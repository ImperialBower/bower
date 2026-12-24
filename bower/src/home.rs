//! The book's home page (EPIC-28): what each `home="…"` directive becomes.
//!
//! Every fact here is one bower already holds — `book.toml`'s `[book]`, the
//! cover, `bower.toml`'s edition and repositories, `SUMMARY.md`, the plan — so
//! nothing on the home page is written twice. Rendering is pure: [`Home`] is
//! built from configuration already loaded, and [`Home::renders`] reads no
//! file.
//!
//! HTML only. Paper has a cover and a contents of its own, so a chapter that
//! holds a home block is left out of the epub and the PDF
//! ([`crate::publish::Publish::render_plan`]).

use bower_core::prelude::{BookPlan, BookSource, HomeKind, MediaPlan};

use crate::config::BookConfig;
use crate::media::Media;
use crate::publish::{BookMeta, Publish};
use crate::push::PushPlan;
use crate::render::{Renders, StepText};

/// One file a reader can download from the edition's release.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Download {
    pub name: String,
    pub url: String,
}

/// The edition a book declares, and where its files are.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Edition {
    /// `[book] version`, as written.
    pub version: String,
    pub downloads: Vec<Download>,
}

/// The facts the home blocks show, gathered once per render.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Home {
    pub meta: BookMeta,
    /// `None` for a book that declares no `version`: a book with no editions.
    pub edition: Option<Edition>,
    /// Each generated repository a reader can open: `owner/name`.
    pub repos: Vec<String>,
}

