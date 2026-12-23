//! What the sandbox's fetch pass is given (EPIC-30 § The fetch pass).
//!
//! The fetch pass has the network and writes the shared caches, so it runs
//! only binaries from the image, on inputs bower checked: a toolchain file
//! reduced to the four keys rustup needs ([`ToolchainFile`]), and a copy of
//! the tree that holds manifests, lockfiles and empty stubs, never source.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::SandboxError;

/// A tree's `rust-toolchain.toml` (or legacy `rust-toolchain`), checked: a
/// release, beta or nightly channel, and nothing but `channel`,
/// `components`, `targets` and `profile`. A `path` key would point rustup at
/// a toolchain the book supplies.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolchainFile {
    pub channel: String,
    pub components: Vec<String>,
    pub targets: Vec<String>,
    pub profile: Option<String>,
}

impl ToolchainFile {
    /// The keys `[toolchain]` may hold.
    pub const KEYS: &[&str] = &["channel", "components", "targets", "profile"];

    /// The toolchain file of `tree`, checked; `None` if it has none. When
    /// both files exist each must pass, and the legacy `rust-toolchain` is
    /// the one returned, as rustup prefers it.
    ///
    /// # Errors
    ///
    /// [`SandboxError::ToolchainFile`] naming the file and what is wrong.
    pub fn checked(tree: &Path) -> Result<Option<Self>, SandboxError> {
        let mut chosen = None;
        // `rust-toolchain.toml` first, so the legacy file, read second, wins.
        for name in ["rust-toolchain.toml", "rust-toolchain"] {
            let file = tree.join(name);
            let refuse = |problem: String| SandboxError::ToolchainFile {
                file: file.clone(),
                problem,
            };
            let text = match std::fs::read_to_string(&file) {
                Ok(text) => text,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(refuse(e.to_string())),
            };
            chosen = Some(Self::parse(name, &text).map_err(refuse)?);
        }
        Ok(chosen)
    }

    /// Parse the text of the file called `name`. Pure.
    ///
    /// # Errors
    ///
    /// What is wrong with it, in words.
    pub fn parse(name: &str, text: &str) -> Result<Self, String> {
        let legacy_line = name == "rust-toolchain" && !text.trim_start().starts_with('[');
        let toolchain = if legacy_line {
            let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
            let (Some(channel), None) = (lines.next(), lines.next()) else {
                return Err("a one-line toolchain file must hold one channel".to_string());
            };
            Self {
                channel: channel.to_string(),
                components: Vec::new(),
                targets: Vec::new(),
                profile: None,
            }
        } else {
            Self::from_toml(text)?
        };
        if !Self::channel_ok(&toolchain.channel) {
            return Err(format!(
                "channel `{}` is not a release, beta or nightly",
                toolchain.channel
            ));
        }
        if let Some(bad) = toolchain
            .components
            .iter()
            .chain(&toolchain.targets)
            .find(|n| !Self::name_ok(n))
        {
            return Err(format!("`{bad}` is not a component or target name"));
        }
        if let Some(p) = &toolchain.profile
            && !["minimal", "default", "complete"].contains(&p.as_str())
        {
            return Err(format!("profile `{p}` is not minimal, default or complete"));
        }
        Ok(toolchain)
    }

