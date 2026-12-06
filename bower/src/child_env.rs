//! The environment a book-controlled command starts with (EPIC-29 Phase 3).
//!
//! A book is untrusted input, and its `check`, `verify`, run-output and REPL
//! commands run on the operator's machine. Before this module they inherited
//! the whole environment: every token and password the operator's shell held.
//! Now they start from an empty one, with only [`ChildEnv::KEEP`] carried
//! over, plus the names the book's `[repos.X] env` asks for.

use std::ffi::{OsStr, OsString};
use std::process::Command;

/// The environment a book-controlled command starts with.
pub struct ChildEnv;

impl ChildEnv {
    /// Kept from the parent (EPIC-29 Q3). `LC_*` matches by prefix.
    ///
    /// `CARGO_HOME` stays even though it holds registry credentials: without
    /// it cargo re-downloads every crate, and its tokens matter only to
    /// `cargo publish`, which no book runs.
    pub const KEEP: &[&str] = &[
        "PATH",
        "HOME",
        "USER",
        "LANG",
        "LC_*",
        "TERM",
        "TMPDIR",
        "RUSTUP_HOME",
        "CARGO_HOME",
    ];

    /// Whether `name` is on [`Self::KEEP`].
    #[must_use]
    pub fn keeps(name: &OsStr) -> bool {
        let Some(name) = name.to_str() else {
            return false;
        };
        Self::KEEP.iter().any(|k| match k.strip_suffix('*') {
            Some(prefix) => name.starts_with(prefix),
            None => name == *k,
        })
    }

    /// The pairs of `parent` that [`Self::KEEP`] allows. Pure, so the
    /// allowlist is tested without touching this process's environment.
    #[must_use]
    pub fn kept(
        parent: impl IntoIterator<Item = (OsString, OsString)>,
    ) -> Vec<(OsString, OsString)> {
        parent.into_iter().filter(|(k, _)| Self::keeps(k)).collect()
    }

    /// The operator's values for `names`, the book's `[repos.X] env`. A name
    /// the operator's environment does not set is left out, as it would be
    /// had the command inherited everything.
    #[must_use]
    pub fn named(names: &[String]) -> Vec<(&str, String)> {
        names
            .iter()
            .filter_map(|n| std::env::var(n).ok().map(|v| (n.as_str(), v)))
            .collect()
    }

    /// Clear `cmd`'s environment and give it [`Self::KEEP`] from this
    /// process. Whatever the caller sets on `cmd` afterwards is added on top.
    pub fn apply(cmd: &mut Command) {
        cmd.env_clear().envs(Self::kept(std::env::vars_os()));
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod child_env_tests {
    use super::*;

    struct Fx;

    impl Fx {
        fn pairs(names: &[&str]) -> Vec<(OsString, OsString)> {
            names
                .iter()
                .map(|n| (OsString::from(n), OsString::from("v")))
                .collect()
        }
    }

    #[test]
    fn kept__drops_a_secret_and_keeps_the_allowlist() {
        let kept = ChildEnv::kept(Fx::pairs(&[
            "PATH",
            "HOME",
            "AWS_SECRET_ACCESS_KEY",
            "GITHUB_TOKEN",
            "CARGO_HOME",
            "RUSTUP_TOOLCHAIN",
        ]));
        let names: Vec<_> = kept.iter().map(|(k, _)| k.to_str().unwrap()).collect();
        assert_eq!(names, ["PATH", "HOME", "CARGO_HOME"]);
    }

    #[test]
    fn keeps__lc_matches_by_prefix_and_nothing_else_does() {
        assert!(ChildEnv::keeps(OsStr::new("LC_ALL")));
        assert!(ChildEnv::keeps(OsStr::new("LC_CTYPE")));
        assert!(!ChildEnv::keeps(OsStr::new("LANGUAGE")));
        assert!(!ChildEnv::keeps(OsStr::new("PATHEXT")));
        assert!(!ChildEnv::keeps(OsStr::new("path")));
    }

    #[test]
    fn named__leaves_out_a_name_the_parent_does_not_set() {
        let names = [
            "CARGO_PKG_NAME".to_string(),
            "BOWER_NEVER_SET_ANYWHERE_7f3a".to_string(),
        ];
        let found = ChildEnv::named(&names);
        assert_eq!(found, [("CARGO_PKG_NAME", "bower".to_string())]);
    }
}
