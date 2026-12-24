//! Reading a book off disk into the value the kernel consumes.
//!
//! The kernel never opens a file (`bower-core/src/lib.rs:11`); this module does
//! all of it and hands over a [`BookSource`]. Reading order is `SUMMARY.md`
//! order, because document order is the default step order.
//!
//! Chapter paths are stored **book-root-relative** — `src/ch01-a-repo.md`, not
//! `ch01-a-repo.md` — because every `Book-Source` commit trailer prints one, and
//! a trailer has to name a path a reader can actually open.

use std::fmt;
use std::path::{Path, PathBuf};

use bower_core::prelude::{BookSource, Chapter, MediaSheet, PartError, PartMark};

use crate::display::Shown;

/// Reads an mdBook directory.
pub struct BookLoader {
    root: PathBuf,
}

/// Why a book could not be loaded.
#[derive(Debug)]
pub enum LoadError {
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    /// `SUMMARY.md` listed no chapters — almost always a malformed summary
    /// rather than a deliberately empty book, so it is an error, not an
    /// empty plan.
    NoChapters { path: PathBuf },
    /// A `SUMMARY.md` link names a chapter that is not on disk — almost
    /// always a page moved without its link following, or an editor's
    /// "update links on move" that pasted the new path over the old one.
    /// `suggestion` is set only when exactly one file fits; Bower points at
    /// it but never rewrites the summary itself.
    MissingChapter {
        link: String,
        line: usize,
        suggestion: Option<String>,
    },
    /// A `SUMMARY.md` link points outside the book. Refused rather than
    /// skipped: a book that asks to read `/etc/passwd` is not a book with a
    /// typo, and quietly omitting the chapter would hide that.
    UnsafeLink { link: String, reason: String },
    /// An `op="copy"` directive's `src` points outside the book. Refused for
    /// the same reason as [`LoadError::UnsafeLink`], and more so: what it
    /// names would be committed to a public repository.
    UnsafeAsset { src: String, reason: String },
    /// A symbolic link under `src/`, `theme/` or `media/` (EPIC-29, Q1).
    /// mdBook copies the first two into the site and follows links, and bower
    /// publishes from the third, so a link there would publish whatever it
    /// points at. Refused wherever it points.
    Link { reason: String },
    /// A part title with no chapter under it — almost always a heading left
    /// behind after a chapter moved. mdBook would draw a bare label; Bower
    /// refuses it, so the epub and the PDF never get a part page with
    /// nothing behind it.
    EmptyPart { title: String },
    /// The part titles do not fit the chapters.
    Parts(PartError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            Self::NoChapters { path } => {
                write!(f, "{} lists no chapters", path.display())
            }
            Self::MissingChapter {
                link,
                line,
                suggestion,
            } => {
                write!(
                    f,
                    "SUMMARY.md:{line} links `{}`, which is not in src/",
                    Shown(link)
                )?;
                match suggestion {
                    Some(s) => write!(f, "; did you mean `{}`?", Shown(s)),
                    None => Ok(()),
                }
            }
            Self::UnsafeLink { link, reason } => {
                write!(
                    f,
                    "SUMMARY.md links outside the book: `{}` — {}",
                    Shown(link),
                    Shown(reason)
                )
            }
            Self::UnsafeAsset { src, reason } => {
                write!(
                    f,
                    "an op=\"copy\" src is refused: `{}` — {}",
                    Shown(src),
                    Shown(reason)
                )
            }
            Self::Link { reason } => write!(f, "{}", Shown(reason)),
            Self::EmptyPart { title } => write!(
                f,
                "SUMMARY.md: part `{}` has no chapter under it; link one, or remove the title",
                Shown(title)
            ),
            Self::Parts(e) => write!(f, "SUMMARY.md: {}", Shown(&e.to_string())),
        }
    }
}

impl std::error::Error for LoadError {}