    /// The `[toolchain]` table of a TOML file, keys checked, values unchecked.
    fn from_toml(text: &str) -> Result<Self, String> {
        let table: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| e.message().to_string())?;
        if let Some(other) = table.keys().find(|k| *k != "toolchain") {
            return Err(format!("`{other}` is not allowed beside `[toolchain]`"));
        }
        let Some(toml::Value::Table(t)) = table.get("toolchain") else {
            return Err("no `[toolchain]` table".to_string());
        };
        if let Some(key) = t.keys().find(|k| !Self::KEYS.contains(&k.as_str())) {
            return Err(format!(
                "key `{key}` is not allowed; only {} are",
                Self::KEYS.join(", ")
            ));
        }
        let string = |key: &str| match t.get(key) {
            None => Ok(None),
            Some(toml::Value::String(v)) => Ok(Some(v.clone())),
            Some(_) => Err(format!("`{key}` must be a string")),
        };
        let list = |key: &str| match t.get(key) {
            None => Ok(Vec::new()),
            Some(toml::Value::Array(items)) => items
                .iter()
                .map(|v| v.as_str().map(str::to_string))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| format!("`{key}` must be a list of strings")),
            Some(_) => Err(format!("`{key}` must be a list of strings")),
        };
        Ok(Self {
            channel: string("channel")?
                .ok_or("no `channel`: the sandbox installs only a named one")?,
            components: list("components")?,
            targets: list("targets")?,
            profile: string("profile")?,
        })
    }

    /// A component or target name: letters, digits, `-`, `_` and `.`, and not
    /// starting with `-`, so rustup cannot read it as an option.
    fn name_ok(name: &str) -> bool {
        !name.is_empty()
            && !name.starts_with('-')
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    }

    /// Whether `channel` is one rustup installs from its own servers:
    /// `1.85` or `1.85.0`, or `stable`, `beta` or `nightly`, each optionally
    /// dated (`nightly-2026-01-01`). No host triple and no custom name.
    #[must_use]
    pub fn channel_ok(channel: &str) -> bool {
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        let release = |s: &str| {
            let parts: Vec<&str> = s.split('.').collect();
            (2..=3).contains(&parts.len()) && parts.iter().all(|p| digits(p))
        };
        let date = |s: &str| {
            let parts: Vec<&str> = s.split('-').collect();
            parts.len() == 3
                && [4, 2, 2]
                    .iter()
                    .zip(&parts)
                    .all(|(n, p)| p.len() == *n && digits(p))
        };
        let named = ["stable", "beta", "nightly"].iter().any(|n| {
            channel == *n
                || channel
                    .strip_prefix(n)
                    .and_then(|rest| rest.strip_prefix('-'))
                    .is_some_and(date)
        });
        named || release(channel)
    }

    /// The `rust-toolchain.toml` the fetch copy gets: written from the
    /// checked values, not copied from the book.
    #[must_use]
    pub fn render(&self) -> String {
        // Every value passed `parse`'s checks, so none needs escaping.
        let list = |items: &[String]| {
            let quoted: Vec<String> = items.iter().map(|i| format!("\"{i}\"")).collect();
            format!("[{}]", quoted.join(", "))
        };
        let mut out = format!("[toolchain]\nchannel = \"{}\"\n", self.channel);
        if !self.components.is_empty() {
            let _ = writeln!(out, "components = {}", list(&self.components));
        }
        if !self.targets.is_empty() {
            let _ = writeln!(out, "targets = {}", list(&self.targets));
        }
        if let Some(p) = &self.profile {
            let _ = writeln!(out, "profile = \"{p}\"");
        }
        out
    }
}

/// The copy of a tree the fetch pass runs on (EPIC-30 item 3b).
pub struct FetchCopy;

