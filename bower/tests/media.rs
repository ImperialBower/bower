//! Section media (EPIC-26), driven as an author drives it: the installed
//! binaries over a small book on disk.

#![allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const CHAPTER: &str = concat!(
    "# One\n\nFirst.\n\n",
    "## Two\n\nSecond.\n\n",
    "<!-- bower repo=\"r\" step=\"init\" file=\"a.rs\" -->\n\n```rust\nx\n```\n",
);
const SHEET: &str = concat!(
    "# read on a Tuesday\n",
    "format 1\n\n",
    "audio one   file=\"ch.m4a\" at=0:00\n",
    "audio two   file=\"ch.m4a\" at=0:30.500\n",
);

#[test]
fn a_book_without_sheets_says_so_and_succeeds() {
    let book = Fx::book("none", None);
    let (ok, text) = Fx::bower(&book, &["media"]);
    assert!(ok, "{text}");
    assert!(text.contains("no media sheets"), "{text}");
    assert!(text.contains("--init"), "{text}");
}

#[test]
fn init__lists_every_section_and_refuses_to_overwrite() {
    let book = Fx::book("init", None);
    let (ok, text) = Fx::bower(&book, &["media", "--init", "ch"]);
    assert!(ok, "{text}");
    let sheet = std::fs::read_to_string(book.join("media/ch.media")).unwrap();
    assert!(sheet.contains("# audio one "), "{sheet}");
    assert!(sheet.contains("# audio two "), "{sheet}");
    // The new sheet marks nothing yet, and the book still stands.
    let (ok, text) = Fx::bower(&book, &["media"]);
    assert!(ok, "{text}");

    std::fs::write(book.join("media/ch.media"), SHEET).unwrap();
    let (ok, text) = Fx::bower(&book, &["media", "--init", "src/ch.md"]);
    assert!(!ok, "{text}");
    assert!(text.contains("media/ch.media"), "{text}");
    assert_eq!(Fx::sheet(&book), SHEET);

    let (ok, text) = Fx::bower(&book, &["media", "--init", "nope"]);
    assert!(!ok);
    assert!(text.contains("`nope`"), "{text}");
}

#[test]
fn record__stamps_every_mark_and_is_a_no_op_twice() {
    let book = Fx::book("record", Some(SHEET));
    let (ok, text) = Fx::bower(&book, &["media", "--record"]);
    assert!(ok, "{text}");
    let signed = Fx::sheet(&book);
    assert_eq!(signed.matches(" text=").count(), 2, "{signed}");
    assert!(signed.starts_with("# read on a Tuesday\nformat 1\n\naudio one   file="));

    let (ok, text) = Fx::bower(&book, &["media", "--record"]);
    assert!(ok, "{text}");
    assert!(text.contains("nothing to sign"), "{text}");
    assert_eq!(Fx::sheet(&book), signed);
}

#[test]
fn an_edited_section_is_named_as_stale_and_its_neighbour_is_not() {
    let book = Fx::book("stale", Some(SHEET));
    assert!(Fx::bower(&book, &["media", "--record"]).0);
    assert!(Fx::bower(&book, &["media"]).0);

    std::fs::write(
        book.join("src/ch.md"),
        CHAPTER.replace("Second.", "Edited."),
    )
    .unwrap();
    let (ok, text) = Fx::bower(&book, &["media"]);
    assert!(!ok, "stale must exit non-zero: {text}");
    let stale: Vec<&str> = text.lines().filter(|l| l.contains("STALE")).collect();
    assert_eq!(stale.len(), 1, "{text}");
    assert!(stale[0].contains("two"), "{text}");

    // `status` says it too, and does not call it drift: nothing bower can
    // rebuild is out of date.
    let (ok, text) = Fx::bower(&book, &["status", "-o", "/nonexistent-repo"]);
    assert!(ok, "{text}");
    assert!(
        text.contains("media     2 of 2 sections narrated"),
        "{text}"
    );
    assert!(text.contains("stale        two"), "{text}");
}

#[test]
fn status_has_no_media_line_without_sheets() {
    let book = Fx::book("status-none", None);
    let (_, text) = Fx::bower(&book, &["status", "-o", "/nonexistent-repo"]);
    assert!(!text.contains("media"), "{text}");
}

#[test]
fn a_false_mark_fails_at_the_sheets_line_everywhere_a_page_is_made() {
    let book = Fx::book(
        "false",
        Some("format 1\n\naudio tow file=\"ch.m4a\" at=0:00\n"),
    );
    for args in [
        &["media"][..],
        &["media", "--record"],
        &["publish", "--target", "epub"],
        &["status"],
    ] {
        let (ok, text) = Fx::bower(&book, args);
        assert!(!ok, "{args:?}: {text}");
        assert!(text.contains("media/ch.media:3:"), "{args:?}: {text}");
        assert!(text.contains("one, two"), "{args:?}: {text}");
    }
    let out = Fx::preprocess(&book);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("media/ch.media:3:"), "{err}");
}

