//! `bower publish` — one render, several targets (spec § 13 M1).
//!
//! Publishing is a pure fold from a book and its plan to a *render plan*, with
//! renderers as replaceable I/O at the edges — the same relationship
//! `TreeState` has with git. This module owns the fold; the renderers live
//! beside it.
//!
//! As of EPIC-06 Phase 0 it owns [`Target`] alone, which is the one thing the
//! render actually varies on.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use bower_core::prelude::{BookPlan, BookSource};
use serde::Deserialize;

use crate::config::LinkTemplates;
use crate::materialize::BookPath;
use crate::render::Renders;

/// What is being produced.
///
/// Threaded through the render because the elision rule differs, and only
/// because of that. A boolean would do the job today; an enum is right anyway,
/// because spec § 13 names `pdf` and `ipynb` as the next two rungs and a `bool`
/// called `is_html` is a variable that stops being true.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    /// mdBook HTML. Rust fences keep the eye-toggle a reader expands in place.
    Html,
    /// pandoc epub. No toggle exists anywhere in an epub, so every elision —
    /// Rust included — collapses to a comment naming what was left out.
    Epub,
    /// Typst PDF. Elides exactly as an epub does, for the same reason: paper
    /// has no toggle either. Unlike an epub, its typography is ours to choose.
    Pdf,
}

impl Target {
    /// Whether this target can hide code behind a toggle the reader expands.
    ///
    /// True only for [`Target::Html`], and even there only Rust fences use it:
    /// mdBook's hidden-line rule is a Rust feature, not a markdown one.
    #[must_use]
    pub fn has_hidden_lines(self) -> bool {
        matches!(self, Self::Html)
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Html => "html",
            Self::Epub => "epub",
            Self::Pdf => "pdf",
        })
    }
}

impl std::str::FromStr for Target {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "html" => Ok(Self::Html),
            "epub" => Ok(Self::Epub),
            "pdf" => Ok(Self::Pdf),
            other => Err(format!(
                "unknown target `{other}` — this build knows html, epub, and pdf \
                 (ipynb is spec § 15's, and needs play cells)"
            )),
        }
    }
}

/// Why a publish could not proceed.
#[derive(Debug)]
pub enum PublishError {
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
    /// A renderer's binary is not installed.
    MissingTool { tool: String, install: String },
    /// The renderer ran and failed.
    Failed { what: String, stderr: String },
}

impl fmt::Display for PublishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            Self::Parse { path, source } => write!(f, "cannot parse {}: {source}", path.display()),
            Self::MissingTool { tool, install } => {
                write!(f, "`{tool}` is not installed; try: {install}")
            }
            Self::Failed { what, stderr } => write!(f, "{what} failed: {stderr}"),
        }
    }
}

impl std::error::Error for PublishError {}

/// The book's identity, as an epub's metadata needs it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BookMeta {
    pub title: String,
    pub authors: Vec<String>,
    pub language: String,
    /// `[book] description`, mdBook's own key: one sentence saying what the
    /// book is. The home page's cover block shows it (EPIC-28).
    pub description: Option<String>,
    /// The composed cover, when the book ships one. `None` is a normal book:
    /// every book that existed before covers did publishes unchanged.
    pub cover: Option<Cover>,
}

impl BookMeta {
    /// Read `[book]` out of `book.toml`.
    ///
    /// From mdBook's file, not a second copy in `bower.toml`: the book's title
    /// and authors are already written down once, and two places to say who
    /// wrote a book is one place to get it wrong.
    ///
    /// # Errors
    ///
    /// [`PublishError`] if `book.toml` is missing or unparseable. An epub with
    /// no title is not worth producing, so this fails rather than defaulting.
    pub fn load(book_root: &Path) -> Result<Self, PublishError> {
        let path = book_root.join("book.toml");
        let text = std::fs::read_to_string(&path).map_err(|source| PublishError::Read {
            path: path.clone(),
            source,
        })?;
        let wire: WireBookToml =
            toml::from_str(&text).map_err(|source| PublishError::Parse { path, source })?;
        Ok(Self {
            title: wire.book.title,
            authors: wire.book.authors,
            language: wire.book.language,
            description: wire.book.description.filter(|d| !d.trim().is_empty()),
            cover: Publish::load_cover(book_root)?,
        })
    }
}

/// A book's cover, composed into one SVG document.
///
/// A newtype rather than a bare `String` because a cover with artwork is
/// megabytes of base64, and a derived `Debug` on [`BookMeta`] that dumped it
/// would make every failing assertion in this crate unreadable.
#[derive(Clone, Eq, PartialEq)]
pub struct Cover(String);

impl Cover {
    /// The SVG source.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }

    /// Write it where a renderer can point an external tool at it.
    ///
    /// Written to a fresh, exclusively created file beside `path` and renamed
    /// over it. A rename replaces a symlink planted at `path` instead of
    /// writing through it, so the fixed names this is called with
    /// (`.cover.svg`, `.typst/cover.svg`) cannot be used to overwrite another
    /// file (Aikido 1156678490).
    ///
    /// # Errors
    ///
    /// [`PublishError::Read`] if the file cannot be written.
    pub fn write(&self, path: &Path) -> Result<(), PublishError> {
        let fail = |source| PublishError::Read {
            path: path.to_path_buf(),
            source,
        };
        let dir = path.parent().filter(|d| !d.as_os_str().is_empty());
        let mut tmp =
            tempfile::NamedTempFile::new_in(dir.unwrap_or_else(|| Path::new("."))).map_err(fail)?;
        std::io::Write::write_all(&mut tmp, self.0.as_bytes()).map_err(fail)?;
        tmp.persist(path).map_err(|e| fail(e.error))?;
        Ok(())
    }
}

impl fmt::Debug for Cover {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Cover({} bytes)", self.0.len())
    }
}

/// `book.toml` is mdBook's file, full of keys this crate does not own —
/// `src`, `[output.html]`, `[preprocessor.bower]`. So, uniquely among this
/// crate's wire structs, it does **not** carry `deny_unknown_fields`: rejecting
/// a key mdBook added would break every book on the next mdBook release.
#[derive(Deserialize)]
struct WireBookToml {
    book: WireBookTable,
}

#[derive(Deserialize)]
struct WireBookTable {
    title: String,
    #[serde(default)]
    authors: Vec<String>,
    #[serde(default = "Publish::default_language")]
    language: String,
    #[serde(default)]
    description: Option<String>,
}

/// One chapter, rendered for one target.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderedChapter {
    /// Book-relative and `src/`-prefixed, as everywhere else in this crate.
    pub path: String,
    /// The chapter's first heading, or its filename if it has none.
    pub title: String,
    pub markdown: String,
}

/// A part title, placed for a renderer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderedPart {
    pub title: String,
    /// Path of the [`RenderedChapter`] this part comes before.
    pub before: String,
}

/// A file beside the chapters that a chapter links but does not contain — an
/// image, most of the time.
///
/// A path, not the bytes, for a file the book has: [`RenderPlan`] stays pure,
/// and a `Debug` of a book stays readable instead of printing a JPEG. Only a
/// generated asset, which has no file, carries its bytes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderAsset {
    /// Path relative to the book's `src/`, exactly as a chapter links it —
    /// `images/spinal-tap.jpg`. The copy has to land at this same relative
    /// path or the link still dangles.
    pub rel: String,
    /// Where its bytes come from.
    pub from: AssetSource,
}

/// Where a [`RenderAsset`]'s bytes come from.
#[derive(Clone, Eq, PartialEq)]
pub enum AssetSource {
    /// A file in the book, copied as is.
    File(PathBuf),
    /// Drawn by bower, never on disk in `src/`: a table's still (EPIC-21).
    Bytes(Vec<u8>),
}

impl AssetSource {
    /// The bytes: read from the file, or the ones carried.
    ///
    /// # Errors
    ///
    /// [`PublishError::Read`] if the file cannot be read.
    pub fn read(&self) -> Result<Vec<u8>, PublishError> {
        match self {
            Self::File(path) => BookPath::read_listed(path).map_err(|source| PublishError::Read {
                path: path.clone(),
                source,
            }),
            Self::Bytes(bytes) => Ok(bytes.clone()),
        }
    }
}

impl std::fmt::Debug for AssetSource {
    /// A path, or a byte count: never the bytes themselves.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::File(path) => f.debug_tuple("File").field(path).finish(),
            Self::Bytes(bytes) => write!(f, "Bytes({} bytes)", bytes.len()),
        }
    }
}

impl From<PathBuf> for AssetSource {
    fn from(path: PathBuf) -> Self {
        Self::File(path)
    }
}

/// A whole book, rendered for one target.
///
/// Pure: no I/O, no renderer, nothing written. This is to publishing what
/// `TreeState` is to git — and it is what lets a test assert that the epub
/// elides a Rust block while the HTML keeps its toggle, with no renderer
/// installed and no binary artifact to inspect.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RenderPlan {
    pub target: Target,
    pub meta: BookMeta,
    /// The book's edition, from `bower.toml`'s `[book] version`. `None` is a
    /// normal book; it names its artifacts without a version, as it always did.
    pub version: Option<String>,
    pub chapters: Vec<RenderedChapter>,
    /// Part titles, in reading order (EPIC-17). Empty for a book without
    /// parts. The HTML target ignores them: mdBook draws its own.
    pub parts: Vec<RenderedPart>,
    /// Non-markdown files under the book's `src/`. mdBook copies these itself,
    /// so the HTML target ignores them; pandoc and typst are handed only the
    /// files bower writes, and would otherwise render a book with holes in it.
    pub assets: Vec<RenderAsset>,
}

impl Renders {
    /// [`Renders::render_plan`], with each table's render (EPIC-21) in place of its
    /// fence. The stills it links must already be among `assets`, so their
    /// links are rebased like any other asset's.
    #[must_use]
    #[allow(clippy::too_many_arguments)] // render_plan's seven, and the renders; a bundling struct would be one more type for one call
    pub fn render_plan(
        &self,
        book: &BookSource,
        plan: &BookPlan,
        meta: BookMeta,
        target: Target,
        links: &BTreeMap<String, LinkTemplates>,
        version: Option<String>,
        assets: Vec<RenderAsset>,
    ) -> RenderPlan {
        // A home page is HTML only (EPIC-28): paper has its own front matter.
        let html_only =
            |path: &str| target != Target::Html && plan.homes.iter().any(|h| h.loc.chapter == path);
        let chapters = book
            .chapters
            .iter()
            .filter(|c| !html_only(&c.path))
            .map(|c| {
                let markdown = self.chapter(&c.text, &c.path, plan, links, target);
                RenderedChapter {
                    path: c.path.clone(),
                    title: c.title(),
                    markdown: match target {
                        Target::Html => markdown,
                        Target::Epub | Target::Pdf => {
                            Publish::rebase_asset_links(&markdown, &c.path, &assets)
                        }
                    },
                }
            })
            .collect();
        RenderPlan {
            target,
            meta,
            version,
            assets,
            parts: book
                .parts
                .iter()
                .map(|p| RenderedPart {
                    title: p.title.clone(),
                    before: p.first.clone(),
                })
                .collect(),
            chapters,
        }
    }
}

/// What a render produced.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Artifact {
    pub path: PathBuf,
    pub bytes: u64,
}

/// Something that turns a [`RenderPlan`] into files.
///
/// Shaped like `Forge` (`bower/src/forge.rs:57`) and for the same reason: the
/// decisions are tested against a fake, and only the shelling-out is not.
pub trait Renderer {
    /// The binaries this renderer needs, checked before anything is written.
    ///
    /// # Errors
    ///
    /// [`PublishError::MissingTool`], naming the install command.
    fn preflight(&self) -> Result<(), PublishError>;

    /// Produce the artifact under `out`.
    ///
    /// # Errors
    ///
    /// [`PublishError`] if writing fails or the renderer refuses the input.
    fn render(&self, plan: &RenderPlan, out: &Path) -> Result<Artifact, PublishError>;
}

/// The epub, via pandoc.
pub struct PandocRenderer;

impl Renderer for PandocRenderer {
    fn preflight(&self) -> Result<(), PublishError> {
        Publish::need("pandoc", "brew install pandoc")
    }

