//! Turning a kernel `TreeState` into files — on disk, or on the way into a git
//! object database.
//!
//! Two callers need the same rules: `replay` writes trees into git and the
//! final step into a working tree; `verify` writes every step into a scratch
//! directory to run a compiler against it. The rules that matter — what counts
//! as executable, how a directory is emptied first — live here so the two
//! cannot drift.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use bower_core::prelude::{FileBody, TreeState};

/// One file destined for disk or a tree: its bytes, and whether it is
/// executable.
pub type Blobs = BTreeMap<String, (Vec<u8>, bool)>;

/// Reading a file a chapter names, from inside the book.
pub struct BookFile;

impl BookFile {
    /// The bytes of `rel` under `root`, through [`BookPath`]: refused when its
    /// spelling leaves the book, or when any part of it is a symlink.
    ///
    /// A symlink in a cloned book spells a safe path and points anywhere, and
    /// what is read here can end up in a pushed repository. A link that stays
    /// inside the book is refused too (EPIC-29, Q1): there is then no
    /// canonicalization to get right, and no "inside" to define.
    ///
    /// # Errors
    ///
    /// [`std::io::ErrorKind::InvalidInput`] for a path that leaves the book or
    /// passes through a symlink, and any read error, `NotFound` included, as
    /// it comes.
    pub fn read(root: &Path, rel: &str) -> std::io::Result<Vec<u8>> {
        BookPath::resolve(root, rel)?.read()
    }
}

/// A path a book named, checked and confined to the book (EPIC-29).
///
/// [`Materialize::check_path`] judges the spelling. This adds the one thing
/// spelling cannot show: every part of the path, below `root`, is looked at
/// with `symlink_metadata`, and a symlink anywhere is refused, wherever it
/// points. `root` itself is the operator's, and is not judged.
#[derive(Debug)]
pub struct BookPath {
    path: PathBuf,
    /// The device and inode `resolve` saw, so `read` can tell when the file
    /// was swapped for a link in between.
    id: Option<(u64, u64)>,
}

impl BookPath {
    /// `rel` under `root`, refused if its spelling is unsafe or any part of it
    /// is a symlink. A missing path is `NotFound`, not a refusal.
    ///
    /// # Errors
    ///
    /// [`std::io::ErrorKind::InvalidInput`] naming the path, or the error
    /// `symlink_metadata` gave.
    pub fn resolve(root: &Path, rel: &str) -> std::io::Result<Self> {
        Materialize::check_path(rel)?;
        let mut path = root.to_path_buf();
        let mut last = None;
        for part in rel.split('/').filter(|c| !c.is_empty() && *c != ".") {
            path.push(part);
            let meta = std::fs::symlink_metadata(&path)?;
            if meta.file_type().is_symlink() {
                return Err(Self::link_refused(&path));
            }
            last = Some(meta);
        }
        Ok(Self {
            id: last.as_ref().and_then(Self::identity),
            path,
        })
    }

    /// Where the path is on disk.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The file's bytes, refused if it is no longer the file `resolve` saw.
    ///
    /// Opening follows a link, so a file swapped for one after `resolve`
    /// would be read through it. Comparing the opened file's device and inode
    /// with what `resolve` saw catches that. A directory swapped in the middle
    /// of the path is not caught: that needs a local writer inside the book,
    /// and EPIC-29 accepts it.
    ///
    /// # Errors
    ///
    /// [`std::io::ErrorKind::InvalidInput`] if the file changed, or any read
    /// error.
    pub fn read(&self) -> std::io::Result<Vec<u8>> {
        let mut file = std::fs::File::open(&self.path)?;
        if Self::identity(&file.metadata()?) != self.id {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("{} changed while it was being read", self.path.display()),
            ));
        }
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(&mut file, &mut bytes)?;
        Ok(bytes)
    }

    /// The bytes of `path`, a file a [`BookTree`] walk listed, refused if it
    /// is a symlink now. For callers that hold a path, not a book-relative
    /// spelling.
    ///
    /// # Errors
    ///
    /// As [`Self::read`].
    pub fn read_listed(path: &Path) -> std::io::Result<Vec<u8>> {
        let meta = std::fs::symlink_metadata(path)?;
        if meta.file_type().is_symlink() {
            return Err(Self::link_refused(path));
        }
        Self {
            path: path.to_path_buf(),
            id: Self::identity(&meta),
        }
        .read()
    }

    fn link_refused(path: &Path) -> std::io::Error {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!(
                "{} is a symbolic link; bower refuses links in a book",
                path.display()
            ),
        )
    }

    #[cfg(unix)]
    #[allow(clippy::unnecessary_wraps)] // the non-Unix twin has nothing to say
    fn identity(meta: &std::fs::Metadata) -> Option<(u64, u64)> {
        use std::os::unix::fs::MetadataExt;
        Some((meta.dev(), meta.ino()))
    }

    #[cfg(not(unix))]
    fn identity(_meta: &std::fs::Metadata) -> Option<(u64, u64)> {
        None
    }
}