impl BookLoader {
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    /// Read `src/SUMMARY.md` and every chapter it links, in order.
    ///
    /// # Errors
    ///
    /// Returns [`LoadError`] if the summary or any chapter cannot be read, if
    /// the summary links no chapters, or if a part title has no chapter
    /// under it.
    pub fn load(&self) -> Result<BookSource, LoadError> {
        self.refuse_links()?;
        let summary_path = self.root.join("src").join("SUMMARY.md");
        let summary_text = Self::read(&summary_path)?;

        let Summary { links, parts } = Summary::parse(&summary_text);
        if links.is_empty() {
            return Err(LoadError::NoChapters { path: summary_path });
        }
        let mut marks = Vec::with_capacity(parts.len());
        for (title, first) in parts {
            let Some(first) = first else {
                return Err(LoadError::EmptyPart { title });
            };
            marks.push(PartMark {
                title,
                first: format!("src/{first}"),
            });
        }

        let mut chapters = Vec::with_capacity(links.len());
        for link in links {
            // A `SUMMARY.md` is book content, so its links are as untrusted as
            // any `file="…"` directive.
            crate::materialize::Materialize::check_path(&link).map_err(|e| {
                LoadError::UnsafeLink {
                    link: link.clone(),
                    reason: e.to_string(),
                }
            })?;
            let rel = format!("src/{link}");
            let on_disk = match crate::materialize::BookPath::resolve(&self.root, &rel) {
                Ok(p) => p,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    return Err(LoadError::MissingChapter {
                        line: Self::line_of(&summary_text, &link),
                        suggestion: Self::suggest(&self.root.join("src"), &link),
                        link,
                    });
                }
                Err(e) => {
                    return Err(LoadError::UnsafeLink {
                        link,
                        reason: e.to_string(),
                    });
                }
            };
            let text = on_disk
                .read()
                .and_then(|b| String::from_utf8(b).map_err(std::io::Error::other))
                .map_err(|source| LoadError::Read {
                    path: on_disk.path().to_path_buf(),
                    source,
                })?;
            chapters.push(Chapter::new(&format!("src/{link}"), &text));
        }

        // The block library (`include=`) is left empty: no chapter in any
        // current book uses it, and inventing a directory convention before a
        // book needs one would be guesswork.
        let book = BookSource::from_chapters(chapters)
            .with_parts(marks)
            .map_err(LoadError::Parts)?;
        self.attach_assets(book)
    }

    /// Refuse a book with a symbolic link anywhere under `src/`, `theme/` or
    /// `media/` (EPIC-29, Q1): mdBook copies the first two into the site and
    /// follows links, and a recording is published from the third.
    /// Elsewhere in the book is not walked: `e2e/node_modules/.bin` is all
    /// links, and nothing there is published. A missing one is fine.
    ///
    /// # Errors
    ///
    /// [`LoadError::Link`] for the first link found, or [`LoadError::Read`].
    pub fn refuse_links(&self) -> Result<(), LoadError> {
        for dir in ["src", "theme", "media"] {
            let path = self.root.join(dir);
            match crate::materialize::BookTree::files(&path, false) {
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) if e.kind() == std::io::ErrorKind::InvalidInput => {
                    return Err(LoadError::Link {
                        reason: e.to_string(),
                    });
                }
                Err(source) => return Err(LoadError::Read { path, source }),
            }
        }
        Ok(())
    }

    /// The same book with every file its `op="copy"` directives name read
    /// into [`BookSource::assets`], and every media sheet into
    /// [`BookSource::media`]. A `src` is book-relative, like
    /// `template`: `src="code/session/lib.rs"` reads
    /// `<book>/code/session/lib.rs`. No directory but `media/` is scanned;
    /// only what a directive names is read.
    ///
    /// A `src` that is not on disk is left out, so the kernel reports it as
    /// `AssetMissing` at the directive's line.
    ///
    /// # Errors
    ///
    /// [`LoadError::UnsafeAsset`] for a `src` that leaves the book, by its
    /// spelling or through a symlink, and
    /// [`LoadError::Read`] for a file that is there but cannot be read.
    pub fn with_assets(&self, book: BookSource) -> Result<BookSource, LoadError> {
        self.refuse_links()?;
        self.attach_assets(book)
    }

    /// [`Self::with_assets`] after its link check, for `load`, which has
    /// already made it.
    fn attach_assets(&self, mut book: BookSource) -> Result<BookSource, LoadError> {
        book.media = self.sheets()?;
        for src in book.copy_sources() {
            crate::materialize::Materialize::check_path(&src).map_err(|e| {
                LoadError::UnsafeAsset {
                    src: src.clone(),
                    reason: e.to_string(),
                }
            })?;
            let path = self.root.join(&src);
            match crate::materialize::BookFile::read(&self.root, &src) {
                Ok(bytes) => {
                    book.assets.insert(src, bytes);
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) if e.kind() == std::io::ErrorKind::InvalidInput => {
                    return Err(LoadError::UnsafeAsset {
                        src,
                        reason: e.to_string(),
                    });
                }
                Err(source) => return Err(LoadError::Read { path, source }),
            }
        }
        Ok(book)
    }

    /// Every media sheet (EPIC-26), `media/**/*.media`, by its book-relative
    /// path. The recordings beside them are not read.
    fn sheets(&self) -> Result<std::collections::BTreeMap<String, String>, LoadError> {
        let dir = self.root.join("media");
        let names = match crate::materialize::BookTree::files(&dir, true) {
            Ok(names) => names,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(source) => return Err(LoadError::Read { path: dir, source }),
        };
        names
            .into_iter()
            .filter(|name| name.ends_with(MediaSheet::EXTENSION))
            .map(|name| {
                let rel = format!("media/{name}");
                let text = crate::materialize::BookFile::read(&self.root, &rel)
                    .and_then(|b| String::from_utf8(b).map_err(std::io::Error::other))
                    .map_err(|source| LoadError::Read {
                        path: self.root.join(&rel),
                        source,
                    })?;
                Ok((rel, text))
            })
            .collect()
    }
}

