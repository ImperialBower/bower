//! `bower-follow` against a real generated repository (EPIC-14 1d).
//!
//! The sample book is replayed once per run with `bower`'s own replay — the
//! code `bower build` runs — and every test clones it fresh, through
//! `bower-follow start <url>`, so the repo under test has packed refs as a
//! reader's clone does. The binary under test is the installed one.

#![allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use bower::config::BookConfig;
use bower::loader::BookLoader;
use bower::materialize::Materialize;
use bower::replay::Replayer;
use bower_core::prelude::{BookPlan, Line, RepoPlan};
use bower_follow::{Git as _, ShellGit};

/// Decision 3: the tree at a step's tag is the tree `bower verify` judged —
/// the scaffolding plus the step's tree — so "your tree is canonical and still
/// fails" can only mean the toolchain differs. The last main step's commit
/// also carries the generated index files, and nothing else.
#[test]
fn follow__canonical_tree_equals_the_verified_tree() {
    let (config, book, plan) = Fx::sample_plan();
    let scaffolding = Replayer::scaffolding(&config, &book, &plan.repo.0).unwrap();
    let git = ShellGit::at(Fx::book_repo());
    let last_main = plan
        .steps
        .iter()
        .rev()
        .find(|s| s.line == Line::Main)
        .unwrap();
    for step in &plan.steps {
        let mut verified = scaffolding.clone();
        verified.extend(Materialize::blobs_of(&step.tree));
        let mut tagged = git.tree(&step.tag()).unwrap();
        if step.id == last_main.id {
            for generated in ["STEPS.md", ".bower/steps", "PULLS.md"] {
                tagged.remove(generated);
            }
        }
        assert!(
            tagged == verified,
            "{}: the tag's tree is not the verified tree",
            step.tag()
        );
    }
}

/// Walk the whole main line with `next`: every landing is the book's tree.
#[test]
fn follow__next_walks_the_main_line_landing_on_each_steps_tree() {
    let (_config, _book, plan) = Fx::sample_plan();
    let main: Vec<String> = plan
        .steps
        .iter()
        .filter(|s| s.line == Line::Main)
        .map(bower_core::prelude::PlannedStep::tag)
        .collect();
    let (_tmp, repo) = Fx::clone_at(None);
    for tag in &main[1..] {
        // `--reveal`: chapter 9's last exercise keeps its answer hidden.
        let text = Fx::ok(&Fx::follow(&repo, &["next", "--no-check", "--reveal"]));
        assert!(text.contains(&format!("· {tag} ·")), "{text}");
        assert_eq!(
            Fx::ok(&Fx::follow(&repo, &["diff"])),
            format!("your tree matches {tag}\n")
        );
    }
    let out = Fx::follow(&repo, &["next"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("the book's last step"));
}

#[test]
fn follow__next_refuses_to_overwrite_a_reader_change() {
    let (_tmp, repo) = Fx::clone_at(Some("greet-test"));
    let lib = repo.join("src").join("lib.rs");
    std::fs::write(&lib, "// my own greet\n").unwrap();
    let out = Fx::follow(&repo, &["next", "--no-check"]);
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("pass --force") && err.contains("  src/lib.rs"),
        "{err}"
    );
    assert_eq!(std::fs::read_to_string(&lib).unwrap(), "// my own greet\n");

    let text = Fx::ok(&Fx::follow(&repo, &["next", "--no-check", "--force"]));
    assert!(
        text.contains("overwrote your changes to:\n  src/lib.rs\n"),
        "{text}"
    );
    assert_eq!(
        Fx::ok(&Fx::follow(&repo, &["diff"])),
        "your tree matches step-011-test-that-fails\n"
    );
}