    fn render(&self, plan: &RenderPlan, out: &Path) -> Result<Artifact, PublishError> {
        let io = |path: &Path| {
            let path = path.to_path_buf();
            move |source| PublishError::Read { path, source }
        };

        std::fs::create_dir_all(out).map_err(io(out))?;
        let chapters = out.join(".chapters");
        let inputs = Publish::write_chapters(&chapters, plan)?;
        // After `write_chapters`, which clears the directory first.
        Publish::copy_assets(&chapters, &plan.assets)?;

        let artifact = out.join(Publish::artifact_name(
            &plan.meta.title,
            plan.version.as_deref(),
            "epub",
        ));
        let mut cmd = std::process::Command::new("pandoc");
        cmd.arg("--from")
            .arg("markdown")
            .arg("--to")
            .arg("epub")
            .arg("--toc")
            .arg("--metadata")
            .arg(format!("title={}", plan.meta.title))
            .arg("--metadata")
            .arg(format!("lang={}", plan.meta.language));
        for author in &plan.meta.authors {
            cmd.arg("--metadata").arg(format!("author={author}"));
        }
        // Written beside the chapters rather than passed inline: pandoc takes a
        // path, and the composed cover is the same bytes the PDF gets.
        if let Some(cover) = &plan.meta.cover {
            let path = out.join(".cover.svg");
            cover.write(&path)?;
            cmd.arg("--epub-cover-image").arg(&path);
        }
        // Pandoc resolves an image path against its working directory, not
        // against the chapter that links it. Without this the epub is built
        // with a warning on stderr and a hole where the picture was.
        cmd.arg("--resource-path").arg(&chapters);
        cmd.arg("-o").arg(&artifact).args(&inputs);

        let output = cmd.output().map_err(|e| PublishError::Failed {
            what: "pandoc".to_string(),
            stderr: e.to_string(),
        })?;
        if !output.status.success() {
            return Err(PublishError::Failed {
                what: "pandoc".to_string(),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            });
        }

        let bytes = std::fs::metadata(&artifact).map_err(io(&artifact))?.len();
        Ok(Artifact {
            path: artifact,
            bytes,
        })
    }
}

/// One asset as the site fingerprint reads it: its `src`-relative path and
/// its bytes.
pub type AssetBytes = (String, Vec<u8>);

/// The HTML, via mdBook.
///
/// This renderer does **not** consume the `RenderPlan` the way `PandocRenderer`
/// does: mdBook re-runs `mdbook-bower` itself, so the render happens inside the
/// preprocessor rather than here. The plan is still built and still checked
/// first — a book that will not resolve fails before `mdbook` is invoked — but
/// the HTML path renders twice. Unifying that means teaching `mdbook-bower` to
/// read a prepared plan, and is deliberately not in EPIC-06.
pub struct MdBookRenderer {
    /// mdBook needs the source directory, not the plan. Hence the field.
    pub book_root: PathBuf,
    /// The `.bower-site` contents, when this render is destined for a site
    /// branch. `None` renders HTML for local reading only.
    pub site_marker: Option<String>,
    /// Where the site's seal is recorded once it is rendered (EPIC-29
    /// Phase 6). Only read with a `site_marker`. `None` writes the marker
    /// unsealed, and `bower push` refuses such a site.
    pub seal: Option<crate::seal::SiteSeal>,
    /// The path the site is served under (`/hello-playbook/`), passed to
    /// mdBook as `output.html.site-url`. mdBook uses it only for
    /// `404.html`'s `<base href>`: that page is served at any depth, so it
    /// is the one page relative links cannot serve. `None` keeps mdBook's
    /// default, `/`. Set from `[book] site` (see [`Self::site_path`]) rather
    /// than in `book.toml`, so the same book renders for any host.
    pub site_path: Option<String>,
    /// Files bower built that mdBook cannot know about, written into the
    /// site after it builds: the REPL controls' modules (EPIC-25).
    pub extra: Vec<RenderAsset>,
}

impl MdBookRenderer {
    /// The path part of a site URL, with a leading and a trailing `/` — the
    /// shape mdBook's `site-url` wants. `https://x.github.io/book` is
    /// `/book/`; a domain of its own is `/`.
    #[must_use]
    pub fn site_path(site: &str) -> String {
        let after_scheme = site.split_once("://").map_or(site, |(_, rest)| rest);
        let path = after_scheme.find('/').map_or("", |at| &after_scheme[at..]);
        let path = path.split(['?', '#']).next().unwrap_or("");
        let trimmed = path.trim_matches('/');
        if trimmed.is_empty() {
            "/".to_string()
        } else {
            format!("/{trimmed}/")
        }
    }
}

impl Renderer for MdBookRenderer {
    fn preflight(&self) -> Result<(), PublishError> {
        Publish::need("mdbook", "cargo install mdbook")?;
        // `book.toml` declares `[preprocessor.bower]`, so mdBook will fail
        // without this on PATH — and failing here says why.
        Publish::need(
            "mdbook-bower",
            "cargo build -p bower && export PATH=\"$PWD/target/debug:$PATH\"",
        )
    }

    fn render(&self, _plan: &RenderPlan, out: &Path) -> Result<Artifact, PublishError> {
        // mdBook resolves `-d` **relative to the book root**, so a relative
        // `out` lands inside the book rather than where the caller asked.
        let dest = std::path::absolute(out).map_err(|source| PublishError::Read {
            path: out.to_path_buf(),
            source,
        })?;
        let mut cmd = std::process::Command::new("mdbook");
        cmd.arg("build").arg(&self.book_root).arg("-d").arg(&dest);
        if let Some(path) = &self.site_path {
            // mdBook's own config override: `MDBOOK_` + the key, `__` for
            // each table, `_` for `-`.
            cmd.env("MDBOOK_OUTPUT__HTML__SITE_URL", path);
        }
        let output = cmd.output().map_err(|e| PublishError::Failed {
            what: "mdbook build".to_string(),
            stderr: e.to_string(),
        })?;
        if !output.status.success() {
            return Err(PublishError::Failed {
                what: "mdbook build".to_string(),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            });
        }
        // Reporting 0 bytes for a file that is not there would hide exactly
        // the bug that `-d` relativity caused.
        Publish::copy_assets(&dest, &self.extra)?;
        if let Some(marker) = &self.site_marker {
            match &self.seal {
                Some(seal) => Publish::write_and_seal_site(&dest, marker, seal),
                None => Publish::write_site_files(&dest, marker),
            }
            .map_err(|source| PublishError::Read {
                path: dest.clone(),
                source,
            })?;
        }

        let index = dest.join("index.html");
        let bytes = std::fs::metadata(&index).map_err(|source| PublishError::Read {
            path: index.clone(),
            source,
        })?;
        Ok(Artifact {
            path: index,
            bytes: bytes.len(),
        })
    }
}

/// The helpers pandoc's Typst writer calls but does not emit.
///
/// pandoc defines these in its *standalone template*, and this renderer
/// deliberately does not use that template — a preamble in front of the body is
/// all a template needs to be. So the definitions have to come from somewhere,
/// and that somewhere is here.
///
/// Which helpers the writer reaches for depends on the pandoc version:
/// pandoc 3.11 emits `#quote(block: true)` and `#divider()`, both of which
/// Typst's standard library provides, while the pandoc in Ubuntu 24.04 emits
/// `#blockquote[…]` and `#horizontalrule`, which it does not. Without these,
/// a book containing a block quote — which is every book with an
/// [`crate::render`] exercise, since an exercise box *is* a block quote outside
/// HTML — fails `typst compile` with `unknown variable: blockquote`.
///
/// Defining a helper the installed pandoc never calls costs nothing: an unused
/// `#let` binding emits no content, so this cannot move a single byte of a PDF
/// rendered through a newer pandoc.
const PANDOC_TYPST_HELPERS: &str = "\
// Definitions pandoc's Typst writer assumes its own template supplies.
// Unused under a pandoc new enough to emit the Typst built-ins instead.
#let blockquote(body) = [
  #set text(size: 0.92em)
  #block(inset: (left: 1.5em, top: 0.2em, bottom: 0.2em))[#body]
]
#let horizontalrule = line(start: (25%, 0%), end: (75%, 0%))
";

/// The PDF, via `pandoc --to typst` and `typst compile`.
///
/// Two steps rather than `pandoc --to pdf`, because that route reaches for
/// LaTeX. EPIC-07 Phase 0 measured both: a LaTeX PDF is **not** reproducible
/// even with `SOURCE_DATE_EPOCH` and `FORCE_SOURCE_DATE` pinned, while a Typst
/// one is byte-identical with `SOURCE_DATE_EPOCH` alone. This project promises
/// byte-identical output everywhere else; a target that cannot is a hole in the
/// argument.
pub struct TypstRenderer {
    /// Seconds since the Unix epoch, pinned so two runs agree. Comes from
    /// `bower.toml`'s `epoch` — the same value that already makes commit SHAs
    /// reproducible. One epoch, every artifact.
    pub epoch: i64,
    /// A `.typ` preamble setting page size, fonts, and code styling. `None`
    /// uses Typst's defaults, which are legible but not tuned for code.
    pub template: Option<PathBuf>,
}

impl Renderer for TypstRenderer {
    fn preflight(&self) -> Result<(), PublishError> {
        Publish::need("pandoc", "brew install pandoc")?;
        Publish::need("typst", "brew install typst")?;
        if let Some(template) = &self.template {
            let text = std::fs::read_to_string(template).map_err(|source| PublishError::Read {
                path: template.clone(),
                source,
            })?;
            Publish::check_fonts(&text)?;
        }
        Ok(())
    }

    fn render(&self, plan: &RenderPlan, out: &Path) -> Result<Artifact, PublishError> {
        let io = |path: &Path| {
            let path = path.to_path_buf();
            move |source| PublishError::Read { path, source }
        };

        std::fs::create_dir_all(out).map_err(io(out))?;
        let work = out.join(".typst");
        let inputs = Publish::write_chapters(&work.join("chapters"), plan)?;
        // Beside `book.typ`, not beside the chapters: typst resolves an
        // `image("images/x.jpg")` against the `.typ` file it is compiling.
        Publish::copy_assets(&work, &plan.assets)?;

        // One `.typ` for the whole book: pandoc resolves cross-chapter links
        // and builds one document, which is what a PDF is.
        let body = work.join("body.typ");
        let mut cmd = std::process::Command::new("pandoc");
        cmd.arg("--from")
            .arg("markdown")
            .arg("--to")
            .arg("typst")
            .arg("--metadata")
            .arg(format!("title={}", plan.meta.title))
            .arg("--metadata")
            .arg(format!("lang={}", plan.meta.language));
        for author in &plan.meta.authors {
            cmd.arg("--metadata").arg(format!("author={author}"));
        }
        let output = cmd
            .arg("-o")
            .arg(&body)
            .args(&inputs)
            .output()
            .map_err(|e| PublishError::Failed {
                what: "pandoc --to typst".to_string(),
                stderr: e.to_string(),
            })?;
        if !output.status.success() {
            return Err(PublishError::Failed {
                what: "pandoc --to typst".to_string(),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            });
        }

        // The template goes in front of pandoc's output rather than around it:
        // Typst's `#set` rules apply to everything that follows, so a preamble
        // is all a template needs to be.
        let source = work.join("book.typ");
        let mut text = String::new();
        if let Some(template) = &self.template {
            text.push_str(&std::fs::read_to_string(template).map_err(io(template))?);
            text.push('\n');
        }
        text.push_str(PANDOC_TYPST_HELPERS);
        // Between the template and the body, because the template's `#set`
        // rules must already be in force and the cover must precede chapter
        // one. `#page` with a body opens a page of its own, so the override of
        // margin and numbering ends when the cover does.
        if let Some(cover) = &plan.meta.cover {
            cover.write(&work.join("cover.svg"))?;
            text.push_str(
                "#page(margin: 0pt, numbering: none)[\n  \
                 #image(\"cover.svg\", width: 100%, height: 100%, fit: \"contain\")\n]\n\
                 // The cover is not page 1. Without this reset the first page a\n\
                 // reader sees prints \"2\", because Typst counts the cover even\n\
                 // though it prints no number on it.\n\
                 #counter(page).update(1)\n",
            );
        }
        text.push_str(&std::fs::read_to_string(&body).map_err(io(&body))?);
        std::fs::write(&source, text).map_err(io(&source))?;

        let artifact = out.join(Publish::artifact_name(
            &plan.meta.title,
            plan.version.as_deref(),
            "pdf",
        ));
        let output = std::process::Command::new("typst")
            .arg("compile")
            // Phase 0 measured this: without it, two runs differ; with it, they
            // are byte-identical.
            .env("SOURCE_DATE_EPOCH", self.epoch.to_string())
            .arg(&source)
            .arg(&artifact)
            .output()
            .map_err(|e| PublishError::Failed {
                what: "typst compile".to_string(),
                stderr: e.to_string(),
            })?;
        if !output.status.success() {
            return Err(PublishError::Failed {
                what: "typst compile".to_string(),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            });
        }

        let bytes = std::fs::metadata(&artifact).map_err(io(&artifact))?.len();
        Ok(Artifact {
            path: artifact,
            bytes,
        })
    }
}

/// A [`Renderer`] that writes nothing and remembers what it was handed.
///
/// Public for the same reason `FakeForge` is: an integration test needs it, and
/// the assertions that matter are about what a renderer was *given*, which only
/// something that records can answer.
pub struct FakeRenderer {
    seen: std::cell::RefCell<Vec<RenderPlan>>,
}