impl BookLoader {
    fn read(path: &Path) -> Result<String, LoadError> {
        std::fs::read_to_string(path).map_err(|source| LoadError::Read {
            path: path.to_path_buf(),
            source,
        })
    }

    /// The 1-based `SUMMARY.md` line that first links `link`.
    fn line_of(summary: &str, link: &str) -> usize {
        let needle = format!("]({link})");
        summary
            .lines()
            .position(|l| l.contains(&needle))
            .map_or(0, |i| i + 1)
    }

    /// The one `.md` file under `src` that a broken `link` most plausibly meant,
    /// or `None` when no single file fits. Two cases, both what moving a page
    /// leaves behind:
    ///
    /// - the link *starts with* a file's path — a rename that pasted the new
    ///   path over the old one (`prelude/intro.mdtro.md`); the longest such
    ///   file wins;
    /// - a file has the link's *filename* in another directory — a page moved
    ///   and its link not updated. Two such files is a guess, so neither wins.
    fn suggest(src: &Path, link: &str) -> Option<String> {
        let files = Self::markdown_under(src);

        let prefixed = files
            .iter()
            .filter(|f| link.starts_with(f.as_str()))
            .max_by_key(|f| f.len());
        if let Some(found) = prefixed {
            return Some(found.clone());
        }

        let name = Path::new(link).file_name()?;
        let mut same_name = files
            .iter()
            .filter(|f| Path::new(f).file_name() == Some(name));
        match (same_name.next(), same_name.next()) {
            (Some(only), None) => Some(only.clone()),
            _ => None,
        }
    }

    /// Every `.md` file under `src`, as a `/`-separated path relative to it,
    /// walked with [`crate::materialize::BookTree`], so a link is never
    /// followed. A tree that cannot be walked gives no files: this only feeds
    /// a suggestion.
    fn markdown_under(src: &Path) -> Vec<String> {
        crate::materialize::BookTree::files(src, false)
            .unwrap_or_default()
            .into_iter()
            .filter(|rel| Summary::is_markdown(rel))
            .collect()
    }
}

/// What `SUMMARY.md` says: the chapters, and where each part opens.
#[derive(Debug, Default, Eq, PartialEq)]
struct Summary {
    links: Vec<String>,
    /// A title, and the link that followed it. `None` is an empty part.
    parts: Vec<(String, Option<String>)>,
}