/// Exit criterion 3, without a compiler: from the exercise, `--hands-on`
/// writes nothing — the answer is all the reader's — and attempts it.
#[test]
fn follow__hands_on_from_the_exercise_writes_nothing() {
    let (_tmp, repo) = Fx::clone_at(Some("test-that-fails"));
    let text = Fx::ok(&Fx::follow(&repo, &["next", "--hands-on", "--no-check"]));
    assert!(
        text.contains("given:   nothing\nyours:   src/lib.rs\n"),
        "{text}"
    );
    assert!(
        text.contains("mode      hands-on, writing test-that-passes"),
        "{text}"
    );
    assert_eq!(
        Fx::git(&repo, &["status", "--porcelain"]),
        "",
        "nothing was written"
    );
}

/// An answer the book keeps hidden is neither printed nor written without
/// `--reveal` (Decision 8).
#[test]
fn follow__hidden_solution_needs_reveal() {
    let (_tmp, repo) = Fx::clone_at(Some("yell"));
    let out = Fx::follow(&repo, &["next", "--no-check"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("keeps hidden"));
    assert!(out.stdout.is_empty(), "no diff of the answer");
    assert_eq!(Fx::git(&repo, &["status", "--porcelain"]), "");
}

/// The slow lane: the whole exercise loop with the book's real `cargo`.
/// Exit criteria 1 and 3.
#[test]
#[ignore = "runs cargo on the sample book; `make slow`"]
fn follow__the_exercise_loop_with_real_cargo() {
    let (_tmp, repo) = Fx::clone_at(Some("test-that-fails"));
    let out = Fx::follow(&repo, &["check"]);
    assert_eq!(out.status.code(), Some(1), "the exercise is open");
    assert!(String::from_utf8_lossy(&out.stdout).contains("step-012-test-that-passes claims pass"));

    let text = Fx::ok(&Fx::follow(&repo, &["next", "--hands-on"]));
    assert!(text.contains("yours:   src/lib.rs"), "{text}");
    assert_eq!(Fx::follow(&repo, &["check"]).status.code(), Some(1));

    // The reader writes the answer (here: the book's own `greet`).
    let answer = Fx::git(&repo, &["show", "step-012-test-that-passes:src/lib.rs"]);
    std::fs::write(repo.join("src").join("lib.rs"), format!("{answer}\n")).unwrap();
    assert_eq!(Fx::follow(&repo, &["check"]).status.code(), Some(0));
    let text = Fx::ok(&Fx::follow(&repo, &["next"]));
    assert!(
        text.starts_with("accepted: your tree upholds step-012-test-that-passes"),
        "{text}"
    );
    assert!(Fx::ok(&Fx::follow(&repo, &["where"])).contains("step-012-test-that-passes"));
}

/// EPIC-09 lines (Decision 11): `next` walks the branch's own steps and
/// stops at its head; it never wanders back onto main.
#[test]
fn follow__next_stops_at_a_branch_head() {
    let (_tmp, repo) = Fx::clone_at(Some("greet-many"));
    let text = Fx::ok(&Fx::follow(&repo, &["where"]));
    assert!(text.contains("line      feat/greet-many"), "{text}");
    assert!(
        !text.starts_with("warning"),
        "a branch tag is not stale: {text}"
    );
    let text = Fx::ok(&Fx::follow(&repo, &["next", "--no-check"]));
    assert!(text.contains("step-023-greet-many-test"), "{text}");
    let out = Fx::follow(&repo, &["next", "--no-check"]);
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("the head of branch `feat/greet-many`"),
        "{err}"
    );
}

/// Decision 9: the state file lives in `.git`; lose it, and `HEAD`'s tree
/// says where the reader is.
#[test]
fn follow__a_lost_state_file_is_recovered_from_head() {
    let (_tmp, repo) = Fx::clone_at(Some("test-that-fails"));
    std::fs::remove_file(repo.join(".git").join("bower-follow")).unwrap();
    let text = Fx::ok(&Fx::follow(&repo, &["where"]));
    assert!(
        text.starts_with("note: the state file was gone; HEAD is step-011-test-that-fails"),
        "{text}"
    );
    assert!(repo.join(".git").join("bower-follow").exists());
}

