//! `bower follow …` hands over to `bower-follow` before any `bower.toml` is
//! read (EPIC-14 4c): a reader runs it inside a generated repository.

#![cfg(unix)]
#![allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]

use std::os::unix::fs::PermissionsExt as _;
use std::process::Command;

#[test]
fn follow__passes_its_arguments_through_with_no_bower_toml() {
    let tmp = tempfile::tempdir().unwrap();
    let fake = tmp.path().join("fake-follow");
    std::fs::write(&fake, "#!/bin/sh\necho \"args: $*\"\nexit 1\n").unwrap();
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_bower"))
        .args(["follow", "check", "--at", "11", "--help"])
        .current_dir(tmp.path())
        .env("BOWER_FOLLOW", &fake)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "args: check --at 11 --help\n"
    );
    assert_eq!(out.status.code(), Some(1), "the exit code passes through");
}

#[test]
fn follow__names_the_install_when_bower_follow_is_missing() {
    let tmp = tempfile::tempdir().unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_bower"))
        .args(["follow", "where"])
        .current_dir(tmp.path())
        .env("BOWER_FOLLOW", tmp.path().join("nowhere"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("cargo install"));
}