impl Default for FakeRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeRenderer {
    #[must_use]
    pub fn new() -> Self {
        Self {
            seen: std::cell::RefCell::new(Vec::new()),
        }
    }

    /// Every plan this renderer was asked to render, in order.
    #[must_use]
    pub fn seen(&self) -> Vec<RenderPlan> {
        self.seen.borrow().clone()
    }
}

impl Renderer for FakeRenderer {
    fn preflight(&self) -> Result<(), PublishError> {
        Ok(())
    }

    fn render(&self, plan: &RenderPlan, out: &Path) -> Result<Artifact, PublishError> {
        self.seen.borrow_mut().push(plan.clone());
        Ok(Artifact {
            path: out.join("fake"),
            bytes: 0,
        })
    }
}

/// The parts of `bower publish` no single renderer owns: the cover, the
/// render plan, assets, and the site's fingerprint.
pub struct Publish;

impl Publish {
    /// The composed cover of the book at `book_root`, if it ships one.
    ///
    /// Found by convention beside `book.toml`, exactly as `template.typ` is
    /// (`bower/src/main.rs`): `cover.svg` is the title band, and `cover.png` /
    /// `cover.jpg` is optional artwork stacked below it. A book with the svg and
    /// no artwork gets a cover that is all title, which is what lets an author add
    /// the picture later without a second code path.
    ///
    /// # Errors
    ///
    /// [`PublishError::Read`] if a file that exists cannot be read.
    pub fn load_cover(book_root: &Path) -> Result<Option<Cover>, PublishError> {
        let Some(title) = Self::book_file(book_root, "cover.svg")? else {
            return Ok(None);
        };
        let text = String::from_utf8(title).map_err(|e| PublishError::Read {
            path: book_root.join("cover.svg"),
            source: std::io::Error::other(e),
        })?;

        // First match wins, in a fixed order: two artwork files would otherwise
        // make the cover depend on directory iteration order, and this project
        // does not have artifacts that depend on that.
        for name in ["cover.png", "cover.jpg", "cover.jpeg"] {
            let Some(mime) = Self::art_mime(Path::new(name)) else {
                continue;
            };
            if let Some(bytes) = Self::book_file(book_root, name)? {
                return Ok(Some(Cover(Self::compose_cover(
                    &text,
                    Some((&bytes, mime)),
                ))));
            }
        }
        Ok(Some(Cover(Self::compose_cover(&text, None))))
    }

    /// The bytes of `name` beside `book.toml`, through [`BookPath`]: `None`
    /// when it is not there, refused when it is a symbolic link (EPIC-29, Q1).
    fn book_file(book_root: &Path, name: &str) -> Result<Option<Vec<u8>>, PublishError> {
        let read = BookPath::resolve(book_root, name).and_then(|p| p.read());
        match read {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(PublishError::Read {
                path: book_root.join(name),
                source,
            }),
        }
    }

