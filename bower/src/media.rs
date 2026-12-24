//! Section media (EPIC-26): the author's recordings, in the page and at the
//! command line.
//!
//! The kernel binds each mark of a media sheet to its section or step
//! ([`MediaPlan`]). This module does the rest: `bower media`'s report, its
//! `--init` and `--record`, the control each target prints, and the list of
//! files the site carries. Bower never opens a recording; a file is bytes with
//! a name.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use bower_core::follow::Manifest;
use bower_core::prelude::{
    Anchor, BookPlan, BookSource, BoundMark, Chapter, MediaKind, MediaPlan, MediaSheet, Narration,
};

use crate::display::Shown;
use crate::home::Home;
use crate::materialize::{BookPath, Materialize};
use crate::publish::{AssetSource, RenderAsset, Target};
use crate::record::ChapterWriter;
use crate::render::Renders;

/// How much of a book is narrated, for `bower status` and the home page.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MediaCount {
    /// Sections with a recording, stale and unstamped ones included.
    pub narrated: usize,
    /// Every section of the book, the home page's left out.
    pub sections: usize,
    /// Marks nobody has signed.
    pub unstamped: usize,
    /// What has changed since it was recorded, by name.
    pub stale: Vec<String>,
}

/// The recordings' render, report and sheets.
pub struct Media;

impl Media {
    /// Where the site keeps the recordings and the player.
    pub const DIR: &str = "media";
    /// Where the book, and the site, keep the files a sheet names.
    pub const FILES: &str = "media/files";
    /// The player every page with a control loads.
    pub const SCRIPT: &str = include_str!("media.js");

    /// The control for every mark in the book: after its heading, or after its
    /// step's anchor. In HTML, a link the player takes over, or a video; on
    /// paper, a line linking to the hosted page, and nothing for a book with
    /// no `site`. Empty for a book with no sheets.
    #[must_use]
    pub fn renders(
        media: &MediaPlan,
        plan: &BookPlan,
        target: Target,
        site: Option<&str>,
    ) -> Renders {
        let mut out = Renders::default();
        for c in &media.chapters {
            let hidden = Renders::hidden_by_line(plan, &c.chapter);
            // One heading may have an audio and a video: one render, in the
            // sheet's order.
            let mut at_line: BTreeMap<usize, Vec<String>> = BTreeMap::new();
            for m in &c.marks {
                // An answer no page shows is not played either.
                if hidden.contains(&m.target.line) {
                    continue;
                }
                let text = match target {
                    Target::Html => Some(Self::control(&c.chapter, m)),
                    Target::Epub | Target::Pdf => Self::paper_line(site, &c.chapter, m),
                };
                at_line.entry(m.target.line).or_default().extend(text);
            }
            if target == Target::Html
                && let Some(last) = at_line.values_mut().last()
            {
                // A module: it runs once the page is read, wherever it stands.
                last.push(format!(
                    r#"<script type="module" src="{}{}/media.js"></script>"#,
                    Self::up(&c.chapter),
                    Self::DIR
                ));
            }
            for (line, texts) in at_line {
                if !texts.is_empty() {
                    out.insert_after(&c.chapter, line, texts.join("\n\n"));
                }
            }
        }
        out
    }