/// Decision 12: a tag the clone holds that is not on its main is stale.
#[test]
fn follow__stale_tags_are_detected_not_fetched() {
    let (_tmp, repo) = Fx::clone_at(Some("test-that-fails"));
    // As a rebuilt-and-fetched book leaves it: main moved, the tag did not.
    // Re-tagging a commit off main stands in for the rebuild.
    let orphan = Fx::git(
        &repo,
        &[
            "commit-tree",
            "-m",
            "old build",
            "step-011-test-that-fails^{tree}",
        ],
    );
    Fx::git(&repo, &["tag", "-f", "step-011-test-that-fails", &orphan]);
    let text = Fx::ok(&Fx::follow(&repo, &["where"]));
    assert!(text.contains("git fetch --tags --force"), "{text}");
}

/// Open question 3's lean: a fork's CI names its step and needs no `start`.
#[test]
fn follow__check_at_runs_without_start() {
    let tmp = tempfile::tempdir().unwrap();
    let book = tmp.path().join("book");
    let built = tmp.path().join("built");
    Fx::matrix_book(&book);
    Fx::replay(&book, &built);
    Fx::git(
        tmp.path(),
        &["clone", "--quiet", built.to_str().unwrap(), "m"],
    );
    let repo = tmp.path().join("m");
    assert_eq!(
        Fx::follow(&repo, &["check", "--at", "pass-holds"])
            .status
            .code(),
        Some(0)
    );
}

/// EPIC-14 2d: a book whose commands are shell scripts its own steps write,
/// so every row of the § 6 matrix reaches `check` with no compiler. Each
/// `next` runs `check` and exits with its code.
#[test]
fn follow__check_drives_every_row_of_the_matrix() {
    let tmp = tempfile::tempdir().unwrap();
    let book = tmp.path().join("book");
    let built = tmp.path().join("built");
    Fx::matrix_book(&book);
    Fx::replay(&book, &built);
    let url = built.to_str().unwrap();
    Fx::ok(&Fx::follow(tmp.path(), &["start", url, "m"]));
    let repo = tmp.path().join("m");

    let first = Fx::follow(&repo, &["check"]);
    let mut seen = vec![(first.status.code(), Fx::verdict_word(&first))];
    loop {
        let out = Fx::follow(&repo, &["next"]);
        if out.status.code() == Some(2) {
            assert!(String::from_utf8_lossy(&out.stderr).contains("last step"));
            break;
        }
        seen.push((out.status.code(), Fx::verdict_word(&out)));
    }
    assert_eq!(
        seen,
        [
            (Some(0), "ok"),      // pass, and it passes
            (Some(1), "not yet"), // pass, but its tests fail
            (Some(0), "ok"),      // test_fail, and they fail
            (Some(0), "ok"),      // compile_fail, and it does not compile
            (Some(1), "not yet"), // test_fail, but it does not compile
            (Some(1), "not yet"), // compile_fail, but it compiles
            (Some(0), "nothing"), // none: nothing runs
            (Some(1), "not yet"), // test_fail, but the tests pass
        ]
    );
}

#[test]
fn follow__starts_in_a_fresh_clone_and_says_where() {
    let (_tmp, repo) = Fx::clone_at(Some("test-that-fails"));
    assert_eq!(Fx::git(&repo, &["branch", "--show-current"]), "follow");
    assert_eq!(
        Fx::git(&repo, &["rev-parse", "HEAD"]),
        Fx::git(&repo, &["rev-parse", "step-011-test-that-fails^{commit}"])
    );

    let out = Fx::follow(&repo, &["where"]);
    let text = Fx::ok(&out);
    assert!(
        text.starts_with("step 11 of "),
        "the main line counts from 1: {text}"
    );
    assert!(text.contains("step-011-test-that-fails · ch04-tests-and-failing-on-purpose"));
    assert!(text.contains("expect    test_fail"));
    assert!(text.contains("/ch04-tests-and-failing-on-purpose.html#step-test-that-fails"));
    assert!(text.contains("exercise  Make the test pass (the answer is step test-that-passes)"));
}

#[test]
fn follow__starts_at_the_first_step_by_default() {
    let (_tmp, repo) = Fx::clone_at(None);
    let text = Fx::ok(&Fx::follow(&repo, &["where"]));
    assert!(text.starts_with("step 1 of "), "{text}");
    assert!(text.contains("step-001-cargo-init"), "{text}");
}

