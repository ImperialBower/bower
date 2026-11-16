//! The sample book, `books/hello-playbook/`, planned and checked.
//!
//! The chapters are real files on disk, pulled in by `fixtures::Fixture::hello_playbook()`
//! at compile time. If a chapter's directives drift, this test fails.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use bower_testkit::prelude::*;

const REPO: &str = "hello-playbook";

use bower_testkit::fixtures::{HELLO_PLAYBOOK_FINAL_PATHS, HELLO_PLAYBOOK_TAGS};

#[test]
fn plans_cleanly_with_the_expected_tags() {
    let p = Fx::book_plan();
    assert_eq!(Fx::tags(&p), HELLO_PLAYBOOK_TAGS);
}

#[test]
fn records_the_two_deliberate_failures() {
    let p = Fx::book_plan();
    let repo = p.repo(REPO).expect("repo present");
    let expect_of = |id: &str| {
        repo.steps
            .iter()
            .find(|s| s.id.0 == id)
            .unwrap_or_else(|| panic!("no step `{id}`"))
            .expect
    };

    assert_eq!(expect_of("test-that-fails"), Expect::TestFail);
    assert_eq!(expect_of("wont-compile"), Expect::CompileFail);
    assert_eq!(expect_of("test-that-passes"), Expect::Pass);
    assert_eq!(expect_of("scratch-fixed"), Expect::Pass);
}

#[test]
fn records_what_the_compiler_says_at_both_failures() {
    let p = Fx::book_plan();
    let repo = p.repo(REPO).expect("repo present");
    let outputs_of = |id: &str| {
        repo.steps
            .iter()
            .find(|s| s.id.0 == id)
            .unwrap_or_else(|| panic!("no step `{id}`"))
            .outputs
            .clone()
    };

    let red = outputs_of("test-that-fails");
    assert_eq!(red.len(), 1);
    assert_eq!(red[0].capture, Capture::Verify);
    // The sample book's one `[...]` trim: it quotes the failure, not the run.
    assert_eq!(red[0].lines.first().map(String::as_str), Some(ELISION));
    assert_eq!(red[0].lines.last().map(String::as_str), Some(ELISION));
    assert!(
        red[0].lines.iter().any(|l| {
            l == "thread 'tests::greet_ignores_stray_whitespace' panicked at src/lib.rs:20:9:"
        }),
        "{:#?}",
        red[0].lines
    );

    let broken = outputs_of("wont-compile");
    assert_eq!(broken[0].capture, Capture::Check);
    assert_eq!(broken[0].lines[0], "error[E0308]: mismatched types");
    assert_eq!(Recorded::error_codes(&broken[0].lines), vec!["E0308"]);
}

#[test]
fn final_tree_holds_exactly_the_expected_files() {
    let tree = Fx::final_tree();
    let paths: Vec<&str> = tree.paths().collect();
    assert_eq!(paths, HELLO_PLAYBOOK_FINAL_PATHS);
}

#[test]
fn no_region_marker_survives_into_any_tree() {
    let p = Fx::book_plan();
    for step in &p.repo(REPO).expect("repo present").steps {
        for path in step.tree.paths() {
            let Some(text) = step.tree.text(path) else {
                continue;
            };
            assert!(
                !text.contains("bower:"),
                "{} still carries a marker at {}",
                path,
                step.tag()
            );
        }
    }
}

