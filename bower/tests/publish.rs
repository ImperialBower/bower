//! `bower publish` — the render plan, and the artifacts it produces.
//!
//! The fast cases assert on the **plan**, with no renderer installed and no
//! binary artifact to inspect. That is what the pure fold buys: the claim that
//! epub and html share one display engine is checked in milliseconds.
//!
//! The end-to-end epub is `#[ignore]`d, because it needs pandoc. Run it with:
//!
//! ```text
//! cargo test -p bower --test publish -- --ignored
//! ```

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use bower::config::BookConfig;
use bower::loader::BookLoader;
use bower::publish::{BookMeta, Publish, RenderPlan, Target};
use bower_core::prelude::BookPlan;

#[test]
fn epub_plan_elides_chapter_four() {
    // The golden, over real chapters, with no renderer installed.
    let epub = Fx::plan_for(Target::Epub);
    let ch4 = &epub.chapters[3].markdown;

    assert!(
        ch4.contains("lines elided"),
        "the epub must say what it left out"
    );
    assert!(
        ch4.contains("full file: https://github.com/abstecker/hello-playbook/blob/"),
        "spec § 3.4 asks for the link"
    );
    assert!(
        !ch4.contains("# mod tests {"),
        "an epub hidden line is a comment nobody can expand"
    );
}

#[test]
fn html_plan_keeps_the_toggle() {
    let html = Fx::plan_for(Target::Html);
    // Past the home page, which only the HTML has (EPIC-28).
    let ch4 = &html.chapters[4].markdown;

    assert!(
        ch4.contains("# mod tests {"),
        "html keeps mdBook's hidden lines"
    );
    assert!(
        !ch4.contains("lines elided"),
        "and needs no elision comment"
    );
}

#[test]
fn epub_plan_carries_the_exercise_without_a_toggle() {
    let ch4 = &Fx::plan_for(Target::Epub).chapters[3].markdown;
    assert!(ch4.contains("> **Your turn: Make the test pass**"), "{ch4}");
    assert!(!ch4.contains("<details"), "{ch4}");
    assert!(!ch4.contains("step-exercise"), "{ch4}");

    let html = &Fx::plan_for(Target::Html).chapters[4].markdown;
    assert!(html.contains("<details class=\"step-answer\">"), "{html}");
}

#[test]
fn both_targets_carry_every_chapter_and_its_metadata() {
    for target in [Target::Html, Target::Epub] {
        let mut p = Fx::plan_for(target);
        assert_eq!(p.target, target);
        assert_eq!(p.meta.title, "Hello, Playbook");
        // The home page leads the HTML and is no part of paper (EPIC-28).
        if target == Target::Html {
            assert_eq!(p.chapters.remove(0).path, "src/home.md");
        }
        assert_eq!(
            p.chapters.len(),
            13,
            "a dropped chapter is one nobody misses"
        );
        assert_eq!(p.chapters[0].title, "A repo that builds");
        assert_eq!(p.chapters[7].title, "Talk to it");
        assert_eq!(p.chapters[8].title, "When it breaks");
        assert_eq!(p.chapters[9].title, "Appendix: credits");
        assert_eq!(p.chapters[10].title, "Appendix: figures");
        assert_eq!(p.chapters[11].title, "Appendix: back matter");
        assert_eq!(p.chapters[12].title, "Footnotes");
        assert!(
            p.meta.cover.is_some(),
            "the sample book ships a cover, and every target carries it"
        );
    }
}

#[test]
fn epub_and_pdf_omit_a_hidden_solution() {
    // EPIC-13 exit criterion 3: `reveal="never"` holds on every target, not
    // only behind HTML's fold.
    for target in [Target::Html, Target::Epub, Target::Pdf] {
        let ch09 = Fx::chapter(target, "src/ch09-when-it-breaks.md");
        assert!(!ch09.contains("to_uppercase"), "{target:?}: {ch09}");
        assert!(
            ch09.contains("step-032-yell-done"),
            "{target:?}: the box names it"
        );
        let anchor = match target {
            Target::Html => "id=\"step-yell-done\"",
            Target::Epub | Target::Pdf => "[]{#step-yell-done}",
        };
        assert!(
            ch09.contains(anchor),
            "{target:?}: the anchor stays: {ch09}"
        );
    }
}