impl Summary {
    /// Every local `.md` target of a markdown link, in document order, without
    /// repeats, and every part title. Deliberately not a full markdown parser:
    /// `SUMMARY.md` is a list of links by definition, and a chapter listed twice
    /// would be planned twice.
    ///
    /// A part title is an `# H1`, read where mdBook reads one (measured against
    /// mdBook 0.4.52): the first H1 is the summary's own title when nothing but
    /// blank lines comes before it, and every later one is a part title. A title
    /// is pending until the next new link claims it; one still pending at the
    /// next title, or at the end of the file, is an empty part.
    fn parse(text: &str) -> Self {
        let mut out = Self::default();
        let mut pending: Option<String> = None;
        let mut only_blanks = true;
        for line in text.lines() {
            if let Some(title) = Self::h1(line)
                && !only_blanks
            {
                if let Some(empty) = pending.take() {
                    out.parts.push((empty, None));
                }
                pending = Some(title.to_string());
            }
            only_blanks &= line.trim().is_empty();
            let mut rest = line;
            while let Some(i) = rest.find("](") {
                let after = &rest[i + 2..];
                let Some(j) = after.find(')') else { break };
                let target = after[..j].trim();
                if Self::is_markdown(target)
                    && !target.contains("://")
                    && !out.links.iter().any(|seen| seen == target)
                {
                    out.links.push(target.to_string());
                    if let Some(title) = pending.take() {
                        out.parts.push((title, Some(target.to_string())));
                    }
                }
                rest = &after[j + 1..];
            }
        }
        if let Some(empty) = pending {
            out.parts.push((empty, None));
        }
        out
    }

