//! The one side-effect seam: every question `bower-follow` asks of the
//! repository, and the two things it may do to it besides writing files.
//!
//! [`ShellGit`] runs the reader's own `git` (Decision 10): it reads packed
//! refs, which a fresh clone always has, and links nothing. Tests use a fake
//! that records every call, which is how the suite proves nothing ever
//! pushes, fetches, or commits.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::error::FollowError;

/// A tree, path by path: the bytes and whether the file is executable.
pub type Tree = BTreeMap<String, (Vec<u8>, bool)>;

/// What `bower-follow` asks of git. Nothing here pushes, fetches, commits, or
/// touches any ref but the `follow` branch.
pub trait Git {
    /// A file's bytes at `rev`, or `None` when `rev` or the path is missing.
    ///
    /// # Errors
    ///
    /// When `git` cannot run.
    fn show(&self, rev: &str, path: &str) -> Result<Option<Vec<u8>>, FollowError>;

    /// Every file at `rev`, with its exec bit.
    ///
    /// # Errors
    ///
    /// When `git` fails, including for an unknown `rev`.
    fn tree(&self, rev: &str) -> Result<Tree, FollowError>;

    /// Whether `ancestor` is reachable from `rev`.
    ///
    /// # Errors
    ///
    /// When `git` cannot run.
    fn is_ancestor(&self, ancestor: &str, rev: &str) -> Result<bool, FollowError>;

    /// The absolute git directory, where the state file lives.
    ///
    /// # Errors
    ///
    /// When this is not a git repository.
    fn git_dir(&self) -> Result<PathBuf, FollowError>;

    /// Paths with changes to tracked files, staged or not, and untracked files.
    ///
    /// # Errors
    ///
    /// When `git` fails.
    fn dirty(&self) -> Result<Vec<String>, FollowError>;

    /// Untracked, unignored files: the ones `git diff` cannot show.
    ///
    /// # Errors
    ///
    /// When `git` fails.
    fn untracked(&self) -> Result<Vec<String>, FollowError>;

    /// Whether the local branch exists.
    ///
    /// # Errors
    ///
    /// When `git` cannot run.
    fn branch_exists(&self, branch: &str) -> Result<bool, FollowError>;

    /// Create `branch` at `rev` and switch to it; `force` moves an existing one.
    /// `start` is its only caller.
    ///
    /// # Errors
    ///
    /// When `git` refuses.
    fn switch_new(&self, branch: &str, rev: &str, force: bool) -> Result<(), FollowError>;

    /// The working tree against `rev`, leaving out `exclude`.
    ///
    /// # Errors
    ///
    /// When `git` fails.
    fn diff(&self, rev: &str, stat: bool, exclude: &[&str]) -> Result<String, FollowError>;

    /// Clone `url` into `dir` and return a `Git` for the clone. `start <url>` is
    /// its only caller.
    ///
    /// # Errors
    ///
    /// When the clone fails.
    fn clone_into(&self, url: &str, dir: &Path) -> Result<Self, FollowError>
    where
        Self: Sized;
}

/// [`Git`] by running `git -C <dir>`.
#[derive(Clone, Debug)]
pub struct ShellGit {
    pub dir: PathBuf,
}

impl ShellGit {
    /// A `ShellGit` for the repository at (or above) `dir`.
    #[must_use]
    pub fn at(dir: impl Into<PathBuf>) -> ShellGit {
        ShellGit { dir: dir.into() }
    }

    fn output(&self, args: &[&str]) -> Result<Output, FollowError> {
        Command::new("git")
            .arg("-C")
            .arg(&self.dir)
            .args(args)
            .output()
            .map_err(|e| FollowError::Io(format!("cannot run git: {e}")))
    }

    /// Run `git`, returning stdout, or the failure with its stderr.
    fn run(&self, args: &[&str]) -> Result<Vec<u8>, FollowError> {
        let out = self.output(args)?;
        if out.status.success() {
            Ok(out.stdout)
        } else {
            Err(Self::failed(args, &out))
        }
    }