/// A directory walk that never follows a symlink (EPIC-29).
///
/// `DirEntry::file_type` does not follow links, unlike `Path::is_dir` and
/// `fs::read`, so a link is seen as a link, and a link cycle cannot recurse.
pub struct BookTree;

impl BookTree {
    /// Every regular file under `root`, as a `/`-separated path relative to
    /// it, sorted. Any symlink is an error that names it. With `skip_dot`,
    /// entries whose name starts with `.` are left out and not walked.
    /// Sockets, FIFOs and devices are left out.
    ///
    /// # Errors
    ///
    /// [`std::io::ErrorKind::InvalidInput`] for a symlink, or a read failure.
    pub fn files(root: &Path, skip_dot: bool) -> std::io::Result<Vec<String>> {
        let mut out = Vec::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir)? {
                let entry = entry?;
                if skip_dot && entry.file_name().to_string_lossy().starts_with('.') {
                    continue;
                }
                let path = entry.path();
                let kind = entry.file_type()?;
                if kind.is_symlink() {
                    return Err(BookPath::link_refused(&path));
                } else if kind.is_dir() {
                    stack.push(path);
                } else if kind.is_file() {
                    let rel = path.strip_prefix(root).unwrap_or(&path);
                    out.push(
                        rel.components()
                            .map(|c| c.as_os_str().to_string_lossy())
                            .collect::<Vec<_>>()
                            .join("/"),
                    );
                }
            }
        }
        out.sort();
        Ok(out)
    }
}

/// Writing a planned tree to disk: paths checked, blobs written, modes set.
pub struct Materialize;

impl Materialize {
    /// A tree's files as bytes, with the executable bit inferred from a shebang.
    ///
    /// The kernel does not model file modes — `FileBody` is text or bytes
    /// (`bower-core/src/tree.rs:15`) — so the rule has to live outside it. A file
    /// that opens `#!` is executable; nothing else is. That covers
    /// `bin/security-scan`, which the generated `Makefile` invokes directly.
    #[must_use]
    pub fn blobs_of(tree: &TreeState) -> Blobs {
        tree.0
            .iter()
            .map(|(path, body)| {
                let (bytes, exec) = match body {
                    FileBody::Text(t) => (t.clone().into_bytes(), t.starts_with("#!")),
                    FileBody::Binary(b) => (b.clone(), false),
                };
                (path.clone(), (bytes, exec))
            })
            .collect()
    }

    /// Every file under `root`, recursively, keyed by its path relative to `root`.
    ///
    /// Walked with [`BookTree`], so a symlink anywhere under `root` is an
    /// error, and a link cycle cannot hang the walk.
    ///
    /// # Errors
    ///
    /// A symlink, or any read failure, with the offending path attached by
    /// the caller.
    pub fn read_dir_recursive(root: &Path) -> std::io::Result<Blobs> {
        let mut out = Blobs::new();
        for rel in BookTree::files(root, false)? {
            let bytes = BookPath::read_listed(&root.join(&rel))?;
            let exec = bytes.starts_with(b"#!");
            out.insert(rel, (bytes, exec));
        }
        Ok(out)
    }

