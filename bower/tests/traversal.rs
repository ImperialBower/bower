//! A book is data, and `file="…"` is book-controlled. These are the escapes
//! that worked before the guard existed, kept as regression tests.
//!
//! Found in review, reproduced, then fixed. `bower verify` was the exploitable
//! path: it writes each step's tree to disk with no git anywhere in the loop.
//! `bower build` was protected only incidentally, by `gix` refusing `..` as a
//! tree filename — a protection that would have vanished with a change of git
//! backend, and never covered absolute paths at all.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[test]
fn verify_refuses_a_relative_escape() {
    let root = Fx::scratch("verify-rel");
    let book = root.join("book");
    Fx::evil_book(&book, "../../ESCAPED.txt");

    let out = Fx::bower(
        &book,
        &["verify", "--work", root.join("work").to_str().unwrap()],
    );
    assert!(!out.status.success(), "the escape must fail the command");
    assert!(
        !root.join("ESCAPED.txt").exists(),
        "a file was written outside the work directory"
    );
}

#[test]
fn verify_refuses_an_absolute_escape() {
    // The worse variant: `Path::join` discards its base when given an absolute
    // path, so this escapes with no `..` to notice.
    let root = Fx::scratch("verify-abs");
    let book = root.join("book");
    let target = root.join("ABSOLUTE.txt");
    Fx::evil_book(&book, target.to_str().unwrap());

    let out = Fx::bower(
        &book,
        &["verify", "--work", root.join("work").to_str().unwrap()],
    );
    assert!(!out.status.success(), "the escape must fail the command");
    assert!(!target.exists(), "a file was written to an absolute path");
}

#[test]
fn build_refuses_an_absolute_escape() {
    // `gix` never protected against this one.
    let root = Fx::scratch("build-abs");
    let book = root.join("book");
    let target = root.join("ABSOLUTE.txt");
    Fx::evil_book(&book, target.to_str().unwrap());

    let out = Fx::bower(&book, &["build", "-o", root.join("out").to_str().unwrap()]);
    assert!(!out.status.success(), "the escape must fail the command");
    assert!(!target.exists(), "a file was written to an absolute path");
}

#[test]
fn build_refuses_a_relative_escape_by_our_own_rule() {
    let root = Fx::scratch("build-rel");
    let book = root.join("book");
    Fx::evil_book(&book, "../../ESCAPED.txt");

    let out = Fx::bower(&book, &["build", "-o", root.join("out").to_str().unwrap()]);
    assert!(!out.status.success());
    assert!(!root.join("ESCAPED.txt").exists());
    // Ours, not `gix`'s incidental filename validation — so the guarantee
    // survives swapping the git backend.
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("unsafe path in book"),
        "the refusal should be ours: {stderr}"
    );
}

#[test]
fn plan_refuses_a_summary_link_that_climbs_out() {
    let root = Fx::scratch("plan-summary");
    let book = root.join("book");
    Fx::evil_book(&book, "src/lib.rs");
    std::fs::write(
        book.join("src").join("SUMMARY.md"),
        "# Summary\n\n- [Out](../../../../../../etc/hosts.md)\n",
    )
    .unwrap();

    let out = Fx::bower(&book, &["plan"]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("links outside the book"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// EPIC-29 Q1: a book may not contain a symbolic link under `src/`, wherever
/// it points. mdBook would copy what it points at into the site.
#[cfg(unix)]
#[test]
fn plan_refuses_a_symlink_under_src() {
    let root = Fx::scratch("link-src");
    let book = root.join("book");
    Fx::evil_book(&book, "src/lib.rs");
    std::os::unix::fs::symlink(Fx::secret(&root), book.join("src/a.png")).unwrap();

    let out = Fx::bower(&book, &["plan"]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("symbolic link"), "{stderr}");
}

#[cfg(unix)]
#[test]
fn build_refuses_a_symlinked_template_directory() {
    let root = Fx::scratch("link-template");
    let book = root.join("book");
    Fx::evil_book(&book, "src/lib.rs");
    let toml = std::fs::read_to_string(book.join("bower.toml")).unwrap();
    std::fs::write(book.join("bower.toml"), toml + "template = \"template\"\n").unwrap();
    let elsewhere = root.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("id_rsa"), "private").unwrap();
    std::os::unix::fs::symlink(&elsewhere, book.join("template")).unwrap();

    let out_dir = root.join("out");
    let out = Fx::bower(&book, &["build", "-o", out_dir.to_str().unwrap()]);
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("symbolic link"), "{stderr}");
    assert!(
        !out_dir.join("id_rsa").exists(),
        "the linked file reached the repo"
    );
}

#[cfg(unix)]
#[test]
fn publish_refuses_a_symlinked_template_typ() {
    let root = Fx::scratch("link-typ");
    let book = root.join("book");
    Fx::evil_book(&book, "src/lib.rs");
    std::fs::write(book.join("book.toml"), "[book]\ntitle = \"T\"\n").unwrap();
    std::os::unix::fs::symlink(Fx::secret(&root), book.join("template.typ")).unwrap();

    let out = Fx::bower(
        &book,
        &[
            "publish",
            "--target",
            "pdf",
            "-o",
            root.join("pdf").to_str().unwrap(),
        ],
    );
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("template.typ") && stderr.contains("symbolic link"),
        "{stderr}"
    );
}

struct Fx;

impl Fx {
    /// A file outside the book that a link points at.
    fn secret(root: &Path) -> PathBuf {
        std::fs::create_dir_all(root).unwrap();
        let path = root.join("secret.txt");
        std::fs::write(&path, "not the book's\n").unwrap();
        path
    }

    fn scratch(case: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bower-traversal-{case}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// A one-chapter book whose single directive writes to `target`.
    fn evil_book(dir: &Path, target: &str) {
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("bower.toml"),
            concat!(
                "[book]\nepoch = 2026-09-01T00:00:00Z\n\n",
                "[identity]\nname = \"T\"\nemail = \"t@example.invalid\"\n\n",
                "[repos.evil]\ncheck = \"true\"\nverify = \"true\"\n",
            ),
        )
        .unwrap();
        std::fs::write(
            dir.join("src").join("SUMMARY.md"),
            "# Summary\n\n- [One](ch01.md)\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("src").join("ch01.md"),
            format!(
                "# Escape\n\n<!-- bower repo=\"evil\" step=\"escape\" file=\"{target}\" -->\n\n\
                 ```text\nshould never be written\n```\n"
            ),
        )
        .unwrap();
    }

    fn bower(book: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_bower"))
            .arg("--book")
            .arg(book)
            .args(args)
            .output()
            .expect("the bower binary must run")
    }
}