#[test]
fn back_matter_reaches_every_target_plan() {
    // The same three indices, with the same rows, in html, epub, and pdf
    // (EPIC-12 exit criterion 1); they differ only in how a link is written.
    let mut rows = Vec::new();
    for target in [Target::Html, Target::Epub, Target::Pdf] {
        let back = Fx::back_matter(target);
        assert!(!back.contains("bower index="), "{target:?}: {back}");
        assert!(
            back.contains("| Step | Expect | Chapter | What fails |"),
            "{target:?}"
        );
        assert!(
            back.contains("| Step | Expect | Chapter | Subject |"),
            "{target:?}"
        );
        assert!(back.contains("### `src/scratch.rs`"), "{target:?}");
        rows.push(
            back.lines()
                .filter(|l| l.starts_with("| "))
                .map(|l| {
                    l.replace("../", "")
                        .replace("ch04-tests-and-failing-on-purpose.md#", "#")
                })
                .map(|l| Fx::without_chapter_paths(&Fx::without_page_numbers(&l)))
                .collect::<Vec<_>>(),
        );
    }
    assert_eq!(rows[0], rows[1], "html and epub list the same rows");
    assert_eq!(rows[1], rows[2], "epub and pdf list the same rows");
}

#[test]
fn the_failure_index_lists_the_four_declared_failures() {
    // EPIC-12 exit criterion 3, as the sample book stands today: ch04's two,
    // ch07's experiment on a branch (EPIC-09, after the EPIC was filed), and
    // ch09's exercise with a hidden solution (EPIC-13).
    let back = Fx::back_matter(Target::Html);
    let failures = Fx::section(&back, "Failures");
    let rows: Vec<&str> = failures.lines().filter(|l| l.starts_with("| [`")).collect();
    assert_eq!(rows.len(), 4, "{failures}");
    assert!(rows[0].contains("[`step-011-test-that-fails`](ch04-tests-and-failing-on-purpose.md#step-test-that-fails)"), "{failures}");
    assert!(
        rows[0].contains("| test_fail |") && rows[0].contains("exercise"),
        "{failures}"
    );
    assert!(
        rows[1].contains("`step-013-wont-compile`") && rows[1].contains("| compile_fail |"),
        "{failures}"
    );
    assert!(
        rows[2].contains("shout") && rows[2].contains("| test_fail |"),
        "{failures}"
    );
    assert!(
        rows[3].contains("`step-031-yell`") && rows[3].contains("| test_fail |"),
        "{failures}"
    );
}

#[test]
fn failures_show_their_captured_code_and_test() {
    // EPIC-12 exit criterion 7: step 013 under the code its recorded check
    // output shows, linked to the rustc error index; step 011 with the test
    // its recorded verify output says failed.
    let back = Fx::back_matter(Target::Html);
    let failures = Fx::section(&back, "Failures");
    assert!(
        failures.contains("| [E0308](https://doc.rust-lang.org/error_codes/E0308.html) | [`step-013-wont-compile`]"),
        "{failures}"
    );
    let row = failures
        .lines()
        .find(|l| l.contains("`step-011-test-that-fails`"))
        .unwrap();
    assert!(
        row.ends_with("| test `tests::greet_ignores_stray_whitespace` |"),
        "{row}"
    );
    // ch07's branch experiment records nothing: listed, never dropped.
    let uncoded = failures
        .lines()
        .find(|l| l.starts_with("| No error code or lint |"))
        .unwrap();
    assert!(
        uncoded.contains("step-011") && uncoded.contains("shout"),
        "{uncoded}"
    );
}

#[test]
fn scratch_rs_reads_created_changed_deleted() {
    let back = Fx::back_matter(Target::Html);
    let at = back.find("### `src/scratch.rs`").unwrap();
    let scratch = &back[at..];
    let scratch = &scratch[..scratch[4..].find("### ").map_or(scratch.len(), |i| i + 4)];
    let events: Vec<(&str, &str)> = scratch
        .lines()
        .filter_map(|l| {
            let word = ["created", "changed", "deleted"]
                .into_iter()
                .find(|w| l.starts_with(&format!("| {w} |")))?;
            let tag = l.split('`').nth(1)?;
            Some((word, tag))
        })
        .collect();
    assert_eq!(
        events,
        [
            ("created", "step-013-wont-compile"),
            ("changed", "step-014-scratch-fixed"),
            ("deleted", "step-020-drop-scratch"),
        ],
        "{scratch}"
    );
}

#[test]
fn no_directive_line_reaches_either_target() {
    for target in [Target::Html, Target::Epub] {
        for chapter in Fx::plan_for(target).chapters {
            for line in chapter.markdown.lines() {
                assert!(
                    !line.trim_start().starts_with("<!-- bower"),
                    "{} leaked a directive: {line}",
                    chapter.path
                );
            }
        }
    }
}

