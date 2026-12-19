//! The rendered site's seal (EPIC-29 Phase 6, Aikido 1156678481).
//!
//! `bower push` publishes whatever is in the rendered site's directory. Its
//! `.bower-site` marker says which plan the site was rendered from, but
//! anyone who can write that directory can change a page and leave the
//! marker alone, or rewrite the marker too. So the seal is kept where they
//! cannot reach it: at render, bower hashes every file it will publish and
//! records the digest in the per-user cache ([`crate::scratch::UserCache`],
//! `0700`, ownership-checked). `bower status` and `bower push` compare the
//! directory against that record, and the push compares the staged copy it
//! is about to send once more.
//!
//! The record is this user's, on this machine: a site rendered elsewhere, or
//! before seals existed, is [`Sealed::Unsealed`] until it is rendered again.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use sha2::{Digest as _, Sha256};

use crate::materialize::BookTree;

/// Where seals are recorded: one file per rendered site directory.
pub struct SiteSeal {
    records: PathBuf,
}

/// What a site directory is, against its seal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Sealed {
    /// Every file is what was rendered. Carries the digest.
    Matches(String),
    /// Something was changed, added, removed or linked since the render.
    Altered,
    /// No seal for this directory: rendered on another machine, by another
    /// user, or before seals existed.
    Unsealed,
}

impl SiteSeal {
    /// The current user's seals, under `<cache>/bower/sites`.
    ///
    /// # Errors
    ///
    /// As [`crate::scratch::UserCache::dir`].
    pub fn user() -> std::io::Result<Self> {
        Ok(Self::at(crate::scratch::UserCache::dir(&["sites"])?))
    }

    /// Seals kept in `records`, created on the first [`SiteSeal::record`].
    #[must_use]
    pub fn at(records: PathBuf) -> Self {
        Self { records }
    }

    /// The SHA-256, in hex, of every file under `site` that a push publishes:
    /// each one's `/`-separated path and bytes, in path order. `.git` is left
    /// out, as staging leaves it out.
    ///
    /// # Errors
    ///
    /// `InvalidInput` for a symlink anywhere in the tree (none is ever
    /// rendered, and staging refuses one), or the I/O error from a read.
    pub fn digest(site: &Path) -> std::io::Result<String> {
        let mut hash = Sha256::new();
        for rel in BookTree::files(site, false)? {
            if rel.split('/').any(|part| part == ".git") {
                continue;
            }
            let bytes = std::fs::read(site.join(&rel))?;
            hash.update(rel.as_bytes());
            hash.update([0]);
            hash.update((bytes.len() as u64).to_be_bytes());
            hash.update(&bytes);
        }
        Ok(Self::hex(&hash.finalize()))
    }

    /// Record `digest` as `site`'s seal, replacing any earlier one. The
    /// file is written `0600` under a temporary name and renamed into place.
    ///
    /// # Errors
    ///
    /// The I/O error from resolving `site` or writing the record.
    pub fn record(&self, site: &Path, digest: &str) -> std::io::Result<()> {
        let (path, site) = self.record_path(site)?;
        std::fs::create_dir_all(&self.records)?;
        let mut file = tempfile::NamedTempFile::new_in(&self.records)?;
        write!(
            file,
            "format 1\nsite: {}\ndigest: {digest}\n",
            site.display()
        )?;
        file.persist(&path).map_err(|e| e.error)?;
        Ok(())
    }

    /// The digest recorded for `site`, if any.
    ///
    /// # Errors
    ///
    /// The I/O error from resolving `site` or reading its record.
    pub fn recorded(&self, site: &Path) -> std::io::Result<Option<String>> {
        let (path, _) = self.record_path(site)?;
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        Ok(text
            .lines()
            .find_map(|l| l.strip_prefix("digest: "))
            .map(str::to_string))
    }

    /// `site` against its seal. A tree that cannot be hashed, because a link
    /// was planted in it, is [`Sealed::Altered`]: no render writes a link. A
    /// record that cannot be read is [`Sealed::Unsealed`].
    #[must_use]
    pub fn check(&self, site: &Path) -> Sealed {
        let Ok(Some(recorded)) = self.recorded(site) else {
            return Sealed::Unsealed;
        };
        match Self::digest(site) {
            Ok(now) if now == recorded => Sealed::Matches(now),
            _ => Sealed::Altered,
        }
    }

    /// The record file for `site`, named by a SHA-256 of its canonical path,
    /// and that path.
    fn record_path(&self, site: &Path) -> std::io::Result<(PathBuf, PathBuf)> {
        let site = site.canonicalize()?;
        let key = Self::hex(&Sha256::digest(site.as_os_str().as_encoded_bytes()));
        Ok((self.records.join(key), site))
    }