    /// Run `git` for a yes/no answer: exit 0 is yes, 1 is no.
    fn ask(&self, args: &[&str]) -> Result<bool, FollowError> {
        let out = self.output(args)?;
        match out.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => Err(Self::failed(args, &out)),
        }
    }

    fn failed(args: &[&str], out: &Output) -> FollowError {
        FollowError::Git {
            command: format!("git {}", args.join(" ")),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    fn text(bytes: Vec<u8>) -> String {
        String::from_utf8(bytes)
            .unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
    }

    fn nul_list(bytes: &[u8]) -> Vec<String> {
        bytes
            .split(|b| *b == 0)
            .filter(|s| !s.is_empty())
            .map(|s| String::from_utf8_lossy(s).into_owned())
            .collect()
    }
}

impl Git for ShellGit {
    fn show(&self, rev: &str, path: &str) -> Result<Option<Vec<u8>>, FollowError> {
        let spec = format!("{rev}:{path}");
        if !self.ask(&["rev-parse", "--verify", "--quiet", &spec])? {
            return Ok(None);
        }
        self.run(&["cat-file", "blob", &spec]).map(Some)
    }

    fn tree(&self, rev: &str) -> Result<Tree, FollowError> {
        let listing = self.run(&["ls-tree", "-r", "-z", rev])?;
        let mut tree = Tree::new();
        for entry in Self::nul_list(&listing) {
            // "<mode> <type> <sha>\t<path>"
            let Some((meta, path)) = entry.split_once('\t') else {
                continue;
            };
            let mut meta = meta.split(' ');
            let (Some(mode), Some("blob"), Some(sha)) = (meta.next(), meta.next(), meta.next())
            else {
                continue; // a submodule: not a file the book wrote
            };
            let bytes = self.run(&["cat-file", "blob", sha])?;
            tree.insert(path.to_string(), (bytes, mode == "100755"));
        }
        Ok(tree)
    }

    fn is_ancestor(&self, ancestor: &str, rev: &str) -> Result<bool, FollowError> {
        self.ask(&["merge-base", "--is-ancestor", ancestor, rev])
    }

    fn git_dir(&self) -> Result<PathBuf, FollowError> {
        let out = Self::text(self.run(&["rev-parse", "--absolute-git-dir"])?);
        Ok(PathBuf::from(out.trim_end()))
    }

    fn dirty(&self) -> Result<Vec<String>, FollowError> {
        let out = self.run(&["status", "--porcelain=v1", "-z"])?;
        let mut paths = Vec::new();
        let mut entries = Self::nul_list(&out).into_iter();
        while let Some(e) = entries.next() {
            if e.len() > 3 {
                paths.push(e[3..].to_string());
            }
            // A rename or copy is followed by its source path.
            if e.starts_with('R') || e.starts_with('C') {
                entries.next();
            }
        }
        Ok(paths)
    }

    fn untracked(&self) -> Result<Vec<String>, FollowError> {
        let out = self.run(&["ls-files", "--others", "--exclude-standard", "-z"])?;
        Ok(Self::nul_list(&out))
    }

    fn branch_exists(&self, branch: &str) -> Result<bool, FollowError> {
        let full = format!("refs/heads/{branch}");
        self.ask(&["rev-parse", "--verify", "--quiet", &full])
    }

    fn switch_new(&self, branch: &str, rev: &str, force: bool) -> Result<(), FollowError> {
        let flag = if force { "-C" } else { "-c" };
        self.run(&["switch", "--quiet", flag, branch, rev])
            .map(|_| ())
    }

    fn diff(&self, rev: &str, stat: bool, exclude: &[&str]) -> Result<String, FollowError> {
        let excluded: Vec<String> = exclude.iter().map(|p| format!(":(exclude){p}")).collect();
        let mut args = vec!["diff"];
        if stat {
            args.push("--stat");
        }
        args.extend([rev, "--", "."]);
        args.extend(excluded.iter().map(String::as_str));
        self.run(&args).map(Self::text)
    }

    fn clone_into(&self, url: &str, dir: &Path) -> Result<Self, FollowError> {
        let out = Command::new("git")
            .arg("clone")
            .arg("--quiet")
            .arg(url)
            .arg(dir)
            .output()
            .map_err(|e| FollowError::Io(format!("cannot run git: {e}")))?;
        if !out.status.success() {
            return Err(FollowError::Git {
                command: format!("git clone {url} {}", dir.display()),
                stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
            });
        }
        Ok(ShellGit::at(dir))
    }
}

/// A [`Git`] with no repository behind it: files and refs are whatever the
/// test says, and every call is recorded by name.
#[cfg(test)]
pub(crate) mod fake {
    use std::cell::RefCell;
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Path, PathBuf};

    use super::{Git, Tree};
    use crate::error::FollowError;

    #[derive(Default)]
    pub(crate) struct FakeGit {
        /// `(rev, path)` → bytes.
        pub files: BTreeMap<(String, String), Vec<u8>>,
        pub dirty: Vec<String>,
        pub untracked: Vec<String>,
        pub branches: RefCell<BTreeSet<String>>,
        pub git_dir: PathBuf,
        /// Every call, as `"verb arg…"`.
        pub calls: RefCell<Vec<String>>,
    }

    impl FakeGit {
        pub(crate) fn with_git_dir(dir: &Path) -> FakeGit {
            FakeGit {
                git_dir: dir.to_path_buf(),
                ..FakeGit::default()
            }
        }

        pub(crate) fn file(mut self, rev: &str, path: &str, text: &str) -> FakeGit {
            self.files
                .insert((rev.into(), path.into()), text.as_bytes().to_vec());
            self
        }

        fn call(&self, what: String) {
            self.calls.borrow_mut().push(what);
        }
    }

    impl Git for FakeGit {
        fn show(&self, rev: &str, path: &str) -> Result<Option<Vec<u8>>, FollowError> {
            self.call(format!("show {rev}:{path}"));
            Ok(self.files.get(&(rev.into(), path.into())).cloned())
        }

        fn tree(&self, rev: &str) -> Result<Tree, FollowError> {
            self.call(format!("tree {rev}"));
            Ok(self
                .files
                .iter()
                .filter(|((r, _), _)| r == rev)
                .map(|((_, p), b)| (p.clone(), (b.clone(), false)))
                .collect())
        }

        fn is_ancestor(&self, ancestor: &str, rev: &str) -> Result<bool, FollowError> {
            self.call(format!("is_ancestor {ancestor} {rev}"));
            Ok(true)
        }

        fn git_dir(&self) -> Result<PathBuf, FollowError> {
            self.call("git_dir".into());
            Ok(self.git_dir.clone())
        }

        fn dirty(&self) -> Result<Vec<String>, FollowError> {
            self.call("dirty".into());
            Ok(self.dirty.clone())
        }

        fn untracked(&self) -> Result<Vec<String>, FollowError> {
            self.call("untracked".into());
            Ok(self.untracked.clone())
        }

        fn branch_exists(&self, branch: &str) -> Result<bool, FollowError> {
            self.call(format!("branch_exists {branch}"));
            Ok(self.branches.borrow().contains(branch))
        }

        fn switch_new(&self, branch: &str, rev: &str, force: bool) -> Result<(), FollowError> {
            self.call(format!("switch_new {branch} {rev} {force}"));
            self.branches.borrow_mut().insert(branch.into());
            Ok(())
        }

        fn diff(&self, rev: &str, stat: bool, exclude: &[&str]) -> Result<String, FollowError> {
            self.call(format!("diff {rev} {stat} {}", exclude.join(",")));
            Ok(String::new())
        }

        fn clone_into(&self, url: &str, dir: &Path) -> Result<Self, FollowError> {
            self.call(format!("clone_into {url} {}", dir.display()));
            Ok(FakeGit {
                files: self.files.clone(),
                git_dir: self.git_dir.clone(),
                ..FakeGit::default()
            })
        }
    }
}