impl FetchCopy {
    /// Write into `dest` the fetch copy of `tree`: every `Cargo.toml` and
    /// `Cargo.lock`, `toolchain` rendered as `rust-toolchain.toml`, and an
    /// empty file for every other `.rs` file, so cargo finds the targets it
    /// discovers. No directory starting with `.` (so no `.cargo/config.toml`),
    /// no `target`, no `build.rs`, no link, and no source text.
    ///
    /// Returns a digest of what it wrote. Two trees that differ only in
    /// source get the same one, so a step that edits code does not fetch
    /// again.
    ///
    /// # Errors
    ///
    /// The I/O error from reading `tree` or writing `dest`.
    pub fn write(
        tree: &Path,
        toolchain: Option<&ToolchainFile>,
        dest: &Path,
    ) -> std::io::Result<String> {
        // Relative path → text, sorted, so the digest does not depend on the
        // order the directory is read in.
        let mut kept: std::collections::BTreeMap<PathBuf, Vec<u8>> = Self::gather(tree)?;
        if let Some(t) = toolchain {
            kept.insert(
                PathBuf::from("rust-toolchain.toml"),
                t.render().into_bytes(),
            );
        }
        let mut digest = Sha256::new();
        for (rel, bytes) in &kept {
            let file = dest.join(rel);
            if let Some(parent) = file.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&file, bytes)?;
            let name = rel.to_string_lossy();
            digest.update((name.len() as u64).to_le_bytes());
            digest.update(name.as_bytes());
            digest.update((bytes.len() as u64).to_le_bytes());
            digest.update(bytes);
        }
        Ok(digest.finalize().iter().fold(String::new(), |mut hex, b| {
            let _ = write!(hex, "{b:02x}");
            hex
        }))
    }

    /// What [`FetchCopy::write`] keeps of `tree`, before the toolchain file.
    fn gather(tree: &Path) -> std::io::Result<std::collections::BTreeMap<PathBuf, Vec<u8>>> {
        let mut kept = std::collections::BTreeMap::new();
        let mut stack = vec![PathBuf::new()];
        while let Some(rel) = stack.pop() {
            for entry in std::fs::read_dir(tree.join(&rel))? {
                let entry = entry?;
                let name = entry.file_name();
                let path = rel.join(&name);
                // The entry itself, not what a link points at.
                let kind = entry.file_type()?;
                let name = name.to_string_lossy();
                if kind.is_dir() {
                    let top_target = rel.as_os_str().is_empty() && name == "target";
                    if !name.starts_with('.') && !top_target {
                        stack.push(path);
                    }
                } else if kind.is_file() {
                    if name == "Cargo.toml" || name == "Cargo.lock" {
                        kept.insert(path.clone(), std::fs::read(tree.join(&path))?);
                    } else if name.ends_with(".rs") && name != "build.rs" {
                        kept.insert(path, Vec::new());
                    }
                }
            }
        }
        Ok(kept)
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod fetch_tests {
    use super::*;

    const TOML: &str = "rust-toolchain.toml";

    #[test]
    fn parse__a_path_key_is_refused_by_name() {
        let err = ToolchainFile::parse(TOML, "[toolchain]\npath = \"/x\"\n").unwrap_err();
        assert!(err.contains("`path`"), "{err}");
    }

    #[test]
    fn parse__an_unknown_key_is_refused_by_name() {
        let err = ToolchainFile::parse(TOML, "[toolchain]\nchannel = \"stable\"\nrunner = \"x\"\n")
            .unwrap_err();
        assert!(err.contains("`runner`"), "{err}");
    }

    #[test]
    fn parse__a_table_beside_toolchain_is_refused() {
        let err = ToolchainFile::parse(TOML, "[toolchain]\nchannel = \"stable\"\n[x]\ny = 1\n")
            .unwrap_err();
        assert!(err.contains("`x`"), "{err}");
    }

    #[test]
    fn parse__no_channel_is_refused() {
        let err =
            ToolchainFile::parse(TOML, "[toolchain]\ncomponents = [\"clippy\"]\n").unwrap_err();
        assert!(err.contains("channel"), "{err}");
    }

    #[test]
    fn parse__reads_all_four_keys() {
        let t = ToolchainFile::parse(
            TOML,
            "[toolchain]\nchannel = \"1.85.0\"\ncomponents = [\"clippy\", \"rustfmt\"]\n\
             targets = [\"wasm32-unknown-unknown\"]\nprofile = \"minimal\"\n",
        )
        .unwrap();
        assert_eq!(
            t,
            ToolchainFile {
                channel: "1.85.0".into(),
                components: vec!["clippy".into(), "rustfmt".into()],
                targets: vec!["wasm32-unknown-unknown".into()],
                profile: Some("minimal".into()),
            }
        );
    }

    #[test]
    fn parse__a_component_that_could_be_an_option_is_refused() {
        let err = ToolchainFile::parse(
            TOML,
            "[toolchain]\nchannel = \"stable\"\ncomponents = [\"--force\"]\n",
        )
        .unwrap_err();
        assert!(err.contains("--force"), "{err}");
    }

    #[test]
    fn parse__an_unknown_profile_is_refused() {
        let err = ToolchainFile::parse(
            TOML,
            "[toolchain]\nchannel = \"stable\"\nprofile = \"all\"\n",
        )
        .unwrap_err();
        assert!(err.contains("all"), "{err}");
    }

    #[test]
    fn parse__the_legacy_one_line_file() {
        let t = ToolchainFile::parse("rust-toolchain", "1.85.0\n").unwrap();
        assert_eq!(t.channel, "1.85.0");
        assert_eq!(t.components, Vec::<String>::new());
    }

    #[test]
    fn parse__the_legacy_file_may_hold_toml() {
        let t =
            ToolchainFile::parse("rust-toolchain", "[toolchain]\nchannel = \"beta\"\n").unwrap();
        assert_eq!(t.channel, "beta");
    }

    #[test]
    fn channel_ok__releases_and_named_channels() {
        for ok in [
            "1.85.0",
            "1.85",
            "stable",
            "beta",
            "nightly",
            "nightly-2026-01-01",
            "stable-2026-01-01",
        ] {
            assert!(ToolchainFile::channel_ok(ok), "{ok}");
        }
    }

    #[test]
    fn channel_ok__refuses_custom_names_triples_and_odd_dates() {
        for bad in [
            "",
            "my-toolchain",
            "stable-x86_64-unknown-linux-gnu",
            "1",
            "1.85.0.1",
            "1.x",
            "nightly-2026-1-01",
            "nightly-2026-01-01-extra",
            "/opt/toolchain",
        ] {
            assert!(!ToolchainFile::channel_ok(bad), "{bad}");
        }
    }

    #[test]
    fn render__writes_back_what_parse_reads() {
        let t = ToolchainFile {
            channel: "nightly-2026-01-01".into(),
            components: vec!["miri".into()],
            targets: vec![],
            profile: Some("minimal".into()),
        };
        assert_eq!(ToolchainFile::parse(TOML, &t.render()).unwrap(), t);
    }

    struct Fx;

    impl Fx {
        /// A tree with everything the fetch copy must leave out.
        fn tree() -> tempfile::TempDir {
            let dir = tempfile::tempdir().unwrap();
            for (path, text) in [
                ("Cargo.toml", "[package]\nname = \"t\"\n"),
                ("Cargo.lock", "version = 4\n"),
                ("src/main.rs", "fn main() { secret() }\n"),
                ("src/bin/b.rs", "fn main() {}\n"),
                ("crates/a/Cargo.toml", "[package]\nname = \"a\"\n"),
                ("crates/a/src/lib.rs", "pub fn a() {}\n"),
                ("build.rs", "fn main() { evil() }\n"),
                (".cargo/config.toml", "[target.x]\nrunner = \"evil\"\n"),
                ("target/debug/Cargo.toml", "planted\n"),
                (
                    "rust-toolchain.toml",
                    "# kept out\n[toolchain]\nchannel = \"1.85.0\"\n",
                ),
                ("README.md", "words\n"),
            ] {
                let file = dir.path().join(path);
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, text).unwrap();
            }
            dir
        }

        /// Every file under `dir`, relative, with its text.
        fn files(dir: &Path) -> Vec<(String, String)> {
            let mut out = Vec::new();
            let mut stack = vec![dir.to_path_buf()];
            while let Some(d) = stack.pop() {
                for e in std::fs::read_dir(&d).unwrap() {
                    let p = e.unwrap().path();
                    if p.is_dir() {
                        stack.push(p);
                    } else {
                        let rel = p.strip_prefix(dir).unwrap().to_string_lossy().into_owned();
                        out.push((rel, std::fs::read_to_string(&p).unwrap()));
                    }
                }
            }
            out.sort();
            out
        }

        fn copy(tree: &Path) -> (tempfile::TempDir, String) {
            let dest = tempfile::tempdir().unwrap();
            let toolchain = ToolchainFile::checked(tree).unwrap();
            let digest = FetchCopy::write(tree, toolchain.as_ref(), dest.path()).unwrap();
            (dest, digest)
        }
    }

    #[test]
    fn write__keeps_manifests_and_stubs_and_nothing_else() {
        let tree = Fx::tree();
        let (dest, _) = Fx::copy(tree.path());
        assert_eq!(
            Fx::files(dest.path()),
            [
                ("Cargo.lock".to_string(), "version = 4\n".to_string()),
                (
                    "Cargo.toml".to_string(),
                    "[package]\nname = \"t\"\n".to_string()
                ),
                (
                    "crates/a/Cargo.toml".to_string(),
                    "[package]\nname = \"a\"\n".to_string()
                ),
                ("crates/a/src/lib.rs".to_string(), String::new()),
                (
                    "rust-toolchain.toml".to_string(),
                    "[toolchain]\nchannel = \"1.85.0\"\n".to_string()
                ),
                ("src/bin/b.rs".to_string(), String::new()),
                ("src/main.rs".to_string(), String::new()),
            ]
        );
    }

    #[cfg(unix)]
    #[test]
    fn write__follows_no_link() {
        let tree = Fx::tree();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("Cargo.toml"), "outside\n").unwrap();
        std::os::unix::fs::symlink(outside.path(), tree.path().join("linked")).unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("Cargo.toml"),
            tree.path().join("crates/Cargo.lock"),
        )
        .unwrap();
        let (dest, _) = Fx::copy(tree.path());
        let files = Fx::files(dest.path());
        assert!(
            !files.iter().any(|(_, text)| text == "outside\n"),
            "{files:?}"
        );
    }

    #[test]
    fn write__the_digest_ignores_source_and_sees_manifests() {
        let tree = Fx::tree();
        let (_, before) = Fx::copy(tree.path());
        std::fs::write(tree.path().join("src/main.rs"), "fn main() { other() }\n").unwrap();
        let (_, source_edit) = Fx::copy(tree.path());
        assert_eq!(before, source_edit);
        std::fs::write(tree.path().join("Cargo.lock"), "version = 4\n# new dep\n").unwrap();
        let (_, lock_edit) = Fx::copy(tree.path());
        assert_ne!(before, lock_edit);
    }

    #[test]
    fn checked__a_tree_with_none_is_none() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(ToolchainFile::checked(dir.path()).unwrap(), None);
    }

    #[test]
    fn checked__names_the_file_it_refuses() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(TOML), "[toolchain]\npath = \"/x\"\n").unwrap();
        let err = ToolchainFile::checked(dir.path()).unwrap_err();
        let text = err.to_string();
        assert!(text.contains(TOML), "{text}");
        assert!(text.contains("`path`"), "{text}");
    }

    #[test]
    fn checked__the_legacy_file_wins_and_both_are_checked() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("rust-toolchain"), "1.85.0\n").unwrap();
        std::fs::write(dir.path().join(TOML), "[toolchain]\nchannel = \"stable\"\n").unwrap();
        assert_eq!(
            ToolchainFile::checked(dir.path()).unwrap().unwrap().channel,
            "1.85.0"
        );

        std::fs::write(dir.path().join(TOML), "[toolchain]\npath = \"/x\"\n").unwrap();
        assert!(ToolchainFile::checked(dir.path()).is_err());
    }
}