    /// The MIME type of an artwork file, by extension.
    ///
    /// A closed list, because the value is written into a `data:` URI: guessing
    /// wrong there produces a cover that renders in one reader and not the next.
    fn art_mime(path: &Path) -> Option<&'static str> {
        match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "png" => Some("image/png"),
            "jpg" | "jpeg" => Some("image/jpeg"),
            _ => None,
        }
    }

    /// The cover page: a title band on top, artwork below it.
    ///
    /// Pure, and the reason this is one function rather than two renderer methods:
    /// epub and PDF both need exactly **one** image file, so the stacking has to
    /// happen before either renderer sees it. Compose once, hand the same bytes to
    /// pandoc and to Typst, and the two formats cannot drift apart.
    ///
    /// Artwork is embedded as a `data:` URI rather than linked, so the composed
    /// file is self-contained — a linked path would resolve differently in
    /// pandoc's working directory than in Typst's.
    #[must_use]
    pub fn compose_cover(title_svg: &str, art: Option<(&[u8], &str)>) -> String {
        // A 2:3 page, the ordinary book-cover proportion. Fixed rather than
        // configurable: this is a coordinate system, not a design decision — both
        // renderers scale the result to whatever page they have.
        const W: u32 = 1600;
        const H: u32 = 2400;
        const BAND: u32 = 800;

        let band = if art.is_some() { BAND } else { H };
        // Built in one `format!` rather than appended to: an SVG document has no
        // meaning until it is whole, and a half-written one is not a thing this
        // function should be able to hold.
        let title = Self::nest_svg(title_svg, 0, 0, W, band);
        let artwork = art.map_or_else(String::new, |(bytes, mime)| {
            // `slice` rather than `meet`: artwork fills its band and is cropped,
            // because a letterboxed photo on a cover reads as a mistake.
            format!(
                "<image x=\"0\" y=\"{BAND}\" width=\"{W}\" height=\"{}\" \
    preserveAspectRatio=\"xMidYMid slice\" xlink:href=\"data:{mime};base64,{}\"/>",
                H - BAND,
                Self::base64(bytes)
            )
        });
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" \
    version=\"1.1\" width=\"{W}\" height=\"{H}\" viewBox=\"0 0 {W} {H}\">\
    <rect width=\"{W}\" height=\"{H}\" fill=\"#ffffff\"/>{title}{artwork}</svg>"
        )
    }

    /// Place one SVG document inside another as a viewport at `(at_x, at_y)`.
    ///
    /// The surgery is on the root start tag only: the prologue is dropped (an
    /// `<?xml?>` declaration is legal at the top of a file and illegal in the
    /// middle of one), and the sizing attributes are replaced with ours so the
    /// author's drawing scales into the band instead of overflowing it. Its
    /// `viewBox` is kept — that is what says how the drawing maps onto its own
    /// coordinates — and synthesized from `width`/`height` when it has none.
    fn nest_svg(svg: &str, at_x: u32, at_y: u32, width: u32, height: u32) -> String {
        let body = Self::strip_prologue(svg);
        let Some(open) = body.find("<svg") else {
            return String::new();
        };
        let rest = &body[open + "<svg".len()..];
        let Some(close) = Self::tag_end(rest) else {
            return String::new();
        };
        let (mut inner, tail) = (&rest[..close], &rest[close + 1..]);

        let self_closing = inner.trim_end().ends_with('/');
        if self_closing {
            inner = &inner[..inner.trim_end().len() - 1];
        }
        let attrs = Self::attrs_of(inner);
        let value = |name: &str| {
            attrs
                .iter()
                .find(|(found, _)| found == name)
                .map(|(_, v)| v.as_str())
        };
        let number = |name: &str| {
            value(name).and_then(|v| v.trim().trim_end_matches("px").parse::<f64>().ok())
        };
        let view_box = value("viewBox").map_or_else(
            || match (number("width"), number("height")) {
                (Some(wide), Some(high)) => format!("0 0 {wide} {high}"),
                _ => format!("0 0 {width} {height}"),
            },
            ToString::to_string,
        );
        let kept = attrs
            .iter()
            .filter(|(name, _)| {
                !matches!(
                    name.as_str(),
                    "x" | "y" | "width" | "height" | "viewBox" | "preserveAspectRatio"
                )
            })
            .fold(String::new(), |mut acc, (name, v)| {
                acc.push(' ');
                acc.push_str(name);
                acc.push_str("=\"");
                acc.push_str(v);
                acc.push('"');
                acc
            });

        let head = format!(
            "<svg{kept} x=\"{at_x}\" y=\"{at_y}\" width=\"{width}\" height=\"{height}\" \
    viewBox=\"{view_box}\" preserveAspectRatio=\"xMidYMid meet\""
        );
        if self_closing {
            format!("{head}/>")
        } else {
            format!("{head}>{tail}")
        }
    }

    /// Everything before an SVG's root element: declaration, doctype, comments.
    fn strip_prologue(svg: &str) -> &str {
        svg.find("<svg").map_or(svg, |i| &svg[i..])
    }

    /// The offset of the `>` that closes a start tag, ignoring quoted `>`.
    fn tag_end(rest: &str) -> Option<usize> {
        let mut quote = None;
        for (i, c) in rest.char_indices() {
            match (quote, c) {
                (None, '"' | '\'') => quote = Some(c),
                (Some(q), c) if c == q => quote = None,
                (None, '>') => return Some(i),
                _ => {}
            }
        }
        None
    }

    /// The `name="value"` pairs inside a start tag.
    ///
    /// A scanner rather than an XML parser: this crate parses its own directives by
    /// hand for the same reason, and the input here is one start tag.
    fn attrs_of(inner: &str) -> Vec<(String, String)> {
        let chars: Vec<char> = inner.chars().collect();
        let mut out = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            while chars.get(i).is_some_and(|c| c.is_whitespace()) {
                i += 1;
            }
            let start = i;
            while chars
                .get(i)
                .is_some_and(|c| !c.is_whitespace() && *c != '=')
            {
                i += 1;
            }
            if i == start {
                break;
            }
            let name: String = chars[start..i].iter().collect();
            while chars.get(i).is_some_and(|c| c.is_whitespace()) {
                i += 1;
            }
            if chars.get(i) != Some(&'=') {
                out.push((name, String::new()));
                continue;
            }
            i += 1;
            while chars.get(i).is_some_and(|c| c.is_whitespace()) {
                i += 1;
            }
            let quote = chars.get(i).copied().filter(|c| *c == '"' || *c == '\'');
            if quote.is_some() {
                i += 1;
            }
            let vstart = i;
            while chars
                .get(i)
                .is_some_and(|c| quote.map_or(!c.is_whitespace(), |q| *c != q))
            {
                i += 1;
            }
            let value: String = chars[vstart..i].iter().collect();
            if i < chars.len() {
                i += 1;
            }
            out.push((name, value));
        }
        out
    }

    /// Standard base64, written out rather than pulled in.
    ///
    /// Same call as the FNV-1a digest below: a dependency for forty lines of table
    /// lookup is a dependency this project has declined before.
    pub(crate) fn base64(bytes: &[u8]) -> String {
        const ALPHABET: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let at = |i: usize| char::from(ALPHABET[i & 63]);

        let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for chunk in bytes.chunks(3) {
            let byte = |i: usize| usize::from(chunk.get(i).copied().unwrap_or(0));
            let n = (byte(0) << 16) | (byte(1) << 8) | byte(2);
            out.push(at(n >> 18));
            out.push(at(n >> 12));
            out.push(if chunk.len() > 1 { at(n >> 6) } else { '=' });
            out.push(if chunk.len() > 2 { at(n) } else { '=' });
        }
        out
    }

    fn default_language() -> String {
        "en".to_string()
    }

    /// The markdown handed to pandoc for one part title: the heading alone on a
    /// page. The page breaks are raw Typst, so the Typst writer emits them and the
    /// epub writer drops them, and one text serves both targets.
    #[must_use]
    pub fn part_divider(title: &str) -> String {
        const BREAK: &str = "```{=typst}\n#pagebreak(weak: true)\n```\n";
        format!("{BREAK}\n# {title}\n\n{BREAK}")
    }

    /// Fold a loaded book and its resolved plan into a render plan.
    #[must_use]
    pub fn render_plan(
        book: &BookSource,
        plan: &BookPlan,
        meta: BookMeta,
        target: Target,
        links: &BTreeMap<String, LinkTemplates>,
        version: Option<String>,
        assets: Vec<RenderAsset>,
    ) -> RenderPlan {
        Renders::default().render_plan(book, plan, meta, target, links, version, assets)
    }

    /// Rewrite a chapter's links to book assets so they resolve from `src/`.
    ///
    /// mdBook resolves a link against the chapter's own directory, so a chapter
    /// in `src/prelude/` rightly links `../images/a.jpg`. pandoc and typst see one
    /// flattened document whose assets are mirrored from `src/`, where that link
    /// climbs out of the book — typst refuses it, pandoc drops the image. Only a
    /// link that lands on a known asset is touched: a chapter link, a URL, or a
    /// typo is left exactly as written, for its own error to report.
    fn rebase_asset_links(markdown: &str, chapter: &str, assets: &[RenderAsset]) -> String {
        let dir = chapter
            .strip_prefix("src/")
            .unwrap_or(chapter)
            .rsplit_once('/')
            .map_or("", |(dir, _)| dir);
        if dir.is_empty() {
            return markdown.to_string();
        }
        let mut out = String::with_capacity(markdown.len());
        let mut rest = markdown;
        while let Some(i) = rest.find("](") {
            let (before, after) = rest.split_at(i + 2);
            out.push_str(before);
            let Some(j) = after.find(')') else {
                rest = after;
                break;
            };
            let inside = &after[..j];
            // `(path "title")`: only the path moves.
            let (target, title) = inside.split_once(' ').unwrap_or((inside, ""));
            match Self::rebased(dir, target, assets) {
                Some(new) => {
                    out.push_str(&new);
                    if !title.is_empty() {
                        out.push(' ');
                        out.push_str(title);
                    }
                }
                None => out.push_str(inside),
            }
            out.push(')');
            rest = &after[j + 1..];
        }
        out.push_str(rest);
        out
    }

    /// `target`, read from `dir`, as a `src/`-relative path — when it names one of
    /// `assets`. Still percent-encoded as the author wrote it; decoded only to
    /// compare against the file on disk.
    fn rebased(dir: &str, target: &str, assets: &[RenderAsset]) -> Option<String> {
        if target.is_empty() || target.contains("://") || target.starts_with(['#', '/']) {
            return None;
        }
        let mut parts: Vec<&str> = dir.split('/').collect();
        for seg in target.split('/') {
            match seg {
                "" | "." => {}
                ".." => {
                    parts.pop()?;
                }
                _ => parts.push(seg),
            }
        }
        let joined = parts.join("/");
        let decoded = Self::percent_decode(&joined);
        assets.iter().any(|a| a.rel == decoded).then_some(joined)
    }

    /// `%XX` escapes decoded, anything malformed kept as is. Enough to match a
    /// link like `Sinfonie_5%2C_4.png` to the file `Sinfonie_5,_4.png`.
    fn percent_decode(s: &str) -> String {
        let bytes = s.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%'
                && let Some(hex) = s.get(i + 1..i + 3)
                && let Ok(b) = u8::from_str_radix(hex, 16)
            {
                out.push(b);
                i += 3;
            } else {
                out.push(bytes[i]);
                i += 1;
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    }

    /// Whether a binary can be run at all.
    ///
    /// Pure enough to test: point it at a name nothing could plausibly install.
    #[must_use]
    pub fn tool_present(tool: &str) -> bool {
        std::process::Command::new(tool)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
    }

    fn need(tool: &str, install: &str) -> Result<(), PublishError> {
        if Self::tool_present(tool) {
            Ok(())
        } else {
            Err(PublishError::MissingTool {
                tool: tool.to_string(),
                install: install.to_string(),
            })
        }
    }

    /// What a rendered artifact is called: the book's slug, its version when it
    /// declares one, and the target's extension.
    ///
    /// `Rust for Failures` at `0.1.0` becomes `rust-for-failures_0.1.0.epub`. A
    /// book with no `version` keeps the plain `hello-playbook.epub` — every book
    /// that existed before this did publishes under the name it always had.
    ///
    /// The version is filtered rather than slugged: a dot separates a version's
    /// parts and must survive, while anything a filesystem or a URL would argue
    /// about is dropped.
    #[must_use]
    pub fn artifact_name(title: &str, version: Option<&str>, ext: &str) -> String {
        let stem = Self::slug(title);
        match version.map(Self::version_tag).filter(|v| !v.is_empty()) {
            Some(v) => format!("{stem}_{v}.{ext}"),
            None => format!("{stem}.{ext}"),
        }
    }

    /// The filename-safe part of a version string.
    fn version_tag(version: &str) -> String {
        version
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
            .collect()
    }

    /// A filename-safe form of a book's title: `Hello, Playbook` → `hello-playbook`.
    #[must_use]
    pub fn slug(title: &str) -> String {
        let mut out = String::with_capacity(title.len());
        let mut dash = false;
        for c in title.chars() {
            if c.is_ascii_alphanumeric() {
                out.push(c.to_ascii_lowercase());
                dash = false;
            } else if !dash && !out.is_empty() {
                out.push('-');
                dash = true;
            }
        }
        // A title of pure punctuation would otherwise name a file `-`.
        let trimmed = out.trim_end_matches('-');
        if trimmed.is_empty() {
            "book".to_string()
        } else {
            trimmed.to_string()
        }
    }

    /// Write a plan's chapters to `dir` as numbered markdown files, in reading
    /// order, with a [`Publish::part_divider`] before each chapter a part opens at, and
    /// return them in that order.
    ///
    /// Shared by every renderer that hands files to an external tool. Two copies of
    /// this loop would be two chances to order a book differently, and a reader
    /// would only find out at chapter 3.
    ///
    /// # Errors
    ///
    /// Any filesystem failure while clearing, creating, or writing.
    pub fn write_chapters(dir: &Path, plan: &RenderPlan) -> Result<Vec<PathBuf>, PublishError> {
        let io = |path: &Path| {
            let path = path.to_path_buf();
            move |source| PublishError::Read { path, source }
        };

        if dir.exists() {
            std::fs::remove_dir_all(dir).map_err(io(dir))?;
        }
        std::fs::create_dir_all(dir).map_err(io(dir))?;

        let mut out = Vec::with_capacity(plan.chapters.len() + plan.parts.len());
        // Numbered so the order an external tool receives is visible on disk.
        // Dividers share the count, so a book without parts keeps its names.
        let mut write = |stem: &str, text: &str| {
            let file = dir.join(format!("{:03}-{stem}.md", out.len() + 1));
            std::fs::write(&file, text).map_err(io(&file))?;
            out.push(file);
            Ok::<_, PublishError>(())
        };
        for chapter in &plan.chapters {
            for part in plan.parts.iter().filter(|p| p.before == chapter.path) {
                write("part", &Self::part_divider(&part.title))?;
            }
            let stem = chapter
                .path
                .rsplit('/')
                .next()
                .unwrap_or(&chapter.path)
                .trim_end_matches(".md");
            write(stem, &chapter.markdown)?;
        }
        Ok(out)
    }

    /// Every non-markdown file under a book's `src/`, sorted, book-`src`-relative.
    ///
    /// mdBook already does this for the HTML target, which is why a missing image
    /// only ever showed up in the epub and the PDF. The rule is mdBook's rule:
    /// markdown is a chapter, anything else is a file to carry along. Guessing at
    /// a list of image extensions instead would drop the next `.svg` or `.csv` a
    /// chapter links, and drop it silently.
    #[must_use]
    pub fn book_assets(book_root: &Path) -> Vec<RenderAsset> {
        let src = book_root.join("src");
        let mut out = Vec::new();
        Self::collect_assets_into(&src, &src, &mut out);
        out.sort_by(|a, b| a.rel.cmp(&b.rel));
        out
    }

    /// What the HTML book is made from that is not under `src/`: `book.toml`,
    /// `bower.toml` and every file under `theme/`, sorted, book-root-relative
    /// (`theme/table.js`).
    ///
    /// These never reach paper — a chapter cannot link them — so they are not
    /// [`Publish::book_assets`]. But they decide what the rendered site *is*: `book.toml`
    /// names the scripts and stylesheets, and `theme/` holds them. Until EPIC-19
    /// neither was fingerprinted, so editing the script that upgrades a picture
    /// left `bower status` saying the site was in sync (found by EPIC-18, which
    /// left it for the next EPIC rather than mark every book's site stale as a
    /// side effect of a spike).
    ///
    /// `bower.toml` holds the link templates in every step's footer, and the
    /// `repl_build` that makes a page's wasm. All of it is hashed, though some
    /// keys (`check`, `github`) never reach a page: a false "stale" costs one
    /// re-render, and a list of the keys that count could miss one.
    #[must_use]
    pub fn theme_assets(book_root: &Path) -> Vec<RenderAsset> {
        let mut out = Vec::new();
        for name in ["book.toml", "bower.toml"] {
            let toml = book_root.join(name);
            if toml.is_file() {
                out.push(RenderAsset {
                    rel: name.to_string(),
                    from: toml.into(),
                });
            }
        }
        let theme = book_root.join("theme");
        let mut files = Vec::new();
        Self::collect_assets_into(&theme, &theme, &mut files);
        out.extend(files.into_iter().map(|a| RenderAsset {
            rel: format!("theme/{}", a.rel),
            from: a.from,
        }));
        out.sort_by(|a, b| a.rel.cmp(&b.rel));
        out
    }

    /// Walk `dir`, recording every non-markdown file relative to `src`.
    ///
    /// A directory that cannot be read is skipped rather than fatal: a book whose
    /// `src/` has no extra files at all is the normal case, and an unreadable
    /// subdirectory is not a reason to refuse to render the prose.
    ///
    /// A symbolic link is not followed (EPIC-29, Q1). It is recorded like a
    /// file, so [`AssetSource::read`] and [`Publish::copy_assets`] refuse it by
    /// name, rather than the walk dropping it without a word.
    fn collect_assets_into(src: &Path, dir: &Path, out: &mut Vec<RenderAsset>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            // Dotfiles are the renderers' own scratch, never book content.
            if path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with('.'))
            {
                continue;
            }
            // `file_type` does not follow a link; `Path::is_dir` would.
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                Self::collect_assets_into(src, &path, out);
            } else if !path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                && let Ok(rel) = path.strip_prefix(src)
            {
                // Slashes, not the platform separator: this string is compared
                // against what a markdown link says, and a link says `/`.
                let rel = rel
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/");
                out.push(RenderAsset {
                    rel,
                    from: path.into(),
                });
            }
        }
    }

    /// Copy a plan's assets under `dir`, keeping their relative paths.
    ///
    /// `dir` is whatever the external tool resolves links against, and the two
    /// tools disagree: typst resolves against the `.typ` it is compiling, pandoc
    /// against its `--resource-path`. Both are satisfied by the same mirror, put
    /// in a different place.
    ///
    /// # Errors
    ///
    /// Any filesystem failure while creating a directory or copying a file.
    pub fn copy_assets(dir: &Path, assets: &[RenderAsset]) -> Result<(), PublishError> {
        for asset in assets {
            let dest = dir.join(&asset.rel);
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).map_err(|source| PublishError::Read {
                    path: parent.to_path_buf(),
                    source,
                })?;
            }
            match &asset.from {
                AssetSource::File(_) => {
                    // Read without following a link, then written: `fs::copy`
                    // follows one.
                    let bytes = asset.from.read()?;
                    std::fs::write(&dest, bytes).map_err(|source| PublishError::Read {
                        path: dest.clone(),
                        source,
                    })?;
                }
                AssetSource::Bytes(bytes) => {
                    std::fs::write(&dest, bytes).map_err(|source| PublishError::Read {
                        path: dest.clone(),
                        source,
                    })?;
                }
            }
        }
        Ok(())
    }

    /// A short, stable fingerprint of a plan.
    ///
    /// FNV-1a, written out rather than pulled in: "did this change" needs no
    /// cryptography, and this project has declined a dependency for less. Stable
    /// across runs and machines, which is all the site marker asks of it.
    #[must_use]
    pub fn digest(text: &str) -> String {
        Self::digest_bytes(text.as_bytes())
    }

    /// [`Publish::digest`] over raw bytes. A figure's SVG is text; its `.wasm` is not, and
    /// the site fingerprint has to hash both.
    #[must_use]
    pub fn digest_bytes(bytes: &[u8]) -> String {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        format!("{h:016x}")
    }

    /// What the rendered book depends on, as one string to digest.
    ///
    /// **Not just the lock.** `lock_text` records step ids, expectations, anchors,
    /// and files — but not commit subjects, and not a word of prose. Digesting it
    /// alone means an edited paragraph, or a changed `msg=`, leaves the site
    /// reporting "in sync" while serving different text. That was found live on
    /// 2 September 2026, by changing one `msg=` and watching the repo drift while
    /// the site did not.
    ///
    /// So: the lock, plus every chapter's source, plus every part mark, plus the
    /// bytes of every file under `src/` that is not a chapter — a redrawn figure
    /// changes the render without changing a word (EPIC-18). Some
    /// changes this catches would render identically — a trailing space, say — and
    /// that is the right way to be wrong. A false "stale" costs one re-render; a false "in sync" serves the
    /// wrong book.
    #[must_use]
    pub fn site_fingerprint(book: &BookSource, lock: &str, assets: &[AssetBytes]) -> String {
        let mut all = String::from(lock);
        for chapter in &book.chapters {
            all.push_str(&chapter.path);
            all.push('\n');
            all.push_str(&chapter.text);
        }
        // Parts go after chapters, and only when there are any, so a book without
        // parts keeps the fingerprint it had before parts existed.
        for part in &book.parts {
            all.push_str("\npart\n");
            all.push_str(&part.title);
            all.push('\n');
            all.push_str(&part.first);
            all.push('\n');
        }
        // Assets go last by the same rule: a book without figures keeps the
        // fingerprint it had before figures existed.
        let mut bytes = all.into_bytes();
        for (rel, data) in assets {
            bytes.extend_from_slice(b"\nasset\n");
            bytes.extend_from_slice(rel.as_bytes());
            bytes.push(b'\n');
            bytes.extend_from_slice(data);
        }
        Self::digest_bytes(&bytes)
    }

    /// Read every asset [`Publish::book_assets`] found, keeping its order.
    ///
    /// # Errors
    ///
    /// [`PublishError::Read`] if a file cannot be read — removed between the walk
    /// and the read, or unreadable. A fingerprint that skipped it would claim a
    /// site is in sync with a book nobody could render.
    pub fn read_assets(assets: &[RenderAsset]) -> Result<Vec<AssetBytes>, PublishError> {
        assets
            .iter()
            .map(|a| a.from.read().map(|bytes| (a.rel.clone(), bytes)))
            .collect()
    }

    /// Every asset of the book at `book_root`, read — what [`Publish::site_fingerprint`]
    /// needs beside the book and the lock: the `src/` files paper also gets,
    /// then `book.toml`, `bower.toml` and `theme/**`, which only the HTML book uses
    /// ([`Publish::theme_assets`]). A book with neither keeps the fingerprint it had.
    ///
    /// # Errors
    ///
    /// As [`Publish::read_assets`].
    pub fn site_assets(book_root: &Path) -> Result<Vec<AssetBytes>, PublishError> {
        let mut all = Self::book_assets(book_root);
        all.extend(Self::theme_assets(book_root));
        Self::read_assets(&all)
    }

    /// The contents of `.bower-site`.
    ///
    /// One file, two jobs. `marker_line` makes it readable by
    /// `trailers::Trailers::book_named_in`, so `bower push`'s gate works on a site branch
    /// unchanged — a branch with content and no marker is refused. The digest lets
    /// `bower status` answer "is this site current?" without fetching a page.
    #[must_use]
    pub fn site_marker(book_name: &str, fingerprint: &str) -> String {
        format!(
            "{}\n\nplan-digest: {}\n",
            crate::trailers::Trailers::marker_line(book_name),
            fingerprint
        )
    }

    /// The plan digest a `.bower-site` records, if it carries one.
    ///
    /// The inverse of the `plan-digest:` line [`Publish::site_marker`] writes. Together they
    /// answer "was this site rendered from the plan the book produces now?" without
    /// fetching a single page.
    #[must_use]
    pub fn site_plan_digest(marker: &str) -> Option<&str> {
        marker
            .lines()
            .find_map(|l| l.trim().strip_prefix("plan-digest:"))
            .map(str::trim)
            .filter(|d| !d.is_empty())
    }

    /// Write the two files a static host needs beside the rendered book.
    ///
    /// `.nojekyll` matters more than it looks: without it GitHub Pages runs Jekyll,
    /// which silently drops files and directories beginning with `_`. mdBook emits
    /// none today, so the failure mode is missing CSS with no error anywhere —
    /// exactly the class of bug that survives unnoticed.
    ///
    /// # Errors
    ///
    /// Any filesystem failure while writing.
    pub fn write_site_files(dir: &Path, marker: &str) -> std::io::Result<()> {
        std::fs::write(dir.join(".nojekyll"), "")?;
        std::fs::write(dir.join(".bower-site"), marker)
    }

    /// [`Publish::write_site_files`], then seal the finished directory
    /// (EPIC-29 Phase 6): its [`crate::seal::SiteSeal::digest`] is recorded in
    /// `seal`, where `bower status` and `bower push` compare against it. Last,
    /// so the seal covers every file the push will send, the marker included.
    ///
    /// # Errors
    ///
    /// Any filesystem failure while writing, hashing or recording.
    pub fn write_and_seal_site(
        dir: &Path,
        marker: &str,
        seal: &crate::seal::SiteSeal,
    ) -> std::io::Result<()> {
        Self::write_site_files(dir, marker)?;
        seal.record(dir, &crate::seal::SiteSeal::digest(dir)?)
    }

    /// Refuse a template naming a font Typst cannot see.
    ///
    /// Typst substitutes silently for a missing font, which is precisely how the
    /// `⋯` glyph bug reached a spike unnoticed (EPIC-06, corrigendum item 7). A
    /// template that asks for a face nobody has should say so, not quietly render
    /// in something else.
    ///
    /// # Errors
    ///
    /// [`PublishError::MissingTool`] naming the font and how to see the list.
    pub fn check_fonts(template: &str) -> Result<(), PublishError> {
        let available = std::process::Command::new("typst")
            .arg("fonts")
            .output()
            .map_err(|e| PublishError::Failed {
                what: "typst fonts".to_string(),
                stderr: e.to_string(),
            })?;
        let have = String::from_utf8_lossy(&available.stdout);

        for name in Self::fonts_named_in(template) {
            if !have.lines().any(|f| f.trim() == name) {
                return Err(PublishError::MissingTool {
                    tool: format!("font `{name}`"),
                    install: "install it, or run `typst fonts` to see what is available"
                        .to_string(),
                });
            }
        }
        Ok(())
    }

    /// Every `font: "…"` a Typst template names.
    ///
    /// Deliberately a scan rather than a parser: this is a guard, and a guard that
    /// needs a language front end to work is a guard that stops working.
    #[must_use]
    pub fn fonts_named_in(template: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = template;
        while let Some(i) = rest.find("font:") {
            rest = &rest[i + 5..];
            let Some(open) = rest.find('"') else { break };
            let after = &rest[open + 1..];
            let Some(close) = after.find('"') else { break };
            let name = after[..close].to_string();
            if !name.is_empty() && !out.contains(&name) {
                out.push(name);
            }
            rest = &after[close + 1..];
        }
        out
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod publish_tests {
    use super::*;

    struct Fx;

    impl Fx {
        fn sample_root() -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("books")
                .join("hello-playbook")
        }

        fn sample_plan() -> (BookSource, BookPlan) {
            let book = BookLoader::new(&Self::sample_root()).load().unwrap();
            let plan =
                BookPlan::resolve(&book, &RepoCatalog::from_names(&["hello-playbook"])).unwrap();
            (book, plan)
        }

        fn links() -> BTreeMap<String, LinkTemplates> {
            let mut m = BTreeMap::new();
            m.insert(
                "hello-playbook".to_string(),
                LinkTemplates {
                    blob: Some("https://x.invalid/blob/{tag}/{path}#L{start}-L{end}".to_string()),
                    tree: None,
                    commit: None,
                    checkout: None,
                    ..LinkTemplates::default()
                },
            );
            m
        }

        fn asset(rel: &str) -> RenderAsset {
            RenderAsset {
                rel: rel.to_string(),
                from: PathBuf::from("/unused").into(),
            }
        }

        /// The sample's render plan for `target`, with `parts` laid over the book.
        fn parted_plan(parts: Vec<PartMark>, target: Target) -> RenderPlan {
            let (book, plan) = Self::sample_plan();
            let book = book.with_parts(parts).unwrap();
            let meta = BookMeta::load(&Self::sample_root()).unwrap();
            Publish::render_plan(&book, &plan, meta, target, &Self::links(), None, Vec::new())
        }

        fn two_parts() -> Vec<PartMark> {
            vec![
                PartMark::new("Part I: Start", "src/ch01-a-repo-that-builds.md"),
                PartMark::new("Part II: *Checks*", "src/ch03-lints-and-format.md"),
            ]
        }

        fn names(files: &[PathBuf]) -> Vec<String> {
            files
                .iter()
                .map(|f| f.file_name().unwrap().to_string_lossy().into_owned())
                .collect()
        }

        /// A throwaway book root with a `src/` chapter and a figure, for the
        /// theme tests to add to.
        fn theme_fixture(name: &str) -> std::path::PathBuf {
            let dir = std::env::temp_dir().join(format!("bower-theme-{name}"));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("src/figures")).unwrap();
            std::fs::write(dir.join("src/ch01.md"), "# One\n").unwrap();
            std::fs::write(dir.join("src/figures/x.svg"), "<svg/>").unwrap();
            dir
        }
    }

    #[cfg(unix)]
    #[test]
    fn cover_write__replaces_a_planted_symlink_instead_of_writing_through_it() {
        // Aikido 1156678490: `.cover.svg` is a fixed name, so a link planted
        // there used to be written through, over whatever it pointed at.
        let dir = tempfile::tempdir().unwrap();
        let victim = dir.path().join("victim");
        std::fs::write(&victim, "keep me").unwrap();
        let path = dir.path().join(".cover.svg");
        std::os::unix::fs::symlink(&victim, &path).unwrap();

        Cover("<svg/>".to_string()).write(&path).unwrap();

        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "keep me");
        assert!(
            !std::fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "<svg/>");
    }
    #[test]
    fn site_path__a_project_site_is_served_under_its_path() {
        assert_eq!(
            MdBookRenderer::site_path("https://abstecker.github.io/hello-playbook"),
            "/hello-playbook/"
        );
        assert_eq!(
            MdBookRenderer::site_path("https://abstecker.github.io/hello-playbook/"),
            "/hello-playbook/"
        );
        assert_eq!(MdBookRenderer::site_path("https://x.io/a/b"), "/a/b/");
    }

    #[test]
    fn site_path__a_domain_of_its_own_is_served_at_the_root() {
        assert_eq!(MdBookRenderer::site_path("https://books.example"), "/");
        assert_eq!(MdBookRenderer::site_path("https://books.example/"), "/");
    }

    #[test]
    fn site_path__a_query_or_fragment_is_not_part_of_the_path() {
        assert_eq!(
            MdBookRenderer::site_path("https://x.io/book/?v=1#top"),
            "/book/"
        );
    }

    #[test]
    fn target__only_html_hides_lines() {
        assert!(Target::Html.has_hidden_lines());
        assert!(!Target::Epub.has_hidden_lines());
    }

    #[test]
    fn target__pdf_has_no_toggle() {
        // A PDF has no toggle, exactly like an epub. That is the whole render
        // rule this target adds.
        assert!(!Target::Pdf.has_hidden_lines());
    }

    #[test]
    fn target__round_trips_through_its_name() {
        for t in [Target::Html, Target::Epub, Target::Pdf] {
            assert_eq!(t.to_string().parse::<Target>().unwrap(), t);
        }
    }

    #[test]
    fn target__an_unbuilt_target_says_which_are_built() {
        let err = "ipynb".parse::<Target>().unwrap_err();
        assert!(err.contains("html, epub, and pdf"), "{err}");
    }

    use crate::loader::BookLoader;
    use bower_core::prelude::{BookPlan, Chapter, PartMark, RepoCatalog};

    #[test]
    fn meta__comes_from_book_toml() {
        let meta = BookMeta::load(&Fx::sample_root()).unwrap();
        assert_eq!(meta.title, "Hello, Playbook");
        assert_eq!(meta.authors, vec!["ImperialBower".to_string()]);
        assert_eq!(meta.language, "en");
        assert_eq!(
            meta.description.as_deref(),
            Some("A Rust project foundation, taught as a book that builds its own repository.")
        );
    }

    #[test]
    fn meta__missing_book_toml_is_an_error() {
        // An epub with no title is not worth producing.
        let err = BookMeta::load(Path::new("/nonexistent-book")).unwrap_err();
        assert!(matches!(err, PublishError::Read { .. }), "{err:?}");
    }

    #[test]
    fn meta__ignores_the_keys_mdbook_owns() {
        // `book.toml` carries `src`, `[output.html]`, `[preprocessor.bower]`.
        // Rejecting a key mdBook adds would break every book on its next
        // release, so this wire struct alone does not deny unknown fields.
        let meta = BookMeta::load(&Fx::sample_root());
        assert!(meta.is_ok(), "{meta:?}");
    }

    #[test]
    fn book_assets__collects_every_non_markdown_file_under_src() {
        // mdBook copies these itself for the HTML target. pandoc and typst get
        // nothing unless bower hands it to them, and a missing image is a
        // hard error in one and a silent hole in the other.
        let root = std::env::temp_dir().join("bower-book-assets");
        let _ = std::fs::remove_dir_all(&root);
        let src = root.join("src");
        std::fs::create_dir_all(src.join("images")).unwrap();
        std::fs::write(src.join("SUMMARY.md"), "x").unwrap();
        std::fs::write(src.join("ch01.md"), "x").unwrap();
        std::fs::write(src.join("images").join("a.jpg"), b"jpg").unwrap();
        std::fs::write(src.join("notes.csv"), "1,2").unwrap();

        let found = Publish::book_assets(&root);
        let rels: Vec<&str> = found.iter().map(|a| a.rel.as_str()).collect();
        assert_eq!(
            rels,
            vec!["images/a.jpg", "notes.csv"],
            "sorted, no markdown"
        );
        assert_eq!(found[0].from, src.join("images").join("a.jpg").into());
    }

    /// EPIC-29 Q1. The walk does not follow a link, so a linked directory's
    /// contents are never listed; the link itself is listed, so reading or
    /// copying it fails, naming it, rather than dropping it silently.
    #[cfg(unix)]
    #[test]
    fn book_assets__a_symlink_is_refused_on_read_and_copy() {
        let root = std::env::temp_dir().join("bower-book-assets-link");
        let _ = std::fs::remove_dir_all(&root);
        let src = root.join("src");
        std::fs::create_dir_all(&src).unwrap();
        let outside = std::env::temp_dir().join("bower-book-assets-secret");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("key"), b"secret").unwrap();
        std::os::unix::fs::symlink(outside.join("key"), src.join("a.png")).unwrap();
        std::os::unix::fs::symlink(&outside, src.join("dir")).unwrap();

        let found = Publish::book_assets(&root);
        let rels: Vec<&str> = found.iter().map(|a| a.rel.as_str()).collect();
        assert_eq!(rels, ["a.png", "dir"], "links listed, not walked");

        let err = Publish::read_assets(&found).unwrap_err();
        assert!(err.to_string().contains("symbolic link"), "{err}");
        let dest = root.join("dest");
        let err = Publish::copy_assets(&dest, &found).unwrap_err();
        assert!(err.to_string().contains("symbolic link"), "{err}");
        assert!(!dest.join("a.png").exists());
    }

    #[test]
    fn book_assets__a_book_without_a_src_directory_is_empty_not_a_panic() {
        assert!(
            Publish::book_assets(Path::new("/no/such/book")).is_empty(),
            "{:?}",
            Publish::book_assets(Path::new("/no/such/book"))
        );
    }

    #[test]
    fn copy_assets__mirrors_the_relative_layout_a_chapter_links() {
        // The markdown says `images/a.jpg`. Typst resolves that against the
        // `.typ` beside it, so flattening the copy into one directory would
        // put the file on disk and still not be found.
        let root = std::env::temp_dir().join("bower-copy-assets");
        let _ = std::fs::remove_dir_all(&root);
        let from = root.join("from");
        std::fs::create_dir_all(&from).unwrap();
        std::fs::write(from.join("a.jpg"), b"jpg").unwrap();

        let dest = root.join("dest");
        std::fs::create_dir_all(&dest).unwrap();
        Publish::copy_assets(
            &dest,
            &[RenderAsset {
                rel: "images/a.jpg".to_string(),
                from: from.join("a.jpg").into(),
            }],
        )
        .unwrap();

        assert_eq!(
            std::fs::read(dest.join("images").join("a.jpg")).unwrap(),
            b"jpg"
        );
    }

    #[test]
    fn copy_assets__writes_a_generated_asset_s_bytes() {
        // A table's still (EPIC-21) is drawn, not found: it has no file in
        // `src/` to copy, only the SVG bower drew.
        let dest = std::env::temp_dir().join("bower-copy-generated");
        let _ = std::fs::remove_dir_all(&dest);
        std::fs::create_dir_all(&dest).unwrap();
        Publish::copy_assets(
            &dest,
            &[RenderAsset {
                rel: "bowery/ch01-1.svg".to_string(),
                from: AssetSource::Bytes(b"<svg/>".to_vec()),
            }],
        )
        .unwrap();
        assert_eq!(
            std::fs::read(dest.join("bowery/ch01-1.svg")).unwrap(),
            b"<svg/>"
        );
    }

    #[test]
    fn rebase_asset_links__a_nested_chapter_links_from_src() {
        // mdBook resolves `../images/a.jpg` against `src/prelude/`. pandoc and
        // typst see one flattened document based at `src/`, where the same
        // link climbs out of the book.
        let assets = [Fx::asset("images/a.jpg"), Fx::asset("images/b, c.png")];
        let md = "![a](../images/a.jpg)\n![b](../images/b%2C%20c.png \"B\")\n";
        assert_eq!(
            Publish::rebase_asset_links(md, "src/prelude/intro.md", &assets),
            "![a](images/a.jpg)\n![b](images/b%2C%20c.png \"B\")\n"
        );
    }

    #[test]
    fn rebase_asset_links__leaves_everything_that_is_not_an_asset() {
        let assets = [Fx::asset("images/a.jpg")];
        let md = concat!(
            "[next](../ch01.md)\n",
            "[web](https://x.invalid/a.jpg)\n",
            "[here](#top)\n",
            "![gone](../images/missing.jpg)\n",
        );
        assert_eq!(
            Publish::rebase_asset_links(md, "src/prelude/intro.md", &assets),
            md
        );
    }

    #[test]
    fn rebase_asset_links__a_top_level_chapter_is_untouched() {
        let assets = [Fx::asset("images/a.jpg")];
        let md = "![a](images/a.jpg)\n";
        assert_eq!(Publish::rebase_asset_links(md, "src/ch01.md", &assets), md);
    }

    #[test]
    fn render_plan__rebases_asset_links_except_for_html() {
        let (mut book, plan) = Fx::sample_plan();
        book.chapters.push(Chapter::new(
            "src/prelude/pic.md",
            "# Pic\n\n![a](../images/a.jpg)\n",
        ));
        let meta = BookMeta::load(&Fx::sample_root()).unwrap();
        let md = |target| {
            let rp = Publish::render_plan(
                &book,
                &plan,
                meta.clone(),
                target,
                &Fx::links(),
                None,
                vec![Fx::asset("images/a.jpg")],
            );
            rp.chapters.last().unwrap().markdown.clone()
        };
        assert!(md(Target::Pdf).contains("](images/a.jpg)"));
        assert!(md(Target::Epub).contains("](images/a.jpg)"));
        // mdBook resolves against the chapter, as the author wrote it.
        assert!(md(Target::Html).contains("](../images/a.jpg)"));
    }

    #[test]
    fn render_plan__carries_the_assets_it_was_given() {
        let (book, plan) = Fx::sample_plan();
        let meta = BookMeta::load(&Fx::sample_root()).unwrap();
        let assets = vec![RenderAsset {
            rel: "images/a.jpg".to_string(),
            from: PathBuf::from("/tmp/a.jpg").into(),
        }];
        let rp = Publish::render_plan(
            &book,
            &plan,
            meta,
            Target::Pdf,
            &Fx::links(),
            None,
            assets.clone(),
        );
        assert_eq!(rp.assets, assets);
    }

    #[test]
    fn render_plan__covers_every_chapter_in_reading_order() {
        // A chapter silently dropped from an epub is one nobody notices is
        // missing.
        let (book, plan) = Fx::sample_plan();
        let meta = BookMeta::load(&Fx::sample_root()).unwrap();
        let rp = Publish::render_plan(
            &book,
            &plan,
            meta,
            Target::Epub,
            &Fx::links(),
            None,
            Vec::new(),
        );

        // Every chapter but the home page, which is HTML only (EPIC-28).
        assert_eq!(book.chapters[0].path, "src/home.md");
        assert_eq!(rp.chapters.len(), book.chapters.len() - 1);
        let paths: Vec<&str> = rp.chapters.iter().map(|c| c.path.as_str()).collect();
        assert_eq!(paths[0], "src/ch01-a-repo-that-builds.md");
        assert_eq!(paths[5], "src/ch06-ci.md");
        assert_eq!(rp.chapters[3].title, "Tests, and failing on purpose");
    }

    #[test]
    fn render__home_chapter_is_not_in_the_epub() {
        // Paper has its own cover and contents (EPIC-28 Decision 4): a chapter
        // holding a home block is HTML only.
        let (mut book, _) = Fx::sample_plan();
        book.chapters.insert(
            0,
            Chapter::new("src/home.md", "# Home\n\n<!-- bower home=\"cover\" -->\n"),
        );
        let plan = BookPlan::resolve(&book, &RepoCatalog::from_names(&["hello-playbook"])).unwrap();
        let meta = BookMeta::load(&Fx::sample_root()).unwrap();
        let first = |target| {
            Publish::render_plan(
                &book,
                &plan,
                meta.clone(),
                target,
                &Fx::links(),
                None,
                Vec::new(),
            )
            .chapters[0]
                .path
                .clone()
        };
        assert_eq!(first(Target::Epub), "src/ch01-a-repo-that-builds.md");
        assert_eq!(first(Target::Pdf), "src/ch01-a-repo-that-builds.md");
        assert_eq!(first(Target::Html), "src/home.md");
    }

    #[test]
    fn render_plan__pdf_matches_epub_markdown() {
        // pdf and epub share an elision rule, so their markdown must be
        // byte-identical. If this ever fails, two targets have quietly grown
        // two engines — which is the thing EPIC-06's architecture exists to
        // prevent.
        let (book, plan) = Fx::sample_plan();
        let meta = BookMeta::load(&Fx::sample_root()).unwrap();
        let epub = Publish::render_plan(
            &book,
            &plan,
            meta.clone(),
            Target::Epub,
            &Fx::links(),
            None,
            Vec::new(),
        );
        let pdf = Publish::render_plan(
            &book,
            &plan,
            meta,
            Target::Pdf,
            &Fx::links(),
            None,
            Vec::new(),
        );

        for (e, p) in epub.chapters.iter().zip(pdf.chapters.iter()) {
            assert_eq!(e.markdown, p.markdown, "{} differs between targets", e.path);
        }
    }

    #[test]
    fn render_plan__epub_and_html_differ_only_in_elision() {
        // The claim that there is one engine, made testable.
        let (book, plan) = Fx::sample_plan();
        let meta = BookMeta::load(&Fx::sample_root()).unwrap();
        let html = Publish::render_plan(
            &book,
            &plan,
            meta.clone(),
            Target::Html,
            &Fx::links(),
            None,
            Vec::new(),
        );
        let epub = Publish::render_plan(
            &book,
            &plan,
            meta,
            Target::Epub,
            &Fx::links(),
            None,
            Vec::new(),
        );

        // The home page is HTML only; past it, the two list the same chapters.
        assert_eq!(html.chapters[0].path, "src/home.md");
        let html = &html.chapters[1..];
        assert_eq!(html.len(), epub.chapters.len());

        // Chapters without display markers render identically, but for how
        // a step anchor is written (EPIC-12: a pandoc span off the site).
        let as_html = |md: &str| {
            md.lines()
                .map(
                    |l| match l.strip_prefix("[]{#").and_then(|r| r.strip_suffix('}')) {
                        Some(id) => format!("<a id=\"{id}\"></a>"),
                        None => l.to_string(),
                    },
                )
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert_eq!(
            html[0].markdown.trim_end(),
            as_html(&epub.chapters[0].markdown),
            "an unmarked chapter must not vary by target"
        );

        // Chapter 4 is the marked one, and only there do they diverge.
        let h4 = &html[3].markdown;
        let e4 = &epub.chapters[3].markdown;
        assert_ne!(h4, e4);
        assert!(h4.contains("# mod tests {"), "html keeps the toggle");
        assert!(!e4.contains("# mod tests {"), "epub has no toggle to keep");
        assert!(e4.contains("lines elided"), "epub says what it left out");
        assert!(e4.contains("full file: https://x.invalid/blob/"), "{e4}");
    }

    #[test]
    #[ignore = "needs pandoc on PATH"]
    fn tool_present__says_no_to_something_nobody_installs() {
        assert!(!Publish::tool_present("bower-no-such-tool-exists"));
        // pandoc is this repo's documented publishing dependency.
        assert!(
            Publish::tool_present("pandoc"),
            "pandoc is needed to publish an epub"
        );
    }

    #[test]
    fn renderer__preflight_names_the_install_command() {
        // The failure a reader will actually hit.
        let err = PublishError::MissingTool {
            tool: "pandoc".into(),
            install: "brew install pandoc".into(),
        };
        let text = err.to_string();
        assert!(text.contains("pandoc"), "{text}");
        assert!(text.contains("brew install pandoc"), "{text}");
    }

    #[test]
    fn artifact_name__carries_the_version() {
        assert_eq!(
            Publish::artifact_name("Rust for Failures", Some("0.1.0"), "epub"),
            "rust-for-failures_0.1.0.epub"
        );
        assert_eq!(
            Publish::artifact_name("Rust for Failures", Some("0.1.0"), "pdf"),
            "rust-for-failures_0.1.0.pdf"
        );
    }

    #[test]
    fn artifact_name__a_book_without_a_version_keeps_its_old_name() {
        // Every book that shipped before versioned filenames existed must
        // publish under the name it always had.
        assert_eq!(
            Publish::artifact_name("Hello, Playbook", None, "epub"),
            "hello-playbook.epub"
        );
    }

    #[test]
    fn artifact_name__a_version_of_pure_punctuation_is_no_version() {
        // Filtering can empty a string. `book_..epub` would be the alternative.
        assert_eq!(
            Publish::artifact_name("A Book", Some("///"), "pdf"),
            "a-book.pdf"
        );
    }

    #[test]
    fn artifact_name__keeps_a_version_readable() {
        // Dots separate a version's parts and must survive; a space must not.
        assert_eq!(
            Publish::artifact_name("A Book", Some("1.2.3-rc.1"), "epub"),
            "a-book_1.2.3-rc.1.epub"
        );
        assert_eq!(
            Publish::artifact_name("A Book", Some("1.0 beta"), "epub"),
            "a-book_1.0beta.epub"
        );
    }

    #[test]
    fn slug__is_filename_safe() {
        assert_eq!(Publish::slug("Hello, Playbook"), "hello-playbook");
        assert_eq!(Publish::slug("Rust for Failures!"), "rust-for-failures");
        assert_eq!(Publish::slug("  spaced  out  "), "spaced-out");
        // A title of pure punctuation would otherwise name a file `-`.
        assert_eq!(Publish::slug("!!!"), "book");
    }

    #[test]
    fn fake__records_the_plan_it_was_given() {
        let (book, plan) = Fx::sample_plan();
        let meta = BookMeta::load(&Fx::sample_root()).unwrap();
        let rp = Publish::render_plan(
            &book,
            &plan,
            meta,
            Target::Epub,
            &Fx::links(),
            None,
            Vec::new(),
        );

        let fake = FakeRenderer::new();
        fake.preflight().unwrap();
        let artifact = fake.render(&rp, Path::new("/tmp/nowhere")).unwrap();

        assert_eq!(fake.seen().len(), 1);
        assert_eq!(fake.seen()[0].target, Target::Epub);
        assert_eq!(fake.seen()[0].chapters.len(), 13);
        assert_eq!(artifact.bytes, 0, "a fake writes nothing");
    }

    #[test]
    fn mdbook_renderer__keeps_the_book_root_because_mdbook_needs_it() {
        // Recorded as a test because it is the one asymmetry in this design:
        // mdBook re-runs the preprocessor, so it needs the source directory
        // rather than the plan.
        let r = MdBookRenderer {
            book_root: Fx::sample_root(),
            site_marker: None,
            seal: None,
            site_path: None,
            extra: Vec::new(),
        };
        assert!(r.book_root.join("book.toml").exists());
    }

    #[test]
    fn base64__matches_the_rfc_4648_vectors() {
        // The canonical vectors, because a base64 bug shows up as a cover that
        // renders in one reader and not another — the worst kind to chase.
        for (input, want) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(Publish::base64(input.as_bytes()), want, "{input:?}");
        }
    }

    #[test]
    fn art_mime__knows_the_formats_a_reader_can_show() {
        assert_eq!(Publish::art_mime(Path::new("cover.png")), Some("image/png"));
        assert_eq!(
            Publish::art_mime(Path::new("cover.JPG")),
            Some("image/jpeg")
        );
        assert_eq!(
            Publish::art_mime(Path::new("cover.jpeg")),
            Some("image/jpeg")
        );
        assert_eq!(Publish::art_mime(Path::new("cover.tiff")), None);
    }

    #[test]
    fn compose_cover__stacks_the_art_below_the_title() {
        let title =
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="800"><rect/></svg>"#;
        let svg = Publish::compose_cover(title, Some((b"abc", "image/png")));

        assert!(
            svg.starts_with("<svg "),
            "the result must be one svg document"
        );
        assert!(svg.contains("viewBox=\"0 0 1600 2400\""), "{svg}");
        // The title band occupies the top; the art is placed under it.
        assert!(
            svg.contains("<rect/>"),
            "the title svg is nested, not dropped"
        );
        assert!(
            svg.contains(r#"<image x="0" y="800""#),
            "art starts where the title band ends: {svg}"
        );
        assert!(
            svg.contains("data:image/png;base64,YWJj"),
            "art is embedded, not linked: {svg}"
        );
    }

    #[test]
    fn compose_cover__without_art_is_still_a_cover() {
        // Option B: the book ships a title svg and no artwork yet. That must
        // publish, not fail — otherwise adding a cover is all-or-nothing.
        let title =
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="2400"><rect/></svg>"#;
        let svg = Publish::compose_cover(title, None);

        assert!(!svg.contains("<image"), "no art means no image element");
        assert!(svg.contains("<rect/>"), "the title still fills the page");
        assert!(
            svg.contains(r#"height="2400""#),
            "the title band grows to the full page: {svg}"
        );
    }

    #[test]
    fn compose_cover__strips_the_xml_prologue_it_cannot_nest() {
        // An `<?xml?>` declaration is legal at the top of a file and illegal in
        // the middle of one. Editors emit it; nesting it produces a cover that
        // silently fails to draw.
        let title = concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
            "<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"x.dtd\">\n",
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1\" height=\"1\"><rect/></svg>",
        );
        let svg = Publish::compose_cover(title, None);

        assert!(!svg.contains("<?xml"), "prologue must not be nested: {svg}");
        assert!(
            !svg.contains("<!DOCTYPE"),
            "doctype must not be nested: {svg}"
        );
        assert!(svg.contains("<rect/>"), "the drawing survives: {svg}");
    }

    #[test]
    fn compose_cover__is_byte_identical_across_calls() {
        // The PDF promises identical bytes across runs. A cover that hashed a
        // map or read a clock would break that promise from inside.
        let title = r#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>"#;
        let art: &[u8] = b"\x89PNG\r\n\x1a\n0123456789";
        assert_eq!(
            Publish::compose_cover(title, Some((art, "image/png"))),
            Publish::compose_cover(title, Some((art, "image/png")))
        );
    }

    #[test]
    fn load_cover__composes_the_sample_books_cover() {
        // The sample book ships `cover.svg`; `cover.png` is the author's to add.
        let cover = Publish::load_cover(&Fx::sample_root()).unwrap().unwrap();
        assert!(
            cover.text().contains("Hello, Playbook"),
            "the title is drawn"
        );
        assert_eq!(
            cover.text().contains("<image"),
            Fx::sample_root().join("cover.png").exists(),
            "art appears exactly when the file does"
        );
    }

    /// EPIC-29 Q1: the artwork is embedded in the epub and the PDF, so a link
    /// to a private image would ship it.
    #[cfg(unix)]
    #[test]
    fn load_cover__a_symlinked_cover_or_artwork_is_refused() {
        let outside = std::env::temp_dir().join("bower-cover-link-secret.png");
        std::fs::write(&outside, b"\x89PNG private").unwrap();
        for (case, link) in [
            ("bower-cover-link-art", "cover.png"),
            ("bower-cover-link-svg", "cover.svg"),
        ] {
            let dir = std::env::temp_dir().join(case);
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            if link != "cover.svg" {
                std::fs::write(dir.join("cover.svg"), "<svg/>").unwrap();
            }
            std::os::unix::fs::symlink(&outside, dir.join(link)).unwrap();
            let err = Publish::load_cover(&dir).unwrap_err();
            assert!(err.to_string().contains("symbolic link"), "{case}: {err}");
        }
    }

    #[test]
    fn load_cover__a_book_without_one_publishes_anyway() {
        // Every book that existed before this feature has no `cover.svg`, and
        // must keep publishing unchanged.
        let dir = std::env::temp_dir().join("bower-cover-none");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(Publish::load_cover(&dir).unwrap().is_none());
    }

    #[test]
    fn book_meta__carries_the_sample_books_cover() {
        let meta = BookMeta::load(&Fx::sample_root()).unwrap();
        assert!(meta.cover.is_some(), "the sample book has a cover to carry");
    }

    #[test]
    #[ignore = "needs pandoc and typst on PATH"]
    fn typst__preflight_names_both_tools() {
        // The failure a reader hits first: one of the two binaries missing.
        let r = TypstRenderer {
            epoch: 0,
            template: None,
        };
        // Both are installed here, so this passes; the shape of the failure is
        // covered by `renderer__preflight_names_the_install_command`.
        assert!(r.preflight().is_ok(), "pandoc and typst are both required");
    }

    #[test]
    fn fonts_named_in__finds_every_face_a_template_asks_for() {
        let template = concat!(
            "#set text(font: \"Libertinus Serif\", size: 10.5pt)\n",
            "#show raw: set text(font: \"DejaVu Sans Mono\")\n",
            "#show raw: set text(font: \"DejaVu Sans Mono\")\n",
        );
        // Deduplicated, in order.
        assert_eq!(
            Publish::fonts_named_in(template),
            vec![
                "Libertinus Serif".to_string(),
                "DejaVu Sans Mono".to_string()
            ]
        );
        assert!(
            Publish::fonts_named_in("#set page(paper: \"a4\")").is_empty(),
            "{:?}",
            Publish::fonts_named_in("#set page(paper: \"a4\")")
        );
    }

    #[test]
    #[ignore = "needs typst on PATH"]
    fn check_fonts__refuses_a_face_nobody_has() {
        // Typst substitutes silently, which is how a missing glyph reaches a
        // reader. A template asking for a font nobody has must fail loudly.
        let err =
            Publish::check_fonts("#set text(font: \"No Such Font Exists 9000\")").unwrap_err();
        let text = err.to_string();
        assert!(text.contains("No Such Font Exists 9000"), "{text}");
        assert!(
            text.contains("typst fonts"),
            "the way to look must be named: {text}"
        );
    }

    #[test]
    #[ignore = "needs typst and the Libertinus/DejaVu fonts installed"]
    fn check_fonts__accepts_the_sample_books_template() {
        let template = Fx::sample_root().join("template.typ");
        let text = std::fs::read_to_string(&template).unwrap();
        assert!(
            Publish::check_fonts(&text).is_ok(),
            "the shipped template must compile"
        );
    }

    #[test]
    #[ignore = "needs typst and the Libertinus/DejaVu fonts installed"]
    fn pandoc_helpers__compile_what_an_older_pandoc_emits() {
        // The regression this guards: pandoc in Ubuntu 24.04 writes
        // `#blockquote[…]` for a block quote, and an exercise box *is* a block
        // quote outside HTML — so without these definitions every book with an
        // exercise failed `typst compile` with `unknown variable: blockquote`,
        // on the pandoc most readers have. Compile it rather than grep for it:
        // a definition that does not typecheck would pass a string assertion.
        let template = std::fs::read_to_string(Fx::sample_root().join("template.typ")).unwrap();
        let dir = std::env::temp_dir().join("bower-pandoc-helpers");
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("book.typ");
        std::fs::write(
            &source,
            format!(
                "{template}\n{PANDOC_TYPST_HELPERS}\n#blockquote[a quote]\n\n#horizontalrule\n"
            ),
        )
        .unwrap();

        let out = std::process::Command::new("typst")
            .arg("compile")
            .arg(&source)
            .arg(dir.join("book.pdf"))
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn write_chapters__numbers_them_in_reading_order() {
        // Shared by pandoc and typst, so a bug here would misorder an epub too.
        let (book, plan) = Fx::sample_plan();
        let meta = BookMeta::load(&Fx::sample_root()).unwrap();
        let rp = Publish::render_plan(
            &book,
            &plan,
            meta,
            Target::Pdf,
            &Fx::links(),
            None,
            Vec::new(),
        );

        let dir = std::env::temp_dir().join("bower-write-chapters");
        let files = Publish::write_chapters(&dir, &rp).unwrap();

        // Thirteen chapters and the sample's three part dividers (EPIC-17).
        assert_eq!(
            Fx::names(&files),
            [
                "001-part.md",
                "002-ch01-a-repo-that-builds.md",
                "003-ch02-the-gate.md",
                "004-part.md",
                "005-ch03-lints-and-format.md",
                "006-ch04-tests-and-failing-on-purpose.md",
                "007-ch05-supply-chain.md",
                "008-part.md",
                "009-ch06-ci.md",
                "010-ch07-try-it-on-a-branch.md",
                "011-ch08-talk-to-it.md",
                "012-ch09-when-it-breaks.md",
                "013-appendix-credits.md",
                "014-appendix-figures.md",
                "015-appendix-back-matter.md",
                "016-FOOTNOTES.md",
            ],
            "the appendices and footnotes are last, outside Part III"
        );
    }

    #[test]
    fn render_plan__carries_parts_in_order() {
        let rp = Fx::parted_plan(Fx::two_parts(), Target::Epub);
        assert_eq!(
            rp.parts,
            vec![
                RenderedPart {
                    title: "Part I: Start".to_string(),
                    before: "src/ch01-a-repo-that-builds.md".to_string(),
                },
                RenderedPart {
                    title: "Part II: *Checks*".to_string(),
                    before: "src/ch03-lints-and-format.md".to_string(),
                },
            ]
        );
        assert_eq!(rp.chapters.len(), 13, "a part adds no chapter");
    }

    #[test]
    fn divider__is_a_heading_between_two_typst_page_breaks() {
        assert_eq!(
            Publish::part_divider("Part I: The *repo*"),
            concat!(
                "```{=typst}\n#pagebreak(weak: true)\n```\n",
                "\n# Part I: The *repo*\n\n",
                "```{=typst}\n#pagebreak(weak: true)\n```\n",
            )
        );
    }

    #[test]
    fn write_chapters__puts_a_divider_before_its_chapter() {
        let rp = Fx::parted_plan(Fx::two_parts(), Target::Pdf);
        let dir = std::env::temp_dir().join("bower-write-chapters-parts");
        let files = Publish::write_chapters(&dir, &rp).unwrap();

        assert_eq!(
            Fx::names(&files)[..5],
            [
                "001-part.md",
                "002-ch01-a-repo-that-builds.md",
                "003-ch02-the-gate.md",
                "004-part.md",
                "005-ch03-lints-and-format.md",
            ]
        );
        assert_eq!(files.len(), 15);
        assert_eq!(
            std::fs::read_to_string(&files[3]).unwrap(),
            Publish::part_divider("Part II: *Checks*")
        );
    }

    #[test]
    fn write_chapters__a_partless_book_writes_todays_names() {
        let rp = Fx::parted_plan(Vec::new(), Target::Pdf);
        let dir = std::env::temp_dir().join("bower-write-chapters-partless");
        let files = Publish::write_chapters(&dir, &rp).unwrap();
        assert_eq!(
            Fx::names(&files),
            [
                "001-ch01-a-repo-that-builds.md",
                "002-ch02-the-gate.md",
                "003-ch03-lints-and-format.md",
                "004-ch04-tests-and-failing-on-purpose.md",
                "005-ch05-supply-chain.md",
                "006-ch06-ci.md",
                "007-ch07-try-it-on-a-branch.md",
                "008-ch08-talk-to-it.md",
                "009-ch09-when-it-breaks.md",
                "010-appendix-credits.md",
                "011-appendix-figures.md",
                "012-appendix-back-matter.md",
                "013-FOOTNOTES.md",
            ]
        );
    }

    #[test]
    fn fingerprint__a_partless_book_is_unchanged() {
        // Today's formula, written out: the lock, then each chapter's path and
        // text. A published site must not turn stale the day parts ship.
        let (mut book, _) = Fx::sample_plan();
        book.parts.clear();
        let mut before = String::from("lock");
        for c in &book.chapters {
            before.push_str(&c.path);
            before.push('\n');
            before.push_str(&c.text);
        }
        assert_eq!(
            Publish::site_fingerprint(&book, "lock", &[]),
            Publish::digest(&before)
        );
    }

    #[test]
    fn fingerprint__a_renamed_part_changes_it() {
        let (book, _) = Fx::sample_plan();
        let a = book.clone().with_parts(Fx::two_parts()).unwrap();
        let mut renamed = Fx::two_parts();
        renamed[1].title = "Part II: Lints".to_string();
        let b = book.clone().with_parts(renamed).unwrap();
        assert_ne!(
            Publish::site_fingerprint(&a, "lock", &[]),
            Publish::site_fingerprint(&b, "lock", &[])
        );
        assert_ne!(
            Publish::site_fingerprint(&a, "lock", &[]),
            Publish::site_fingerprint(&book.with_parts(Vec::new()).unwrap(), "lock", &[])
        );
    }

    #[test]
    fn fingerprint__a_moved_part_changes_it() {
        let (book, _) = Fx::sample_plan();
        let a = book.clone().with_parts(Fx::two_parts()).unwrap();
        let mut moved = Fx::two_parts();
        moved[1].first = "src/ch04-tests-and-failing-on-purpose.md".to_string();
        let b = book.with_parts(moved).unwrap();
        assert_ne!(
            Publish::site_fingerprint(&a, "lock", &[]),
            Publish::site_fingerprint(&b, "lock", &[])
        );
    }

    #[test]
    fn fingerprint__a_changed_figure_changes_it() {
        // The bug EPIC-18 found: a redrawn figure left `bower status` saying
        // the site was in sync, because only prose was hashed.
        let (book, _) = Fx::sample_plan();
        let a = vec![("figures/a.svg".to_string(), b"<svg>one</svg>".to_vec())];
        let b = vec![("figures/a.svg".to_string(), b"<svg>two</svg>".to_vec())];
        assert_ne!(
            Publish::site_fingerprint(&book, "lock", &a),
            Publish::site_fingerprint(&book, "lock", &b)
        );
        assert_ne!(
            Publish::site_fingerprint(&book, "lock", &a),
            Publish::site_fingerprint(&book, "lock", &[]),
            "adding a figure is a change too"
        );
    }

    #[test]
    fn fingerprint__a_book_without_assets_is_unchanged() {
        // A site published before figures existed must not turn stale the day
        // they ship: no assets, no bytes appended.
        let (book, _) = Fx::sample_plan();
        let mut before = String::from("lock");
        for c in &book.chapters {
            before.push_str(&c.path);
            before.push('\n');
            before.push_str(&c.text);
        }
        for part in &book.parts {
            before.push_str("\npart\n");
            before.push_str(&part.title);
            before.push('\n');
            before.push_str(&part.first);
            before.push('\n');
        }
        assert_eq!(
            Publish::site_fingerprint(&book, "lock", &[]),
            Publish::digest(&before)
        );
    }

    #[test]
    fn fingerprint__reads_non_utf8_bytes() {
        // A `.wasm` is not text. The fingerprint hashes bytes, not a String.
        let (book, _) = Fx::sample_plan();
        let wasm = vec![(
            "figures/m7/x.wasm".to_string(),
            vec![0x00, 0x61, 0x73, 0x6d, 0xff],
        )];
        assert_eq!(Publish::site_fingerprint(&book, "lock", &wasm).len(), 16);
    }

    #[test]
    fn book_assets__lists_figures_in_order() {
        let dir = std::env::temp_dir().join("bower-book-assets-figures");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src/figures/m3")).unwrap();
        std::fs::write(dir.join("src/ch01.md"), "# One\n").unwrap();
        std::fs::write(dir.join("src/figures/m3/gate-ch03.svg"), "<svg/>").unwrap();
        std::fs::write(dir.join("src/figures/m3/gate-ch02.svg"), "<svg/>").unwrap();
        let rels: Vec<String> = Publish::book_assets(&dir)
            .into_iter()
            .map(|a| a.rel)
            .collect();
        assert_eq!(
            rels,
            ["figures/m3/gate-ch02.svg", "figures/m3/gate-ch03.svg"]
        );
        let read = Publish::read_assets(&Publish::book_assets(&dir)).unwrap();
        assert_eq!(
            read[0],
            ("figures/m3/gate-ch02.svg".to_string(), b"<svg/>".to_vec())
        );
    }

    #[test]
    fn theme_assets__lists_theme_files_and_book_toml_in_order() {
        // EPIC-19 Phase 3: the script that upgrades a picture to a table lives
        // in theme/, and book.toml is what loads it. Neither is under src/, so
        // neither reached the fingerprint — editing them left `bower status`
        // saying the site was in sync (EPIC-18 § Where each piece belongs).
        let dir = Fx::theme_fixture("lists");
        std::fs::create_dir_all(dir.join("theme/sub")).unwrap();
        std::fs::write(dir.join("theme/b.js"), "b").unwrap();
        std::fs::write(dir.join("theme/a.css"), "a").unwrap();
        std::fs::write(dir.join("theme/sub/c.js"), "c").unwrap();
        std::fs::write(dir.join("theme/.DS_Store"), "junk").unwrap();
        std::fs::write(dir.join("book.toml"), "[book]\n").unwrap();
        let rels: Vec<String> = Publish::theme_assets(&dir)
            .into_iter()
            .map(|a| a.rel)
            .collect();
        assert_eq!(
            rels,
            ["book.toml", "theme/a.css", "theme/b.js", "theme/sub/c.js"]
        );
        // The paper copy is untouched: a theme file is HTML-only and never
        // something a chapter links.
        let paper: Vec<String> = Publish::book_assets(&dir)
            .into_iter()
            .map(|a| a.rel)
            .collect();
        assert_eq!(paper, ["figures/x.svg"]);
    }

    #[test]
    fn site_assets__a_theme_edit_changes_the_fingerprint() {
        let (book, _) = Fx::sample_plan();
        let dir = Fx::theme_fixture("edit");
        std::fs::create_dir_all(dir.join("theme")).unwrap();
        std::fs::write(dir.join("theme/table.js"), "// one").unwrap();
        let before = Publish::site_fingerprint(&book, "lock", &Publish::site_assets(&dir).unwrap());
        std::fs::write(dir.join("theme/table.js"), "// two").unwrap();
        let after = Publish::site_fingerprint(&book, "lock", &Publish::site_assets(&dir).unwrap());
        assert_ne!(before, after, "a theme script changes the rendered site");
    }

    #[test]
    fn site_assets__a_book_toml_edit_changes_the_fingerprint() {
        let (book, _) = Fx::sample_plan();
        let dir = Fx::theme_fixture("toml");
        std::fs::write(dir.join("book.toml"), "[output.html]\n").unwrap();
        let before = Publish::site_fingerprint(&book, "lock", &Publish::site_assets(&dir).unwrap());
        std::fs::write(
            dir.join("book.toml"),
            "[output.html]\nadditional-js = [\"theme/table.js\"]\n",
        )
        .unwrap();
        let after = Publish::site_fingerprint(&book, "lock", &Publish::site_assets(&dir).unwrap());
        assert_ne!(before, after, "book.toml decides what the HTML loads");
    }

    #[test]
    fn site_assets__a_bower_toml_edit_changes_the_fingerprint() {
        // A link template is in every step's footer, and `repl_build` makes the
        // wasm the page loads. Neither is in the lock or a chapter.
        let (book, _) = Fx::sample_plan();
        let dir = Fx::theme_fixture("bower-toml");
        let blob = |host: &str| format!("[repos.r.links]\nblob = \"https://{host}/{{path}}\"\n");
        std::fs::write(dir.join("bower.toml"), blob("a.example")).unwrap();
        let before = Publish::site_fingerprint(&book, "lock", &Publish::site_assets(&dir).unwrap());
        std::fs::write(dir.join("bower.toml"), blob("b.example")).unwrap();
        let after = Publish::site_fingerprint(&book, "lock", &Publish::site_assets(&dir).unwrap());
        assert_ne!(before, after, "bower.toml decides where every link goes");
    }

    #[test]
    fn site_assets__a_book_without_theme_or_book_toml_is_unchanged() {
        // A site published before this landed, by a book with no theme/ and
        // no book.toml, must not turn stale: only src/ assets, as before.
        let (book, _) = Fx::sample_plan();
        let dir = Fx::theme_fixture("plain");
        let src_only = Publish::read_assets(&Publish::book_assets(&dir)).unwrap();
        assert_eq!(Publish::site_assets(&dir).unwrap(), src_only);
        assert_eq!(
            Publish::site_fingerprint(&book, "lock", &Publish::site_assets(&dir).unwrap()),
            Publish::site_fingerprint(&book, "lock", &src_only)
        );
    }

    #[test]
    fn digest__is_stable_and_changes_with_content() {
        assert_eq!(
            Publish::digest("abc"),
            Publish::digest("abc"),
            "must be stable across calls"
        );
        assert_ne!(Publish::digest("abc"), Publish::digest("abd"));
        assert_eq!(
            Publish::digest("abc").len(),
            16,
            "fixed-width hex is easier to eyeball"
        );
        // The empty case has a defined value rather than a panic.
        assert_eq!(Publish::digest("").len(), 16);
    }

    #[test]
    fn site_marker__round_trips_through_book_named_in() {
        // The guard reads what the renderer wrote. This is the fourth time
        // this project has needed that assertion, and the reason `marker_line`
        // and `book_named_in` are one definition.
        use crate::trailers::Trailers;
        let m = Publish::site_marker("hello-playbook", "0123456789abcdef");
        assert_eq!(Trailers::book_named_in(&m), Some("hello-playbook"));
        assert!(m.contains("plan-digest: "), "{m}");
    }

    #[test]
    fn site_marker__changes_when_the_plan_does() {
        // Staleness is answerable without fetching a page.
        let a = Publish::site_marker(
            "b",
            &Publish::site_fingerprint(&Fx::sample_plan().0, "lock-a", &[]),
        );
        let b = Publish::site_marker(
            "b",
            &Publish::site_fingerprint(&Fx::sample_plan().0, "lock-b", &[]),
        );
        assert_ne!(a, b, "a changed plan must change the marker");
    }

    #[test]
    fn write_site_files__writes_nojekyll_and_the_marker() {
        // Without `.nojekyll`, GitHub Pages runs Jekyll and silently drops
        // anything starting with `_`. No error, just missing CSS.
        let dir = std::env::temp_dir().join("bower-site-files");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let marker = Publish::site_marker("hello-playbook", "0123456789abcdef");
        Publish::write_site_files(&dir, &marker).unwrap();

        assert!(
            dir.join(".nojekyll").exists(),
            "Jekyll would eat the assets"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join(".bower-site")).unwrap(),
            marker
        );
    }

    #[test]
    fn write_and_seal_site__seals_every_file_the_push_will_send() {
        // EPIC-29 Phase 6: the seal covers the marker files too, so it is
        // taken after they are written.
        let root = std::env::temp_dir().join("bower-site-sealed");
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join("site");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("index.html"), "<p>hi</p>").unwrap();
        let seal = crate::seal::SiteSeal::at(root.join("records"));

        let marker = Publish::site_marker("hello-playbook", "0123456789abcdef");
        Publish::write_and_seal_site(&dir, &marker, &seal).unwrap();

        assert!(
            matches!(seal.check(&dir), crate::seal::Sealed::Matches(_)),
            "{:?}",
            seal.check(&dir)
        );
        std::fs::write(dir.join(".nojekyll"), "x").unwrap();
        assert_eq!(seal.check(&dir), crate::seal::Sealed::Altered);
    }
}
