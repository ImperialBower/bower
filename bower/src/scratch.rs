//! Private places to write: a fresh per-run [`Scratch`] directory, and the
//! per-user [`UserCache`] that keeps cargo's build output between runs
//! (EPIC-29 Phase 2).
//!
//! The rule both serve: bower never writes to, or deletes under, a path in a
//! shared temp directory that another local user could have created first. A
//! fixed name such as `$TMPDIR/bower-verify/<book>` let another user plant the
//! directory, or a symlink in its place, and then read the trees under test or
//! redirect what bower wrote and later published.

use std::path::{Path, PathBuf};

/// A per-run directory: a random name, mode `0700` on Unix, created in one
/// step that fails if the path exists, and removed on drop unless kept.
#[derive(Debug)]
pub struct Scratch(tempfile::TempDir);

impl Scratch {
    /// A new scratch directory directly under the system temp directory.
    ///
    /// # Errors
    ///
    /// The I/O error if the directory cannot be created.
    pub fn new(prefix: &str) -> std::io::Result<Self> {
        Self::new_in(prefix, &std::env::temp_dir())
    }

    /// A new scratch directory under `under`.
    ///
    /// # Errors
    ///
    /// The I/O error if the directory cannot be created.
    pub fn new_in(prefix: &str, under: &Path) -> std::io::Result<Self> {
        let mut builder = tempfile::Builder::new();
        builder.prefix(prefix);
        // `tempfile` leaves a directory's mode to the umask unless told.
        #[cfg(unix)]
        builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700));
        builder.tempdir_in(under).map(Self)
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        self.0.path()
    }

    /// Leave the directory behind, for a reader to inspect after a failure.
    #[must_use]
    pub fn keep(self) -> PathBuf {
        self.0.keep()
    }
}

/// The per-user cache directory: build output that is worth keeping between
/// runs, and never source trees.
///
/// `$XDG_CACHE_HOME/bower`, else `~/Library/Caches/bower` on macOS, else
/// `~/.cache/bower`. Every directory bower creates in it is `0700`. One that
/// already exists is used only if it is a real directory (not a link), owned
/// by this user, and closed to group and others; anything else is refused, so
/// a cache another user could write to is never trusted with build output.
pub struct UserCache;