impl Home {
    /// The two files `bower publish` writes for paper, by the names it gives
    /// them. Named, not looked for: the assets directory is a build product,
    /// and the home page is rendered before it is filled.
    const PAPER: [&'static str; 2] = ["epub", "pdf"];

    /// Gather the home page's facts from the book's own configuration.
    ///
    /// The downloads are the files the release of this edition carries: the
    /// epub and the PDF, for each repository that publishes to GitHub and
    /// declares an `assets` directory (`bower push` attaches what it finds
    /// there).
    #[must_use]
    pub fn new(meta: BookMeta, cfg: &BookConfig) -> Self {
        let edition = cfg.version.as_ref().map(|version| {
            let tag = PushPlan::release_tag(version);
            let downloads = cfg
                .repos
                .values()
                .filter(|r| r.assets.is_some())
                .filter_map(|r| r.github.as_deref())
                .flat_map(|github| Self::PAPER.iter().map(move |ext| (github, *ext)))
                .map(|(github, ext)| {
                    let name = Publish::artifact_name(&meta.title, Some(version), ext);
                    Download {
                        url: format!("https://github.com/{github}/releases/download/{tag}/{name}"),
                        name,
                    }
                })
                .collect();
            Edition {
                version: version.clone(),
                downloads,
            }
        });
        let repos = cfg
            .repos
            .values()
            .filter_map(|r| r.github.clone())
            .collect();
        Self {
            meta,
            edition,
            repos,
        }
    }

    /// One render per home block in `plan`, keyed by its directive's line. A
    /// block with nothing to show renders as nothing.
    #[must_use]
    pub fn renders(&self, book: &BookSource, plan: &BookPlan, media: &MediaPlan) -> Renders {
        let mut out = Renders::default();
        for home in &plan.homes {
            let text = match home.kind {
                HomeKind::Cover => self.cover(),
                HomeKind::Editions => self.editions(),
                HomeKind::Contents => Self::contents(book, plan, &home.loc.chapter),
                HomeKind::Media => Media::home_block(book, plan, media, &home.loc.chapter),
            };
            out.insert(&home.loc.chapter, home.loc.line, text);
        }
        out
    }

    /// The cover, the title, the authors, the description: one HTML block,
    /// with no blank line inside it, so markdown leaves it whole.
    fn cover(&self) -> String {
        let meta = &self.meta;
        let mut lines = vec!["<div class=\"bower-home-cover\">".to_string()];
        if let Some(cover) = &meta.cover {
            // Inlined, not linked: the page then has no path to get wrong,
            // wherever the site is served from.
            lines.push(format!(
                "<img src=\"data:image/svg+xml;base64,{}\" alt=\"The cover of {}\">",
                Publish::base64(cover.text().as_bytes()),
                Self::escape_html(&meta.title)
            ));
        }
        lines.push(format!(
            "<p class=\"bower-home-title\">{}</p>",
            Self::escape_html(&meta.title)
        ));
        if !meta.authors.is_empty() {
            lines.push(format!(
                "<p class=\"bower-home-authors\">{}</p>",
                Self::escape_html(&meta.authors.join(", "))
            ));
        }
        if let Some(description) = &meta.description {
            lines.push(format!(
                "<p class=\"bower-home-description\">{}</p>",
                Self::escape_html(description)
            ));
        }
        lines.push("</div>".to_string());
        lines.join("\n")
    }

    /// The current edition, its downloads, and the repositories. Empty for a
    /// book that declares no edition.
    fn editions(&self) -> String {
        let Some(edition) = &self.edition else {
            return String::new();
        };
        let mut out = vec![
            "<div class=\"bower-home-editions\">".to_string(),
            String::new(),
            format!("**Edition {}**", Self::escape_markdown(&edition.version)),
            String::new(),
        ];
        for d in &edition.downloads {
            out.push(format!(
                "- Download [{}]({})",
                StepText::escape_link_text(&d.name),
                d.url
            ));
        }
        for repo in &self.repos {
            out.push(format!(
                "- The code: [{}](https://github.com/{repo})",
                StepText::escape_link_text(repo)
            ));
        }
        out.push(String::new());
        out.push("</div>".to_string());
        out.join("\n")
    }

    /// Every chapter but the home page itself, under its part, with its step
    /// count. Links are relative to `home`, so the site moves as one.
    fn contents(book: &BookSource, plan: &BookPlan, home: &str) -> String {
        let mut out = vec![
            "<div class=\"bower-home-contents\">".to_string(),
            String::new(),
        ];
        let mut listing = false;
        for chapter in &book.chapters {
            if plan.homes.iter().any(|h| h.loc.chapter == chapter.path) {
                continue;
            }
            if let Some(part) = book.part_at(&chapter.path) {
                if listing {
                    out.push(String::new());
                }
                out.push(format!("**{}**", Self::escape_markdown(&part.title)));
                out.push(String::new());
            }
            let title = chapter
                .heading()
                .unwrap_or_else(|| chapter.stem().to_string());
            let steps = plan
                .repos
                .iter()
                .flat_map(|r| &r.steps)
                .filter(|s| s.anchor.chapter == chapter.path)
                .count();
            let count = match steps {
                0 => String::new(),
                1 => " — 1 step".to_string(),
                n => format!(" — {n} steps"),
            };
            out.push(format!(
                "- [{}]({}){count}",
                StepText::escape_link_text(&title),
                Self::link(home, &chapter.path)
            ));
            listing = true;
        }
        out.push(String::new());
        out.push("</div>".to_string());
        out.join("\n")
    }

    /// `to` as a link written in `from`: both are book paths under `src/`.
    /// mdBook turns the `.md` into `.html`.
    pub(crate) fn link(from: &str, to: &str) -> String {
        let depth = from
            .strip_prefix("src/")
            .unwrap_or(from)
            .matches('/')
            .count();
        let target = to.strip_prefix("src/").unwrap_or(to);
        let path = format!("{}{target}", "../".repeat(depth));
        if path.contains([' ', '(', ')', '<', '>']) {
            format!("<{}>", path.replace('<', "%3C").replace('>', "%3E"))
        } else {
            path
        }
    }

    pub(crate) fn escape_html(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                _ => out.push(c),
            }
        }
        out
    }

    /// Text that must stay text inside markdown: emphasis, links and HTML
    /// characters escaped.
    fn escape_markdown(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            if matches!(c, '\\' | '*' | '_' | '[' | ']' | '<' | '>' | '`' | '&') {
                out.push('\\');
            }
            out.push(c);
        }
        out
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod home_tests {
    use super::*;
    use bower_core::prelude::{BookPlan, Chapter, PartMark, RepoCatalog};

    struct Fixture;

    impl Fixture {
        fn meta() -> BookMeta {
            BookMeta {
                title: "Hello, Playbook".to_string(),
                authors: vec!["Ada".to_string(), "Grace".to_string()],
                language: "en".to_string(),
                description: Some("A book that builds its repository.".to_string()),
                cover: None,
            }
        }

        /// `bower.toml` with `book` under `[book]` and `repos` after the
        /// fixed identity.
        fn config(book: &str, repos: &str) -> BookConfig {
            BookConfig::parse(&format!(
                "[book]\nepoch = 2026-09-01T00:00:00Z\n{book}\n[identity]\nname = \"B\"\nemail = \"b@example.invalid\"\n\n{repos}"
            ))
            .unwrap()
        }

        fn published() -> BookConfig {
            Self::config(
                "version = \"0.2.0\"",
                "[repos.hello]\ngithub = \"abstecker/hello\"\nassets = \"published\"\n",
            )
        }

        fn book(chapters: &[(&str, &str)]) -> BookSource {
            BookSource::from_chapters(chapters.iter().map(|(p, t)| Chapter::new(p, t)).collect())
        }

        fn step(n: usize) -> String {
            format!(
                "<!-- bower repo=\"hello\" file=\"src/f{n}.rs\" -->\n```rust\nfn f{n}() {{}}\n```\n"
            )
        }
    }

    #[test]
    fn home__cover_shows_title_authors_and_description() {
        let cover = Home::new(Fixture::meta(), &Fixture::published()).cover();
        assert!(
            cover.contains("<p class=\"bower-home-title\">Hello, Playbook</p>"),
            "{cover}"
        );
        assert!(
            cover.contains("<p class=\"bower-home-authors\">Ada, Grace</p>"),
            "{cover}"
        );
        assert!(
            cover.contains("A book that builds its repository."),
            "{cover}"
        );
        assert!(!cover.contains("<img"), "no cover, no image: {cover}");
        assert!(!cover.contains("\n\n"), "one HTML block: {cover}");
    }

    #[test]
    fn home__cover_escapes_html() {
        let mut meta = Fixture::meta();
        meta.title = "Rust & <Failures>".to_string();
        let cover = Home::new(meta, &Fixture::published()).cover();
        assert!(cover.contains("Rust &amp; &lt;Failures&gt;"), "{cover}");
    }

    #[test]
    fn home__cover_inlines_the_composed_cover() {
        let root = std::env::temp_dir().join("bower-home-cover");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("cover.svg"),
            "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
        )
        .unwrap();
        let mut meta = Fixture::meta();
        meta.cover = crate::publish::Publish::load_cover(&root).unwrap();
        let cover = Home::new(meta, &Fixture::published()).cover();
        assert!(
            cover.contains("<img src=\"data:image/svg+xml;base64,"),
            "{cover}"
        );
        assert!(
            cover.contains("alt=\"The cover of Hello, Playbook\""),
            "{cover}"
        );
    }

    #[test]
    fn home__editions_is_empty_without_a_version() {
        let cfg = Fixture::config("", "[repos.hello]\ngithub = \"abstecker/hello\"\n");
        assert_eq!(Home::new(Fixture::meta(), &cfg).editions(), "");
    }

    #[test]
    fn home__editions_links_the_releases_files_and_the_repository() {
        let editions = Home::new(Fixture::meta(), &Fixture::published()).editions();
        assert_eq!(
            editions,
            "<div class=\"bower-home-editions\">\n\n**Edition 0.2.0**\n\n\
- Download [hello-playbook_0.2.0.epub](https://github.com/abstecker/hello/releases/download/v0.2.0/hello-playbook_0.2.0.epub)\n\
- Download [hello-playbook_0.2.0.pdf](https://github.com/abstecker/hello/releases/download/v0.2.0/hello-playbook_0.2.0.pdf)\n\
- The code: [abstecker/hello](https://github.com/abstecker/hello)\n\n</div>"
        );
    }

    #[test]
    fn home__editions_lists_no_download_without_an_assets_directory() {
        let cfg = Fixture::config(
            "version = \"2e\"",
            "[repos.hello]\ngithub = \"abstecker/hello\"\n",
        );
        let editions = Home::new(Fixture::meta(), &cfg).editions();
        assert!(editions.contains("**Edition 2e**"), "{editions}");
        assert!(!editions.contains("Download"), "{editions}");
        assert!(editions.contains("- The code:"), "{editions}");
    }

    #[test]
    fn home__contents_counts_steps_per_chapter() {
        let two = format!("# Two steps\n\n{}\n{}", Fixture::step(1), Fixture::step(2));
        let book = Fixture::book(&[
            ("src/home.md", "<!-- bower home=\"contents\" -->\n"),
            ("src/ch01.md", &two),
            (
                "src/ch02.md",
                &format!("# One step\n\n{}", Fixture::step(3)),
            ),
            ("src/ch03.md", "# Prose only\n"),
        ]);
        let p = BookPlan::resolve(&book, &RepoCatalog::from_names(&["hello"])).unwrap();
        let contents = Home::contents(&book, &p, "src/home.md");
        assert_eq!(
            contents,
            "<div class=\"bower-home-contents\">\n\n\
- [Two steps](ch01.md) — 2 steps\n\
- [One step](ch02.md) — 1 step\n\
- [Prose only](ch03.md)\n\n</div>"
        );
    }

    #[test]
    fn home__contents_puts_chapters_under_their_parts() {
        let book = Fixture::book(&[
            ("src/home.md", "<!-- bower home=\"contents\" -->\n"),
            ("src/a/ch01.md", "# First\n"),
            ("src/b/ch02.md", "# Second\n"),
        ])
        .with_parts(vec![
            PartMark::new("Part *One*", "src/a/ch01.md"),
            PartMark::new("Part Two", "src/b/ch02.md"),
        ])
        .unwrap();
        let p = BookPlan::resolve(&book, &RepoCatalog::from_names(&["hello"])).unwrap();
        let contents = Home::contents(&book, &p, "src/home.md");
        assert_eq!(
            contents,
            "<div class=\"bower-home-contents\">\n\n\
**Part \\*One\\***\n\n- [First](a/ch01.md)\n\n\
**Part Two**\n\n- [Second](b/ch02.md)\n\n</div>"
        );
    }

    #[test]
    fn home__links_climb_out_of_the_home_chapters_directory() {
        assert_eq!(Home::link("src/home.md", "src/a/ch01.md"), "a/ch01.md");
        assert_eq!(Home::link("src/front/home.md", "src/ch01.md"), "../ch01.md");
        assert_eq!(Home::link("src/home.md", "src/my ch.md"), "<my ch.md>");
    }

    #[test]
    fn home__renders_each_block_at_its_directive_and_media_as_nothing() {
        let text = "# Home\n\n<!-- bower home=\"cover\" -->\n<!-- bower home=\"media\" -->\n";
        let book = Fixture::book(&[("src/home.md", text)]);
        let p = BookPlan::resolve(&book, &RepoCatalog::from_names(&["hello"])).unwrap();
        let renders = Home::new(Fixture::meta(), &Fixture::published()).renders(
            &book,
            &p,
            &MediaPlan::default(),
        );
        assert!(
            renders
                .get("src/home.md", 3)
                .unwrap()
                .contains("bower-home-cover")
        );
        assert_eq!(renders.get("src/home.md", 4), Some(""));
    }
}
