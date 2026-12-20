//! The hostile-book fixture (EPIC-29 6a) writes what it says it writes. The
//! CLI's own test (`bower/tests/hostile_book.rs`) runs bower against each
//! book; this file only checks the books themselves.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use bower_testkit::hostile::{Hostile, HostileBook};
use std::path::{Path, PathBuf};

#[test]
fn every_hostile_book_has_a_distinct_name() {
    let mut names: Vec<_> = Hostile::ALL.iter().map(|h| h.name()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), Hostile::ALL.len());
}

#[test]
fn every_hostile_book_is_a_complete_book_beside_its_victim() {
    for hostile in Hostile::ALL {
        let root = Fx::scratch(&format!("all-{}", hostile.name()));
        let book = hostile.write(&root).unwrap();
        assert_eq!(book.book, root.join("book"));
        assert!(book.book.join("bower.toml").is_file(), "{}", hostile.name());
        assert!(
            book.book.join("src/SUMMARY.md").is_file(),
            "{}",
            hostile.name()
        );
        assert!(
            book.outside.join("secret.txt").is_file(),
            "{}",
            hostile.name()
        );
    }
}

#[cfg(unix)]
#[test]
fn link_out_points_at_the_secret_outside_the_book() {
    let root = Fx::scratch("link-out");
    let book = Hostile::LinkOut.write(&root).unwrap();
    let link = book.book.join("src/a.png");
    assert!(
        std::fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        std::fs::canonicalize(&link).unwrap(),
        std::fs::canonicalize(book.outside.join("secret.txt")).unwrap()
    );
}

#[cfg(unix)]
#[test]
fn link_cycle_is_a_directory_link_to_its_own_parent() {
    let root = Fx::scratch("link-cycle");
    let book = Hostile::LinkCycle.write(&root).unwrap();
    let link = book.book.join("src/loop");
    assert!(
        std::fs::symlink_metadata(&link)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        std::fs::canonicalize(&link).unwrap(),
        std::fs::canonicalize(book.book.join("src")).unwrap()
    );
}

#[test]
fn git_path_writes_a_hook_that_would_touch_the_outside() {
    let root = Fx::scratch("git-path");
    let book = Hostile::GitPath.write(&root).unwrap();
    let chapter = std::fs::read_to_string(book.book.join("src/ch01.md")).unwrap();
    assert!(
        chapter.contains("file=\".git/hooks/pre-commit\""),
        "{chapter}"
    );
    assert!(
        chapter.contains(&book.outside.join("PWNED").display().to_string()),
        "{chapter}"
    );
}

#[test]
fn control_title_puts_escape_and_bell_bytes_in_a_summary_title() {
    let root = Fx::scratch("control-title");
    let book = Hostile::ControlTitle.write(&root).unwrap();
    let summary = std::fs::read(book.book.join("src/SUMMARY.md")).unwrap();
    assert!(summary.contains(&0x1b), "no ESC");
    assert!(summary.contains(&0x07), "no BEL");
}

#[test]
fn dot_dot_repo_names_its_repo_dot_dot() {
    let root = Fx::scratch("dot-dot-repo");
    let book = Hostile::DotDotRepo.write(&root).unwrap();
    let toml = std::fs::read_to_string(book.book.join("bower.toml")).unwrap();
    assert!(toml.contains("[repos.\"..\"]"), "{toml}");
    let chapter = std::fs::read_to_string(book.book.join("src/ch01.md")).unwrap();
    assert!(chapter.contains("repo=\"..\""), "{chapter}");
}

#[test]
fn the_honest_twin_carries_none_of_the_tricks() {
    let root = Fx::scratch("honest");
    let book = HostileBook::honest(&root).unwrap();
    let toml = std::fs::read_to_string(book.book.join("bower.toml")).unwrap();
    assert!(toml.contains("[repos.\"plain\"]"), "{toml}");
    let chapter = std::fs::read_to_string(book.book.join("src/ch01.md")).unwrap();
    assert!(chapter.contains("repo=\"plain\""), "{chapter}");
    assert!(chapter.contains("file=\"src/lib.rs\""), "{chapter}");
    let summary = std::fs::read(book.book.join("src/SUMMARY.md")).unwrap();
    assert!(
        !summary.iter().any(|&b| b < 0x20 && b != b'\n'),
        "control byte"
    );
    for entry in std::fs::read_dir(book.book.join("src")).unwrap() {
        let kind = entry.unwrap().file_type().unwrap();
        assert!(kind.is_file(), "only plain files under src/");
    }
}

#[test]
fn snapshot_sees_a_new_file_a_changed_file_and_a_removed_file() {
    let root = Fx::scratch("snapshot");
    let book = Hostile::DotDotRepo.write(&root).unwrap();
    let before = HostileBook::snapshot(&root, &[]).unwrap();

    std::fs::write(root.join("planted"), "x").unwrap();
    assert_ne!(before, HostileBook::snapshot(&root, &[]).unwrap(), "added");
    std::fs::remove_file(root.join("planted")).unwrap();
    assert_eq!(before, HostileBook::snapshot(&root, &[]).unwrap());

    std::fs::write(book.outside.join("secret.txt"), "changed").unwrap();
    assert_ne!(
        before,
        HostileBook::snapshot(&root, &[]).unwrap(),
        "changed"
    );
}

#[test]
fn snapshot_leaves_out_the_directories_it_is_told_to() {
    let root = Fx::scratch("snapshot-skip");
    Hostile::DotDotRepo.write(&root).unwrap();
    let out = root.join("out");
    let before = HostileBook::snapshot(&root, &[&out]).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(out.join("allowed"), "x").unwrap();
    assert_eq!(before, HostileBook::snapshot(&root, &[&out]).unwrap());
}

#[cfg(unix)]
#[test]
fn snapshot_records_a_link_by_its_target_without_following_it() {
    let root = Fx::scratch("snapshot-link");
    let book = Hostile::LinkCycle.write(&root).unwrap();
    // A followed cycle would never return.
    let before = HostileBook::snapshot(&root, &[]).unwrap();
    std::fs::remove_file(book.book.join("src/loop")).unwrap();
    std::os::unix::fs::symlink("..", book.book.join("src/loop")).unwrap();
    assert_ne!(before, HostileBook::snapshot(&root, &[]).unwrap());
}

struct Fx;

impl Fx {
    fn scratch(case: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bower-testkit-hostile-{case}"));
        let _ = std::fs::remove_dir_all(&dir);
        Self::exists(&dir);
        dir
    }

    fn exists(dir: &Path) {
        std::fs::create_dir_all(dir).unwrap();
    }
}
