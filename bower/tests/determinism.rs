//! The headline requirement (spec § 5.1): an unchanged book replays to
//! byte-identical SHAs, every time.
//!
//! These tests drive the **installed binary**, not the crate's internals. That
//! is deliberate: the artifact a reader runs is the artifact under test, and it
//! keeps the CLI's own argument handling inside the guarantee.

#![allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use bower_testkit::fixtures::{HELLO_PLAYBOOK_FINAL_PATHS, HELLO_PLAYBOOK_TAGS};

/// Recording an output rewrites a fence, which moves every later line of its
/// chapter. Commits name steps by id, never by line, so no SHA may move
/// (EPIC-11 Decision 9, exit criterion 5). No compiler needed: any new fence
/// body proves it.
#[test]
fn replay__recording_an_output_moves_no_sha() {
    let book = Fx::scratch("sha-book");
    Fx::copy_dir(&Fx::book_root(), &book);
    let before = Fx::build_from(&book, &Fx::scratch("sha-before"));

    let chapter = book
        .join("src")
        .join("ch04-tests-and-failing-on-purpose.md");
    let text = std::fs::read_to_string(&chapter).unwrap();
    let line = text
        .lines()
        .position(|l| l.contains("output=\"check\""))
        .unwrap()
        + 1;
    let longer: Vec<String> = ["a", "longer", "recording", "moves", "every later line"]
        .iter()
        .map(ToString::to_string)
        .collect();
    std::fs::write(
        &chapter,
        bower_core::prelude::Recorded::rewrite(&text, line, &longer),
    )
    .unwrap();

    let after = Fx::build_from(&book, &Fx::scratch("sha-after"));
    assert_eq!(before, after, "a fence body is not part of any commit");
}

#[test]
fn hello_playbook_is_byte_identical_across_runs() {
    let a = Fx::scratch("run-a");
    let b = Fx::scratch("run-b");

    let head_a = Fx::build(&a);
    let head_b = Fx::build(&b);

    assert_eq!(head_a, head_b, "two replays of one book must agree");
}

#[test]
fn starts_from_empty_even_over_a_dirty_directory() {
    let dir = Fx::scratch("dirty");
    let clean_head = Fx::build(&dir);

    // Junk a merging implementation would carry forward.
    std::fs::write(dir.join("STOWAWAY.md"), "should not survive").unwrap();
    std::fs::write(dir.join("Cargo.toml"), "garbage").unwrap();

    let second_head = Fx::build(&dir);

    assert_eq!(
        second_head, clean_head,
        "replay must not inherit the old tree"
    );
    assert!(
        !dir.join("STOWAWAY.md").exists(),
        "a replay that leaves strays behind is not a replay from empty"
    );
}

#[test]
fn tags_match_the_planned_tags() {
    let dir = Fx::scratch("tags");
    Fx::build(&dir);
    let found = Fx::tags(&dir);

    for tag in HELLO_PLAYBOOK_TAGS {
        assert!(found.contains(*tag), "missing tag {tag}");
    }
    // Thirty step tags plus one `<chapter>-end` tag per chapter with a
    // main step.
    assert_eq!(
        found.len(),
        HELLO_PLAYBOOK_TAGS.len() + 9,
        "unexpected tag set: {found:?}"
    );
}

#[test]
fn final_worktree_is_the_kernels_tree_plus_scaffolding_and_steps_md() {
    let dir = Fx::scratch("worktree");
    Fx::build(&dir);

    let mut expected: BTreeSet<String> = HELLO_PLAYBOOK_FINAL_PATHS
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    // Two things the repository has that the kernel's tree does not: the
    // generated index back into the book, and the scaffolding the template
    // contributes at step 0 and every step thereafter.
    expected.insert("STEPS.md".to_string());
    expected.insert(".bower/steps".to_string());
    expected.insert("PULLS.md".to_string());
    for scaffold in [
        ".gitignore",
        "CODE_OF_CONDUCT.md",
        "CONTRIBUTING.md",
        "LICENSE-APACHE",
        "LICENSE-GPLv3",
        "LICENSE-MIT",
        "README.md",
        "SECURITY.md",
    ] {
        expected.insert(scaffold.to_string());
    }

    assert_eq!(Fx::worktree_files(&dir), expected);
}

#[test]
fn replay__final_tree_carries_the_manifest() {
    let dir = Fx::scratch("manifest");
    Fx::build(&dir);

    let text = std::fs::read_to_string(dir.join(".bower/steps")).unwrap();
    let m = bower_core::follow::Manifest::parse(&text).unwrap();
    assert_eq!(m.header.book, "hello-playbook");
    assert_eq!(m.header.check, "cargo check");
    assert!(m.header.scaffolding, "the sample book has a template");
    // Every step tag the repo carries is a manifest row, in order.
    let tags: Vec<&str> = m.steps.iter().map(|s| s.tag.as_str()).collect();
    for tag in HELLO_PLAYBOOK_TAGS
        .iter()
        .filter(|t| t.starts_with("step-"))
    {
        assert!(tags.contains(tag), "{tag} missing from the manifest");
    }
    let fails = m.find("test-that-fails").unwrap();
    assert_eq!(fails.exercise.as_ref().unwrap().answer, "test-that-passes");
}

#[test]
fn steps_md_indexes_every_step_back_into_the_book() {
    let dir = Fx::scratch("steps-md");
    Fx::build(&dir);

    let steps_md = std::fs::read_to_string(dir.join("STEPS.md")).unwrap();
    for tag in HELLO_PLAYBOOK_TAGS {
        assert!(steps_md.contains(tag), "STEPS.md omits {tag}");
    }
    assert!(steps_md.contains("#step-test-that-fails"));
    assert!(steps_md.contains("test_fail"));
}

