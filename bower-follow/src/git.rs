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

    /// The tree id `rev` names, or `None` when there is no such rev.
    ///
    /// # Errors
    ///
    /// When `git` cannot run.
    fn tree_id(&self, rev: &str) -> Result<Option<String>, FollowError>;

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

    /// The top of the working tree, where commands run and files are written.
    ///
    /// # Errors
    ///
    /// When this is not a git repository with a working tree.
    fn top(&self) -> Result<PathBuf, FollowError>;

    /// What changed from `from` to `to`, as `next` shows it before writing;
    /// only `paths` when any are given.
    ///
    /// # Errors
    ///
    /// When `git` fails.
    fn diff_between(
        &self,
        from: &str,
        to: &str,
        stat: bool,
        paths: &[String],
    ) -> Result<String, FollowError>;

    /// Paths with changes to tracked files, staged or not, and untracked files.
    ///
    /// # Errors
    ///
    /// When `git` fails.
    fn dirty(&self) -> Result<Vec<String>, FollowError>;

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

    /// The working tree against `rev`, leaving out `exclude` — every file,
    /// whether or not the reader's index knows it: `next` writes files the
    /// index has never seen, and they belong in the diff.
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
        self.output_with(args, None)
    }

    /// Run `git`, with `GIT_INDEX_FILE` pointed at `index` when given.
    fn output_with(&self, args: &[&str], index: Option<&Path>) -> Result<Output, FollowError> {
        let mut cmd = Command::new("git");
        cmd.arg("-C").arg(&self.dir).args(args);
        if let Some(index) = index {
            cmd.env("GIT_INDEX_FILE", index);
        }
        cmd.output()
            .map_err(|e| FollowError::Io(format!("cannot run git: {e}")))
    }

    fn run_with(&self, args: &[&str], index: &Path) -> Result<Vec<u8>, FollowError> {
        let out = self.output_with(args, Some(index))?;
        if out.status.success() {
            Ok(out.stdout)
        } else {
            Err(Self::failed(args, &out))
        }
    }

    /// `diff` in a throwaway index: `rev`'s tree, plus every untracked,
    /// unignored file marked intent-to-add, which writes no object. The
    /// reader's own index is never touched (requirement 3).
    fn diff_in(
        &self,
        index: &Path,
        rev: &str,
        stat: bool,
        exclude: &[&str],
    ) -> Result<String, FollowError> {
        self.run_with(&["read-tree", rev], index)?;
        let new = Self::nul_list(
            &self.run_with(&["ls-files", "--others", "--exclude-standard", "-z"], index)?,
        );
        if !new.is_empty() {
            let mut args = vec!["add", "--intent-to-add", "--"];
            args.extend(new.iter().map(String::as_str));
            self.run_with(&args, index)?;
        }
        let excluded: Vec<String> = exclude.iter().map(|p| format!(":(exclude){p}")).collect();
        let mut args = vec!["diff"];
        if stat {
            args.push("--stat");
        }
        args.extend([rev, "--", "."]);
        args.extend(excluded.iter().map(String::as_str));
        self.run_with(&args, index).map(Self::text)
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

    fn tree_id(&self, rev: &str) -> Result<Option<String>, FollowError> {
        let spec = format!("{rev}^{{tree}}");
        let out = self.output(&["rev-parse", "--verify", "--quiet", &spec])?;
        Ok(out
            .status
            .success()
            .then(|| Self::text(out.stdout).trim().to_string()))
    }

    fn is_ancestor(&self, ancestor: &str, rev: &str) -> Result<bool, FollowError> {
        self.ask(&["merge-base", "--is-ancestor", ancestor, rev])
    }

    fn git_dir(&self) -> Result<PathBuf, FollowError> {
        let out = Self::text(self.run(&["rev-parse", "--absolute-git-dir"])?);
        Ok(PathBuf::from(out.trim_end()))
    }

    fn top(&self) -> Result<PathBuf, FollowError> {
        let out = Self::text(self.run(&["rev-parse", "--show-toplevel"])?);
        Ok(PathBuf::from(out.trim_end()))
    }

    fn diff_between(
        &self,
        from: &str,
        to: &str,
        stat: bool,
        paths: &[String],
    ) -> Result<String, FollowError> {
        let mut args = vec!["diff"];
        if stat {
            args.push("--stat");
        }
        args.extend([from, to, "--"]);
        args.extend(paths.iter().map(String::as_str));
        self.run(&args).map(Self::text)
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
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let index =
            std::env::temp_dir().join(format!("bower-follow-index-{}-{nanos}", std::process::id()));
        let result = self.diff_in(&index, rev, stat, exclude);
        let _ = std::fs::remove_file(&index);
        result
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
#[allow(clippy::unwrap_used)]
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
        /// rev → tree id, for `tree_id`.
        pub tree_ids: BTreeMap<String, String>,
        /// `is_ancestor` answers no: the clone's tags are stale.
        pub stale: bool,
        /// What `diff` answers: empty means the tree is canonical.
        pub diff: String,
        pub branches: RefCell<BTreeSet<String>>,
        pub git_dir: PathBuf,
        /// The working tree `next` writes into.
        pub top: PathBuf,
        /// Every call, as `"verb arg…"`.
        pub calls: RefCell<Vec<String>>,
    }

    impl FakeGit {
        /// A repository whose working tree is `dir` and git directory `dir/.git`.
        pub(crate) fn with_git_dir(dir: &Path) -> FakeGit {
            std::fs::create_dir_all(dir.join(".git")).unwrap();
            FakeGit {
                git_dir: dir.join(".git"),
                top: dir.to_path_buf(),
                ..FakeGit::default()
            }
        }

        pub(crate) fn file(mut self, rev: &str, path: &str, text: &str) -> FakeGit {
            self.files
                .insert((rev.into(), path.into()), text.as_bytes().to_vec());
            self
        }

        /// The working tree as `rev`'s, file by file.
        pub(crate) fn check_out(&self, rev: &str) {
            for ((r, path), bytes) in &self.files {
                if r == rev {
                    let p = self.top.join(path);
                    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
                    std::fs::write(p, bytes).unwrap();
                }
            }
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

        fn tree_id(&self, rev: &str) -> Result<Option<String>, FollowError> {
            self.call(format!("tree_id {rev}"));
            Ok(self.tree_ids.get(rev).cloned())
        }

        fn is_ancestor(&self, ancestor: &str, rev: &str) -> Result<bool, FollowError> {
            self.call(format!("is_ancestor {ancestor} {rev}"));
            Ok(!self.stale)
        }

        fn git_dir(&self) -> Result<PathBuf, FollowError> {
            self.call("git_dir".into());
            Ok(self.git_dir.clone())
        }

        fn top(&self) -> Result<PathBuf, FollowError> {
            self.call("top".into());
            Ok(self.top.clone())
        }

        fn diff_between(
            &self,
            from: &str,
            to: &str,
            stat: bool,
            paths: &[String],
        ) -> Result<String, FollowError> {
            self.call(format!(
                "diff_between {from} {to} {stat} {}",
                paths.join(",")
            ));
            Ok(String::new())
        }

        fn dirty(&self) -> Result<Vec<String>, FollowError> {
            self.call("dirty".into());
            Ok(self.dirty.clone())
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
            Ok(self.diff.clone())
        }

        fn clone_into(&self, url: &str, dir: &Path) -> Result<Self, FollowError> {
            self.call(format!("clone_into {url} {}", dir.display()));
            Ok(FakeGit {
                files: self.files.clone(),
                git_dir: self.git_dir.clone(),
                top: self.top.clone(),
                ..FakeGit::default()
            })
        }
    }
}
