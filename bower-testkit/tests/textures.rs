//! `normalize` against real output: every texture reduces to the lines a
//! reader of the book should see, and nothing that varies by machine or run.

#![allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]

use bower_testkit::prelude::*;
use bower_testkit::textures::{self, Textures};

#[test]
fn texture__e0004_keeps_the_spans_and_notes() {
    assert_eq!(
        Recorded::normalize(textures::E0004, &Textures::scrub()),
        Fx::v(&[
            "error[E0004]: non-exhaustive patterns: `'\\0'..='@'`, `'B'..='J'`, `'L'..='`'` and 3 more not covered",
            "  --> src/lib.rs:8:15",
            "   |",
            " 8 |         match c {",
            "   |               ^ patterns `'\\0'..='@'`, `'B'..='J'`, `'L'..='`'` and 3 more not covered",
            "   |",
            "   = note: the matched value is of type `char`",
            "help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern as shown, or multiple match arms",
            "   |",
            "10 ~             'K' | 'k' => Rank::KING,",
            "11 ~             _ => todo!(),",
            "   |",
            "",
            "For more information about this error, try `rustc --explain E0004`.",
            "error: could not compile `rank` (lib) due to 1 previous error",
        ])
    );
}

#[test]
fn texture__colour_and_crlf_change_nothing() {
    let plain = Recorded::normalize(textures::E0004, &Textures::scrub());
    assert_eq!(
        Recorded::normalize(textures::E0004_ANSI, &Textures::scrub()),
        plain
    );
    assert_eq!(
        Recorded::normalize(&textures::Textures::e0004_crlf(), &Textures::scrub()),
        plain
    );
}

#[test]
fn texture__the_test_panic_loses_its_thread_id_clock_and_paths() {
    let lines = Recorded::normalize(textures::TEST_PANIC, &Textures::scrub());
    assert_eq!(lines[0], "running 2 tests");
    assert!(
        lines.contains(
            &"thread 'tests::greet_ignores_stray_whitespace' panicked at src/lib.rs:20:9:"
                .to_string()
        ),
        "{lines:#?}"
    );
    assert!(
        lines.contains(
            &"test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out"
                .to_string()
        ),
        "{lines:#?}"
    );
    assert_eq!(
        lines.last().unwrap(),
        "error: test failed, to rerun pass `--lib`"
    );
    assert!(
        !lines.iter().any(|l| l.contains(textures::SCRATCH)),
        "{lines:#?}"
    );
    assert!(
        !lines
            .iter()
            .any(|l| l.contains("Compiling") || l.contains("Running")),
        "{lines:#?}"
    );
}

#[test]
fn texture__a_warning_only_check_keeps_the_warning() {
    let lines = Recorded::normalize(textures::WARNING_ONLY, &Textures::scrub());
    assert_eq!(
        lines[0],
        "warning: method `hello__world` should have a snake case name"
    );
    assert_eq!(
        lines.last().unwrap(),
        "warning: `rust4failures` (lib) generated 1 warning"
    );
}

#[test]
fn texture__the_manifest_error_names_a_relative_path() {
    assert_eq!(
        Recorded::normalize(textures::MANIFEST_ERROR, &Textures::scrub())[0],
        "error: failed to parse manifest at `Cargo.toml`"
    );
}

#[test]
fn texture__two_runs_of_one_suite_normalize_alike() {
    assert_eq!(
        Recorded::normalize(textures::TIMED_PASS_SHUFFLED, &Textures::scrub()),
        Recorded::normalize(textures::TIMED_PASS, &Textures::scrub())
    );
}

#[test]
fn texture__error_codes_come_from_the_headline() {
    assert_eq!(
        Recorded::error_codes(&Recorded::normalize(textures::E0004, &Textures::scrub())),
        vec!["E0004"]
    );
    assert_eq!(
        Recorded::error_codes(&Recorded::normalize(textures::E0308, &Textures::scrub())),
        vec!["E0308"]
    );
    assert!(
        Recorded::error_codes(&Recorded::normalize(
            textures::TEST_PANIC,
            &Textures::scrub()
        ))
        .is_empty()
    );
}

#[test]
fn part_split__cuts_a_create_fence_into_a_part_group() {
    let book = BookSource::from_chapters(vec![Chapter::new(
        "c.md",
        "<!-- bower repo=\"gen\" file=\"f0.rs\" op=\"create\" -->\n```rust\na\nb\nc\n```\n",
    )]);
    let cut = PartSplit::cut(&book, &[1, 5]);
    let text = &cut.chapters[0].text;
    assert!(text.contains("part=\"p0\""), "{text}");
    assert!(
        text.contains("<!-- bower part=\"p1\" -->\n```rust,ignore\nb\n"),
        "{text}"
    );
    assert!(
        text.contains("<!-- bower part=\"p2\" -->\n```rust\nc\n"),
        "{text}"
    );
    let catalog = RepoCatalog::from_names(&["gen"]);
    let p = BookPlan::resolve(&cut, &catalog).unwrap();
    assert_eq!(p.repos[0].steps[0].displays.len(), 3);
    assert_eq!(p.repos[0].steps[0].tree.text("f0.rs"), Some("a\nb\nc\n"));
}

#[test]
fn part_split__unlined_drops_only_chapter_line_numbers() {
    assert_eq!(
        PartSplit::unlined("001 s anchor=ch/a.md:12 files=a.rs\n    output check at=b.md:3\n"),
        "001 s anchor=ch/a.md files=a.rs\n    output check at=b.md\n"
    );
}

struct Fx;

impl Fx {
    fn v(lines: &[&str]) -> Vec<String> {
        lines.iter().map(ToString::to_string).collect()
    }
}