#[test]
fn cargo_toml_and_lib_rs_match_their_goldens() {
    let tree = Fx::final_tree();

    assert_eq!(
        tree.text("Cargo.toml").expect("Cargo.toml exists"),
        concat!(
            "[package]\n",
            "name = \"hello-playbook\"\n",
            "version = \"0.1.0\"\n",
            "edition = \"2021\"\n",
            "rust-version = \"1.95\"\n",
            "license = \"MIT OR Apache-2.0 OR GPL-3.0-or-later\"\n",
            "\n",
            "[dependencies]\n",
            "\n",
            "[lints.rust]\n",
            "unsafe_code = \"forbid\"\n",
            "\n",
            "[lints.clippy]\n",
            "pedantic = { level = \"warn\", priority = -1 }\n",
            "unwrap_used = \"warn\"\n",
            "expect_used = \"warn\"\n",
            // Chapter 8: the same `Session`, compiled to wasm.
            "\n",
            "[lib]\n",
            "crate-type = [\"rlib\", \"cdylib\"]\n",
            "\n",
            "[features]\n",
            "wasm = [\"dep:wasm-bindgen\", \"dep:console_error_panic_hook\"]\n",
            "\n",
            "[dependencies.wasm-bindgen]\n",
            "version = \"0.2\"\n",
            "optional = true\n",
            "\n",
            "[dependencies.console_error_panic_hook]\n",
            "version = \"0.1\"\n",
            "optional = true\n",
        )
    );

    let lib = tree.text("src/lib.rs").expect("src/lib.rs exists");
    assert!(lib.starts_with(concat!(
        "//! A greeting, and nothing else.\n\n",
        "mod session;\npub use session::Session;\n\n",
        "/// Build a greeting"
    )));
    assert!(lib.contains("format!(\"Hello, {}!\", name.trim())"));
    assert!(lib.contains("fn greet_ignores_stray_whitespace()"));
    assert!(!lib.contains("pub mod scratch;"));
    assert!(
        !lib.contains("\n\n\n"),
        "two blank lines in a row — `cargo fmt --check` would reject this:\n{lib}"
    );
}

#[test]
fn makefile_ends_with_the_full_gate() {
    let tree = Fx::final_tree();
    let mk = tree.text("Makefile").expect("Makefile exists");
    assert!(mk.contains("GATE := build fmt lint test audit"));
    assert!(mk.contains("audit:\n\t./bin/security-scan"));
    assert!(mk.contains(".DEFAULT_GOAL := ayce"));
}

#[test]
fn planning_twice_is_byte_identical() {
    assert_eq!(Fx::book_plan(), Fx::book_plan());
}

#[test]
fn plans_the_branches_the_chapter_declares() {
    let p = Fx::book_plan();
    let repo = p.repo(REPO).expect("repo present");
    let names: Vec<&str> = repo.branches.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(names, ["try/shout", "feat/greet-many"]);

    let shout = &repo.branches[0];
    assert_eq!(
        (shout.forked_from, shout.head, shout.merged_at),
        (20, 21, None)
    );
    assert_eq!(shout.pr.as_ref().map(|pr| pr.state), Some(PrState::Open));

    let many = &repo.branches[1];
    assert_eq!(
        (many.forked_from, many.head, many.merged_at),
        (20, 23, Some(25))
    );
    // A PR on the merged branch too, so a push opens one on a stepping stone
    // (EPIC-09 Decision 20) and the live run can see it merged.
    let many_pr = many.pr.as_ref().expect("feat/greet-many declares a PR");
    assert_eq!(many_pr.title, "Greet many names at once");
    assert_eq!(many_pr.state, PrState::Merged);

    let step = |id: &str| repo.steps.iter().find(|s| s.id.0 == id).unwrap();
    assert_eq!(step("shout").expect, Expect::TestFail);
    let merge = step("merge-greet-many");
    assert_eq!(merge.parents, vec![24, 23]);
    let lib = merge.tree.text("src/lib.rs").unwrap();
    assert!(lib.contains("pub fn greet_all"), "{lib}");
    assert!(
        !lib.contains("HELLO"),
        "the experiment never reaches main: {lib}"
    );
    assert!(
        merge.tree.text("CHANGELOG.md").is_some(),
        "main's own step survives the merge"
    );
}

struct Fx;

impl Fx {
    fn book_plan() -> BookPlan {
        let f = fixtures::Fixture::hello_playbook();
        match BookPlan::resolve(&f.book, &f.catalog) {
            Ok(p) => p,
            Err(errs) => panic!("the sample book must plan cleanly:\n{errs}"),
        }
    }

    fn tags(p: &BookPlan) -> Vec<String> {
        p.repo(REPO)
            .expect("the sample book targets `hello-playbook`")
            .steps
            .iter()
            .map(PlannedStep::tag)
            .collect()
    }

    fn final_tree() -> TreeState {
        let p = Self::book_plan();
        let repo = p.repo(REPO).expect("repo present");
        repo.steps.last().expect("the book has steps").tree.clone()
    }
}