#[test]
fn the_scaffolding_survives_every_step() {
    // The template is applied as step 0 and must persist. Each step's tree
    // *replaces* the tree, so a step built from the kernel's paths alone
    // silently deletes the licences, the README, and the .gitignore that the
    // scaffolding commit had just added.
    let dir = Fx::scratch("scaffolding");
    Fx::build(&dir);

    let files = Fx::worktree_files(&dir);
    for expected in [
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "LICENSE-GPLv3",
        "README.md",
        ".gitignore",
        "CODE_OF_CONDUCT.md",
        "CONTRIBUTING.md",
        "SECURITY.md",
    ] {
        assert!(
            files.contains(expected),
            "the scaffolding lost `{expected}` — a generated repo with no licence"
        );
    }
}

#[test]
fn hello_playbook_keeps_its_branches_as_refs() {
    let dir = Fx::scratch("branches");
    Fx::build(&dir);
    for b in ["try/shout", "feat/greet-many"] {
        assert!(
            dir.join(".git/refs/heads").join(b).is_file(),
            "missing branch {b}"
        );
    }
    // The working tree is main's: the merged feature, never the experiment.
    let lib = std::fs::read_to_string(dir.join("src/lib.rs")).unwrap();
    assert!(lib.contains("greet_all"), "{lib}");
    assert!(!lib.contains("HELLO"), "{lib}");
}

/// Exit criterion 3: editing a branch step moves that step, its successors on
/// its line, and the merge — and nothing else. Refs are read as loose files, so
/// the check shares no code with the replay.
#[test]
fn editing_a_branch_step_moves_only_what_descends_from_it() {
    let book = Fx::scratch("blast-book");
    Fx::copy_dir(&Fx::book_root(), &book);
    let before = Fx::scratch("blast-before");
    Fx::build_from(&book, &before);

    let chapter = book.join("src").join("ch07-try-it-on-a-branch.md");
    let text = std::fs::read_to_string(&chapter).unwrap();
    let edited = text.replacen(
        "fn greet_all_keeps_the_order() {",
        "fn greet_all_keeps_the_order() {\n        // edited on the branch",
        1,
    );
    assert_ne!(text, edited);
    std::fs::write(&chapter, edited).unwrap();
    let after = Fx::scratch("blast-after");
    Fx::build_from(&book, &after);

    let sha = |dir: &Path, r: &str| std::fs::read_to_string(dir.join(".git").join(r)).unwrap();
    // The merge's descendants on main move with it: chapters 8 and 9 come after it.
    let descendants = [
        "step-023-greet-many-test",
        "step-025-merge-greet-many",
        "step-026-session",
        "step-027-repl-example",
        "step-028-repl-wasm",
        "step-029-long-names",
        "step-030-long-names-reply",
        "step-031-yell",
        "step-032-yell-done",
    ];
    for tag in HELLO_PLAYBOOK_TAGS
        .iter()
        .filter(|t| !descendants.contains(t))
    {
        let r = format!("refs/tags/{tag}");
        assert_eq!(
            sha(&before, &r),
            sha(&after, &r),
            "{tag} does not descend from the edit"
        );
    }
    for tag in descendants {
        let r = format!("refs/tags/{tag}");
        assert_ne!(
            sha(&before, &r),
            sha(&after, &r),
            "{tag} descends from the edit"
        );
    }
    assert_eq!(
        sha(&before, "refs/heads/try/shout"),
        sha(&after, "refs/heads/try/shout")
    );
}

struct Fx;

impl Fx {
    fn book_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("books")
            .join("hello-playbook")
    }

    /// A scratch directory unique to this case, removed on entry so every run
    /// starts from nothing.
    fn scratch(case: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bower-determinism-{case}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// Run `bower build` and return the HEAD id it reports.
    fn build(out: &Path) -> String {
        Self::build_from(&Self::book_root(), out)
    }

    /// `build`, for any book.
    fn build_from(book: &Path, out: &Path) -> String {
        let output = Command::new(env!("CARGO_BIN_EXE_bower"))
            .arg("--book")
            .arg(book)
            .arg("build")
            .arg("-o")
            .arg(out)
            .output()
            .expect("the bower binary must run");

        assert!(
            output.status.success(),
            "bower build failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );

        let stdout = String::from_utf8_lossy(&output.stdout);
        let head = stdout
            .split("HEAD ")
            .nth(1)
            .and_then(|rest| rest.split_whitespace().next())
            .expect("build must report a HEAD id");
        assert_eq!(head.len(), 40, "a HEAD id is 40 hex characters: {head}");
        head.to_string()
    }

    /// Copy a book, leaving out mdBook's render output, which is not part of it.
    fn copy_dir(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap();
            if name == "book" {
                continue;
            }
            let target = to.join(name);
            if path.is_dir() {
                Self::copy_dir(&path, &target);
            } else {
                std::fs::copy(&path, &target).unwrap();
            }
        }
    }

    /// Loose refs under `.git/refs/tags`, read from disk rather than through a git
    /// library, so the test cannot share a bug with the code it checks.
    fn tags(out: &Path) -> BTreeSet<String> {
        let dir = out.join(".git").join("refs").join("tags");
        std::fs::read_dir(&dir)
            .expect("a replayed repo has tags")
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }

    /// Every file in the working tree, `.git` excluded, repo-relative.
    fn worktree_files(out: &Path) -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        let mut stack = vec![out.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.file_name().is_some_and(|n| n == ".git") {
                    continue;
                }
                if path.is_dir() {
                    stack.push(path);
                } else {
                    found.insert(
                        path.strip_prefix(out)
                            .unwrap()
                            .to_string_lossy()
                            .replace('\\', "/"),
                    );
                }
            }
        }
        found
    }
}