#[test]
fn follow__diff_is_empty_on_the_canonical_tree_and_shows_an_edit() {
    let (_tmp, repo) = Fx::clone_at(Some("test-that-fails"));
    assert_eq!(
        Fx::ok(&Fx::follow(&repo, &["diff"])),
        "your tree matches step-011-test-that-fails\n"
    );

    let lib = repo.join("src").join("lib.rs");
    let text = std::fs::read_to_string(&lib).unwrap();
    std::fs::write(&lib, format!("{text}\n// mine\n")).unwrap();
    std::fs::write(repo.join("NOTES.md"), "scratch").unwrap();

    let diff = Fx::ok(&Fx::follow(&repo, &["diff"]));
    assert!(diff.contains("+// mine"), "{diff}");
    assert!(
        diff.contains("+++ b/NOTES.md"),
        "a new file is in the diff: {diff}"
    );

    let stat = Fx::ok(&Fx::follow(&repo, &["diff", "--stat"]));
    assert!(stat.contains("src/lib.rs | 2 ++"), "{stat}");
}

#[test]
fn follow__start_refuses_a_dirty_tree() {
    let (_tmp, repo) = Fx::clone_at(None);
    std::fs::write(repo.join("Cargo.toml"), "edited").unwrap();
    let out = Fx::follow(&repo, &["start", "--restart", "--from", "12"]);
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("the working tree has changes"), "{err}");
    assert!(err.contains("  Cargo.toml"), "{err}");
    assert_eq!(
        std::fs::read_to_string(repo.join("Cargo.toml")).unwrap(),
        "edited",
        "a refusal writes nothing"
    );
}