    /// One mark, in HTML. No blank line inside: `CommonMark` ends an HTML
    /// block at one.
    fn control(chapter: &str, m: &BoundMark) -> String {
        let up = Self::up(chapter);
        let url = |file: &str| format!("{up}{}/{}", Self::FILES, Self::encode(file));
        let file = url(&m.mark.file);
        let at = m.mark.at.seconds();
        let end = m.until.map(bower_core::media::MediaTime::seconds);
        let span = end.as_ref().map_or(at.clone(), |end| format!("{at},{end}"));
        let title = Home::escape_html(&m.title);
        match m.mark.kind {
            MediaKind::Audio => {
                let end = end.map_or(String::new(), |end| format!(r#" data-end="{end}""#));
                format!(
                    r#"<p class="bower-listen"><a href="{file}#t={span}" data-id="{}" data-file="{file}" data-at="{at}"{end} data-title="{title}">▶ Listen</a></p>"#,
                    Home::escape_html(&m.mark.anchor.fragment()),
                )
            }
            MediaKind::Video => {
                let poster = m
                    .mark
                    .poster
                    .as_ref()
                    .map_or(String::new(), |p| format!(r#" poster="{}""#, url(p)));
                let track = m.mark.captions.as_ref().map_or(String::new(), |c| {
                    format!(
                        r#"<track kind="captions" label="Captions" src="{}" default>"#,
                        url(c)
                    )
                });
                format!(
                    r#"<div class="bower-video"><video controls preload="metadata" src="{file}#t={span}" aria-label="{title}"{poster}>{track}<a href="{file}#t={span}">▶ Watch</a></video></div>"#
                )
            }
        }
    }

    fn paper_line(site: Option<&str>, chapter: &str, m: &BoundMark) -> Option<String> {
        let what = match (&m.mark.anchor, m.mark.kind) {
            (Anchor::Section(_), MediaKind::Audio) => "Listen to this section",
            (Anchor::Section(_), MediaKind::Video) => "Watch this section",
            (Anchor::Step(_), MediaKind::Audio) => "Listen to this step",
            (Anchor::Step(_), MediaKind::Video) => "Watch this step",
        };
        let url = Self::listen_url(site?, chapter, &m.mark.anchor)?;
        Some(format!("[{what}]({url})"))
    }

    /// The hosted page, with this anchor's recording one press away. The one
    /// place a listen link from outside the site is built, so an edition
    /// (EPIC-16) or a media host (EPIC-27) can re-aim them all here.
    #[must_use]
    pub fn listen_url(site: &str, chapter: &str, anchor: &Anchor) -> Option<String> {
        let url = Manifest::book_url(Some(site), chapter, &anchor.fragment())?;
        let (page, fragment) = url.rsplit_once('#')?;
        Some(format!("{page}?play#{fragment}"))
    }

    /// `home="media"` (EPIC-28): how much is narrated, and where to start
    /// listening. Empty for a book with no recording.
    #[must_use]
    pub fn home_block(book: &BookSource, plan: &BookPlan, media: &MediaPlan, home: &str) -> String {
        let audio = media.chapters.iter().find_map(|c| {
            let first = c.marks.iter().find(|m| m.mark.kind == MediaKind::Audio)?;
            Some((c, first))
        });
        let Some((chapter, first)) = audio else {
            return String::new();
        };
        let count = Self::count(book, plan, media);
        let page = Manifest::html_name(&chapter.chapter);
        format!(
            "<div class=\"bower-home-media\">\n\n**Narrated by the author:** {} of {} sections. [Start listening]({}{}?play#{})\n\n</div>",
            count.narrated,
            count.sections,
            Self::up(home),
            Self::encode(&page),
            first.mark.anchor.fragment(),
        )
    }

    /// How much of `book` is narrated.
    #[must_use]
    pub fn count(book: &BookSource, plan: &BookPlan, media: &MediaPlan) -> MediaCount {
        let is_home = |path: &str| plan.homes.iter().any(|h| h.loc.chapter == path);
        MediaCount {
            narrated: media
                .chapters
                .iter()
                .filter(|c| !is_home(&c.chapter))
                .flat_map(|c| &c.sections)
                .filter(|s| s.narration != Narration::Unnarrated)
                .count(),
            sections: book
                .chapters
                .iter()
                .filter(|c| !is_home(&c.path))
                .map(|c| c.sections().len())
                .sum(),
            unstamped: media
                .marks()
                .filter(|m| m.narration() == Narration::Unstamped)
                .count(),
            stale: media
                .stale()
                .iter()
                .map(|m| format!("{} ({})", m.mark.anchor, m.target.chapter))
                .collect(),
        }
    }

    /// Everything the HTML book's recordings need beside its pages: each file
    /// a sheet names, once, and the player. Empty for a book with no marks.
    ///
    /// # Errors
    ///
    /// The first file that is not on disk, with the mark that names it: a
    /// button that plays nothing is not published.
    pub fn assets(media: &MediaPlan, book_root: &Path) -> Result<Vec<RenderAsset>, String> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        for m in media.marks() {
            for file in m.mark.files() {
                let rel = format!("{}/{file}", Self::FILES);
                if !seen.insert(rel.clone()) {
                    continue;
                }
                let on_disk = BookPath::resolve(book_root, &rel).map_err(|e| match e.kind() {
                    std::io::ErrorKind::NotFound => format!(
                        "{}: {rel} is not there; put the recording in place, or remove the mark",
                        m.loc
                    ),
                    _ => format!("{}: {e}", m.loc),
                })?;
                out.push(RenderAsset {
                    rel,
                    from: AssetSource::File(on_disk.path().to_path_buf()),
                });
            }
        }
        if !out.is_empty() {
            out.push(RenderAsset {
                rel: format!("{}/media.js", Self::DIR),
                from: AssetSource::Bytes(Self::SCRIPT.as_bytes().to_vec()),
            });
        }
        Ok(out)
    }

    /// What `sheets` adds to the site's fingerprint: each sheet, and each
    /// file it names that is on disk. A re-record is a stale site. A sheet
    /// that does not parse adds only itself; [`MediaPlan::resolve`] refuses it.
    #[must_use]
    pub fn fingerprinted(sheets: &BTreeMap<String, String>, book_root: &Path) -> Vec<RenderAsset> {
        let mut out: Vec<RenderAsset> = sheets
            .iter()
            .map(|(path, text)| RenderAsset {
                rel: path.clone(),
                from: AssetSource::Bytes(text.clone().into_bytes()),
            })
            .collect();
        let mut files = BTreeSet::new();
        for (path, text) in sheets {
            if let Ok(sheet) = MediaSheet::parse(path, text) {
                for (_, mark) in sheet.marks() {
                    files.extend(mark.files().iter().map(|f| format!("{}/{f}", Self::FILES)));
                }
            }
        }
        out.extend(files.into_iter().filter_map(|rel| {
            let on_disk = BookPath::resolve(book_root, &rel).ok()?;
            Some(RenderAsset {
                rel,
                from: AssetSource::File(on_disk.path().to_path_buf()),
            })
        }));
        out
    }

    /// `bower media`'s report: every section of every chapter that has a
    /// sheet, each step with a recording, and what else the author should
    /// know. The notes never fail the command: the files are git-ignored by
    /// convention, so a clone may well have none.
    #[must_use]
    pub fn report(book: &BookSource, plan: &BookPlan, media: &MediaPlan, root: &Path) -> String {
        let mut out = String::new();
        if media.chapters.is_empty() {
            return "no media sheets; `bower media --init <chapter>` writes one\n".to_string();
        }
        let mut notes = Vec::new();
        for c in &media.chapters {
            let _ = writeln!(out, "{} — {}", Shown(&c.chapter), Shown(&c.sheet));
            for s in &c.sections {
                let mine = |m: &&BoundMark| m.mark.anchor == Anchor::Section(s.section.id.clone());
                if s.narration == Narration::Unnarrated {
                    let _ = writeln!(out, "  {:<11} {}", "unnarrated", Shown(&s.section.id));
                }
                for m in c.marks.iter().filter(mine) {
                    Self::report_mark(&mut out, m);
                }
            }
            for m in &c.marks {
                if matches!(m.mark.anchor, Anchor::Step(_)) {
                    Self::report_mark(&mut out, m);
                }
                for file in m.mark.files() {
                    let rel = format!("{}/{file}", Self::FILES);
                    if BookPath::resolve(root, &rel).is_err() {
                        notes.push(format!("{}: {rel} is not on disk", m.loc));
                    }
                }
                if m.mark.kind == MediaKind::Video && m.mark.captions.is_none() {
                    notes.push(format!("{}: the video has no captions", m.loc));
                }
            }
        }
        let count = Self::count(book, plan, media);
        let _ = writeln!(
            out,
            "\n{} of {} sections narrated, {} unstamped, {} stale",
            count.narrated,
            count.sections,
            count.unstamped,
            count.stale.len()
        );
        for note in notes {
            let _ = writeln!(out, "note: {}", Shown(&note));
        }
        out
    }

    fn report_mark(out: &mut String, m: &BoundMark) {
        let state = match m.narration() {
            Narration::Unnarrated => "unnarrated",
            Narration::Narrated => "narrated",
            Narration::Unstamped => "unstamped",
            Narration::Stale => "STALE",
        };
        let _ = writeln!(
            out,
            "  {state:<11} {} — {} {} at {}",
            Shown(&m.mark.anchor.to_string()),
            m.mark.kind,
            Shown(&m.mark.file),
            m.mark.at
        );
    }

    /// `--init`: write a sheet for `chapter`, named by its path, its file name
    /// or its stem. Returns the sheet's path.
    ///
    /// # Errors
    ///
    /// No such chapter, more than one, a sheet already there, or a failed
    /// write.
    pub fn init(book: &BookSource, root: &Path, chapter: &str) -> Result<String, String> {
        let named = |c: &&Chapter| {
            let inner = c.path.strip_prefix("src/").unwrap_or(&c.path);
            [c.path.as_str(), inner, c.stem()].contains(&chapter)
                || inner.strip_suffix(".md") == Some(chapter)
        };
        let mut found = book.chapters.iter().filter(named);
        let Some(found_one) = found.next() else {
            let all: Vec<&str> = book.chapters.iter().map(Chapter::stem).collect();
            return Err(format!(
                "no chapter `{}`; the book has: {}",
                Shown(chapter),
                Shown(&all.join(", "))
            ));
        };
        if let Some(other) = found.next() {
            return Err(format!(
                "`{}` names both {} and {}; give the path",
                Shown(chapter),
                Shown(&found_one.path),
                Shown(&other.path)
            ));
        }
        let path = MediaSheet::path_for(&found_one.path);
        Self::create(root, &path, &MediaSheet::template(found_one)).map_err(|e| {
            match e.kind() {
                std::io::ErrorKind::AlreadyExists => {
                    format!("{path} is already there; `bower media` reports on it")
                }
                _ => format!("cannot write {path}: {e}"),
            }
        })?;
        Ok(path)
    }

    /// A new file in the book. Each directory is made, then looked at, before
    /// anything goes below it, so a link is refused and not followed.
    fn create(root: &Path, rel: &str, text: &str) -> std::io::Result<()> {
        Materialize::check_path(rel)?;
        for (i, _) in rel.match_indices('/') {
            let dir = &rel[..i];
            match std::fs::create_dir(root.join(dir)) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
            BookPath::resolve(root, dir)?;
        }
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(root.join(rel))?;
        std::io::Write::write_all(&mut file, text.as_bytes())
    }

    /// `--record`: stamp every mark with its text as it is now, through a
    /// temporary file and a rename, so an interrupted run leaves the old
    /// sheets whole. Returns each mark it signed; empty the second time.
    ///
    /// # Errors
    ///
    /// A failed write.
    pub fn record(
        book: &BookSource,
        media: &MediaPlan,
        root: &Path,
    ) -> Result<Vec<String>, String> {
        let mut signed = Vec::new();
        let mut changed = BTreeMap::new();
        for c in &media.chapters {
            let Some(text) = book.media.get(&c.sheet) else {
                continue;
            };
            let mut sheet = MediaSheet::parse(&c.sheet, text).map_err(|e| e.to_string())?;
            let before = signed.len();
            for m in &c.marks {
                if sheet.stamp(m.loc.line, &m.current) {
                    signed.push(format!("{}: {}", m.loc, m.mark.anchor));
                }
            }
            if signed.len() > before {
                changed.insert(c.sheet.clone(), sheet.text());
            }
        }
        ChapterWriter::write(root, &changed).map_err(|e| format!("cannot write a sheet: {e}"))?;
        Ok(signed)
    }

    /// The way from a chapter's page to the site's root.
    fn up(chapter: &str) -> String {
        let inner = chapter.strip_prefix("src/").unwrap_or(chapter);
        "../".repeat(inner.matches('/').count())
    }

    /// `path` as a URL path: every byte but the unreserved ones and `/`
    /// escaped, so it is safe in an attribute too.
    fn encode(path: &str) -> String {
        let mut out = String::with_capacity(path.len());
        for b in path.bytes() {
            if b.is_ascii_alphanumeric() || b"-._~/".contains(&b) {
                out.push(char::from(b));
            } else {
                let _ = write!(out, "%{b:02X}");
            }
        }
        out
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod media_tests {
    use super::*;
    use bower_testkit::fixtures::{Fixture, MediaFixtures};

    struct Fx;

    impl Fx {
        const SITE: Option<&'static str> = Some("https://x.example/book/");

        fn page(f: &Fixture, target: Target, site: Option<&str>) -> String {
            let plan = BookPlan::resolve(&f.book, &f.catalog).unwrap();
            let media = MediaPlan::resolve(&f.book, &plan).unwrap();
            let c = &f.book.chapters[0];
            Media::renders(&media, &plan, target, site).chapter(
                &c.text,
                &c.path,
                &plan,
                &BTreeMap::new(),
                target,
            )
        }

        fn silent(mut f: Fixture) -> Fixture {
            f.book.media.clear();
            f
        }
    }

    #[test]
    fn render__bound_heading_gets_a_button_in_html() {
        let page = Fx::page(&MediaFixtures::narrated(), Target::Html, None);
        assert!(
            page.contains(concat!(
                "## The enum\n\n",
                r#"<p class="bower-listen"><a href="media/files/ranks.m4a#t=41.500" data-id="the-enum" data-file="media/files/ranks.m4a" data-at="41.500" data-title="The enum">▶ Listen</a></p>"#,
                "\n\n",
                r#"<div class="bower-video"><video controls preload="metadata" src="media/files/enum.mp4#t=0,70" aria-label="The enum">"#,
            )),
            "{page}"
        );
        assert!(
            page.contains(r#"href="media/files/ranks.m4a#t=0,41.500""#),
            "{page}"
        );
        assert!(page.contains(r#"data-end="41.500""#), "{page}");
        assert_eq!(page.matches("media/media.js").count(), 1, "{page}");
        // The second `Again` is the one read.
        let read = page.find("again.m4a").unwrap();
        assert!(read > page.rfind("## Again").unwrap(), "{page}");
    }

    #[test]
    fn render__a_step_video_follows_the_steps_anchor() {
        let page = Fx::page(&MediaFixtures::narrated(), Target::Html, None);
        let anchor = page.find("step-rank").unwrap();
        let video = page.find("#t=70\"").unwrap();
        assert!(
            anchor < video && video < page.find("```rust").unwrap(),
            "{page}"
        );
        assert!(page.contains(r#" poster="media/files/enum.jpg""#), "{page}");
        assert!(page.contains(r#"src="media/files/enum.vtt""#), "{page}");
    }

    #[test]
    fn render__bound_heading_gets_a_link_line_in_epub() {
        for target in [Target::Epub, Target::Pdf] {
            let page = Fx::page(&MediaFixtures::narrated(), target, Fx::SITE);
            assert!(
                page.contains(
                    "# Ranks\n\n[Listen to this section](https://x.example/book/ranks.html?play#ranks)\n"
                ),
                "{page}"
            );
            assert!(
                page.contains(
                    "[Watch this step](https://x.example/book/ranks.html?play#step-rank)"
                ),
                "{page}"
            );
            assert!(!page.contains("<script"), "{page}");
        }
    }

    #[test]
    fn render__paper_without_a_site_says_nothing() {
        let narrated = MediaFixtures::narrated();
        assert_eq!(
            Fx::page(&narrated, Target::Epub, None),
            Fx::page(&Fx::silent(narrated), Target::Epub, None)
        );
    }

    #[test]
    fn render__book_without_sheets_is_byte_identical() {
        for f in Fixture::valid() {
            let f = Fx::silent(f);
            let plan = BookPlan::resolve(&f.book, &f.catalog).unwrap();
            let media = MediaPlan::resolve(&f.book, &plan).unwrap();
            assert!(
                Media::renders(&media, &plan, Target::Html, Fx::SITE).is_empty(),
                "{}",
                f.name
            );
        }
    }

    #[test]
    fn render__a_nested_chapter_climbs_to_the_root_and_names_are_escaped() {
        let mut f = MediaFixtures::narrated();
        f.book.chapters[0].path = "src/sub/ranks.md".to_string();
        f.book.media = BTreeMap::from([(
            "media/sub/ranks.media".to_string(),
            "format 1\naudio ranks file=\"take \\\"1\\\" & é#2.m4a\" at=0:00\n".to_string(),
        )]);
        let page = Fx::page(&f, Target::Html, None);
        assert!(
            page.contains(r#"href="../media/files/take%20%221%22%20%26%20%C3%A9%232.m4a#t=0""#),
            "{page}"
        );
        assert!(page.contains(r#"src="../media/media.js""#), "{page}");
    }

    #[test]
    fn render__a_hidden_answer_is_not_played() {
        let mut f = Fixture::exercise_solutions();
        let plan = BookPlan::resolve(&f.book, &f.catalog).unwrap();
        let (chapter, line, id) =
            f.book
                .chapters
                .iter()
                .find_map(|c| {
                    let hidden = Renders::hidden_by_line(&plan, &c.path);
                    let step =
                        plan.repos.iter().flat_map(|r| &r.steps).find(|s| {
                            s.anchor.chapter == c.path && hidden.contains(&s.anchor.line)
                        })?;
                    Some((c.path.clone(), step.anchor.line, step.id.0.clone()))
                })
                .unwrap();
        f.book.media.insert(
            MediaSheet::path_for(&chapter),
            format!("format 1\nvideo step:{id} file=\"answer.mp4\" at=0:00\n"),
        );
        let media = MediaPlan::resolve(&f.book, &plan).unwrap();
        assert_eq!(media.chapters[0].marks[0].target.line, line);
        assert!(Media::renders(&media, &plan, Target::Html, None).is_empty());
    }

    #[test]
    fn fingerprinted__is_the_sheets_and_the_files_that_are_there() {
        let f = MediaFixtures::narrated();
        let got: Vec<String> = Media::fingerprinted(&f.book.media, Path::new("/nonexistent"))
            .into_iter()
            .map(|a| a.rel)
            .collect();
        assert_eq!(got, ["media/ranks.media"]);
        assert_eq!(
            Media::fingerprinted(&BTreeMap::new(), Path::new("/nonexistent")),
            Vec::new()
        );
    }

    /// The interrupted write itself is pinned beside `ChapterWriter`; this
    /// pins that a sheet goes through it.
    #[test]
    #[cfg(unix)]
    fn record__an_interrupted_write_leaves_the_old_sheet() {
        use std::os::unix::fs::PermissionsExt;
        let f = MediaFixtures::narrated();
        let dir = std::env::temp_dir().join(format!("bower-media-rec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("media")).unwrap();
        let path = dir.join("media/ranks.media");
        let old = &f.book.media["media/ranks.media"];
        std::fs::write(&path, old).unwrap();
        let plan = BookPlan::resolve(&f.book, &f.catalog).unwrap();
        let media = MediaPlan::resolve(&f.book, &plan).unwrap();

        // No room for the staged copy: the write fails before the rename.
        std::fs::set_permissions(dir.join("media"), PermissionsExt::from_mode(0o500)).unwrap();
        let failed = Media::record(&f.book, &media, &dir);
        std::fs::set_permissions(dir.join("media"), PermissionsExt::from_mode(0o700)).unwrap();
        assert!(failed.is_err());
        assert_eq!(&std::fs::read_to_string(&path).unwrap(), old);

        assert_eq!(Media::record(&f.book, &media, &dir).unwrap().len(), 5);
        assert_ne!(&std::fs::read_to_string(&path).unwrap(), old);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn home__media_is_empty_without_sheets() {
        let f = Fx::silent(MediaFixtures::narrated());
        let plan = BookPlan::resolve(&f.book, &f.catalog).unwrap();
        let media = MediaPlan::resolve(&f.book, &plan).unwrap();
        assert_eq!(Media::home_block(&f.book, &plan, &media, "src/home.md"), "");
    }

    #[test]
    fn home__media_counts_and_links_the_first_recording() {
        let f = MediaFixtures::narrated();
        let plan = BookPlan::resolve(&f.book, &f.catalog).unwrap();
        let media = MediaPlan::resolve(&f.book, &plan).unwrap();
        let block = Media::home_block(&f.book, &plan, &media, "src/sub/home.md");
        assert!(block.contains("3 of 4 sections"), "{block}");
        assert!(
            block.contains("[Start listening](../ranks.html?play#ranks)"),
            "{block}"
        );
    }
}
