//! The ```` ```bowery ```` block through every command that checks it (EPIC-21).
//!
//! The fixture book (`bower-testkit/fixtures/tables/`) has a play table and
//! The Hand. A copy of it with pkcore's pre-DEFECT_040 hand must fail
//! `build`, `verify`, `publish` and the preprocessor, each naming the
//! chapter, the line and every finding pkcore reports.

#![cfg(feature = "tables")]
#![allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The fixture book, its broken copy, and the commands run against them.
struct Book;

impl Book {
    const HAND: &'static str = "src/prelude/the-hand.md";
    /// Where The Hand's chapter names its `hand:` file.
    const HAND_LINE: &'static str =
        "src/prelude/the-hand.md:7: src/hands/the_hand_before.yaml: hand.";

    fn fixture() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../bower-testkit/fixtures/tables")
    }

    fn scratch(case: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bower-tables-{case}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// A copy of the fixture whose The Hand is pkcore's file before DEFECT_040.
    fn broken(case: &str) -> PathBuf {
        let dir = Self::scratch(case);
        Self::copy(&Self::fixture(), &dir);
        let chapter = dir.join(Self::HAND);
        let text = std::fs::read_to_string(&chapter).unwrap();
        std::fs::write(
            &chapter,
            text.replace("the_hand.yaml", "the_hand_before.yaml"),
        )
        .unwrap();
        dir
    }

    fn copy(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap() {
            let path = entry.unwrap().path();
            let target = to.join(path.file_name().unwrap());
            if path.is_dir() {
                Self::copy(&path, &target);
            } else {
                std::fs::copy(&path, &target).unwrap();
            }
        }
    }

    fn bower(book: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_bower"))
            .arg("--book")
            .arg(book)
            .args(args)
            .output()
            .expect("the bower binary must run")
    }

    /// The preprocessor, fed `book`'s chapters the way mdBook feeds them.
    fn preprocess(book: &Path) -> Output {
        let chapter = |name: &str, path: &str| {
            serde_json::json!({ "Chapter": {
                "name": name,
                "content": std::fs::read_to_string(book.join("src").join(path)).unwrap(),
                "number": [1],
                "sub_items": [],
                "path": path,
                "source_path": path,
                "parent_names": []
            }})
        };
        let envelope = serde_json::json!([
            { "root": book, "config": {}, "renderer": "html", "mdbook_version": "0.4.0" },
            { "sections": [chapter("A table", "ch01-a-table.md"), chapter("The Hand", "prelude/the-hand.md")],
              "__non_exhaustive": null }
        ]);
        let mut child = Command::new(env!("CARGO_BIN_EXE_mdbook-bower"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the mdbook-bower binary must run");
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(envelope.to_string().as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    /// The command failed and printed every machine-detectable DEFECT_040
    /// finding at The Hand's `hand:` line.
    fn assert_defect_040(out: &Output) {
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "{stderr}");
        assert!(stderr.contains(Self::HAND_LINE), "{stderr}");
        for rule in ["(Seats)", "(Result)", "(Money)"] {
            assert!(
                stderr
                    .lines()
                    .any(|l| l.contains(Self::HAND_LINE) && l.ends_with(rule)),
                "{rule} missing: {stderr}"
            );
        }
    }
}

#[test]
fn verify_passes_the_fixture_book() {
    let work = Book::scratch("verify-green");
    let out = Book::bower(
        &Book::fixture(),
        &["verify", "--work", work.to_str().unwrap()],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn verify_fails_with_every_defect_040_finding() {
    let book = Book::broken("verify-red");
    let work = Book::scratch("verify-red-work");
    Book::assert_defect_040(&Book::bower(
        &book,
        &["verify", "--work", work.to_str().unwrap()],
    ));
}

#[test]
fn build_fails_with_every_defect_040_finding() {
    let book = Book::broken("build-red");
    let out = Book::scratch("build-red-out");
    Book::assert_defect_040(&Book::bower(&book, &["build", "-o", out.to_str().unwrap()]));
}

#[test]
fn publish_fails_with_every_defect_040_finding_before_any_renderer() {
    let book = Book::broken("publish-red");
    let out = Book::scratch("publish-red-out");
    for target in ["epub", "pdf", "html"] {
        Book::assert_defect_040(&Book::bower(
            &book,
            &["publish", "--target", target, "-o", out.to_str().unwrap()],
        ));
    }
}

#[test]
fn the_preprocessor_fails_with_every_defect_040_finding() {
    Book::assert_defect_040(&Book::preprocess(&Book::broken("preprocess-red")));
}

#[test]
fn the_preprocessor_passes_the_fixture_book() {
    let out = Book::preprocess(&Book::fixture());
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn the_preprocessor_puts_the_element_in_the_page() {
    let out = Book::preprocess(&Book::fixture());
    let book = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        book.contains(r#"<bowery-table base=\"../bowery/\">"#),
        "{book}"
    );
    assert!(
        book.contains(r#"<bowery-table base=\"bowery/\">"#),
        "{book}"
    );
    assert!(!book.contains("```bowery"), "{book}");
}

#[test]
fn render__bowery_paper_still_is_an_asset_and_its_link_is_rebased() {
    use bower::config::BookConfig;
    use bower::loader::BookLoader;
    use bower::publish::{BookMeta, Publish, Target};
    use bower::tables::Tables;

    let root = Book::fixture();
    let cfg = BookConfig::load(&root).unwrap();
    let book = BookLoader::new(&root).load().unwrap();
    let resolved = bower_core::prelude::BookPlan::resolve(&book, &cfg.catalog()).unwrap();
    let tables = Tables::check(&book, &root).unwrap();
    let mut assets = Publish::book_assets(&root);
    assets.extend(tables.stills());
    let plan = tables
        .renders(Target::Epub, cfg.site.as_deref())
        .render_plan(
            &book,
            &resolved,
            BookMeta::load(&root).unwrap(),
            Target::Epub,
            &std::collections::BTreeMap::new(),
            None,
            assets,
        );
    assert!(
        plan.assets
            .iter()
            .any(|a| a.rel == "bowery/prelude-the-hand-1.svg")
    );
    let hand = plan.chapters.iter().find(|c| c.path == Book::HAND).unwrap();
    // `../bowery/…` from the chapter, `bowery/…` from `src/` once rebased.
    assert!(
        hand.markdown.contains("](bowery/prelude-the-hand-1.svg)"),
        "{}",
        hand.markdown
    );
    assert!(
        hand.markdown
            .contains("https://example.invalid/tables/prelude/the-hand.html"),
        "{}",
        hand.markdown
    );
}
