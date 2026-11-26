//! `bower verify --hands-on` (EPIC-14 3d): each step judged on the tree a
//! hands-on reader starts from — its parent's, with only the given files laid
//! down. The book's commands are shell scripts, so no compiler runs.

#![allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;
use std::process::{Command, Output};

#[test]
fn verify_hands_on__sorts_steps_into_exercise_trivial_reading_and_unjudged() {
    let tmp = tempfile::tempdir().unwrap();
    let book = tmp.path().join("book");
    Fx::book(&book);
    let out = Fx::verify(&book, &tmp.path().join("work"), &["--hands-on"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "a report never fails:\n{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    for row in [
        // Everything it writes is given: nothing to do.
        "reading  001 setup",
        // The answer file is the reader's, and without it the tests fail.
        "exercise 002 answer                       yours: src/answer.txt",
        // The claim holds before the reader writes the note.
        "trivial  003 note",
        "unjudged 004 aside",
    ] {
        assert!(stdout.contains(row), "missing `{row}` in:\n{stdout}");
    }
    assert!(stdout.contains("1 exercise(s), 1 trivial, 0 mixed, 1 reading, 1 unjudged"));
}

#[test]
fn verify_hands_on__refuses_to_record() {
    let tmp = tempfile::tempdir().unwrap();
    let book = tmp.path().join("book");
    Fx::book(&book);
    let out = Fx::verify(&book, &tmp.path().join("work"), &["--hands-on", "--record"]);
    assert!(!out.status.success());
}

/// The slow lane: the sample book, hands-on, with real cargo. Its first
/// exercise's answer is the reader's to write, so it must be a real exercise.
#[test]
#[ignore = "runs cargo on every hands-on step of the sample book; `make slow`"]
fn verify_hands_on__the_sample_books_exercise_is_real() {
    let tmp = tempfile::tempdir().unwrap();
    let book = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("books")
        .join("hello-playbook");
    let out = Fx::verify(&book, tmp.path(), &["--hands-on"]);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let row = stdout
        .lines()
        .find(|l| l.contains(" test-that-passes "))
        .expect("a row for test-that-passes");
    assert!(row.trim_start().starts_with("exercise"), "{row}");
    println!("{stdout}");
}

struct Fx;

impl Fx {
    fn book(dir: &Path) {
        let step = |id: &str, file: &str, op: &str, expect: &str, body: &str| {
            format!(
                "<!-- bower repo=\"m\" step=\"{id}\" file=\"{file}\"{op} expect=\"{expect}\" -->\n\n\
                 ```sh\n{body}\n```\n\n"
            )
        };
        let chapter = [
            "# Hands on\n\n".to_string(),
            step("setup", "check.sh", "", "test_fail", "exit 0"),
            step(
                "setup",
                "tests/run.sh",
                "",
                "test_fail",
                "test -f src/answer.txt",
            ),
            step("answer", "src/answer.txt", "", "pass", "42"),
            step("note", "notes.txt", "", "pass", "hi"),
            step("aside", "notes.txt", " op=\"replace\"", "none", "bye"),
        ]
        .concat();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("bower.toml"),
            "[book]\nepoch = 2026-09-01T00:00:00Z\n\n\
             [identity]\nname = \"T\"\nemail = \"t@example.invalid\"\n\n\
             [repos.m]\ncheck = \"sh check.sh\"\nverify = \"sh tests/run.sh\"\n\n\
             [repos.m.follow]\ngiven = [\"tests/\", \"check.sh\"]\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("src").join("SUMMARY.md"),
            "# Summary\n\n- [Hands on](ch01.md)\n",
        )
        .unwrap();
        std::fs::write(dir.join("src").join("ch01.md"), chapter).unwrap();
    }

    fn verify(book: &Path, work: &Path, extra: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_bower"))
            .arg("--book")
            .arg(book)
            .arg("verify")
            .arg("--work")
            .arg(work)
            .args(extra)
            .output()
            .expect("the bower binary must run")
    }
}