impl UserCache {
    /// `<cache>/bower/<sub>…`, created and checked component by component
    /// below the base cache directory.
    ///
    /// # Errors
    ///
    /// `NotFound` if neither `XDG_CACHE_HOME` nor `HOME` is set,
    /// `PermissionDenied` naming a directory that fails the ownership check,
    /// or the I/O error from creating one.
    pub fn dir(sub: &[&str]) -> std::io::Result<PathBuf> {
        let base = Self::base().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "no cache directory: neither XDG_CACHE_HOME nor HOME is set",
            )
        })?;
        // The base is the user's own (their home, or a directory they named);
        // bower creates it if missing but makes no claim about its mode.
        std::fs::create_dir_all(&base)?;
        let mut dir = base;
        for part in std::iter::once("bower").chain(sub.iter().copied()) {
            if part.is_empty() || part == "." || part == ".." || part.contains(['/', '\\']) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    format!("not a plain cache directory name: {part:?}"),
                ));
            }
            dir.push(part);
            Self::private_dir(&dir)?;
        }
        Ok(dir)
    }

    /// The cache key for a book: its directory's name, so two books do not
    /// share, and thrash, one cargo cache.
    #[must_use]
    pub fn book_key(book_root: &Path) -> String {
        book_root
            .canonicalize()
            .ok()
            .as_deref()
            .and_then(Path::file_name)
            .map_or_else(|| "book".to_string(), |n| n.to_string_lossy().into_owned())
    }

    fn base() -> Option<PathBuf> {
        if let Some(xdg) = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()) {
            let xdg = PathBuf::from(xdg);
            // The XDG spec says a relative value is invalid and is ignored.
            if xdg.is_absolute() {
                return Some(xdg);
            }
        }
        let home = PathBuf::from(std::env::var_os("HOME").filter(|v| !v.is_empty())?);
        if cfg!(target_os = "macos") {
            Some(home.join("Library").join("Caches"))
        } else {
            Some(home.join(".cache"))
        }
    }

    /// Create `dir` mode `0700`, or check the one already there.
    pub(crate) fn private_dir(dir: &Path) -> std::io::Result<()> {
        let mut builder = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        match builder.create(dir) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Self::check_private(dir),
            Err(e) => Err(e),
        }
    }

    #[cfg(unix)]
    fn check_private(dir: &Path) -> std::io::Result<()> {
        use std::os::unix::fs::MetadataExt;
        let refuse = |why: &str| {
            Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                format!("refusing cache directory {}: {why}", dir.display()),
            ))
        };
        let meta = std::fs::symlink_metadata(dir)?;
        if meta.file_type().is_symlink() {
            return refuse("it is a symbolic link");
        }
        if !meta.is_dir() {
            return refuse("it is not a directory");
        }
        if meta.uid() != Self::my_uid()? {
            return refuse("it is owned by another user");
        }
        if meta.mode() & 0o077 != 0 {
            return refuse("group or others can use it (want mode 0700)");
        }
        Ok(())
    }

    #[cfg(not(unix))]
    fn check_private(dir: &Path) -> std::io::Result<()> {
        if std::fs::symlink_metadata(dir)?.is_dir() {
            Ok(())
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                format!(
                    "refusing cache directory {}: not a directory",
                    dir.display()
                ),
            ))
        }
    }

    /// This process's effective uid, without `libc`: the owner of an
    /// anonymous file it has just created.
    #[cfg(unix)]
    fn my_uid() -> std::io::Result<u32> {
        Ok(Self::my_ids()?.0)
    }

    /// The uid and gid of an anonymous file this process has just created,
    /// without `libc`. The uid is the effective one. The gid is the one this
    /// process's new files get: its effective gid on Linux, the temp
    /// directory's group on macOS, where a file takes its directory's.
    ///
    /// # Errors
    ///
    /// The I/O error if the file cannot be created; `Unsupported` off Unix.
    pub(crate) fn my_ids() -> std::io::Result<(u32, u32)> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let meta = tempfile::tempfile()?.metadata()?;
            Ok((meta.uid(), meta.gid()))
        }
        #[cfg(not(unix))]
        Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod scratch_tests {
    use super::*;

    #[test]
    fn scratch__is_private_and_fresh() {
        let under = tempfile::tempdir().unwrap();
        let a = Scratch::new_in("bower-t-", under.path()).unwrap();
        let b = Scratch::new_in("bower-t-", under.path()).unwrap();
        assert_ne!(a.path(), b.path());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(a.path()).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700);
        }
    }

    #[test]
    fn scratch__is_removed_on_drop_unless_kept() {
        let under = tempfile::tempdir().unwrap();
        let dropped = Scratch::new_in("bower-t-", under.path()).unwrap();
        let gone = dropped.path().to_path_buf();
        drop(dropped);
        assert!(!gone.exists());

        let kept = Scratch::new_in("bower-t-", under.path()).unwrap().keep();
        assert!(kept.is_dir());
    }

    #[test]
    fn private_dir__creates_owner_only_and_accepts_its_own() {
        let under = tempfile::tempdir().unwrap();
        let dir = under.path().join("c");
        UserCache::private_dir(&dir).unwrap();
        // A second run finds it there and accepts it.
        UserCache::private_dir(&dir).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&dir).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700);
        }
    }

    #[cfg(unix)]
    #[test]
    fn private_dir__refuses_a_symlink_in_its_place() {
        let under = tempfile::tempdir().unwrap();
        let elsewhere = under.path().join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        let dir = under.path().join("c");
        std::os::unix::fs::symlink(&elsewhere, &dir).unwrap();
        let err = UserCache::private_dir(&dir).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied);
    }

    #[cfg(unix)]
    #[test]
    fn private_dir__refuses_a_directory_others_can_write() {
        use std::os::unix::fs::PermissionsExt;
        let under = tempfile::tempdir().unwrap();
        let dir = under.path().join("c");
        std::fs::create_dir(&dir).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o777)).unwrap();
        let err = UserCache::private_dir(&dir).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied);
    }

    #[test]
    fn book_key__two_books_two_keys() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert_ne!(
            UserCache::book_key(here),
            UserCache::book_key(&here.join("..").join("bower-core"))
        );
    }
}