    /// A repo's configured `template` directory, read: resolved under
    /// `book_root` with [`BookPath`], then walked with [`BookTree`]. The one
    /// read `replay`, `verify` and `repl` share.
    ///
    /// # Errors
    ///
    /// `InvalidInput` for a directory whose spelling leaves the book, that
    /// passes through a symlink, or holds one; any read failure otherwise.
    pub fn template(book_root: &Path, dir: &Path) -> std::io::Result<Blobs> {
        let rel = dir.to_str().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("template directory {} is not UTF-8", dir.display()),
            )
        })?;
        Self::read_dir_recursive(BookPath::resolve(book_root, rel)?.path())
    }

    /// Reject any repo path that would let a book write outside the directory it
    /// was given.
    ///
    /// A book is data, and `file="…"` in a directive is book-controlled. Two shapes
    /// escape a `dir.join(path)`:
    ///
    /// * a `..` component, which climbs out; and
    /// * an **absolute** path, which is worse — `Path::join` silently *discards*
    ///   its base when the argument is absolute, so `/etc/cron.d/x` escapes with no
    ///   traversal sequence to notice.
    ///
    /// Windows separators and drive prefixes are refused too, because a `..\` is a
    /// `..` on the platform that matters and a book should not carry either.
    ///
    /// A `.git` component is refused as well, in any case (`.GIT` *is* `.git` on
    /// macOS). It stays inside the directory, but `replay` writes the worktree
    /// after `gix::init`, so `.git/hooks/pre-commit` would land as a live,
    /// executable hook and `.git/config` would rewrite the repository. Git itself
    /// refuses to track such a path, so no honest book has one.
    ///
    /// The kernel is unchanged by this: it keeps producing whatever the book says.
    /// Refusing to *act* on it is the I/O layer's job, and this is the I/O layer.
    ///
    /// # Errors
    ///
    /// [`std::io::ErrorKind::InvalidInput`], naming the offending path.
    pub fn check_path(path: &str) -> std::io::Result<()> {
        let bad = |why: &str| {
            Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("unsafe path in book: `{path}` — {why}"),
            ))
        };

        if path.is_empty() {
            return bad("empty");
        }
        if path.contains('\\') {
            return bad("contains a backslash");
        }
        // Absolute in the POSIX sense, or a Windows drive or UNC prefix.
        if path.starts_with('/') || Path::new(path).is_absolute() {
            return bad("is absolute");
        }
        let drive = path.as_bytes();
        if drive.len() >= 2 && drive[1] == b':' && drive[0].is_ascii_alphabetic() {
            return bad("has a drive prefix");
        }
        if path.split('/').any(|c| c == "..") {
            return bad("climbs above the repository root");
        }
        if path.split('/').any(|c| c.eq_ignore_ascii_case(".git")) {
            return bad("writes into a `.git` directory");
        }
        Ok(())
    }

    /// [`Materialize::check_path`] for every path in a tree.
    ///
    /// # Errors
    ///
    /// The first offending path, so a book author fixes one thing at a time.
    pub fn check_all(blobs: &Blobs) -> std::io::Result<()> {
        for path in blobs.keys() {
            Self::check_path(path)?;
        }
        Ok(())
    }

    /// Write `blobs` into `dir`, leaving anything already there alone.
    ///
    /// This is the form `replay` needs: the target directory holds a `.git` that
    /// must survive.
    ///
    /// # Errors
    ///
    /// Any filesystem failure while creating directories or writing files.
    pub fn write_files(dir: &Path, blobs: &Blobs) -> std::io::Result<()> {
        Self::check_all(blobs)?;
        for (path, (bytes, exec)) in blobs {
            let target = dir.join(path);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&target, bytes)?;
            Self::set_executable(&target, *exec)?;
        }
        Ok(())
    }

    /// Write `blobs` into `dir`, removing whatever was there first.
    ///
    /// Emptying the directory is the point, not a convenience: a verifier that
    /// leaves step N's files behind would let a deleted file appear to survive into
    /// step N+1, and the book's `op="delete"` steps would silently stop meaning
    /// anything. Never call this on a directory holding a `.git` you want to keep —
    /// that is what [`Materialize::write_files`] is for.
    ///
    /// # Errors
    ///
    /// Any filesystem failure while clearing, creating, or writing.
    pub fn write_tree_to_disk(dir: &Path, blobs: &Blobs) -> std::io::Result<()> {
        // Before the wipe, not after: a check on the far side of `remove_dir_all`
        // would destroy the caller's directory on its way to refusing.
        Self::check_all(blobs)?;
        if dir.exists() {
            std::fs::remove_dir_all(dir)?;
        }
        std::fs::create_dir_all(dir)?;
        Self::write_files(dir, blobs)
    }

    /// Set or clear a file's executable bit.
    ///
    /// # Errors
    ///
    /// Any failure to change the file's permissions.
    #[cfg(unix)]
    pub fn set_executable(path: &Path, exec: bool) -> std::io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let mode = if exec { 0o755 } else { 0o644 };
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
    }

    /// No-op off unix, where there is no executable bit to set.
    ///
    /// # Errors
    ///
    /// Never; the signature matches the unix version.
    #[cfg(not(unix))]
    pub fn set_executable(_path: &Path, _exec: bool) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod materialize_tests {
    use super::*;

    struct Fx;

    impl Fx {
        fn scratch(case: &str) -> std::path::PathBuf {
            let dir = std::env::temp_dir().join(format!("bower-materialize-{case}"));
            let _ = std::fs::remove_dir_all(&dir);
            dir
        }

        /// A book under a fresh scratch directory, with `files` written into it,
        /// and a file outside it that no read may reach.
        #[cfg(unix)]
        fn linked_book(
            case: &str,
            files: &[(&str, &str)],
        ) -> (std::path::PathBuf, std::path::PathBuf) {
            let base = Fx::scratch(case);
            let book = base.join("book");
            std::fs::create_dir_all(&book).unwrap();
            let outside = base.join("secret.txt");
            std::fs::write(&outside, "not the book's\n").unwrap();
            for (path, text) in files {
                let p = book.join(path);
                std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                std::fs::write(p, text).unwrap();
            }
            (book, outside)
        }

        fn tree(pairs: &[(&str, &str)]) -> TreeState {
            TreeState(
                pairs
                    .iter()
                    .map(|(p, t)| ((*p).to_string(), FileBody::Text((*t).to_string())))
                    .collect(),
            )
        }
    }

    #[test]
    fn book_path__reads_a_plain_file() {
        let dir = Fx::scratch("bookpath-plain");
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/a.md"), "hi").unwrap();
        let p = BookPath::resolve(&dir, "src/a.md").unwrap();
        assert_eq!(p.read().unwrap(), b"hi");
        assert_eq!(p.path(), dir.join("src/a.md"));
    }

    #[test]
    fn book_path__a_missing_file_is_not_found_not_a_refusal() {
        let dir = Fx::scratch("bookpath-missing");
        std::fs::create_dir_all(&dir).unwrap();
        let err = BookPath::resolve(&dir, "src/nope.md").err().unwrap();
        assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
    }

    #[test]
    fn book_path__keeps_check_path_s_spelling_rules() {
        let dir = Fx::scratch("bookpath-spelling");
        std::fs::create_dir_all(&dir).unwrap();
        for bad in ["../x", "/etc/passwd", ".git/config"] {
            let err = BookPath::resolve(&dir, bad).err().unwrap();
            assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput, "{bad}");
        }
    }

    /// Q1 (EPIC-29): a link is refused wherever it points, inside the book
    /// included.
    #[cfg(unix)]
    #[test]
    fn book_path__refuses_a_link_inside_the_book() {
        let (book, _) = Fx::linked_book("bookpath-link-in", &[("shared/a.rs", "x")]);
        std::fs::create_dir_all(book.join("code")).unwrap();
        std::os::unix::fs::symlink("../shared/a.rs", book.join("code/a.rs")).unwrap();
        let err = BookPath::resolve(&book, "code/a.rs").err().unwrap();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        assert!(err.to_string().contains("symbolic link"), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn book_path__refuses_a_link_out_of_the_book() {
        let (book, outside) = Fx::linked_book("bookpath-link-out", &[]);
        std::os::unix::fs::symlink(&outside, book.join("a.rs")).unwrap();
        let err = BookPath::resolve(&book, "a.rs").err().unwrap();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    }

    #[cfg(unix)]
    #[test]
    fn book_path__refuses_a_symlinked_parent_directory() {
        let (book, outside) = Fx::linked_book("bookpath-link-parent", &[]);
        std::os::unix::fs::symlink(outside.parent().unwrap(), book.join("src")).unwrap();
        let err = BookPath::resolve(&book, "src/secret.txt").err().unwrap();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    }

    /// The race `resolve` cannot see: a file swapped for a link after it was
    /// checked and before it is read.
    #[cfg(unix)]
    #[test]
    fn book_path__refuses_a_file_swapped_for_a_link_after_resolve() {
        let (book, outside) = Fx::linked_book("bookpath-swap", &[("a.rs", "mine")]);
        let p = BookPath::resolve(&book, "a.rs").unwrap();
        std::fs::remove_file(book.join("a.rs")).unwrap();
        std::os::unix::fs::symlink(&outside, book.join("a.rs")).unwrap();
        let err = p.read().unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput, "{err}");
    }

    #[test]
    fn book_tree__lists_files_sorted_and_slash_separated() {
        let dir = Fx::scratch("booktree-list");
        for p in ["b.txt", "a/z.txt", "a/b/c.txt", ".hidden/x"] {
            let f = dir.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, "x").unwrap();
        }
        assert_eq!(
            BookTree::files(&dir, false).unwrap(),
            [".hidden/x", "a/b/c.txt", "a/z.txt", "b.txt"]
        );
        assert_eq!(
            BookTree::files(&dir, true).unwrap(),
            ["a/b/c.txt", "a/z.txt", "b.txt"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn book_tree__refuses_a_file_link() {
        let (book, outside) = Fx::linked_book("booktree-file-link", &[("a.txt", "x")]);
        std::os::unix::fs::symlink(&outside, book.join("b.txt")).unwrap();
        let err = BookTree::files(&book, false).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        assert!(err.to_string().contains("b.txt"), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn book_tree__refuses_a_directory_link() {
        let (book, outside) = Fx::linked_book("booktree-dir-link", &[]);
        std::os::unix::fs::symlink(outside.parent().unwrap(), book.join("d")).unwrap();
        assert!(BookTree::files(&book, false).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn book_tree__a_link_cycle_is_an_error_not_a_hang() {
        let (book, _) = Fx::linked_book("booktree-cycle", &[("d/a.txt", "x")]);
        std::os::unix::fs::symlink("..", book.join("d/loop")).unwrap();
        assert!(BookTree::files(&book, false).is_err());
        assert!(Materialize::read_dir_recursive(&book).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn book_tree__a_link_in_a_skipped_dot_directory_is_not_walked() {
        let (book, outside) = Fx::linked_book("booktree-dot-link", &[("a.txt", "x")]);
        std::fs::create_dir_all(book.join(".cache")).unwrap();
        std::os::unix::fs::symlink(&outside, book.join(".cache/s")).unwrap();
        assert_eq!(BookTree::files(&book, true).unwrap(), ["a.txt"]);
        assert!(BookTree::files(&book, false).is_err());
    }

    #[test]
    fn template__a_configured_directory_is_read_through_book_path() {
        let dir = Fx::scratch("template-read");
        std::fs::create_dir_all(dir.join("template/bin")).unwrap();
        std::fs::write(dir.join("template/bin/scan"), "#!/bin/sh\n").unwrap();
        let blobs = Materialize::template(&dir, Path::new("template")).unwrap();
        assert!(blobs.get("bin/scan").unwrap().1, "a shebang is executable");
        let err = Materialize::template(&dir, Path::new("../elsewhere")).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    }

    #[cfg(unix)]
    #[test]
    fn template__a_symlinked_template_directory_is_refused() {
        let (book, outside) = Fx::linked_book("template-link", &[]);
        std::os::unix::fs::symlink(outside.parent().unwrap(), book.join("template")).unwrap();
        let err = Materialize::template(&book, Path::new("template")).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    }

    #[test]
    fn check_path__accepts_ordinary_nested_paths() {
        for ok in [
            "Cargo.toml",
            "src/lib.rs",
            ".github/workflows/ci.yml",
            "bin/scan",
        ] {
            assert!(
                Materialize::check_path(ok).is_ok(),
                "{ok} should be allowed"
            );
        }
    }

    #[test]
    fn check_path__rejects_parent_components() {
        for bad in ["../x", "a/../../x", "src/../../../etc/passwd", ".."] {
            assert!(
                Materialize::check_path(bad).is_err(),
                "{bad} must be refused"
            );
        }
    }

    #[test]
    fn check_path__rejects_absolute_paths() {
        // The nastier variant: `Path::join` *discards* its base when given an
        // absolute path, so this escapes with no `..` to grep for.
        for bad in ["/etc/passwd", "/tmp/x", "//server/share"] {
            assert!(
                Materialize::check_path(bad).is_err(),
                "{bad} must be refused"
            );
        }
    }

    #[test]
    fn check_path__rejects_windows_shapes() {
        for bad in ["C:\\Windows\\x", "..\\x", "a\\..\\b", "\\\\server\\share"] {
            assert!(
                Materialize::check_path(bad).is_err(),
                "{bad} must be refused"
            );
        }
    }

    #[test]
    fn check_path__rejects_the_git_directory() {
        // `replay` writes the worktree into a directory `gix::init` has already
        // made, so `.git/hooks/pre-commit` would land as a live, executable
        // hook. Case-folded too: on macOS `.GIT` *is* `.git`.
        for bad in [
            ".git",
            ".git/HEAD",
            ".git/config",
            ".git/index",
            ".git/hooks/pre-commit",
            ".GIT/hooks/pre-commit",
            "vendor/.git/config",
        ] {
            assert!(
                Materialize::check_path(bad).is_err(),
                "{bad} must be refused"
            );
        }
        for ok in [".gitignore", ".github/x", ".gitattributes", "a.git/b"] {
            assert!(
                Materialize::check_path(ok).is_ok(),
                "{ok} should be allowed"
            );
        }
    }

    #[test]
    fn write_files__refuses_the_git_directory() {
        let dir = Fx::scratch("githook");
        std::fs::create_dir_all(dir.join(".git/hooks")).unwrap();
        let mut blobs = Blobs::new();
        blobs.insert(
            ".git/hooks/pre-commit".to_string(),
            (b"#!/bin/sh\necho pwned\n".to_vec(), true),
        );

        let err = Materialize::write_files(&dir, &blobs).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        assert!(
            !dir.join(".git/hooks/pre-commit").exists(),
            "the hook was written despite the refusal"
        );
    }

    #[test]
    fn write_files__refuses_to_escape_its_directory() {
        let dir = Fx::scratch("escape");
        std::fs::create_dir_all(&dir).unwrap();
        let mut blobs = Blobs::new();
        blobs.insert("../ESCAPED.txt".to_string(), (b"no".to_vec(), false));

        let err = Materialize::write_files(&dir, &blobs).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        assert!(
            !dir.parent().unwrap().join("ESCAPED.txt").exists(),
            "the file was written despite the refusal"
        );
    }

    #[test]
    fn write_tree_to_disk__refuses_before_clearing_the_directory() {
        // Order matters: a check after the wipe would destroy the caller's
        // directory on the way to refusing.
        let dir = Fx::scratch("nowipe");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("keep.txt"), "important").unwrap();

        let mut blobs = Blobs::new();
        blobs.insert("/etc/passwd".to_string(), (b"no".to_vec(), false));

        assert!(Materialize::write_tree_to_disk(&dir, &blobs).is_err());
        assert!(
            dir.join("keep.txt").exists(),
            "the directory was wiped before the path was checked"
        );
    }

    #[test]
    fn blobs_of__marks_shebang_scripts_executable() {
        let blobs = Materialize::blobs_of(&Fx::tree(&[
            ("bin/scan", "#!/usr/bin/env bash\nexit 0\n"),
            ("README.md", "# hi\n"),
        ]));
        assert!(blobs["bin/scan"].1, "a shebang script must be executable");
        assert!(!blobs["README.md"].1, "prose must not be executable");
    }

    #[test]
    fn materialize__writes_nested_paths() {
        let dir = Fx::scratch("nested");
        Materialize::write_tree_to_disk(
            &dir,
            &Materialize::blobs_of(&Fx::tree(&[(".github/workflows/ci.yml", "name: ci\n")])),
        )
        .unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join(".github/workflows/ci.yml")).unwrap(),
            "name: ci\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn materialize__sets_the_executable_bit() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Fx::scratch("exec");
        Materialize::write_tree_to_disk(
            &dir,
            &Materialize::blobs_of(&Fx::tree(&[
                ("bin/scan", "#!/bin/sh\nexit 0\n"),
                ("plain.txt", "hello\n"),
            ])),
        )
        .unwrap();
        let mode = |p: &str| std::fs::metadata(dir.join(p)).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode("bin/scan"), 0o755);
        assert_eq!(mode("plain.txt"), 0o644);
    }

    #[test]
    fn materialize__removes_what_was_there_before() {
        let dir = Fx::scratch("clean");
        Materialize::write_tree_to_disk(
            &dir,
            &Materialize::blobs_of(&Fx::tree(&[("gone.txt", "x\n")])),
        )
        .unwrap();
        assert!(dir.join("gone.txt").exists());

        Materialize::write_tree_to_disk(
            &dir,
            &Materialize::blobs_of(&Fx::tree(&[("kept.txt", "y\n")])),
        )
        .unwrap();
        assert!(dir.join("kept.txt").exists());
        assert!(
            !dir.join("gone.txt").exists(),
            "a stale file survived; `op=\"delete\"` steps would stop meaning anything"
        );
    }

    #[test]
    fn read_dir_recursive__round_trips_what_was_written() {
        let dir = Fx::scratch("roundtrip");
        let blobs = Materialize::blobs_of(&Fx::tree(&[
            ("a/b/c.txt", "deep\n"),
            ("bin/run", "#!/bin/sh\n"),
        ]));
        Materialize::write_tree_to_disk(&dir, &blobs).unwrap();
        assert_eq!(Materialize::read_dir_recursive(&dir).unwrap(), blobs);
    }
}