/// End to end through pandoc. Ignored: needs pandoc installed. See the module
/// docs for the command.
#[test]
#[ignore = "needs pandoc installed"]
fn publish_epub_produces_a_readable_book() {
    let out = Fx::scratch("epub");
    let result = Command::new(env!("CARGO_BIN_EXE_bower"))
        .arg("--book")
        .arg(Fx::book_root())
        .args(["publish", "--target", "epub", "-o"])
        .arg(&out)
        .output()
        .expect("the bower binary must run");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );

    let epub = out.join(Fx::artifact(Target::Epub, "epub"));
    assert!(epub.exists(), "no epub was written");

    // An epub is a zip whose first entry is an uncompressed `mimetype`.
    let bytes = std::fs::read(&epub).unwrap();
    assert!(bytes.starts_with(b"PK"), "not a zip");
    assert!(
        String::from_utf8_lossy(&bytes[..200]).contains("application/epub+zip"),
        "the mimetype entry is missing or not first"
    );
    assert!(bytes.len() > 10_000, "suspiciously small: {}", bytes.len());

    // A zip stores its entry names in the clear, so the cover can be found
    // without unpacking. Both must be there: pandoc writes `cover.xhtml` only
    // when it was handed a cover image, and the image itself is what the
    // reader actually sees.
    let names = String::from_utf8_lossy(&bytes);
    assert!(names.contains("cover.xhtml"), "the epub has no cover page");
    assert!(
        names.contains("media/file0.svg"),
        "the composed cover image is not in the epub"
    );

    // The sample's three parts reach the table of contents, each before its
    // first chapter (EPIC-17). `nav.xhtml` is deflated, so it is read out
    // through `unzip` rather than found in the raw bytes.
    let nav = Command::new("unzip")
        .arg("-p")
        .arg(&epub)
        .arg("EPUB/nav.xhtml")
        .output()
        .expect("unzip must be installed to read the table of contents");
    let nav = String::from_utf8_lossy(&nav.stdout);
    let mut from = 0;
    for (part, first) in [
        ("Part I: A repo and its gate", "A repo that builds"),
        ("Part II: What the gate checks", "Lints and format"),
        ("Part III: The gate at work", "CI"),
    ] {
        let at = from
            + nav[from..]
                .find(part)
                .unwrap_or_else(|| panic!("no `{part}`: {nav}"));
        let chapter = format!(">{first}</a>");
        let ch = at
            + nav[at..]
                .find(&chapter)
                .unwrap_or_else(|| panic!("no `{first}` after `{part}`: {nav}"));
        from = ch;
    }
    let appendix = nav.find("Appendix: credits").expect("no appendix");
    assert!(
        appendix > from,
        "the appendix comes after Part III's chapters"
    );
    let figures = nav.find("Appendix: figures").expect("no figures appendix");
    assert!(
        figures > appendix,
        "the figures appendix follows the credits"
    );
}

/// The cover reaches the PDF, and reaches it as the first page.
///
/// Ignored: needs pandoc and typst. See the module docs for the command.
#[test]
#[ignore = "needs pandoc and typst installed"]
fn pdf_opens_on_the_cover() {
    let out = Fx::scratch("pdf-cover");
    let result = Command::new(env!("CARGO_BIN_EXE_bower"))
        .arg("--book")
        .arg(Fx::book_root())
        .args(["publish", "--target", "pdf", "-o"])
        .arg(&out)
        .output()
        .expect("the bower binary must run");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );

    let work = out.join(".typst");
    let cover = std::fs::read_to_string(work.join("cover.svg")).expect("no cover was written");
    assert!(
        cover.contains("Hello, Playbook"),
        "the composed cover lost its title band"
    );

    let source = std::fs::read_to_string(work.join("book.typ")).unwrap();
    let page = source.find("#page(margin: 0pt").expect("no cover page");
    let body = source.find("= A repo that builds").expect("no chapter one");
    assert!(page < body, "the cover must precede chapter one");
    assert!(
        source.contains("#counter(page).update(1)"),
        "chapter one must print page 1, not page 2"
    );
}

