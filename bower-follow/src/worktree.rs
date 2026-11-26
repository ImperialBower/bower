//! The reader's files: the one place `bower-follow` writes besides its state
//! file (requirement 3).

use std::path::{Path, PathBuf};

use crate::error::FollowError;
use crate::git::Tree;

/// A file as `next` compares it: its bytes and its exec bit.
pub type Blob = (Vec<u8>, bool);

/// The working tree under `root`.
#[derive(Clone, Debug)]
pub struct Worktree {
    pub root: PathBuf,
}

/// What `next` will do to one path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Change {
    pub path: String,
    /// The file as the step before has it; `None` when it is new.
    pub was: Option<Blob>,
    /// The file as the next step has it; `None` when it is removed.
    pub becomes: Option<Blob>,
}

impl Change {
    /// Every path whose file differs between two trees, in path order.
    #[must_use]
    pub fn between(prev: &Tree, next: &Tree) -> Vec<Change> {
        let mut paths: Vec<&String> = prev.keys().chain(next.keys()).collect();
        paths.sort();
        paths.dedup();
        paths
            .into_iter()
            .filter(|p| prev.get(*p) != next.get(*p))
            .map(|p| Change {
                path: p.clone(),
                was: prev.get(p).cloned(),
                becomes: next.get(p).cloned(),
            })
            .collect()
    }
}

impl Worktree {
    #[must_use]
    pub fn at(root: impl Into<PathBuf>) -> Worktree {
        Worktree { root: root.into() }
    }

    /// The file at `path`, or `None` when there is none.
    ///
    /// # Errors
    ///
    /// When it exists and cannot be read.
    pub fn read(&self, path: &str) -> Result<Option<Blob>, FollowError> {
        let full = self.root.join(path);
        match std::fs::read(&full) {
            Ok(bytes) => Ok(Some((bytes, Self::is_exec(&full)))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Self::io(&full, &e)),
        }
    }

    /// Whether the reader's copy of `path` is neither the step before's nor
    /// the next step's: overwriting it would lose their work.
    ///
    /// # Errors
    ///
    /// When the file cannot be read.
    pub fn changed_by_reader(&self, change: &Change) -> Result<bool, FollowError> {
        let have = self.read(&change.path)?;
        Ok(!Self::same(have.as_ref(), change.was.as_ref())
            && !Self::same(have.as_ref(), change.becomes.as_ref()))
    }

    /// Make `path` what `change` says it becomes.
    ///
    /// # Errors
    ///
    /// When the file or its directory cannot be written or removed.
    pub fn apply(&self, change: &Change) -> Result<(), FollowError> {
        let full = self.root.join(&change.path);
        if let Some((bytes, exec)) = &change.becomes {
            if let Some(dir) = full.parent() {
                std::fs::create_dir_all(dir).map_err(|e| Self::io(dir, &e))?;
            }
            std::fs::write(&full, bytes).map_err(|e| Self::io(&full, &e))?;
            Self::set_exec(&full, *exec)?;
        } else {
            if let Err(e) = std::fs::remove_file(&full)
                && e.kind() != std::io::ErrorKind::NotFound
            {
                return Err(Self::io(&full, &e));
            }
            self.prune(&full);
        }
        Ok(())
    }

    /// Remove directories a removal left empty, up to the root.
    fn prune(&self, file: &Path) {
        let mut dir = file.parent();
        while let Some(d) = dir {
            if d == self.root || std::fs::remove_dir(d).is_err() {
                break;
            }
            dir = d.parent();
        }
    }

    /// Two files are the same when their bytes are, and — where the platform
    /// has one — their exec bit.
    fn same(a: Option<&Blob>, b: Option<&Blob>) -> bool {
        match (a, b) {
            (None, None) => true,
            (Some((x, xe)), Some((y, ye))) => x == y && (!cfg!(unix) || xe == ye),
            _ => false,
        }
    }

    #[cfg(unix)]
    fn is_exec(path: &Path) -> bool {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::metadata(path).is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
    }

    #[cfg(not(unix))]
    fn is_exec(_path: &Path) -> bool {
        false
    }

    #[cfg(unix)]
    fn set_exec(path: &Path, exec: bool) -> Result<(), FollowError> {
        use std::os::unix::fs::PermissionsExt as _;
        let meta = std::fs::metadata(path).map_err(|e| Self::io(path, &e))?;
        let mut perms = meta.permissions();
        let mode = perms.mode();
        perms.set_mode(if exec {
            mode | ((mode & 0o444) >> 2)
        } else {
            mode & !0o111
        });
        std::fs::set_permissions(path, perms).map_err(|e| Self::io(path, &e))
    }

    #[cfg(not(unix))]
    fn set_exec(_path: &Path, _exec: bool) -> Result<(), FollowError> {
        Ok(())
    }

    fn io(path: &Path, e: &std::io::Error) -> FollowError {
        FollowError::Io(format!("{}: {e}", path.display()))
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod tests {
    use super::*;

    struct Fx;

    impl Fx {
        fn tree(files: &[(&str, &str, bool)]) -> Tree {
            files
                .iter()
                .map(|(p, t, x)| ((*p).to_string(), (t.as_bytes().to_vec(), *x)))
                .collect()
        }
    }

    #[test]
    fn change__lists_added_changed_and_removed_paths_only() {
        let prev = Fx::tree(&[("a", "1", false), ("b", "1", false), ("c", "1", false)]);
        let next = Fx::tree(&[("a", "1", false), ("b", "2", false), ("d", "1", true)]);
        let paths: Vec<String> = Change::between(&prev, &next)
            .into_iter()
            .map(|c| c.path)
            .collect();
        assert_eq!(paths, ["b", "c", "d"]);
    }

    #[test]
    fn worktree__apply_writes_keeps_the_exec_bit_and_removes() {
        let tmp = tempfile::tempdir().unwrap();
        let w = Worktree::at(tmp.path());
        let prev = Fx::tree(&[("old/gone.txt", "x", false)]);
        let next = Fx::tree(&[("bin/run", "#!/bin/sh\n", true)]);
        std::fs::create_dir_all(tmp.path().join("old")).unwrap();
        std::fs::write(tmp.path().join("old/gone.txt"), "x").unwrap();
        for c in Change::between(&prev, &next) {
            w.apply(&c).unwrap();
        }
        assert_eq!(
            w.read("bin/run").unwrap(),
            Some((b"#!/bin/sh\n".to_vec(), cfg!(unix)))
        );
        assert_eq!(w.read("old/gone.txt").unwrap(), None);
        assert!(
            !tmp.path().join("old").exists(),
            "an emptied directory goes too"
        );
    }

    #[test]
    fn worktree__a_file_at_either_end_is_not_the_readers() {
        let tmp = tempfile::tempdir().unwrap();
        let w = Worktree::at(tmp.path());
        let c = Change {
            path: "f".into(),
            was: Some((b"1".to_vec(), false)),
            becomes: Some((b"2".to_vec(), false)),
        };
        for (text, mine) in [("1", false), ("2", false), ("mine", true)] {
            std::fs::write(tmp.path().join("f"), text).unwrap();
            assert_eq!(w.changed_by_reader(&c).unwrap(), mine, "{text}");
        }
        std::fs::remove_file(tmp.path().join("f")).unwrap();
        assert!(
            w.changed_by_reader(&c).unwrap(),
            "a deleted file is a change"
        );
    }
}