#[test]
fn a_sheet_moves_no_lock_line() {
    let silent = Fx::book("lock-silent", None);
    let narrated = Fx::book("lock-narrated", Some(SHEET));
    let lock = |book: &Path| {
        let (ok, text) = Fx::bower(book, &["plan"]);
        assert!(ok, "{text}");
        std::fs::read_to_string(book.join("bower.lock")).unwrap()
    };
    assert_eq!(lock(&silent), lock(&narrated));
}

#[test]
fn the_preprocessor_puts_a_button_under_each_bound_heading() {
    let page = |book: &Path| {
        let out = Fx::preprocess(book);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        json["items"][0]["Chapter"]["content"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let narrated = page(&Fx::book("page", Some(SHEET)));
    assert_eq!(narrated.matches("class=\"bower-listen\"").count(), 2);
    assert!(narrated.starts_with("# One\n\n"), "{narrated}");

    let silent = page(&Fx::book("page-none", None));
    assert!(!silent.contains("bower-listen"), "{silent}");
}

/// The recordings, the script, and the fingerprint, through real mdBook.
#[test]
#[ignore = "needs mdbook installed and mdbook-bower on PATH"]
fn publish_carries_the_recordings_into_the_site() {
    let book = Fx::book("publish", Some(SHEET));
    let site = book.join("site");
    let args = ["publish", "--target", "html", "-o", site.to_str().unwrap()];

    // Git-ignored by convention, so a fresh clone has none: a page whose
    // button plays nothing is refused, by the mark that names the file.
    let (ok, text) = Fx::bower(&book, &args);
    assert!(!ok, "{text}");
    assert!(text.contains("media/ch.media:4:"), "{text}");
    assert!(text.contains("media/files/ch.m4a"), "{text}");

    std::fs::create_dir_all(book.join("media/files")).unwrap();
    std::fs::write(book.join("media/files/ch.m4a"), b"sound").unwrap();
    std::fs::write(book.join("media/files/outtake.m4a"), b"cough").unwrap();
    let (ok, text) = Fx::bower(&book, &args);
    assert!(ok, "{text}");
    assert_eq!(
        std::fs::read(site.join("media/files/ch.m4a")).unwrap(),
        b"sound"
    );
    assert!(site.join("media/media.js").is_file());
    assert!(!site.join("media/files/outtake.m4a").exists(), "unmarked");
    let html = std::fs::read_to_string(site.join("ch.html")).unwrap();
    // The control is beside the heading, not in it: the id is unchanged.
    assert!(html.contains("<h1 id=\"one\">"), "{html}");
    assert!(
        html.contains("href=\"media/files/ch.m4a#t=0,30.500\""),
        "{html}"
    );
}

struct Fx;

impl Fx {
    fn book(case: &str, sheet: Option<&str>) -> PathBuf {
        let dir = std::env::temp_dir()
            .join(format!("bower-media-{}", std::process::id()))
            .join(case);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        for (path, text) in [
            (
                "book.toml",
                "[book]\ntitle = \"T\"\n\n[preprocessor.bower]\ncommand = \"mdbook-bower\"\n",
            ),
            (
                "bower.toml",
                concat!(
                    "[book]\nepoch = 2026-09-01T00:00:00Z\nsite = \"https://x.example/t/\"\n\n",
                    "[identity]\nname = \"N\"\nemail = \"e@example.invalid\"\n\n[repos.r]\n",
                ),
            ),
            ("src/SUMMARY.md", "# Summary\n\n- [Ch](ch.md)\n"),
            ("src/ch.md", CHAPTER),
        ] {
            std::fs::write(dir.join(path), text).unwrap();
        }
        if let Some(sheet) = sheet {
            std::fs::create_dir_all(dir.join("media")).unwrap();
            std::fs::write(dir.join("media/ch.media"), sheet).unwrap();
        }
        dir
    }

    fn sheet(book: &Path) -> String {
        std::fs::read_to_string(book.join("media/ch.media")).unwrap()
    }

    fn bower(book: &Path, args: &[&str]) -> (bool, String) {
        let out = Command::new(env!("CARGO_BIN_EXE_bower"))
            .arg("--book")
            .arg(book)
            .args(args)
            .current_dir(book)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned()
            + &String::from_utf8_lossy(&out.stderr);
        (out.status.success(), text)
    }

    /// `mdbook-bower` over the book, as mdBook 0.5 calls it.
    fn preprocess(book: &Path) -> Output {
        let text = std::fs::read_to_string(book.join("src/ch.md")).unwrap();
        let envelope = serde_json::json!([
            { "root": book },
            { "items": [{ "Chapter": {
                "name": "Ch", "content": text, "path": "ch.md", "sub_items": [],
            }}]}
        ]);
        let mut child = Command::new(env!("CARGO_BIN_EXE_mdbook-bower"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(envelope.to_string().as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }
}
