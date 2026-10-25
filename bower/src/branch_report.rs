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
use std::thread;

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
    let mut archive = Command::new("git");
    archive.arg("-C").arg(scratch_bare).arg("archive").arg(sha);

    let mut tar = Command::new("tar");
    tar.arg("-x").arg("-m").arg("-C").arg(dest);

    let out = pipe_through(archive, tar)?;

    if !out.first_ok {
        return Err(format!("git archive {sha}: {}", out.first_stderr.trim()));
    }
    if !out.second_ok {
        return Err(format!("tar extraction: {}", out.second_stderr.trim()));
    }
    Ok(())
}

/// Both children of a piped pair, judged separately — `first`'s stderr (the
/// producer, e.g. `git archive`) and `second`'s exit/stderr (the consumer,
/// e.g. `tar`). `second`'s stdout is never kept: neither caller here wants
/// it, and a field nobody reads is a field that silently goes stale.
struct PipedOutput {
    first_ok: bool,
    first_stderr: String,
    second_ok: bool,
    second_stderr: String,
}

/// Run `first`, piping its stdout into `second`'s stdin, the way a shell's
/// `first | second` would — without either child's stderr risking a
/// deadlock.
///
/// `first`'s stderr is drained on its own thread, concurrently with the
/// main thread waiting on `second` via `output()` (which both runs `second`
/// to completion and captures its stderr). That concurrency is the whole
/// point: if `first`'s stderr pipe were left unread until after `second`
/// finishes — the seemingly simpler "wait, then read stderr" order — enough
/// stderr from `first` to fill the OS pipe buffer (64KiB on Linux, 16KiB on
/// macOS) before `first` is done writing its stdout would block `first` on
/// that stderr write. That stalls `first`'s stdout with it, so `second`
/// never sees EOF on its stdin, and the pair hangs forever. Draining stderr
/// on a thread the moment it is spawned means that pipe is never left
/// unread long enough to fill, no matter how much `first` writes to it or
/// when.
fn pipe_through(mut first: Command, mut second: Command) -> Result<PipedOutput, String> {
    let mut first_child = first
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let first_stdout = first_child
        .stdout
        .take()
        .ok_or_else(|| "the first command produced no stdout pipe".to_string())?;
    let mut first_stderr_pipe = first_child
        .stderr
        .take()
        .ok_or_else(|| "the first command produced no stderr pipe".to_string())?;

    let stderr_reader = thread::spawn(move || {
        let mut buf = String::new();
        let _ = first_stderr_pipe.read_to_string(&mut buf);
        buf
    });

    let second_out = second
        .stdin(first_stdout)
        .output()
        .map_err(|e| e.to_string())?;

    // `second_out` above only returns once `second` has seen EOF, which
    // happens once `first` has exited (or at least closed its stdout) — so
    // by now `stderr_reader` is done or finishing; `join` never blocks on a
    // still-writing child.
    let first_stderr = stderr_reader.join().unwrap_or_default();
    let first_status = first_child.wait().map_err(|e| e.to_string())?;

    Ok(PipedOutput {
        first_ok: first_status.success(),
        first_stderr,
        second_ok: second_out.status.success(),
        second_stderr: String::from_utf8_lossy(&second_out.stderr).into_owned(),
    })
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
    fn pipe_through__drains_a_large_stderr_without_deadlocking() {
        // `head`'s 300000 zero bytes go through `tr` to `stderr` — comfortably
        // over the largest OS pipe buffer (64KiB on Linux, 16KiB on macOS) —
        // *before* `echo done` ever writes a byte to stdout. If `first`'s
        // stderr were drained only after waiting on `second`, `tr` would
        // block on that full stderr pipe partway through, `echo done` would
        // never run, `second` would never see EOF on its stdin, and this
        // test would hang forever rather than fail. It returning at all is
        // the proof the concurrent drain works.
        let mut first = Command::new("sh");
        first
            .arg("-c")
            .arg("head -c 300000 /dev/zero | tr '\\0' e >&2; echo done");
        let second = Command::new("cat");

        let out = pipe_through(first, second).unwrap();

        assert!(out.first_ok, "stderr: {}", out.first_stderr);
        assert_eq!(out.first_stderr.len(), 300_000);
        assert!(out.second_ok, "stderr: {}", out.second_stderr);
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
