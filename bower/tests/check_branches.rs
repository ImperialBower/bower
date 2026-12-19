//! `bin/check-branches --remote` builds and tests every branch on `origin`:
//! code anyone with push access chose. It refuses unless the operator says
//! so with `CHECK_BRANCHES_RUN=1` (EPIC-29 Phase 5, Aikido 1156678505).

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;
use std::process::{Command, Output};

struct Fx;

impl Fx {
    fn script() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("bin")
            .join("check-branches")
    }

    /// The script with `args`, in a directory that is no git repository, so
    /// nothing past the argument check can succeed.
    fn run(args: &[&str], allow: Option<&str>) -> Output {
        let mut cmd = Command::new("bash");
        cmd.arg(Self::script())
            .args(args)
            .current_dir(std::env::temp_dir())
            .env_remove("CHECK_BRANCHES_RUN");
        if let Some(value) = allow {
            cmd.env("CHECK_BRANCHES_RUN", value);
        }
        cmd.output().unwrap()
    }
}

#[test]
fn remote_without_consent_is_refused() {
    let out = Fx::run(&["--remote"], None);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("CHECK_BRANCHES_RUN=1"), "{stderr}");
}

#[test]
fn remote_with_any_other_value_is_refused() {
    let out = Fx::run(&["-r"], Some("yes"));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("CHECK_BRANCHES_RUN=1"), "{stderr}");
}

#[test]
fn remote_with_consent_gets_past_the_check() {
    // Past the check, the script asks git for the repository, and the temp
    // directory is not one.
    let out = Fx::run(&["--remote"], Some("1"));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!stderr.contains("CHECK_BRANCHES_RUN"), "{stderr}");
}