    /// The text of an ATX level-one heading: up to three spaces, `#`, then a
    /// space or the end of the line. A closing run of `#` is dropped, as
    /// `CommonMark` drops it. `#Title` and `## Title` are not level-one headings.
    fn h1(line: &str) -> Option<&str> {
        let indent = line.len() - line.trim_start_matches(' ').len();
        if indent > 3 {
            return None;
        }
        let rest = line[indent..].strip_prefix('#')?;
        if !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
            return None;
        }
        let title = rest.trim();
        let closed = title.trim_end_matches('#');
        Some(if closed.is_empty() || closed.ends_with([' ', '\t']) {
            closed.trim_end()
        } else {
            title
        })
    }

    /// Every chapter link in `SUMMARY.md`, in order, without repeats.
    #[cfg(test)]
    fn chapter_links(text: &str) -> Vec<String> {
        Self::parse(text).links
    }

    /// A `.md` target, case-insensitively — `SUMMARY.md` is hand-written, and
    /// `Chapter.MD` is a typo worth tolerating rather than silently dropping.
    fn is_markdown(target: &str) -> bool {
        Path::new(target)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("md"))
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod loader_tests {
    use super::*;

    struct Fixture;

    impl Fixture {
        fn sample_book_root() -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("books")
                .join("hello-playbook")
        }
    }

    #[test]
    fn load_error__summary_text_with_controls_is_shown_escaped() {
        // Aikido 1156678484: SUMMARY.md link text, suggestions and part titles
        // reached the terminal raw through `LoadError`.
        let missing = LoadError::MissingChapter {
            link: "ch01\x1b[31m.md".to_string(),
            line: 3,
            suggestion: Some("ch\r01.md".to_string()),
        };
        assert_eq!(
            missing.to_string(),
            "SUMMARY.md:3 links `ch01\\x1b[31m.md`, which is not in src/; did you mean `ch\\r01.md`?"
        );
        let part = LoadError::EmptyPart {
            title: "Part\x07".to_string(),
        };
        assert!(part.to_string().contains("part `Part\\x07`"), "{part}");
        let unsafe_link = LoadError::UnsafeLink {
            link: "../\x1b".to_string(),
            reason: "climbs\nout".to_string(),
        };
        assert!(!unsafe_link.to_string().contains('\x1b'), "{unsafe_link}");
        assert!(!unsafe_link.to_string().contains('\n'), "{unsafe_link}");
    }
    #[test]
    fn links__empty_summary_yields_nothing() {
        // The precondition for `LoadError::NoChapters`, tested here because
        // reaching that variant through `load` would need a temporary book.
        assert!(
            Summary::chapter_links("# Summary\n\nNo links here.\n").is_empty(),
            "{:?}",
            Summary::chapter_links("# Summary\n\nNo links here.\n")
        );
    }

    #[test]
    fn links__are_in_document_order_without_repeats() {
        let summary = concat!(
            "# Summary\n\n",
            "- [One](ch01.md)\n",
            "- [Two](ch02.md)\n",
            "- [One again](ch01.md)\n",
            "- [External](https://example.invalid/x.md)\n",
            "- [Not markdown](image.png)\n",
            "- [Shouty extension](ch03.MD)\n",
        );
        assert_eq!(
            Summary::chapter_links(summary),
            vec!["ch01.md", "ch02.md", "ch03.MD"]
        );
    }

    impl Fixture {
        fn parts(text: &str) -> Vec<(String, Option<String>)> {
            Summary::parse(text).parts
        }

        fn part(title: &str, first: Option<&str>) -> (String, Option<String>) {
            (title.to_string(), first.map(str::to_string))
        }
    }

    #[test]
    fn links__skip_part_headings() {
        let flat = "# Summary\n\n- [One](ch01.md)\n- [Two](ch02.md)\n";
        let parted = concat!(
            "# Summary\n\n",
            "# Part I: Start\n\n- [One](ch01.md)\n\n",
            "# Part II: Finish\n\n- [Two](ch02.md)\n",
        );
        assert_eq!(Summary::chapter_links(parted), Summary::chapter_links(flat));
    }

    #[test]
    fn summary__first_heading_is_the_title_not_a_part() {
        // mdBook reads the first H1 as the title whatever it says, even
        // `# Part One` with no `# Summary` above it.
        assert!(
            Fixture::parts("# Summary\n\n- [One](ch01.md)\n").is_empty(),
            "{:?}",
            Fixture::parts("# Summary\n\n- [One](ch01.md)\n")
        );
        assert_eq!(
            Fixture::parts("\n# Part One\n\n- [A](a.md)\n\n# Part Two\n\n- [B](b.md)\n"),
            vec![Fixture::part("Part Two", Some("b.md"))]
        );
        // Anything but blank lines before it, and it is a part.
        assert_eq!(
            Fixture::parts("Intro.\n\n# Part One\n\n- [A](a.md)\n"),
            vec![Fixture::part("Part One", Some("a.md"))]
        );
    }

    #[test]
    fn summary__a_part_opens_at_the_next_new_link() {
        let text = concat!(
            "# Summary\n\n",
            "[Intro](intro.md)\n\n",
            "# Part I: Start ##\n\n- [One](ch01.md)\n- [Two](ch02.md)\n\n",
            "   # Part II: C#\n- [Three](ch03.md)\n",
        );
        assert_eq!(
            Fixture::parts(text),
            vec![
                Fixture::part("Part I: Start", Some("ch01.md")),
                Fixture::part("Part II: C#", Some("ch03.md")),
            ]
        );
    }

    #[test]
    fn summary__a_part_before_a_repeat_link_is_empty() {
        let text = "# Summary\n\n- [One](ch01.md)\n\n# Again\n\n- [One](ch01.md)\n";
        assert_eq!(Fixture::parts(text), vec![Fixture::part("Again", None)]);
    }

    #[test]
    fn summary__two_titles_in_a_row_leave_the_first_empty() {
        let text = "# Summary\n\n# P1\n\n# P2\n\n- [A](a.md)\n";
        assert_eq!(
            Fixture::parts(text),
            vec![Fixture::part("P1", None), Fixture::part("P2", Some("a.md"))]
        );
    }

    #[test]
    fn summary__a_trailing_title_is_empty() {
        let text = "# Summary\n\n- [A](a.md)\n\n# P1\n";
        assert_eq!(Fixture::parts(text), vec![Fixture::part("P1", None)]);
    }

    #[test]
    fn summary__a_deeper_heading_is_not_a_part() {
        let text = "# Summary\n\n## Sub\n\n#NoSpace\n\n    # Code\n\n- [A](a.md)\n";
        assert!(
            Fixture::parts(text).is_empty(),
            "{:?}",
            Fixture::parts(text)
        );
    }

    #[test]
    fn loader__refuses_an_empty_part_by_title() {
        let dir = std::env::temp_dir().join("bower-loader-empty-part");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src").join("a.md"), "# A\n").unwrap();
        std::fs::write(
            dir.join("src").join("SUMMARY.md"),
            "# Summary\n\n# Part I: Moved away\n\n# Part II: Here\n\n- [A](a.md)\n",
        )
        .unwrap();

        let err = BookLoader::new(&dir).load().unwrap_err();
        assert!(matches!(err, LoadError::EmptyPart { .. }), "{err:?}");
        assert!(err.to_string().contains("`Part I: Moved away`"), "{err}");
    }

    #[test]
    fn loader__reads_part_marks_src_prefixed() {
        let dir = std::env::temp_dir().join("bower-loader-parts");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src").join("a.md"), "# A\n").unwrap();
        std::fs::write(dir.join("src").join("b.md"), "# B\n").unwrap();
        std::fs::write(
            dir.join("src").join("SUMMARY.md"),
            "# Summary\n\n- [A](a.md)\n\n# Part I: B\n\n- [B](b.md)\n",
        )
        .unwrap();

        let book = BookLoader::new(&dir).load().unwrap();
        assert_eq!(book.parts, vec![PartMark::new("Part I: B", "src/b.md")]);
    }

    #[test]
    fn loader__reads_hello_playbook_in_summary_order() {
        let book = BookLoader::new(&Fixture::sample_book_root())
            .load()
            .unwrap();
        let paths: Vec<&str> = book.chapters.iter().map(|c| c.path.as_str()).collect();
        assert_eq!(
            paths,
            vec![
                "src/home.md",
                "src/ch01-a-repo-that-builds.md",
                "src/ch02-the-gate.md",
                "src/ch03-lints-and-format.md",
                "src/ch04-tests-and-failing-on-purpose.md",
                "src/ch05-supply-chain.md",
                "src/ch06-ci.md",
                "src/ch07-try-it-on-a-branch.md",
                "src/ch08-talk-to-it.md",
                "src/ch09-when-it-breaks.md",
                "src/appendix-credits.md",
                "src/appendix-figures.md",
                "src/appendix-back-matter.md",
                "src/FOOTNOTES.md",
            ]
        );
    }

    #[test]
    fn loader__matches_the_testkit_fixture_exactly() {
        // The one test that stops the on-disk loader and the `include_str!`
        // fixture from drifting into two different books.
        let loaded = BookLoader::new(&Fixture::sample_book_root())
            .load()
            .unwrap();
        assert_eq!(
            loaded,
            bower_testkit::fixtures::Fixture::hello_playbook().book
        );
    }

    #[test]
    fn loader__refuses_a_summary_link_that_climbs_out() {
        let dir = std::env::temp_dir().join("bower-loader-escape");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src").join("SUMMARY.md"),
            "# Summary\n\n- [Out](../../../../etc/hosts.md)\n",
        )
        .unwrap();

        let err = BookLoader::new(&dir).load().unwrap_err();
        assert!(matches!(err, LoadError::UnsafeLink { .. }), "{err:?}");
    }

    /// A temporary one-chapter book whose chapter is a single `op="copy"`
    /// directive naming `src`, with `files` (book-relative) beside it.
    struct CopyBook;

    impl CopyBook {
        fn at(name: &str, src: &str, files: &[(&str, &[u8])]) -> PathBuf {
            let dir = std::env::temp_dir().join(name);
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("src")).unwrap();
            std::fs::write(dir.join("src/SUMMARY.md"), "# Summary\n\n- [Ch](ch.md)\n").unwrap();
            std::fs::write(
                dir.join("src/ch.md"),
                format!("<!-- bower repo=\"r\" op=\"copy\" src=\"{src}\" file=\"out.rs\" -->\n"),
            )
            .unwrap();
            for (path, bytes) in files {
                let path = dir.join(path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, bytes).unwrap();
            }
            dir
        }
    }

    /// EPIC-29 Q1: mdBook copies every file under `src/` and `theme/` into the
    /// site, following links, so a link there would publish what it points at.
    #[cfg(unix)]
    #[test]
    fn loader__refuses_a_symlink_anywhere_under_src_theme_or_media() {
        let outside = std::env::temp_dir().join("bower-loader-link-secret.txt");
        std::fs::write(&outside, b"not the book's\n").unwrap();
        for (case, link) in [
            ("bower-loader-link-src", "src/images/a.png"),
            ("bower-loader-link-theme", "theme/head.hbs"),
            ("bower-loader-link-dir", "src/shared"),
            ("bower-loader-link-media", "media/files/a.m4a"),
        ] {
            let dir = CopyBook::at(case, "code/lib.rs", &[("code/lib.rs", b"x\n")]);
            let at = dir.join(link);
            std::fs::create_dir_all(at.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(&outside, &at).unwrap();

            let err = BookLoader::new(&dir).load().unwrap_err();
            assert!(matches!(err, LoadError::Link { .. }), "{case}: {err:?}");
            assert!(err.to_string().contains(link), "{case}: {err}");

            // The preprocessor's route: mdBook hands over the chapters, and
            // `with_assets` reads the rest.
            let book = BookSource::from_chapters(vec![Chapter::new("src/ch.md", "")]);
            let err = BookLoader::new(&dir).with_assets(book).unwrap_err();
            assert!(matches!(err, LoadError::Link { .. }), "{case}: {err:?}");
        }
    }

    #[test]
    fn loader__reads_every_media_sheet_and_no_recording() {
        let dir = CopyBook::at(
            "bower-loader-media",
            "code/lib.rs",
            &[
                ("code/lib.rs", b"x\n"),
                ("media/ch.media", b"format 1\n"),
                ("media/sub/two.media", b"format 1\n# two\n"),
                ("media/files/ch.m4a", b"\xff\xfe not text"),
            ],
        );
        let book = BookLoader::new(&dir).load().unwrap();
        let sheets: Vec<&str> = book.media.keys().map(String::as_str).collect();
        assert_eq!(sheets, ["media/ch.media", "media/sub/two.media"]);
        assert_eq!(book.media["media/sub/two.media"], "format 1\n# two\n");
    }

    #[cfg(unix)]
    #[test]
    fn loader__a_symlink_outside_those_is_not_its_business() {
        // `node_modules/.bin` is all links, and a book's e2e tests carry one.
        let dir = CopyBook::at(
            "bower-loader-link-e2e",
            "code/lib.rs",
            &[("code/lib.rs", b"x\n")],
        );
        std::fs::create_dir_all(dir.join("e2e/node_modules/.bin")).unwrap();
        std::os::unix::fs::symlink("../x", dir.join("e2e/node_modules/.bin/x")).unwrap();
        assert!(BookLoader::new(&dir).load().is_ok());
    }

    #[test]
    fn loader__reads_each_copy_src_into_assets() {
        let dir = CopyBook::at(
            "bower-loader-copy",
            "code/lib.rs",
            &[("code/lib.rs", b"pub struct Session;\n")],
        );
        let book = BookLoader::new(&dir).load().unwrap();
        assert_eq!(
            book.assets.get("code/lib.rs").map(Vec::as_slice),
            Some(&b"pub struct Session;\n"[..])
        );
        assert_eq!(book.assets.len(), 1, "{:?}", book.assets.keys());
    }

    #[test]
    fn loader__leaves_a_missing_copy_src_to_the_kernel() {
        // The kernel reports `AssetMissing` at the directive's line, which is
        // a better message than any the loader could give.
        let dir = CopyBook::at("bower-loader-copy-missing", "code/gone.rs", &[]);
        let book = BookLoader::new(&dir).load().unwrap();
        assert!(book.assets.is_empty(), "{:?}", book.assets.keys());
    }

    #[test]
    fn loader__refuses_a_copy_src_that_climbs_out() {
        let dir = CopyBook::at("bower-loader-copy-escape", "../../../../etc/hosts", &[]);
        let err = BookLoader::new(&dir).load().unwrap_err();
        assert!(matches!(err, LoadError::UnsafeAsset { .. }), "{err:?}");
        assert!(err.to_string().contains("../../../../etc/hosts"), "{err}");
    }

    /// `check_path` judges the spelling; a symlink in a cloned book spells a
    /// safe path and points anywhere. Its bytes would land in the pushed repo.
    #[cfg(unix)]
    #[test]
    fn loader__refuses_a_copy_src_that_is_a_symlink_out_of_the_book() {
        let secret = std::env::temp_dir().join("bower-loader-copy-secret.txt");
        std::fs::write(&secret, b"not the book's\n").unwrap();
        let dir = CopyBook::at("bower-loader-copy-symlink", "code/lib.rs", &[]);
        std::fs::create_dir_all(dir.join("code")).unwrap();
        std::os::unix::fs::symlink(&secret, dir.join("code/lib.rs")).unwrap();
        let err = BookLoader::new(&dir).load().unwrap_err();
        assert!(matches!(err, LoadError::UnsafeAsset { .. }), "{err:?}");
        assert!(err.to_string().contains("code/lib.rs"), "{err}");
    }

    /// A link that stays inside the book is refused too (EPIC-29, Q1).
    #[cfg(unix)]
    #[test]
    fn loader__refuses_a_copy_src_symlinked_inside_the_book() {
        let dir = CopyBook::at(
            "bower-loader-copy-symlink-in",
            "code/lib.rs",
            &[("shared/lib.rs", b"pub struct Session;\n")],
        );
        std::fs::create_dir_all(dir.join("code")).unwrap();
        std::os::unix::fs::symlink("../shared/lib.rs", dir.join("code/lib.rs")).unwrap();
        let err = BookLoader::new(&dir).load().unwrap_err();
        assert!(matches!(err, LoadError::UnsafeAsset { .. }), "{err:?}");
    }

    #[test]
    fn with_assets__fills_a_book_built_elsewhere() {
        // The mdBook preprocessor gets its chapters from mdBook, not from
        // `load`, and needs the same assets.
        let dir = CopyBook::at(
            "bower-loader-copy-attach",
            "code/lib.rs",
            &[("code/lib.rs", b"x")],
        );
        let text = std::fs::read_to_string(dir.join("src/ch.md")).unwrap();
        let book = BookSource::from_chapters(vec![Chapter::new("src/ch.md", &text)]);
        let book = BookLoader::new(&dir).with_assets(book).unwrap();
        assert_eq!(book.assets.len(), 1);
    }

    impl Fixture {
        /// A temporary book whose `src/` holds `files` and this `SUMMARY.md`.
        fn book_with(name: &str, files: &[&str], summary: &str) -> PathBuf {
            let dir = std::env::temp_dir().join(name);
            let _ = std::fs::remove_dir_all(&dir);
            for file in files {
                let path = dir.join("src").join(file);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, "# Chapter\n").unwrap();
            }
            std::fs::create_dir_all(dir.join("src")).unwrap();
            std::fs::write(dir.join("src").join("SUMMARY.md"), summary).unwrap();
            dir
        }
    }

    #[test]
    fn loader__missing_chapter_names_the_summary_line() {
        let dir = Fixture::book_with(
            "bower-loader-missing",
            &["a.md"],
            "# Summary\n\n- [A](a.md)\n- [Gone](gone.md)\n",
        );
        let err = BookLoader::new(&dir).load().unwrap_err();
        assert!(matches!(err, LoadError::MissingChapter { .. }), "{err:?}");
        let msg = err.to_string();
        assert!(msg.contains("SUMMARY.md:4"), "{msg}");
        assert!(msg.contains("`gone.md`"), "{msg}");
        assert!(!msg.contains("did you mean"), "{msg}");
    }

    #[test]
    fn loader__missing_chapter_suggests_a_mangled_rename() {
        // What an editor's "update links on move" left behind: the new path
        // pasted over the old one, with the old tail still attached.
        let dir = Fixture::book_with(
            "bower-loader-mangled",
            &["prelude/ch00a-introduction.md"],
            "# Summary\n\n- [Intro](prelude/ch00a-introduction.mdction.md)\n",
        );
        let err = BookLoader::new(&dir).load().unwrap_err();
        assert!(
            err.to_string()
                .contains("did you mean `prelude/ch00a-introduction.md`?"),
            "{err}"
        );
    }

    #[test]
    fn loader__missing_chapter_suggests_a_moved_file() {
        let dir = Fixture::book_with(
            "bower-loader-moved",
            &["prelude/ch00a-introduction.md"],
            "# Summary\n\n- [Intro](ch00a-introduction.md)\n",
        );
        let err = BookLoader::new(&dir).load().unwrap_err();
        assert!(
            err.to_string()
                .contains("did you mean `prelude/ch00a-introduction.md`?"),
            "{err}"
        );
    }

    #[test]
    fn loader__missing_chapter_does_not_guess_between_two_moves() {
        let dir = Fixture::book_with(
            "bower-loader-ambiguous",
            &["one/intro.md", "two/intro.md"],
            "# Summary\n\n- [Intro](intro.md)\n",
        );
        let err = BookLoader::new(&dir).load().unwrap_err();
        assert!(!err.to_string().contains("did you mean"), "{err}");
    }

    #[test]
    fn loader__missing_book_is_an_error() {
        let err = BookLoader::new(Path::new("/nonexistent-book"))
            .load()
            .unwrap_err();
        assert!(matches!(err, LoadError::Read { .. }), "{err:?}");
    }
}