/// The back matter's links are Typst labels the PDF really has: a link to a
/// missing label fails `typst compile` (EPIC-12 Decision 8), and each row
/// asks Typst for its step's page (Decision 9).
///
/// Ignored: needs pandoc and typst. See the module docs for the command.
#[test]
#[ignore = "needs pandoc and typst installed"]
fn pdf_with_an_index_compiles() {
    let out = Fx::scratch("pdf-index");
    Fx::publish("pdf", &out);
    let source = std::fs::read_to_string(out.join(".typst").join("book.typ")).unwrap();
    assert!(
        source.contains("<step-wont-compile>"),
        "no step label in the Typst source"
    );
    assert!(
        source.contains("counter(page).at(<step-wont-compile>)"),
        "the failure index lost its page number"
    );
    assert!(
        std::fs::read_dir(&out).unwrap().any(|e| e
            .unwrap()
            .path()
            .extension()
            .is_some_and(|x| x == "pdf")),
        "typst wrote no PDF"
    );
}

/// Every `#step-` link in the epub lands on an `id` in the package
/// (EPIC-12 exit criterion 2), and the back matter is in its contents.
///
/// Ignored: needs pandoc and unzip. See the module docs for the command.
#[test]
#[ignore = "needs pandoc and unzip installed"]
fn every_epub_step_link_resolves() {
    let out = Fx::scratch("epub-links");
    Fx::publish("epub", &out);
    let epub = std::fs::read_dir(&out)
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|x| x == "epub"))
        .expect("pandoc wrote no epub");
    let listing = Fx::unzip(&epub, &["-Z1"]);
    let pages: String = listing
        .lines()
        .filter(|n| n.ends_with(".xhtml"))
        .map(|n| Fx::unzip(&epub, &["-p", n]))
        .collect();
    let mut links = 0;
    for piece in pages.split("#step-").skip(1) {
        let id = &piece[..piece.find('"').unwrap()];
        links += 1;
        assert!(
            pages.contains(&format!("id=\"step-{id}\"")),
            "#step-{id} lands nowhere"
        );
    }
    assert!(links > 30, "only {links} step links: the index is missing");
    assert!(
        pages.contains("Appendix: back matter"),
        "the back matter is not in the book"
    );
}

