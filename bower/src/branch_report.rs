//! Fetching a remote branch's tip tree without `git archive --remote`.
//!
//! `bin/check-branches` exports a *local* branch's tree with a plain `git
//! archive <sha> | tar -x -m -C tree` — no checkout, no worktree, nothing
//! but the committed tree landing on disk. A `branch-report` over a book's
//! GitHub remote wants the same thing for branches that live only there, but
//! GitHub's git server disables `git-upload-archive`, so `git archive
//! --remote=<url>` is refused outright. The only operation GitHub does allow
//! is a real `git fetch`, so this module fetches each branch into a scratch
//! bare repo first and then runs the same local `archive | tar` the script
//! already trusted — `archive`'s remote replaced by that scratch repo's own,
//! now-local, history.

use std::fmt;
use std::io::Read as _;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::verify::VerifyError;

/// Why fetching or exporting a branch's tree failed.
#[derive(Debug)]
pub enum BranchReportError {
    /// `git fetch`/`git archive` failed, or the branch is unknown.
    Fetch {
        branch: String,
        reason: String,
    },
    Verify(VerifyError),
}

impl fmt::Display for BranchReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fetch { branch, reason } => write!(f, "fetching `{branch}`: {reason}"),
            Self::Verify(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for BranchReportError {}

/// Fetch `branch`'s tip tree from `remote` into `dest` (emptied first,
/// `target/` kept — `bin/check-branches`'s own export discipline, so a
/// dependency compiled for one branch does not have to compile again for
/// the next), via a scratch bare repo at `scratch_bare`, created once and
/// reused across every branch of the same remote so a shared-history pack
/// is fetched once rather than once per branch. Returns the tip's SHA as
/// hex.
///
/// # Errors
///
/// Returns [`BranchReportError::Fetch`] if the scratch repo cannot be
/// created, the fetch fails (including because `branch` does not exist on
/// `remote`), or the archive/extract step fails.
pub fn fetch_branch_tree(
    remote: &str,
    branch: &str,
    scratch_bare: &Path,
    dest: &Path,
) -> Result<String, BranchReportError> {
    let fail = |reason: String| BranchReportError::Fetch {
        branch: branch.to_string(),
        reason,
    };

    ensure_scratch_bare(scratch_bare).map_err(fail)?;

    // `GIT_TERMINAL_PROMPT=0` turns a hung auth prompt into a fast failure —
    // there is no terminal here to answer it anyway.
    let (ok, _, stderr) = git_in(
        scratch_bare,
        &["fetch", remote, branch],
        &[("GIT_TERMINAL_PROMPT", "0")],
    )
    .map_err(&fail)?;
    if !ok {
        return Err(fail(stderr));
    }

    let (ok, stdout, stderr) =
        git_in(scratch_bare, &["rev-parse", "FETCH_HEAD"], &[]).map_err(&fail)?;
    if !ok {
        return Err(fail(stderr));
    }
    let sha = stdout.trim().to_string();

    empty_except_target(dest).map_err(&fail)?;
    archive_into(scratch_bare, &sha, dest).map_err(&fail)?;

    Ok(sha)
}

/// `git init --bare scratch_bare`, unless it is already one — reused across
/// every branch of the same remote, so the presence of `HEAD` is the whole
/// check: a bare repo always has one, a directory that is merely empty or
/// missing does not.
fn ensure_scratch_bare(scratch_bare: &Path) -> Result<(), String> {
    if scratch_bare.join("HEAD").exists() {
        return Ok(());
    }
    let out = Command::new("git")
        .arg("init")
        .arg("--bare")
        .arg(scratch_bare)
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

/// Empty `dest` of everything but `target/` — the same rule
/// `bin/check-branches` applies to its scratch tree, so a dependency built
/// for one branch does not have to compile again for the next. `dest` is
/// created first, so a fresh (never-used) destination is not an error.
fn empty_except_target(dest: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    for entry in std::fs::read_dir(dest).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.file_name() == "target" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        }
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// `git archive <sha> | tar -x -m -C dest` against the scratch bare repo —
/// the same pipeline `bin/check-branches` runs against local history, now
/// pointed at the scratch repo's. `tar -m` stamps extracted files with the
/// extraction time rather than the commit time, so an older branch's
/// sources never look older than the last build and cargo does not skip
/// them.
///
/// Both children's stderr is captured and folded into the error, same as
/// every `git_in`-based step above — a bad SHA or a disk-full extraction
/// should say why, not just that something failed.
fn archive_into(scratch_bare: &Path, sha: &str, dest: &Path) -> Result<(), String> {
    let mut archive = Command::new("git")
        .arg("-C")
        .arg(scratch_bare)
        .arg("archive")
        .arg(sha)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let archive_stdout = archive
        .stdout
        .take()
        .ok_or_else(|| "git archive produced no stdout pipe".to_string())?;

    // `tar`'s `output()` both runs it to completion and captures its
    // stderr; it also drains `archive`'s stdout pipe, so `archive` is free
    // to exit once it has written its tree.
    let tar_out = Command::new("tar")
        .arg("-x")
        .arg("-m")
        .arg("-C")
        .arg(dest)
        .stdin(archive_stdout)
        .output()
        .map_err(|e| e.to_string())?;

    // By the time `tar` has finished reading, `archive` has written
    // everything it is going to write, so reading its (small, error-only)
    // stderr here cannot deadlock on a full pipe buffer.
    let mut archive_stderr = String::new();
    if let Some(mut stderr) = archive.stderr.take() {
        let _ = stderr.read_to_string(&mut archive_stderr);
    }
    let archive_status = archive.wait().map_err(|e| e.to_string())?;

    if !archive_status.success() {
        return Err(format!("git archive {sha}: {}", archive_stderr.trim()));
    }
    if !tar_out.status.success() {
        return Err(format!(
            "tar extraction: {}",
            String::from_utf8_lossy(&tar_out.stderr).trim()
        ));
    }
    Ok(())
}

/// Run `git -C dir args…`, with `envs` set on the child: success, stdout,
/// stderr. A copy of `forge.rs`'s `git_in` of the same shape, kept private
/// to this module — that one is private to `forge.rs` too, and a shared
/// helper is not worth a third module just to avoid eleven duplicated
/// lines.
fn git_in(
    dir: &Path,
    args: &[&str],
    envs: &[(&str, &str)],
) -> Result<(bool, String, String), String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(args);
    for (key, value) in envs {
        cmd.env(key, value);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    Ok((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn fresh_dir(case: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bower-branch-report-{case}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }

    /// A plain (non-bare) local repo with two branches: `main` has only
    /// `a.txt` = "A"; `other` branches from it, drops `a.txt`, and adds
    /// `b.txt` = "B" — asserting the fetched tree is `other`'s, not
    /// `main`'s, needs the two branches' trees to actually differ, not just
    /// their tips.
    fn fixture_remote(case: &str) -> PathBuf {
        let dir = fresh_dir(&format!("{case}-remote"));
        std::fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-q", "-b", "main"]);
        git(&dir, &["config", "user.email", "t@example.invalid"]);
        git(&dir, &["config", "user.name", "T"]);
        std::fs::write(dir.join("a.txt"), "A\n").unwrap();
        git(&dir, &["add", "a.txt"]);
        git(&dir, &["commit", "-q", "-m", "a"]);
        git(&dir, &["checkout", "-q", "-b", "other"]);
        git(&dir, &["rm", "-q", "a.txt"]);
        std::fs::write(dir.join("b.txt"), "B\n").unwrap();
        git(&dir, &["add", "b.txt"]);
        git(&dir, &["commit", "-q", "-m", "b"]);
        dir
    }

    #[test]
    fn fetch_branch_tree__exports_the_tips_tree() {
        let remote = fixture_remote("exports");
        let scratch = fresh_dir("exports-bare");
        let dest = fresh_dir("exports-dest");

        let sha = fetch_branch_tree(remote.to_str().unwrap(), "other", &scratch, &dest).unwrap();

        assert_eq!(sha, git(&remote, &["rev-parse", "other"]).trim());
        assert_eq!(std::fs::read_to_string(dest.join("b.txt")).unwrap(), "B\n");
        assert!(!dest.join("a.txt").exists());
    }

    #[test]
    fn fetch_branch_tree__empties_dest_of_stale_content_first() {
        let remote = fixture_remote("stale");
        let scratch = fresh_dir("stale-bare");
        let dest = fresh_dir("stale-dest");
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::write(dest.join("stale.txt"), "old").unwrap();

        fetch_branch_tree(remote.to_str().unwrap(), "other", &scratch, &dest).unwrap();

        assert!(
            !dest.join("stale.txt").exists(),
            "emptying dest must remove stale content"
        );
        assert_eq!(std::fs::read_to_string(dest.join("b.txt")).unwrap(), "B\n");
    }

    #[test]
    fn fetch_branch_tree__unknown_branch_is_an_error() {
        let remote = fixture_remote("unknown");
        let scratch = fresh_dir("unknown-bare");
        let dest = fresh_dir("unknown-dest");

        match fetch_branch_tree(remote.to_str().unwrap(), "no-such-branch", &scratch, &dest) {
            Err(BranchReportError::Fetch { .. }) => {}
            other => panic!("expected Fetch error, got {other:?}"),
        }
    }

    #[test]
    fn fetch_branch_tree__reuses_the_scratch_bare_repo_across_branches() {
        let remote = fixture_remote("reuse");
        let scratch = fresh_dir("reuse-bare");

        fetch_branch_tree(
            remote.to_str().unwrap(),
            "main",
            &scratch,
            &fresh_dir("reuse-dest-1"),
        )
        .unwrap();
        std::fs::write(scratch.join("sentinel"), "").unwrap();
        let dest2 = fresh_dir("reuse-dest-2");
        fetch_branch_tree(remote.to_str().unwrap(), "other", &scratch, &dest2).unwrap();

        assert!(
            scratch.join("sentinel").exists(),
            "scratch_bare must not be recreated"
        );
        assert_eq!(std::fs::read_to_string(dest2.join("b.txt")).unwrap(), "B\n");
    }
}