#[test]
fn follow__start_twice_needs_restart() {
    let (_tmp, repo) = Fx::clone_at(None);
    let out = Fx::follow(&repo, &["start", "--from", "12"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("--restart"));

    let text = Fx::ok(&Fx::follow(&repo, &["start", "--restart", "--from", "12"]));
    assert!(text.contains("step-012-test-that-passes"), "{text}");
    assert_eq!(
        Fx::git(&repo, &["rev-parse", "HEAD"]),
        Fx::git(&repo, &["rev-parse", "step-012-test-that-passes^{commit}"])
    );
}

#[test]
fn follow__refuses_a_repo_not_generated_by_bower() {
    let tmp = tempfile::tempdir().unwrap();
    Fx::git(tmp.path(), &["init", "--quiet", "--initial-branch=main"]);
    let out = Fx::follow(tmp.path(), &["start"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("was not generated by bower"));
}

#[test]
fn follow__where_before_start_says_so() {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("hp");
    Fx::git(
        tmp.path(),
        &["clone", "--quiet", Fx::book_repo().to_str().unwrap(), "hp"],
    );
    let out = Fx::follow(&repo, &["where"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("bower-follow start"));
}

struct Fx;

impl Fx {
    fn sample_book() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("books")
            .join("hello-playbook")
    }

    /// A book's config and its first repo's plan.
    fn plan_of(book: &Path) -> (BookConfig, RepoPlan) {
        let config = BookConfig::load(book).unwrap();
        let source = BookLoader::new(book).load().unwrap();
        let plan = BookPlan::resolve(&source, &config.catalog()).unwrap();
        (config, plan.repos.into_iter().next().unwrap())
    }

    fn sample_plan() -> (BookConfig, PathBuf, RepoPlan) {
        let book = Self::sample_book();
        let (config, plan) = Self::plan_of(&book);
        (config, book, plan)
    }

    /// Replay `book`'s first repo into `out`, as `bower build` does.
    fn replay(book: &Path, out: &Path) {
        let (config, plan) = Self::plan_of(book);
        Replayer {
            config: &config,
            book_root: book,
            out_dir: out,
        }
        .run(&plan)
        .unwrap();
    }

    /// The sample book, replayed once per test run.
    fn book_repo() -> &'static Path {
        static REPO: OnceLock<PathBuf> = OnceLock::new();
        REPO.get_or_init(|| {
            let out = std::env::temp_dir().join("bower-follow-hello-playbook");
            let _ = std::fs::remove_dir_all(&out);
            Self::replay(&Self::sample_book(), &out);
            out
        })
    }

    /// A book whose `check` and `verify` are scripts its steps rewrite.
    fn matrix_book(dir: &Path) {
        let step = |id: &str, file: &str, op: &str, expect: &str, body: &str| {
            format!(
                "<!-- bower repo=\"m\" step=\"{id}\" file=\"{file}\"{op} expect=\"{expect}\" -->\n\n\
                 ```sh\n{body}\n```\n\n"
            )
        };
        let replace = " op=\"replace\"";
        let chapter = [
            "# Matrix\n\n".to_string(),
            step("pass-holds", "check.sh", "", "pass", "exit 0"),
            step("pass-holds", "verify.sh", "", "pass", "exit 0"),
            step("pass-breaks", "verify.sh", replace, "pass", "exit 1"),
            step("test-fail-holds", "note.txt", "", "test_fail", "3"),
            step(
                "compile-fail-holds",
                "check.sh",
                replace,
                "compile_fail",
                "exit 1",
            ),
            step(
                "test-fail-uncompiled",
                "note.txt",
                replace,
                "test_fail",
                "5",
            ),
            step(
                "compile-fail-compiles",
                "check.sh",
                replace,
                "compile_fail",
                "exit 0",
            ),
            step("none", "note.txt", replace, "none", "7"),
            step(
                "test-fail-passes",
                "verify.sh",
                replace,
                "test_fail",
                "exit 0",
            ),
        ]
        .concat();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("bower.toml"),
            "[book]\nepoch = 2026-09-01T00:00:00Z\n\n\
             [identity]\nname = \"T\"\nemail = \"t@example.invalid\"\n\n\
             [repos.m]\ncheck = \"sh check.sh\"\nverify = \"sh verify.sh\"\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("src").join("SUMMARY.md"),
            "# Summary\n\n- [Matrix](ch01.md)\n",
        )
        .unwrap();
        std::fs::write(dir.join("src").join("ch01.md"), chapter).unwrap();
    }

    /// The first word of `check`'s verdict line.
    fn verdict_word(out: &Output) -> &'static str {
        let text = String::from_utf8_lossy(&out.stdout);
        if text.contains("ok: ") {
            "ok"
        } else if text.contains("not yet: ") {
            "not yet"
        } else if text.contains("nothing to check") {
            "nothing"
        } else {
            panic!(
                "no verdict in:\n{text}\n{}",
                String::from_utf8_lossy(&out.stderr)
            )
        }
    }

    /// A fresh clone of the sample book, started with `bower-follow start <url>`.
    fn clone_at(from: Option<&str>) -> (tempfile::TempDir, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let url = Self::book_repo().to_str().unwrap().to_string();
        let mut args = vec!["start", url.as_str(), "hp"];
        if let Some(step) = from {
            args.extend(["--from", step]);
        }
        let text = Self::ok(&Self::follow(tmp.path(), &args));
        assert!(text.starts_with("cloned into hp\n"), "{text}");
        let repo = tmp.path().join("hp");
        (tmp, repo)
    }

    fn follow(dir: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_bower-follow"))
            .args(args)
            .current_dir(dir)
            .output()
            .expect("bower-follow must run")
    }

    fn ok(out: &Output) -> String {
        assert!(
            out.status.success(),
            "bower-follow failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// Pins an identity: a CI runner has no global `user.name`, and a test
    /// that writes a commit (`commit-tree`) must not depend on the machine's.
    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .env("GIT_AUTHOR_NAME", "bower-follow tests")
            .env("GIT_AUTHOR_EMAIL", "tests@bower.invalid")
            .env("GIT_COMMITTER_NAME", "bower-follow tests")
            .env("GIT_COMMITTER_EMAIL", "tests@bower.invalid")
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }
}