/// The promise this project keeps everywhere else, kept here too.
///
/// Ignored: needs pandoc and typst. See the module docs for the command.
#[test]
#[ignore = "needs pandoc and typst installed"]
fn pdf_is_byte_identical_across_runs() {
    let a = Fx::scratch("pdf-a");
    let b = Fx::scratch("pdf-b");

    for out in [&a, &b] {
        let result = Command::new(env!("CARGO_BIN_EXE_bower"))
            .arg("--book")
            .arg(Fx::book_root())
            .args(["publish", "--target", "pdf", "-o"])
            .arg(out)
            .output()
            .expect("the bower binary must run");
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    let name = Fx::artifact(Target::Pdf, "pdf");
    let one = std::fs::read(a.join(&name)).unwrap();
    let two = std::fs::read(b.join(&name)).unwrap();
    assert!(one.starts_with(b"%PDF"), "not a pdf");
    assert_eq!(
        one, two,
        "two runs of an unchanged book must produce identical bytes"
    );
}

#[test]
fn pdf_plan_matches_the_epub_plan() {
    // Fast, no renderer: pdf and epub share an elision rule, so their markdown
    // must be identical. Two targets growing two engines would show here first.
    let epub = Fx::plan_for(Target::Epub);
    let pdf = Fx::plan_for(Target::Pdf);
    // Save that the back matter's PDF rows add a page number (EPIC-12).
    for (e, p) in epub.chapters.iter().zip(pdf.chapters.iter()) {
        assert_eq!(
            e.markdown,
            Fx::without_page_numbers(&p.markdown),
            "{} differs",
            e.path
        );
    }
}

/// mdBook's `404.html` is served for any missing path, at any depth, so it
/// cannot use relative links: it carries `<base href>` from `site-url`, which
/// defaults to `/`. On a project site (`…github.io/hello-playbook`) that sent
/// the 404 page to the domain root for its CSS. A render bound for a site
/// takes the path from `[book] site`; `book.toml` stays relocatable.
#[test]
#[ignore = "needs mdbook installed and mdbook-bower on PATH"]
fn a_site_render_serves_its_404_page_from_the_site_path() {
    use bower::publish::{MdBookRenderer, Renderer};

    let out = Fx::scratch("site-404");
    let renderer = MdBookRenderer {
        book_root: Fx::book_root(),
        site_marker: None,
        seal: None,
        site_path: Some("/hello-playbook/".to_string()),
        extra: Vec::new(),
    };
    renderer.render(&Fx::plan_for(Target::Html), &out).unwrap();
    let page = std::fs::read_to_string(out.join("404.html")).unwrap();
    assert!(page.contains("<base href=\"/hello-playbook/\">"), "{page}");
}

struct Fx;

impl Fx {
    fn book_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("books")
            .join("hello-playbook")
    }

    fn scratch(case: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bower-publish-{case}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// What the book itself says a rendered artifact is called.
    ///
    /// Asked of the plan rather than written out here: the name carries the book's
    /// version, so `hello-playbook.epub` became `hello-playbook_0.1.0.epub` the day
    /// `bower.toml` declared one — and a pasted-in name inside an `#[ignore]`d test
    /// reports that as a failure long after the change that caused it.
    fn artifact(target: Target, ext: &str) -> String {
        let plan = Self::plan_for(target);
        Publish::artifact_name(&plan.meta.title, plan.version.as_deref(), ext)
    }

    fn plan_for(target: Target) -> RenderPlan {
        let cfg = BookConfig::load(&Self::book_root()).unwrap();
        let book = BookLoader::new(&Self::book_root()).load().unwrap();
        let resolved = BookPlan::resolve(&book, &cfg.catalog()).unwrap();
        let meta = BookMeta::load(&Self::book_root()).unwrap();
        let links: BTreeMap<_, _> = cfg
            .repos
            .iter()
            .map(|(n, r)| (n.clone(), r.links.clone()))
            .collect();
        // The back matter goes through the generated-block seam, as
        // `bower publish` builds it (EPIC-12).
        bower::backmatter::Indices::renders(&book, &resolved, &links, target).render_plan(
            &book,
            &resolved,
            meta,
            target,
            &links,
            cfg.version.clone(),
            Publish::book_assets(&Self::book_root()),
        )
    }

    /// Run `bower publish --target <target> -o <out>` on the sample book.
    fn publish(target: &str, out: &Path) {
        let result = Command::new(env!("CARGO_BIN_EXE_bower"))
            .arg("--book")
            .arg(Self::book_root())
            .args(["publish", "--target", target, "-o"])
            .arg(out)
            .output()
            .expect("the bower binary must run");
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    /// What `unzip <args…> <epub>` prints, `args` before the archive for
    /// `-Z1`, after it for a member to `-p`.
    fn unzip(epub: &Path, args: &[&str]) -> String {
        let mut cmd = Command::new("unzip");
        match args {
            ["-p", member] => cmd.arg("-p").arg(epub).arg(member),
            _ => cmd.args(args).arg(epub),
        };
        let out = cmd.output().expect("unzip must be installed");
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// The sample book's back matter, rendered for `target`.
    fn chapter(target: Target, path: &str) -> String {
        Self::plan_for(target)
            .chapters
            .into_iter()
            .find(|c| c.path == path)
            .unwrap()
            .markdown
    }

    fn back_matter(target: Target) -> String {
        Self::plan_for(target)
            .chapters
            .into_iter()
            .find(|c| c.path == "src/appendix-back-matter.md")
            .unwrap()
            .markdown
    }

    /// The part of `text` under `## heading`, up to the next `## `.
    fn section<'t>(text: &'t str, heading: &str) -> &'t str {
        let start = text.find(&format!("## {heading}\n")).unwrap();
        let rest = &text[start..];
        &rest[..rest[3..].find("\n## ").map_or(rest.len(), |i| i + 3)]
    }

    /// `text` without the PDF's `· p. <page>` references.
    fn without_page_numbers(text: &str) -> String {
        let mut out = String::new();
        let mut rest = text;
        while let Some(at) = rest.find(" · p. `#context") {
            out.push_str(&rest[..at]);
            let tail = &rest[at..];
            let end = tail.find("{=typst}").expect("an unclosed page reference") + "{=typst}".len();
            rest = &tail[end..];
        }
        out.push_str(rest);
        out
    }

    /// A row with every `(chapter.md#` link target cut to `(#`: html links
    /// a page, paper a fragment.
    fn without_chapter_paths(row: &str) -> String {
        let mut out = String::new();
        let mut rest = row;
        while let Some(open) = rest.find("](") {
            out.push_str(&rest[..open + 2]);
            rest = &rest[open + 2..];
            if let Some(hash) = rest.find('#')
                && rest[..hash].ends_with(".md")
            {
                rest = &rest[hash..];
            }
        }
        out.push_str(rest);
        out
    }
}