    /// `bytes` as lower-case hex.
    fn hex(bytes: &[u8]) -> String {
        bytes
            .iter()
            .fold(String::with_capacity(bytes.len() * 2), |mut hex, b| {
                let _ = std::fmt::Write::write_fmt(&mut hex, format_args!("{b:02x}"));
                hex
            })
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod seal_tests {
    use super::*;
    use std::path::Path;

    struct Fx;

    impl Fx {
        /// A fresh directory for `case`, with a rendered-looking site in
        /// `site/` and an empty record store in `records/`.
        fn site(case: &str) -> (PathBuf, SiteSeal) {
            let root = std::env::temp_dir().join(format!("bower-seal-{case}"));
            let _ = std::fs::remove_dir_all(&root);
            let site = root.join("site");
            std::fs::create_dir_all(site.join("css")).unwrap();
            std::fs::write(site.join("index.html"), "<p>hi</p>").unwrap();
            std::fs::write(site.join("css").join("a.css"), "p{}").unwrap();
            std::fs::write(site.join(".bower-site"), "marker").unwrap();
            (site, SiteSeal::at(root.join("records")))
        }

        fn digest(site: &Path) -> String {
            SiteSeal::digest(site).unwrap()
        }
    }

    #[test]
    fn digest__is_the_same_for_the_same_tree() {
        let (site, _) = Fx::site("same");
        assert_eq!(Fx::digest(&site), Fx::digest(&site));
        assert_eq!(Fx::digest(&site).len(), 64, "a SHA-256, in hex");
    }

    #[test]
    fn digest__changes_when_a_file_changes() {
        let (site, _) = Fx::site("edit");
        let before = Fx::digest(&site);
        std::fs::write(site.join("index.html"), "<p>ho</p>").unwrap();
        assert_ne!(before, Fx::digest(&site));
    }

    #[test]
    fn digest__changes_when_a_file_is_added() {
        let (site, _) = Fx::site("add");
        let before = Fx::digest(&site);
        std::fs::write(site.join("evil.js"), "").unwrap();
        assert_ne!(before, Fx::digest(&site));
    }

    #[test]
    fn digest__changes_when_a_file_moves() {
        let (site, _) = Fx::site("move");
        let before = Fx::digest(&site);
        std::fs::rename(site.join("css").join("a.css"), site.join("a.css")).unwrap();
        assert_ne!(before, Fx::digest(&site));
    }

    #[test]
    fn digest__covers_dot_files() {
        // `.bower-site` and `.nojekyll` are published too.
        let (site, _) = Fx::site("dot");
        let before = Fx::digest(&site);
        std::fs::write(site.join(".bower-site"), "another").unwrap();
        assert_ne!(before, Fx::digest(&site));
    }

    #[test]
    fn digest__leaves_out_git_as_staging_does() {
        // `ForgeCli::copy_tree` never stages `.git`, so it is not published.
        let (site, _) = Fx::site("git");
        let before = Fx::digest(&site);
        std::fs::create_dir_all(site.join(".git")).unwrap();
        std::fs::write(site.join(".git").join("HEAD"), "ref").unwrap();
        assert_eq!(before, Fx::digest(&site));
    }

    #[cfg(unix)]
    #[test]
    fn digest__refuses_a_link() {
        let (site, _) = Fx::site("link");
        std::os::unix::fs::symlink("/etc/hosts", site.join("hosts")).unwrap();
        assert!(SiteSeal::digest(&site).is_err());
    }

    #[test]
    fn recorded__is_none_before_anything_is_recorded() {
        let (site, seal) = Fx::site("none");
        assert_eq!(seal.recorded(&site).unwrap(), None);
    }

    #[test]
    fn record__is_read_back_for_the_same_site() {
        let (site, seal) = Fx::site("roundtrip");
        let digest = Fx::digest(&site);
        seal.record(&site, &digest).unwrap();
        assert_eq!(seal.recorded(&site).unwrap(), Some(digest));
    }

    #[test]
    fn record__is_kept_apart_for_two_sites() {
        let (site, seal) = Fx::site("apart");
        let other = site.parent().unwrap().join("other");
        std::fs::create_dir_all(&other).unwrap();
        seal.record(&site, &Fx::digest(&site)).unwrap();
        assert_eq!(seal.recorded(&other).unwrap(), None);
    }

    #[test]
    fn record__replaces_the_last_one() {
        let (site, seal) = Fx::site("replace");
        seal.record(&site, "old").unwrap();
        seal.record(&site, "new").unwrap();
        assert_eq!(seal.recorded(&site).unwrap().as_deref(), Some("new"));
    }

    #[cfg(unix)]
    #[test]
    fn record__is_private_to_this_user() {
        use std::os::unix::fs::PermissionsExt;
        let (site, seal) = Fx::site("mode");
        seal.record(&site, "d").unwrap();
        let file = std::fs::read_dir(&seal.records)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let mode = std::fs::metadata(file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn check__a_site_untouched_since_its_record_matches() {
        let (site, seal) = Fx::site("check-ok");
        seal.record(&site, &Fx::digest(&site)).unwrap();
        assert_eq!(seal.check(&site), Sealed::Matches(Fx::digest(&site)));
    }

    #[test]
    fn check__a_file_planted_after_the_record_is_altered() {
        let (site, seal) = Fx::site("check-planted");
        seal.record(&site, &Fx::digest(&site)).unwrap();
        std::fs::write(site.join("index.html"), "<script>evil()</script>").unwrap();
        assert_eq!(seal.check(&site), Sealed::Altered);
    }

    #[test]
    fn check__a_site_with_no_record_is_unsealed() {
        let (site, seal) = Fx::site("check-none");
        assert_eq!(seal.check(&site), Sealed::Unsealed);
    }
}
