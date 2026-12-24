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

use std::collections::BTreeMap;
use std::fmt;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::config::{DEFAULT_CHECK, DEFAULT_VERIFY, RepoConfig};
use crate::forge::{Forge, ForgeCli, ForgeError};
use crate::materialize::Materialize;
use crate::runner::Runner;
use crate::verify::{DEFAULT_TIMEOUT, TOOLCHAIN_PROBE, TreeOutcome, Verifier, VerifyError};

/// Why fetching or exporting a branch's tree failed.
#[derive(Debug)]
pub enum BranchReportError {
    /// `git fetch`/`git archive` failed, or the branch is unknown.
    Fetch {
        branch: String,
        reason: String,
    },
    Verify(VerifyError),
    /// The run's [`Limits::run`] passed before this ref was reached: it was
    /// neither fetched nor run.
    Deadline {
        run: Duration,
    },
}

impl fmt::Display for BranchReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fetch { branch, reason } => write!(f, "fetching `{branch}`: {reason}"),
            Self::Verify(e) => write!(f, "{e}"),
            Self::Deadline { run } => write!(
                f,
                "not checked: the report's time limit of {run:?} had passed"
            ),
        }
    }
}

/// What one `bower branch-report` run may cost (EPIC-29 Phase 3). A remote
/// is untrusted input: it decides how many refs there are, how big each tree
/// is, and how long each takes to check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limits {
    /// Refs checked per remote, branches then tags. The rest are counted in
    /// [`BranchReport::unchecked`], not fetched.
    pub refs: usize,
    /// Files in one ref's tree, counted before anything is extracted.
    pub files: usize,
    /// Bytes in one ref's tree, summed before anything is extracted.
    pub bytes: u64,
    /// The whole run, across every repo: a ref reached after it is not
    /// fetched, and no command runs past it.
    pub run: Duration,
}

impl Limits {
    /// Far above any book here: `rust4failures` has 33 refs.
    pub const DEFAULT: Self = Self {
        refs: 200,
        files: 50_000,
        bytes: 512 * 1024 * 1024,
        run: Duration::from_hours(4),
    };
}

/// Where one ref is fetched and checked, and how big its tree may be.
#[derive(Clone, Copy)]
struct Place<'a> {
    /// Where a fetched ref's commands run; `None` runs nothing of it.
    runner: Option<&'a dyn Runner>,
    scratch_bare: &'a Path,
    work_dir: &'a Path,
    limits: &'a Limits,
}

/// [`Limits`], and the one instant the whole run must end by.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    pub limits: Limits,
    pub deadline: Instant,
}

impl Budget {
    /// `limits`, with the run's clock starting now.
    #[must_use]
    pub fn starting_now(limits: Limits) -> Self {
        Self {
            limits,
            deadline: Instant::now() + limits.run,
        }
    }

    /// What is left of the run, or `None` once it is over.
    #[must_use]
    pub fn remaining(&self) -> Option<Duration> {
        self.deadline
            .checked_duration_since(Instant::now())
            .filter(|d| !d.is_zero())
    }
}

impl std::error::Error for BranchReportError {}

/// Which namespace of the remote a report row came from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefKind {
    Branch,
    Tag,
}

impl RefKind {
    /// The full-ref prefix `Forge::remote_heads`/`remote_tags` key by.
    #[must_use]
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Branch => "refs/heads/",
            Self::Tag => "refs/tags/",
        }
    }

    /// [`BranchReport::fetch_branch_tree`], for either namespace. `name` is the short
    /// name; the fetch always names the full ref, so a branch and a tag
    /// sharing a name never shadow each other. Returns the *commit* SHA —
    /// an annotated tag's `FETCH_HEAD` is its tag object, peeled here so a
    /// tag's row means the same thing a branch's does.
    ///
    /// # Errors
    ///
    /// As [`BranchReport::fetch_branch_tree`].
    pub fn fetch_tree(
        self,
        remote: &str,
        name: &str,
        scratch_bare: &Path,
        dest: &Path,
        limits: &Limits,
    ) -> Result<String, BranchReportError> {
        let fail = |reason: String| BranchReportError::Fetch {
            branch: name.to_string(),
            reason,
        };

        BranchReport::ensure_scratch_bare(scratch_bare).map_err(fail)?;

        // `GIT_TERMINAL_PROMPT=0` turns a hung auth prompt into a fast
        // failure — there is no terminal here to answer it anyway.
        let full_ref = format!("{}{name}", self.prefix());
        let (ok, _, stderr) = BranchReport::git_in(
            scratch_bare,
            &["fetch", remote, &full_ref],
            &[("GIT_TERMINAL_PROMPT", "0")],
        )
        .map_err(fail)?;
        if !ok {
            return Err(fail(stderr));
        }

        let (ok, stdout, stderr) =
            BranchReport::git_in(scratch_bare, &["rev-parse", "FETCH_HEAD^{commit}"], &[])
                .map_err(fail)?;
        if !ok {
            return Err(fail(stderr));
        }
        let sha = stdout.trim().to_string();

        BranchReport::within_size(scratch_bare, &sha, limits).map_err(fail)?;
        BranchReport::empty_except_target(dest).map_err(fail)?;
        BranchReport::archive_into(scratch_bare, &sha, dest).map_err(fail)?;

        Ok(sha)
    }
}

impl fmt::Display for RefKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Branch => "branch",
            Self::Tag => "tag",
        })
    }
}

/// How many fresh-directory names [`fresh_work_dir`] tries before giving up.
/// Each candidate mixes the current time (nanoseconds since the epoch), this
/// process's own pid, and the attempt number, so a real collision is not
/// expected; the retry is a hedge against a coarse or frozen clock, not a
/// real budget.
const FRESH_DIR_ATTEMPTS: u32 = 8;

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

/// One `[repos.<name>]` table's branches and tags, as its GitHub remote
/// reports them.
///
/// `branches` holds every branch, then every tag — each row says which in
/// its own `kind`. It is `Err` only when [`Forge::remote_heads`] or
/// [`Forge::remote_tags`] itself failed — the
/// whole report for this repo is unreachable, not "zero branches" (a real
/// GitHub repository always has at least one branch once it holds anything,
/// but the trait does not promise that, and conflating the two would turn an
/// outage into a silent all-pass report).
pub struct BranchReport {
    /// `owner/name`.
    pub repo: String,
    /// Caller-supplied, RFC 3339 — `build_report` never reads a clock, so a
    /// caller reporting on several repos can stamp them all with one instant.
    pub generated_at: String,
    pub branches: Result<Vec<BranchResult>, ForgeError>,
    /// Refs past [`Limits::refs`]: listed by the remote, never fetched.
    pub unchecked: usize,
}

/// One branch's tip, and what running the book's `check`/`verify` against it
/// found.
pub struct BranchResult {
    pub kind: RefKind,
    /// `refs/heads/` or `refs/tags/` stripped. A slash inside the name (`feat/greet-many`) is
    /// kept here — the scratch directory it is fetched into is named by
    /// position, not by this name, so the report still shows the branch's
    /// real name.
    pub name: String,
    /// The tree this row's `outcome` is actually about.
    ///
    /// For [`BranchOutcome::Tested`], this is `fetch_branch_tree`'s own
    /// return value — the SHA that was fetched and run — never
    /// `Forge::remote_heads`' snapshot. The two can disagree: branches are
    /// fetched and built one after another, a book whose `verify` is `make
    /// ci` taking minutes each, so a push to a later branch mid-run would
    /// otherwise be reported under a SHA nothing was ever tested at. For
    /// [`BranchOutcome::Error`] and [`BranchOutcome::SiteBranch`], no tree
    /// was fetched (or, for `Error`, not necessarily to completion), so this
    /// falls back to the `remote_heads` snapshot — informational only, and
    /// never shown next to a PASS/FAIL that would imply it was tested.
    pub sha: String,
    pub outcome: BranchOutcome,
}

/// What came of one branch: its tree was fetched and its `check`/`verify`
/// run, it was never touched because it is the repo's own published site
/// (I1), or something before a tree could be judged at all went wrong.
pub enum BranchOutcome {
    Tested(TreeOutcome),
    /// `cfg.site_branch` named this branch. Never fetched, never run:
    /// `cargo check`ing a rendered HTML site has no `Cargo.toml` and would
    /// fail every time, turning every real book's report permanently red
    /// for a branch nobody intends to compile.
    SiteBranch,
    /// Fetched, and within the limits, but nothing of it run: the report was
    /// made without `--run-fetched-code` (EPIC-29 Phase 5). A ref's `check`
    /// is its own code — a `build.rs`, a proc macro, a script — and until
    /// EPIC-30's sandbox the only safe default is not to run it.
    NotRun,
    Error(BranchReportError),
}

impl BranchReport {
    /// Whether this report should fail `bower branch-report`'s exit code:
    /// the repo was unreachable, or any branch could not be fetched/verified,
    /// or any branch's `check`/`verify` failed. A skipped site branch
    /// (I1) counts toward neither: it was never run, so it cannot have
    /// failed.
    #[must_use]
    pub fn has_failure(&self) -> bool {
        if self.unchecked > 0 {
            return true;
        }
        match &self.branches {
            Err(_) => true,
            Ok(branches) => branches.iter().any(|b| match &b.outcome {
                BranchOutcome::Error(_) => true,
                BranchOutcome::SiteBranch | BranchOutcome::NotRun => false,
                BranchOutcome::Tested(outcome) => {
                    !outcome.check.success || outcome.verify.as_ref().is_some_and(|v| !v.success)
                }
            }),
        }
    }
}

/// Why [`BranchReport::run_branch_report`] could not run at all — distinct from
/// [`BranchReportError`], which covers one branch's own fetch or verify
/// failure without stopping the rest of that repo's report.
#[derive(Debug)]
pub enum BranchReportRunError {
    /// `--repo` named a `[repos.<name>]` table with no `github` key. Reporting
    /// an empty branch list for it would read as "this repo has no branches",
    /// which is not what happened — it cannot have a report at all.
    NotConfigured(String),
    /// Nothing was selected: either `--repo` named a table that does not
    /// exist, or (with no `--repo`) none of the book's repos has a `github`
    /// key. Reporting nothing and exiting 0 would read as success.
    NoMatch,
    /// A report could not be written to disk.
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl fmt::Display for BranchReportRunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConfigured(name) => {
                write!(
                    f,
                    "`{name}` has no `github` key — it cannot have a branch report"
                )
            }
            Self::NoMatch => write!(f, "no repo matched"),
            Self::Io { path, source } => write!(f, "cannot write {}: {source}", path.display()),
        }
    }
}

impl std::error::Error for BranchReportRunError {}

/// At most this many lines of a failing command's output are shown; the rest
/// are summarized. The same convention, and the same limit, as
/// `StatusReport`'s own `Display` (`status.rs`'s `SHOWN`): a report longer
/// than a screen is a report nobody reads.
const SHOWN: usize = 5;

impl fmt::Display for BranchReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "## {}", self.repo)?;
        writeln!(f)?;
        writeln!(f, "_branch report as of {}_", self.generated_at)?;
        writeln!(f)?;

        let branches = match &self.branches {
            Ok(branches) => branches,
            Err(e) => return writeln!(f, "**UNREACHABLE** — {e}"),
        };

        if branches.is_empty() {
            return writeln!(f, "No branches or tags.");
        }

        // GitHub's CommonMark renderer needs a real table — the old
        // two-space-indented prose this replaced folds into one run-on
        // paragraph, which is not a report anyone can read (I2). One row
        // per branch, the SHA actually tested (C1) alongside it; a
        // failure's own output trails the table as a fenced block instead
        // of sitting inline, collected here while the table prints so the
        // log excerpts trail every row instead of interrupting the table a
        // reader is scanning.
        writeln!(f, "| ref | kind | sha | check | verify |")?;
        writeln!(f, "| --- | --- | --- | --- | --- |")?;

        let mut failures: Vec<(&BranchResult, String)> = Vec::new();

        for branch in branches {
            let cells = format!(
                "{} | {}",
                BranchReport::escape_cell(&branch.name),
                branch.kind
            );
            match &branch.outcome {
                BranchOutcome::SiteBranch => {
                    writeln!(
                        f,
                        "| {cells} | {} | SKIP (site branch) | SKIP (site branch) |",
                        branch.sha
                    )?;
                }
                BranchOutcome::NotRun => {
                    writeln!(f, "| {cells} | {} | NOT RUN | NOT RUN |", branch.sha)?;
                }
                BranchOutcome::Tested(outcome) => {
                    let check_mark = if outcome.check.success {
                        "PASS"
                    } else {
                        "FAIL"
                    };
                    let verify_mark = match &outcome.verify {
                        Some(v) if v.success => "PASS",
                        Some(_) => "FAIL",
                        None => "-",
                    };
                    writeln!(
                        f,
                        "| {cells} | {} | {check_mark} | {verify_mark} |",
                        branch.sha
                    )?;
                    let verify_failed = outcome.verify.as_ref().is_some_and(|v| !v.success);
                    if !outcome.check.success || verify_failed {
                        // Whichever command actually failed: `verify` only
                        // ran at all if `check` succeeded, so a failing
                        // `verify` is the one worth showing over `check`.
                        let failing = match &outcome.verify {
                            Some(v) if !v.success => v,
                            _ => &outcome.check,
                        };
                        failures.push((branch, failing.output.clone()));
                    }
                }
                BranchOutcome::Error(e) => {
                    writeln!(f, "| {cells} | {} | ERROR | ERROR |", branch.sha)?;
                    failures.push((branch, e.to_string()));
                }
            }
        }

        // The kind leads the heading: a branch and a tag may share a name.
        for (branch, output) in failures {
            writeln!(f)?;
            writeln!(f, "### {} {} — failure output", branch.kind, branch.name)?;
            writeln!(f)?;
            writeln!(f, "```text")?;
            let lines: Vec<&str> = output.lines().collect();
            let skipped = lines.len().saturating_sub(SHOWN);
            for line in lines.iter().skip(skipped) {
                writeln!(f, "{line}")?;
            }
            if skipped > 0 {
                writeln!(f, "… and {skipped} more line(s)")?;
            }
            writeln!(f, "```")?;
        }

        if branches
            .iter()
            .any(|b| matches!(b.outcome, BranchOutcome::NotRun))
        {
            writeln!(f)?;
            writeln!(
                f,
                "**Fetched code was not run.** A ref's `check` and `verify` run \
                 only with `--run-fetched-code`: pass it for a remote you trust."
            )?;
        }

        if self.unchecked > 0 {
            let (n, refs, was) = match self.unchecked {
                1 => (1, "ref", "was"),
                n => (n, "refs", "were"),
            };
            writeln!(f)?;
            writeln!(
                f,
                "**{n} more {refs} {was} not checked** — over the per-remote limit."
            )?;
        }

        Ok(())
    }
}

impl BranchReport {
    /// Fetch `branch`'s tip tree from `remote` into `dest` (emptied first,
    /// `target/` kept — `bin/check-branches`'s own export discipline, so a
    /// dependency compiled for one branch does not have to compile again for
    /// the next), via a scratch bare repo at `scratch_bare`, created once and
    /// reused across every branch of the same remote so a shared-history pack
    /// is fetched once rather than once per branch. Returns the tip's SHA as
    /// hex.
    ///
    /// `branch` is the short, stripped name (`"other"`, never
    /// `"refs/heads/other"`) — the same convention [`BranchReport::build_report`] already
    /// uses it for display and for naming `dest`. The actual `git fetch`
    /// argument is built from it as a full ref (`refs/heads/<branch>`), never
    /// passed as the bare short name: a real GitHub remote can have a tag
    /// sharing `branch`'s name, in which case `git fetch <remote> <branch>`
    /// silently resolves the *tag* instead, fetching the wrong tree; and a
    /// branch literally named like an option (e.g. `--no-write-fetch-head`,
    /// which `git check-ref-format` accepts) would otherwise be parsed by `git
    /// fetch` as a flag rather than a ref argument, leaving `FETCH_HEAD`
    /// pointed at whatever the *previous* fetch left there and silently
    /// reporting that stale tree under the new branch's name. A fully
    /// qualified ref never starts with `-` and is never ambiguous with a tag
    /// of the same (short) name, so `git fetch` resolves it unambiguously
    /// either way.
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
        RefKind::Branch.fetch_tree(remote, branch, scratch_bare, dest, &Limits::DEFAULT)
    }

    /// Refuse `sha`'s tree if it holds more files or bytes than `limits`
    /// allow, read from `git ls-tree` before anything is extracted.
    fn within_size(scratch_bare: &Path, sha: &str, limits: &Limits) -> Result<(), String> {
        let (ok, stdout, stderr) =
            Self::git_in(scratch_bare, &["ls-tree", "-r", "-l", "-z", sha], &[])?;
        if !ok {
            return Err(format!("git ls-tree {sha}: {}", stderr.trim()));
        }
        let (files, bytes) = Self::tree_size(&stdout);
        if files > limits.files {
            return Err(format!(
                "the tree holds {files} files, over the limit of {}",
                limits.files
            ));
        }
        if bytes > limits.bytes {
            return Err(format!(
                "the tree holds {bytes} bytes, over the limit of {}",
                limits.bytes
            ));
        }
        Ok(())
    }

    /// Files and bytes in `git ls-tree -r -l -z` output: one
    /// `<mode> <type> <object> <size>\t<path>` entry per NUL. Only blobs
    /// count; a submodule's size is `-`.
    #[must_use]
    pub fn tree_size(ls_tree: &str) -> (usize, u64) {
        ls_tree
            .split('\0')
            .filter_map(|entry| {
                let meta = entry.split('\t').next()?;
                let mut fields = meta.split_whitespace();
                let kind = fields.nth(1)?;
                let size = fields.nth(1)?;
                (kind == "blob").then(|| size.parse::<u64>().unwrap_or(0))
            })
            .fold((0, 0), |(n, b), size| (n + 1, b.saturating_add(size)))
    }

    /// `git init --bare scratch_bare`, unless it is already one — reused across
    /// every branch of the same remote, so the presence of `HEAD` is the whole
    /// check: a bare repo always has one, a directory that is merely empty or
    /// missing does not.
    ///
    /// Reuse is gated on ownership ([`ensure_owned_by_us`]), not merely on
    /// `HEAD` existing: `--work` defaults to a fresh, unpredictable directory
    /// ([`fresh_work_dir`]) precisely so there is nothing at a known path for
    /// another local user to pre-seed, but a caller who points `--work` at a
    /// directory they do not exclusively control gets a second, independent
    /// guard here — reusing a scratch bare repo this process did not create
    /// would silently trust whatever `url.*.insteadOf`, `credential.helper`, or
    /// `http.proxy` someone else's `git config` already put there.
    fn ensure_scratch_bare(scratch_bare: &Path) -> Result<(), String> {
        if scratch_bare.join("HEAD").exists() {
            return Self::ensure_owned_by_us(scratch_bare);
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

    /// A freshly created, unpredictable scratch directory directly under
    /// `base` — the default `--work` for `bower branch-report`. In production
    /// `base` is always [`std::env::temp_dir`] itself, not an app-named
    /// subdirectory of it.
    ///
    /// An intermediate subdirectory (the old `$TMPDIR/bower-branch-report/`)
    /// would itself be exactly the kind of fixed, shared location this
    /// function exists to avoid depending on: whoever's `bower branch-report`
    /// ran first on a machine would create it, owned by them at the default
    /// umask, and from then on it is a single fixed path every other local
    /// user's own, entirely legitimate run would have to refuse (the opposite
    /// failure mode from the one a predictable path invites). The system temp
    /// directory has no such single owner — it already carries the sticky bit
    /// on unix, shared by every local user by design — so creating `candidate`
    /// directly inside it needs no intermediate directory of this project's
    /// own to create, own, or defend.
    ///
    /// Guards against a local attacker pre-seeding a *guessable* scratch
    /// directory (e.g. the old, fixed `$TMPDIR/bower-branch-report/<book>/`,
    /// whose book name was visible in this project's own Makefile) with a
    /// malicious `url.*.insteadOf` or `credential.helper` before the real run
    /// ever happens: `ensure_scratch_bare` only checks whether a scratch bare
    /// repo's `HEAD` exists, so a predictable path could be pre-seeded once and
    /// reused forever, invisibly. Mixing the current time in nanoseconds with
    /// this process's pid into the directory's name, and creating it with
    /// [`std::fs::create_dir`] (which fails atomically with `AlreadyExists` if
    /// anything is already there, rather than silently adopting it), means
    /// there is nothing to pre-seed: the name does not exist until this call
    /// picks it, and nothing else can know what that name will be in advance.
    ///
    /// On unix, the directory is also created owner-only (`0700`) as a second,
    /// independent guard — even a name guessed after the fact grants no other
    /// local user permission to write into it.
    ///
    /// `base` itself is never validated (no ownership or symlink check — unlike
    /// a now-removed earlier version of this function, which checked a shared,
    /// fixed, app-named `base` for exactly that reason). The system temp
    /// directory does not need it: it is not any one user's to own, and the
    /// unpredictability and permissions of `candidate` — not of `base` — are
    /// what actually stand between an attacker and this scratch space.
    ///
    /// # Errors
    ///
    /// If `base` cannot be created, every attempt collides (see
    /// `FRESH_DIR_ATTEMPTS` — astronomically unlikely), or the new directory's
    /// permissions could not be tightened.
    pub fn fresh_work_dir(base: &Path) -> std::io::Result<PathBuf> {
        std::fs::create_dir_all(base)?;
        for attempt in 0..FRESH_DIR_ATTEMPTS {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            let candidate = base.join(format!("{nanos:x}-{}-{attempt}", std::process::id()));
            match std::fs::create_dir(&candidate) {
                Ok(()) => {
                    Self::set_private(&candidate)?;
                    return Ok(candidate);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
        }
        Err(std::io::Error::other(format!(
            "could not create a fresh scratch directory under {} after {FRESH_DIR_ATTEMPTS} attempts",
            base.display()
        )))
    }

    /// Owner-only (`0700`) — see [`fresh_work_dir`].
    #[cfg(unix)]
    fn set_private(path: &Path) -> std::io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
    }

    /// No-op off unix, where there is no owner-only mode to set. The directory's
    /// name is still unpredictable, which is the fix's primary defense; this bit
    /// is the unix-only second layer on top of it.
    ///
    /// # Errors
    ///
    /// Never; the signature matches the unix version.
    #[cfg(not(unix))]
    fn set_private(_path: &Path) -> std::io::Result<()> {
        Ok(())
    }

    /// Refuse to reuse `scratch_bare` if this process did not create it.
    ///
    /// This check and the `git fetch` that follows it ([`fetch_branch_tree`])
    /// are two separate filesystem operations, each resolving `scratch_bare` by
    /// name, with a window between them — a textbook check-then-use race
    /// (CWE-367). Closing that race fully would need directory-fd-relative
    /// operations threaded through an external `git` subprocess that re-resolves
    /// paths by name itself, disproportionate for this layer. This check is
    /// therefore **best-effort**: it defends a caller who points `--work` at a
    /// location *shared* with a local attacker (the default `--work`, from
    /// [`fresh_work_dir`], never needs it — its parent is this process's own
    /// freshly created, exclusively owned, `0700` directory), but it is not an
    /// airtight guarantee against an attacker who can still write to
    /// `scratch_bare`'s parent at the exact moment between this check and the
    /// fetch that follows it.
    ///
    /// # Errors
    ///
    /// If `scratch_bare` exists but is owned by a different user.
    #[cfg(unix)]
    fn ensure_owned_by_us(scratch_bare: &Path) -> Result<(), String> {
        use std::os::unix::fs::MetadataExt;
        let theirs = std::fs::metadata(scratch_bare)
            .map_err(|e| e.to_string())?
            .uid();
        let ours = Self::current_uid().map_err(|e| e.to_string())?;
        if Self::uids_match(theirs, ours) {
            Ok(())
        } else {
            Err(format!(
                "{} already exists but is owned by a different user (uid {theirs}, this process is \
                 uid {ours}); refusing to reuse it — pass a fresh --work directory",
                scratch_bare.display()
            ))
        }
    }

    /// No ownership model to check off unix; `--work`'s default is still
    /// unpredictable there ([`fresh_work_dir`]), which is this fix's primary
    /// defense.
    ///
    /// # Errors
    ///
    /// Never; the signature matches the unix version.
    #[cfg(not(unix))]
    fn ensure_owned_by_us(_scratch_bare: &Path) -> Result<(), String> {
        Ok(())
    }

    /// This process's own uid, read off a scratch file it creates and removes on
    /// the spot — the only portable way to learn "our own" uid without a new
    /// dependency (`std` exposes no `geteuid`).
    ///
    /// Uses `OpenOptions::create_new`, not `File::create`: the latter happily
    /// truncates and succeeds even when something already occupies the exact
    /// probe path, which — if that something were planted by, and owned by,
    /// another local user — would make this function silently report *their*
    /// uid as "ours". `create_new` fails closed instead
    /// (`io::ErrorKind::AlreadyExists`), and retries with a fresh name, the same
    /// nanos-plus-pid-plus-attempt scheme and attempt budget
    /// ([`FRESH_DIR_ATTEMPTS`]) [`fresh_work_dir`] uses for exactly the same
    /// reason.
    #[cfg(unix)]
    fn current_uid() -> std::io::Result<u32> {
        use std::fs::OpenOptions;
        use std::os::unix::fs::MetadataExt;

        for attempt in 0..FRESH_DIR_ATTEMPTS {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            let probe = std::env::temp_dir().join(format!(
                "bower-uid-probe-{nanos:x}-{}-{attempt}",
                std::process::id()
            ));
            match OpenOptions::new().write(true).create_new(true).open(&probe) {
                Ok(_) => {
                    let uid = std::fs::metadata(&probe)?.uid();
                    let _ = std::fs::remove_file(&probe);
                    return Ok(uid);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
        }
        Err(std::io::Error::other(format!(
            "could not create a uid probe file under {} after {FRESH_DIR_ATTEMPTS} attempts",
            std::env::temp_dir().display()
        )))
    }

    /// Pulled out of [`ensure_owned_by_us`] so the comparison itself is
    /// testable with synthetic uids — simulating a genuinely different OS user
    /// needs multi-user test infrastructure this project does not have.
    #[cfg(unix)]
    fn uids_match(theirs: u32, ours: u32) -> bool {
        theirs == ours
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

        let out = Self::pipe_through(archive, tar)?;

        if !out.first_ok {
            return Err(format!("git archive {sha}: {}", out.first_stderr.trim()));
        }
        if !out.second_ok {
            return Err(format!("tar extraction: {}", out.second_stderr.trim()));
        }
        Ok(())
    }

    /// Run `first`, piping its stdout into `second`'s stdin, the way a shell's
    /// `first | second` would — without either child's stderr risking a
    /// deadlock, and without a `second` that exits early leaving `first` stuck.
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
    ///
    /// `second.output()` returning only means `second`'s own process is done —
    /// not that it ever read all of `first`'s stdout. `second` (the `Command`
    /// value itself, owned by this function) still holds, inside its own
    /// `stdin` field, the `Stdio` built from `first_stdout`'s file descriptor —
    /// and holds it until `second` drops, which without the `drop` below would
    /// not happen until this function returns. Until then, *this* process still
    /// counts as a reader of that pipe from the kernel's point of view, even
    /// after `second`'s own child has exited and stopped reading it for real.
    /// If `second` exits before draining `first`'s stdout (it fails fast on bad
    /// input, say), `first` can still block on a write to that now-full pipe —
    /// and because some reader (this leftover fd) is still technically open,
    /// the kernel never delivers SIGPIPE to unblock it. That stalls `first`
    /// forever, and since `stderr_reader`'s `join()` below waits for `first` to
    /// finish, the whole function hangs with it. Dropping `second` immediately
    /// after `output()` returns, before that join, closes this process's own
    /// copy of the fd: once `second`'s child has also exited, that was the
    /// pipe's last reader, so `first`'s next write gets SIGPIPE/EPIPE instead of
    /// blocking, and it — and this function — can finish.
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
        // See this function's own doc comment: `second` itself must go before
        // anything below waits on `first`, or a `second` that exited early
        // leaves this process holding the pipe's last open read end, and
        // `first` can block on it forever.
        drop(second);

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

    /// Build a `BranchReport` for one `[repos.<name>]` table.
    ///
    /// `repo` is its `github` slug; `scratch_bare` and `work_dir` are scratch
    /// space the caller owns (one `scratch_bare` per repo, reused across its
    /// branches, so a shared-history pack is fetched once — see
    /// [`BranchReport::fetch_branch_tree`]).
    ///
    /// A `Forge::remote_heads` failure is fatal to the whole report: without the
    /// branch list there is nothing to iterate. A single branch's fetch or
    /// verify failure is not: it is recorded on that branch's `outcome` and the
    /// loop continues, so one unreachable or broken branch never hides the rest.
    #[must_use]
    pub fn build_report(
        forge: &dyn Forge,
        repo: &str,
        cfg: &RepoConfig,
        scratch_bare: &Path,
        work_dir: &Path,
        generated_at: &str,
        runner: Option<&dyn Runner>,
    ) -> BranchReport {
        Self::build_report_within(
            forge,
            repo,
            cfg,
            scratch_bare,
            work_dir,
            generated_at,
            &Budget::starting_now(Limits::DEFAULT),
            runner,
        )
    }

    /// [`BranchReport::build_report`], within `budget` (EPIC-29 Phase 3):
    /// at most [`Limits::refs`] refs, each tree checked against
    /// [`Limits::files`] and [`Limits::bytes`] before it is extracted, and
    /// nothing fetched or run past the budget's deadline.
    #[must_use]
    #[allow(clippy::too_many_arguments)] // `build_report`'s six, plus the budget and the runner
    pub fn build_report_within(
        forge: &dyn Forge,
        repo: &str,
        cfg: &RepoConfig,
        scratch_bare: &Path,
        work_dir: &Path,
        generated_at: &str,
        budget: &Budget,
        runner: Option<&dyn Runner>,
    ) -> BranchReport {
        let listed = forge
            .remote_heads(repo)
            .and_then(|heads| Ok((heads, forge.remote_tags(repo)?)));
        let (heads, tags) = match listed {
            Ok(listed) => listed,
            Err(e) => {
                return BranchReport {
                    repo: repo.to_string(),
                    generated_at: generated_at.to_string(),
                    branches: Err(e),
                    unchecked: 0,
                };
            }
        };

        let remote = ForgeCli::remote_url(repo);
        let unchecked = (heads.len() + tags.len()).saturating_sub(budget.limits.refs);
        // One enumeration across both, so a tag's scratch directory continues
        // the branches' numbering instead of reusing `tree-000`.
        let branches = heads
            .into_iter()
            .map(|r| (RefKind::Branch, r))
            .chain(tags.into_iter().map(|r| (RefKind::Tag, r)))
            .take(budget.limits.refs)
            .enumerate()
            .map(|(index, (kind, (full_ref, snapshot_sha)))| {
                let name = full_ref
                    .strip_prefix(kind.prefix())
                    .unwrap_or(&full_ref)
                    .to_string();
                if kind == RefKind::Branch && cfg.site_branch.as_deref() == Some(name.as_str()) {
                    return BranchResult {
                        kind,
                        name,
                        sha: snapshot_sha,
                        outcome: BranchOutcome::SiteBranch,
                    };
                }
                let Some(left) = budget.remaining() else {
                    return BranchResult {
                        kind,
                        name,
                        sha: snapshot_sha,
                        outcome: BranchOutcome::Error(BranchReportError::Deadline {
                            run: budget.limits.run,
                        }),
                    };
                };
                // No command runs past the run's deadline.
                let bounded = RepoConfig {
                    timeout: Some(cfg.timeout.unwrap_or(DEFAULT_TIMEOUT).min(left)),
                    ..cfg.clone()
                };
                let place = Place {
                    runner,
                    scratch_bare,
                    work_dir,
                    limits: &budget.limits,
                };
                match Self::run_branch(&remote, kind, &name, index, &bounded, &place) {
                    Ok((sha, outcome)) => BranchResult {
                        kind,
                        name,
                        sha,
                        outcome: outcome.map_or(BranchOutcome::NotRun, BranchOutcome::Tested),
                    },
                    Err(e) => BranchResult {
                        kind,
                        name,
                        sha: snapshot_sha,
                        outcome: BranchOutcome::Error(e),
                    },
                }
            })
            .collect();

        BranchReport {
            repo: repo.to_string(),
            generated_at: generated_at.to_string(),
            branches: Ok(branches),
            unchecked,
        }
    }

    /// Fetch one branch's tip tree and run the repo's `check`/`verify` against
    /// it. Returns the SHA actually fetched alongside the outcome — the one
    /// [`build_report`] stores on [`BranchResult`], never `remote_heads`' own
    /// snapshot (see that field's own doc comment for why).
    ///
    /// `index` — the branch's 0-based position in this call's iteration order,
    /// never derived from `name` — names the scratch directories: `tree-NNN` and
    /// `target-NNN`, the same `tree-{:03}` convention `verify.rs`'s own
    /// `run_steps` already uses for one scratch directory per unit of work keyed
    /// by position. Deriving the directory from `name` instead (e.g. replacing
    /// `/` with `_`) looks safe but is not injective: branches literally named
    /// `"a/b"` and `"a_b"` would both resolve to the same sanitized directory and
    /// silently clobber each other's tree and build output. A position can never
    /// collide with another position in the same call, so it is the only key
    /// that is safe without knowing every other branch's name in advance.
    /// `BranchResult.name` still carries the real, unsanitized name — slash and
    /// all.
    fn run_branch(
        remote: &str,
        kind: RefKind,
        name: &str,
        index: usize,
        cfg: &RepoConfig,
        place: &Place,
    ) -> Result<(String, Option<TreeOutcome>), BranchReportError> {
        let Place {
            runner,
            scratch_bare,
            work_dir,
            limits,
        } = *place;
        let dest = work_dir.join(format!("tree-{index:03}"));
        let sha = kind.fetch_tree(remote, name, scratch_bare, &dest, limits)?;
        let Some(runner) = runner else {
            return Ok((sha, None));
        };

        let blobs = Materialize::read_dir_recursive(&dest).map_err(|source| {
            BranchReportError::Verify(VerifyError::Io {
                path: dest.clone(),
                source,
            })
        })?;

        let outcome = Verifier::run_tree(
            runner,
            &dest,
            &work_dir.join(format!("target-{index:03}")),
            &blobs,
            cfg.check.as_deref().unwrap_or(DEFAULT_CHECK),
            Some(cfg.verify.as_deref().unwrap_or(DEFAULT_VERIFY)),
            cfg.toolchain.as_deref(),
            TOOLCHAIN_PROBE,
            false, // records_output: a branch tip records no output fences.
            cfg.timeout.unwrap_or(DEFAULT_TIMEOUT),
            &cfg.env,
        )
        .map_err(BranchReportError::Verify)?;

        Ok((sha, Some(outcome)))
    }

    /// Build and write a [`BranchReport`] for every selected `[repos.<name>]`
    /// table — the repo-selection and file-naming orchestration behind `bower
    /// branch-report`, kept here rather than in `main.rs` so it is unit-testable
    /// against a `FakeForge` directly, the way `plan_push` is
    /// (`bower/tests/push.rs`), without needing the compiled binary.
    ///
    /// Iterates `repos` directly, never through the kernel's resolved plan — a
    /// branch report needs no step plan, only each table's own `github` slug and
    /// `check`/`verify` commands. `only` filters to one table by its
    /// `[repos.<name>]` key; `None` selects every table that has a `github` key,
    /// silently skipping the rest (a local-only book publishes nothing to report
    /// on). Naming a table with no `github` key explicitly is an error instead of
    /// a silent zero-branch report.
    ///
    /// `work` is scratch space this call owns. Each selected table gets its own
    /// bare scratch repo at `work.join("<name>.git")`, reused across its branches
    /// (see [`BranchReport::fetch_branch_tree`]), and its own tree/target scratch directory at
    /// `work.join("<name>")`. Keyed by the config key, not the `github` slug —
    /// the slug itself may contain a `/`, which a directory name cannot.
    ///
    /// When more than one table is selected, each report is written to
    /// `out.join("<name>-BRANCH_REPORT.md")`; with exactly one (the normal case
    /// for every book this project ships today), it is written to `out` as given
    /// — the same `single` rule `run_push` applies to `--out` (`main.rs`).
    ///
    /// # Errors
    ///
    /// [`BranchReportRunError::NotConfigured`] if `only` names a table with no
    /// `github` key; [`BranchReportRunError::NoMatch`] if nothing was selected;
    /// [`BranchReportRunError::Io`] if a report could not be written to disk.
    pub fn run_branch_report(
        forge: &dyn Forge,
        repos: &BTreeMap<String, RepoConfig>,
        only: Option<&str>,
        out: &Path,
        work: &Path,
        generated_at: &str,
        runner: Option<&dyn Runner>,
    ) -> Result<Vec<BranchReport>, BranchReportRunError> {
        let mut selected: Vec<(&str, &RepoConfig, &str)> = Vec::new();
        for (name, cfg) in repos {
            if only.is_some_and(|want| want != name) {
                continue;
            }
            match &cfg.github {
                Some(slug) => selected.push((name.as_str(), cfg, slug.as_str())),
                None if only.is_some() => {
                    return Err(BranchReportRunError::NotConfigured(name.clone()));
                }
                None => {}
            }
        }

        if selected.is_empty() {
            return Err(BranchReportRunError::NoMatch);
        }

        let single = selected.len() == 1;
        let mut reports = Vec::with_capacity(selected.len());
        // One deadline for the whole run, across every repo.
        let budget = Budget::starting_now(Limits::DEFAULT);

        for (name, cfg, slug) in selected {
            let scratch_bare = work.join(format!("{name}.git"));
            let work_dir = work.join(name);
            let report = Self::build_report_within(
                forge,
                slug,
                cfg,
                &scratch_bare,
                &work_dir,
                generated_at,
                &budget,
                runner,
            );

            let path = if single {
                out.to_path_buf()
            } else {
                out.join(format!("{name}-BRANCH_REPORT.md"))
            };
            Self::write_report(&path, &report)?;
            reports.push(report);
        }

        Ok(reports)
    }

    /// Write `report`'s `Display` output to `path`, creating its parent
    /// directory first — `out`'s directory need not exist yet.
    fn write_report(path: &Path, report: &BranchReport) -> Result<(), BranchReportRunError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|source| BranchReportRunError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        std::fs::write(path, report.to_string()).map_err(|source| BranchReportRunError::Io {
            path: path.to_path_buf(),
            source,
        })
    }

    /// Escape a branch name for a Markdown table cell: a literal `|` would
    /// otherwise be read as a cell boundary, splitting the row. Git ref names
    /// may legally contain one (`git check-ref-format` does not forbid it),
    /// unusual as that is in practice. `\` goes first, so escaping `|` never
    /// doubles up a backslash that was already there for it.
    fn escape_cell(name: &str) -> String {
        name.replace('\\', "\\\\").replace('|', "\\|")
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    struct Fx;

    impl Fx {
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
            let dir = Self::fresh_dir(&format!("{case}-remote"));
            std::fs::create_dir_all(&dir).unwrap();
            Self::git(&dir, &["init", "-q", "-b", "main"]);
            Self::git(&dir, &["config", "user.email", "t@example.invalid"]);
            Self::git(&dir, &["config", "user.name", "T"]);
            std::fs::write(dir.join("a.txt"), "A\n").unwrap();
            Self::git(&dir, &["add", "a.txt"]);
            Self::git(&dir, &["commit", "-q", "-m", "a"]);
            Self::git(&dir, &["checkout", "-q", "-b", "other"]);
            Self::git(&dir, &["rm", "-q", "a.txt"]);
            std::fs::write(dir.join("b.txt"), "B\n").unwrap();
            Self::git(&dir, &["add", "b.txt"]);
            Self::git(&dir, &["commit", "-q", "-m", "b"]);
            dir
        }

        fn write_files(dir: &Path, files: &[(&str, &str)]) {
            for (path, content) in files {
                let full = dir.join(path);
                if let Some(parent) = full.parent() {
                    std::fs::create_dir_all(parent).unwrap();
                }
                std::fs::write(full, content).unwrap();
            }
        }

        /// Clear everything but `.git` from a working tree, so the next branch's
        /// commit holds exactly the files it lists — never a leftover from the
        /// branch committed before it.
        fn clean_worktree(dir: &Path) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let entry = entry.unwrap();
                if entry.file_name() == ".git" {
                    continue;
                }
                let path = entry.path();
                if path.is_dir() {
                    std::fs::remove_dir_all(path).unwrap();
                } else {
                    std::fs::remove_file(path).unwrap();
                }
            }
        }

        /// A local (non-bare) repo with one orphan-committed branch per entry.
        /// Unlike `fixture_remote` above (one branch built on the other), each
        /// branch here is independent, which is what `build_report`'s tests need:
        /// a tree with no `Cargo.toml` for a failing check, one with a failing
        /// test for a failing verify, one with its own toolchain pin, and so on,
        /// without one tree's scaffolding leaking into the next.
        fn multi_branch_remote(case: &str, branches: &[(&str, &[(&str, &str)])]) -> PathBuf {
            let dir = Self::fresh_dir(&format!("{case}-remote"));
            std::fs::create_dir_all(&dir).unwrap();
            let (first_name, first_files) = branches[0];
            Self::git(&dir, &["init", "-q", "-b", first_name]);
            Self::git(&dir, &["config", "user.email", "t@example.invalid"]);
            Self::git(&dir, &["config", "user.name", "T"]);
            Self::write_files(&dir, first_files);
            Self::git(&dir, &["add", "-A"]);
            Self::git(&dir, &["commit", "-q", "-m", first_name]);
            for (name, files) in &branches[1..] {
                Self::git(&dir, &["checkout", "-q", "--orphan", name]);
                Self::clean_worktree(&dir);
                Self::write_files(&dir, files);
                Self::git(&dir, &["add", "-A"]);
                Self::git(&dir, &["commit", "-q", "-m", name]);
            }
            dir
        }

        /// A bare scratch repo, already initialized and configured so that
        /// fetching `build_report`'s computed `ForgeCli::remote_url(repo)` actually reaches
        /// `fixture` on disk — `git config url.<fixture>.insteadOf <github-url>`,
        /// the same URL-rewrite trick a developer uses to point a real remote at
        /// a local mirror. `build_report` never learns of this: it calls
        /// `BranchReport::fetch_branch_tree(&ForgeCli::remote_url(repo), …)` exactly as it would in
        /// production, and `ensure_scratch_bare` only (re)initializes a
        /// `scratch_bare` that has no `HEAD` yet, so pre-creating it here (with
        /// this config already in place) is never clobbered.
        fn redirecting_scratch_bare(case: &str, repo: &str, fixture: &Path) -> PathBuf {
            let bare = Self::fresh_dir(&format!("{case}-bare"));
            Self::redirecting_scratch_bare_at(&bare, repo, fixture);
            bare
        }

        /// [`redirecting_scratch_bare`], at a caller-chosen path rather than one
        /// computed from a case name — for
        /// `run_branch_report__two_matched_repos_write_two_distinct_files`, which
        /// needs the redirect pre-seeded at the exact `work.join("<name>.git")`
        /// path `run_branch_report` itself will compute.
        fn redirecting_scratch_bare_at(bare: &Path, repo: &str, fixture: &Path) {
            let out = Command::new("git")
                .arg("init")
                .arg("-q")
                .arg("--bare")
                .arg(bare)
                .output()
                .unwrap();
            assert!(out.status.success());
            let out = Command::new("git")
                .arg("-C")
                .arg(bare)
                .arg("config")
                .arg(format!("url.{}.insteadOf", fixture.display()))
                .arg(ForgeCli::remote_url(repo))
                .output()
                .unwrap();
            assert!(out.status.success());
        }

        fn ok_outcome(cmd: &str) -> Outcome {
            Outcome {
                command: cmd.to_string(),
                success: true,
                timed_out: false,
                output: String::new(),
            }
        }

        /// Unwrap a [`BranchOutcome::Tested`], panicking with the actual variant
        /// otherwise — the `BranchOutcome` equivalent of `Result::unwrap` for
        /// tests that expect a branch to have actually run.
        fn tested(outcome: &BranchOutcome) -> &TreeOutcome {
            match outcome {
                BranchOutcome::Tested(o) => o,
                BranchOutcome::SiteBranch => panic!("expected Tested, got SiteBranch"),
                BranchOutcome::NotRun => panic!("expected Tested, got NotRun"),
                BranchOutcome::Error(e) => panic!("expected Tested, got Error({e})"),
            }
        }

        /// [`Limits::DEFAULT`], with `edit` applied, starting now.
        fn budget(edit: impl FnOnce(&mut Limits)) -> Budget {
            let mut limits = Limits::DEFAULT;
            edit(&mut limits);
            Budget::starting_now(limits)
        }

        /// A remote with `branches`, each holding `files`, and a fake forge
        /// listing them: the setup every limits test shares.
        fn limited(
            case: &str,
            branches: &[&str],
            files: &[(&str, &str)],
        ) -> (crate::forge::FakeForge, PathBuf, String) {
            let spec: Vec<(&str, &[(&str, &str)])> = branches.iter().map(|b| (*b, files)).collect();
            let fixture = Self::multi_branch_remote(case, &spec);
            let repo = format!("o/{case}");
            let scratch = Self::redirecting_scratch_bare(case, &repo, &fixture);
            let mut forge =
                crate::forge::FakeForge::new(crate::forge::RemoteState::HasContent, None);
            forge.heads = branches
                .iter()
                .map(|b| (format!("refs/heads/{b}"), "a".repeat(40)))
                .collect();
            (forge, scratch, repo)
        }

        fn fail_outcome(cmd: &str, output: &str) -> Outcome {
            Outcome {
                command: cmd.to_string(),
                success: false,
                timed_out: false,
                output: output.to_string(),
            }
        }
    }

    #[test]
    fn fetch_branch_tree__exports_the_tips_tree() {
        let remote = Fx::fixture_remote("exports");
        let scratch = Fx::fresh_dir("exports-bare");
        let dest = Fx::fresh_dir("exports-dest");

        let sha =
            BranchReport::fetch_branch_tree(remote.to_str().unwrap(), "other", &scratch, &dest)
                .unwrap();

        assert_eq!(sha, Fx::git(&remote, &["rev-parse", "other"]).trim());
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

        let out = BranchReport::pipe_through(first, second).unwrap();

        assert!(out.first_ok, "stderr: {}", out.first_stderr);
        assert_eq!(out.first_stderr.len(), 300_000);
        assert!(out.second_ok, "stderr: {}", out.second_stderr);
    }

    #[test]
    fn pipe_through__a_second_that_exits_early_must_not_hang_forever() {
        // Reproduced directly against the unfixed function: `first` writes
        // several MB to stdout — comfortably over any OS pipe buffer —
        // while `second` exits immediately without reading any of it. The
        // unfixed `pipe_through` kept this process's own copy of the pipe's
        // read end open (inside `second`'s own `Command`, not yet dropped)
        // after `second`'s child had already exited, so the kernel still
        // saw a reader and never delivered SIGPIPE to `first`: it blocked
        // on the full pipe forever, and `stderr_reader.join()` with it.
        // Run on its own thread with a generous but finite timeout, so a
        // regression fails this test instead of hanging the whole suite.
        let (tx, rx) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let mut first = Command::new("sh");
            first.arg("-c").arg("head -c 4000000 /dev/zero");
            let mut second = Command::new("sh");
            second.arg("-c").arg("exit 1");
            let _ = tx.send(BranchReport::pipe_through(first, second));
        });

        let result = rx.recv_timeout(std::time::Duration::from_secs(10)).expect(
            "pipe_through did not return within 10s: `second` exiting early left `first` \
             blocked on a full pipe forever",
        );
        let out = result.unwrap();
        assert!(!out.second_ok, "`second` exited 1");
    }

    #[test]
    fn fetch_branch_tree__empties_dest_of_stale_content_first() {
        let remote = Fx::fixture_remote("stale");
        let scratch = Fx::fresh_dir("stale-bare");
        let dest = Fx::fresh_dir("stale-dest");
        std::fs::create_dir_all(&dest).unwrap();
        std::fs::write(dest.join("stale.txt"), "old").unwrap();

        BranchReport::fetch_branch_tree(remote.to_str().unwrap(), "other", &scratch, &dest)
            .unwrap();

        assert!(
            !dest.join("stale.txt").exists(),
            "emptying dest must remove stale content"
        );
        assert_eq!(std::fs::read_to_string(dest.join("b.txt")).unwrap(), "B\n");
    }

    #[test]
    fn fetch_branch_tree__unknown_branch_is_an_error() {
        let remote = Fx::fixture_remote("unknown");
        let scratch = Fx::fresh_dir("unknown-bare");
        let dest = Fx::fresh_dir("unknown-dest");

        match BranchReport::fetch_branch_tree(
            remote.to_str().unwrap(),
            "no-such-branch",
            &scratch,
            &dest,
        ) {
            Err(BranchReportError::Fetch { .. }) => {}
            other => panic!("expected Fetch error, got {other:?}"),
        }
    }

    #[test]
    fn fetch_branch_tree__a_tag_sharing_the_branchs_name_does_not_shadow_it() {
        // Confirmed against real git 2.56: `git fetch <url> <short-name>` is
        // ambiguous once a tag of the same name exists, and resolves the
        // *tag* — silently fetching the wrong tree. Qualifying the fetch
        // argument as `refs/heads/<name>` is what this test proves.
        let remote = Fx::fixture_remote("tagshadow");
        // `fixture_remote` leaves `main` on `a.txt` = "A" and builds branch
        // `other` on top with `a.txt` removed and `b.txt` = "B" added. A
        // tag named `other`, left on `main`'s commit, points at a tree that
        // still has `a.txt` and never had `b.txt` — different enough from
        // branch `other`'s tree that fetching the wrong one is obvious.
        Fx::git(&remote, &["tag", "other", "main"]);

        let scratch = Fx::fresh_dir("tagshadow-bare");
        let dest = Fx::fresh_dir("tagshadow-dest");

        let sha =
            BranchReport::fetch_branch_tree(remote.to_str().unwrap(), "other", &scratch, &dest)
                .unwrap();

        assert_eq!(
            sha,
            Fx::git(&remote, &["rev-parse", "refs/heads/other"]).trim(),
            "must resolve the branch, not the tag of the same name"
        );
        assert_eq!(std::fs::read_to_string(dest.join("b.txt")).unwrap(), "B\n");
        assert!(
            !dest.join("a.txt").exists(),
            "fetched the tag's tree (which still has a.txt) instead of the branch's"
        );
    }

    #[test]
    fn fetch_branch_tree__a_branch_named_like_an_option_is_fetched_not_parsed_as_one() {
        // Confirmed against real git 2.56: `git fetch <url>
        // --no-write-fetch-head` is parsed as that flag, not as a ref — the
        // fetch "succeeds" but never writes FETCH_HEAD, so the very next
        // step (`rev-parse FETCH_HEAD`) fails outright against a fresh
        // scratch repo (or, against a reused one, would silently resolve
        // whatever an *earlier* fetch left there, reporting that stale tree
        // under the new branch's name). `git check-ref-format` accepts this
        // as a branch name; qualifying it as
        // `refs/heads/--no-write-fetch-head` never starts with `-`, so git
        // reads it as a ref unambiguously.
        let remote = Fx::fresh_dir("optionish-remote");
        std::fs::create_dir_all(&remote).unwrap();
        Fx::git(&remote, &["init", "-q", "-b", "main"]);
        Fx::git(&remote, &["config", "user.email", "t@example.invalid"]);
        Fx::git(&remote, &["config", "user.name", "T"]);
        std::fs::write(remote.join("a.txt"), "A\n").unwrap();
        Fx::git(&remote, &["add", "a.txt"]);
        Fx::git(&remote, &["commit", "-q", "-m", "a"]);
        // `checkout -b` cannot take a branch name that looks like one of
        // its own flags; `update-ref` creates the same ref without that
        // ambiguity.
        Fx::git(
            &remote,
            &["update-ref", "refs/heads/--no-write-fetch-head", "HEAD"],
        );

        let scratch = Fx::fresh_dir("optionish-bare");
        let dest = Fx::fresh_dir("optionish-dest");

        let sha = BranchReport::fetch_branch_tree(
            remote.to_str().unwrap(),
            "--no-write-fetch-head",
            &scratch,
            &dest,
        )
        .unwrap();

        assert_eq!(
            sha,
            Fx::git(&remote, &["rev-parse", "refs/heads/--no-write-fetch-head"]).trim()
        );
        assert_eq!(std::fs::read_to_string(dest.join("a.txt")).unwrap(), "A\n");
    }

    #[test]
    fn fetch_branch_tree__reuses_the_scratch_bare_repo_across_branches() {
        let remote = Fx::fixture_remote("reuse");
        let scratch = Fx::fresh_dir("reuse-bare");

        BranchReport::fetch_branch_tree(
            remote.to_str().unwrap(),
            "main",
            &scratch,
            &Fx::fresh_dir("reuse-dest-1"),
        )
        .unwrap();
        std::fs::write(scratch.join("sentinel"), "").unwrap();
        let dest2 = Fx::fresh_dir("reuse-dest-2");
        BranchReport::fetch_branch_tree(remote.to_str().unwrap(), "other", &scratch, &dest2)
            .unwrap();

        assert!(
            scratch.join("sentinel").exists(),
            "scratch_bare must not be recreated"
        );
        assert_eq!(std::fs::read_to_string(dest2.join("b.txt")).unwrap(), "B\n");
    }

    #[test]
    fn fetch_tree__an_annotated_tag_exports_its_commits_tree_and_sha() {
        let remote = Fx::fixture_remote("annotated");
        Fx::git(&remote, &["tag", "-a", "-m", "release", "v1", "main"]);
        let scratch = Fx::fresh_dir("annotated-bare");
        let dest = Fx::fresh_dir("annotated-dest");

        let sha = RefKind::Tag
            .fetch_tree(
                remote.to_str().unwrap(),
                "v1",
                &scratch,
                &dest,
                &Limits::DEFAULT,
            )
            .unwrap();

        assert_eq!(
            sha,
            Fx::git(&remote, &["rev-parse", "v1^{commit}"]).trim(),
            "the commit, not the tag object"
        );
        assert_eq!(std::fs::read_to_string(dest.join("a.txt")).unwrap(), "A\n");
        assert!(!dest.join("b.txt").exists());
    }

    #[test]
    fn fetch_tree__a_branch_sharing_the_tags_name_does_not_shadow_it() {
        // The mirror of the branch-side test: `fixture_remote`'s branch
        // `other` has `b.txt`; a tag `other` on `main` does not.
        let remote = Fx::fixture_remote("branchshadow");
        Fx::git(&remote, &["tag", "other", "main"]);
        let scratch = Fx::fresh_dir("branchshadow-bare");
        let dest = Fx::fresh_dir("branchshadow-dest");

        RefKind::Tag
            .fetch_tree(
                remote.to_str().unwrap(),
                "other",
                &scratch,
                &dest,
                &Limits::DEFAULT,
            )
            .unwrap();

        assert!(dest.join("a.txt").exists());
        assert!(
            !dest.join("b.txt").exists(),
            "fetched the branch, not the tag"
        );
    }

    // --- `build_report` ----------------------------------------------------

    use std::collections::BTreeMap;
    use std::time::Duration;

    use crate::forge::{FakeForge, RemoteState};
    use crate::runner::HostRunner;
    use crate::verify::Outcome;

    const CARGO_TOML: &str =
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

    #[test]
    fn build_report__a_passing_branch_is_upheld() {
        let fixture = Fx::multi_branch_remote(
            "passing",
            &[(
                "main",
                &[
                    ("Cargo.toml", CARGO_TOML),
                    (
                        "src/lib.rs",
                        "pub fn add(a: i32, b: i32) -> i32 { a + b }\n\n\
                         #[test]\nfn it_works() { assert_eq!(add(1, 1), 2); }\n",
                    ),
                ],
            )],
        );
        let repo = "o/passing";
        let scratch = Fx::redirecting_scratch_bare("passing", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.heads = BTreeMap::from([("refs/heads/main".to_string(), "a".repeat(40))]);

        let report = BranchReport::build_report(
            &forge,
            repo,
            &RepoConfig::default(),
            &scratch,
            &Fx::fresh_dir("passing-work"),
            "t",
            Some(&HostRunner),
        );

        let branches = report.branches.unwrap();
        assert_eq!(branches.len(), 1);
        assert_eq!(branches[0].name, "main");
        let outcome = Fx::tested(&branches[0].outcome);
        assert!(outcome.check.success, "check: {}", outcome.check.output);
        let verify = outcome.verify.as_ref().unwrap();
        assert!(verify.success, "verify: {}", verify.output);
    }

    #[test]
    fn build_report__a_failing_check_skips_verify() {
        let fixture = Fx::multi_branch_remote("nocargo", &[("main", &[("a.txt", "A\n")])]);
        let repo = "o/nocargo";
        let scratch = Fx::redirecting_scratch_bare("nocargo", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.heads = BTreeMap::from([("refs/heads/main".to_string(), "a".repeat(40))]);

        let report = BranchReport::build_report(
            &forge,
            repo,
            &RepoConfig::default(),
            &scratch,
            &Fx::fresh_dir("nocargo-work"),
            "t",
            Some(&HostRunner),
        );

        let branches = report.branches.unwrap();
        let outcome = Fx::tested(&branches[0].outcome);
        assert!(!outcome.check.success);
        assert!(outcome.verify.is_none());
    }

    #[test]
    fn build_report__a_failing_verify_is_reported() {
        let fixture = Fx::multi_branch_remote(
            "badtest",
            &[(
                "main",
                &[
                    ("Cargo.toml", CARGO_TOML),
                    (
                        "src/lib.rs",
                        "#[test]\nfn broken() { assert!(false, \"assertion failed\"); }\n",
                    ),
                ],
            )],
        );
        let repo = "o/badtest";
        let scratch = Fx::redirecting_scratch_bare("badtest", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.heads = BTreeMap::from([("refs/heads/main".to_string(), "a".repeat(40))]);

        let report = BranchReport::build_report(
            &forge,
            repo,
            &RepoConfig::default(),
            &scratch,
            &Fx::fresh_dir("badtest-work"),
            "t",
            Some(&HostRunner),
        );

        let branches = report.branches.unwrap();
        let outcome = Fx::tested(&branches[0].outcome);
        assert!(outcome.check.success, "check: {}", outcome.check.output);
        let verify = outcome.verify.as_ref().unwrap();
        assert!(!verify.success);
    }

    #[test]
    fn build_report__an_unfetchable_branch_is_a_branchreporterror_not_a_panic() {
        let fixture = Fx::multi_branch_remote(
            "missing",
            &[(
                "main",
                &[
                    ("Cargo.toml", CARGO_TOML),
                    ("src/lib.rs", "pub fn x() {}\n"),
                ],
            )],
        );
        let repo = "o/missing";
        let scratch = Fx::redirecting_scratch_bare("missing", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        // Alphabetically first, so its `Err` is produced — and the loop
        // keeps going to produce `main`'s `Ok` too — before the test could
        // mistake "it stopped early" for "it never reached the bad one".
        forge.heads = BTreeMap::from([
            ("refs/heads/aaa-missing".to_string(), "a".repeat(40)),
            ("refs/heads/main".to_string(), "b".repeat(40)),
        ]);

        let report = BranchReport::build_report(
            &forge,
            repo,
            &RepoConfig::default(),
            &scratch,
            &Fx::fresh_dir("missing-work"),
            "t",
            Some(&HostRunner),
        );

        let branches = report.branches.unwrap();
        assert_eq!(branches.len(), 2);
        assert_eq!(branches[0].name, "aaa-missing");
        match &branches[0].outcome {
            BranchOutcome::Error(BranchReportError::Fetch { .. }) => {}
            BranchOutcome::Error(other) => panic!("expected a Fetch error, got: {other}"),
            BranchOutcome::Tested(_) => panic!("expected a Fetch error, got Tested"),
            BranchOutcome::SiteBranch => panic!("expected a Fetch error, got SiteBranch"),
            BranchOutcome::NotRun => panic!("expected a Fetch error, got NotRun"),
        }
        assert_eq!(branches[1].name, "main");
        assert!(
            matches!(branches[1].outcome, BranchOutcome::Tested(_)),
            "the loop must continue past a bad branch"
        );
    }

    #[test]
    fn build_report__a_branch_with_its_own_toolchain_pin_keeps_it() {
        // Under `cargo test`, rustup's proxy has already exported
        // RUSTUP_TOOLCHAIN into this process. `s.sh` must not see the repo's
        // configured toolchain leak in either — only the tree's own pin
        // should ever decide, and the pin itself is never passed as an env
        // var, so the only correct thing for the script to see is "unset".
        let fixture = Fx::multi_branch_remote(
            "pinned",
            &[(
                "main",
                &[
                    ("rust-toolchain.toml", "[toolchain]\nchannel = \"stable\"\n"),
                    ("s.sh", "echo \"${RUSTUP_TOOLCHAIN:-unset}\"\n"),
                ],
            )],
        );
        let repo = "o/pinned";
        let scratch = Fx::redirecting_scratch_bare("pinned", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.heads = BTreeMap::from([("refs/heads/main".to_string(), "a".repeat(40))]);
        let cfg = RepoConfig {
            check: Some("sh s.sh".to_string()),
            verify: Some("true".to_string()),
            toolchain: Some("bogus-should-not-be-used".to_string()),
            ..RepoConfig::default()
        };

        let report = BranchReport::build_report(
            &forge,
            repo,
            &cfg,
            &scratch,
            &Fx::fresh_dir("pinned-work"),
            "t",
            Some(&HostRunner),
        );

        let branches = report.branches.unwrap();
        let outcome = Fx::tested(&branches[0].outcome);
        assert_eq!(outcome.check.output, "unset\n");
    }

    #[test]
    fn build_report__the_repos_toolchain_key_reaches_a_branch_with_no_pin_of_its_own() {
        // The opposite direction from the pin test above, and the exact
        // case the plan's own Review Focus names: a tree with *no*
        // `rust-toolchain.toml`/`rust-toolchain` of its own must still see
        // the repo's `toolchain` key reach it as `RUSTUP_TOOLCHAIN`. "1.100.1"
        // is this very workspace's own pinned toolchain (`rust-toolchain.toml`
        // at the repo root), already installed wherever these tests run —
        // including CI, which must install it just to build `bower` — so
        // `run_tree`'s toolchain probe resolves it without installing
        // anything new or touching the network, the same reason the pin
        // test above can use a bogus value safely (there, the tree's own
        // pin shadows it before it ever reaches rustup).
        let fixture = Fx::multi_branch_remote(
            "unpinned",
            &[("main", &[("s.sh", "echo \"${RUSTUP_TOOLCHAIN:-unset}\"\n")])],
        );
        let repo = "o/unpinned";
        let scratch = Fx::redirecting_scratch_bare("unpinned", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.heads = BTreeMap::from([("refs/heads/main".to_string(), "a".repeat(40))]);
        let cfg = RepoConfig {
            check: Some("sh s.sh".to_string()),
            verify: Some("true".to_string()),
            toolchain: Some("1.100.1".to_string()),
            ..RepoConfig::default()
        };

        let report = BranchReport::build_report(
            &forge,
            repo,
            &cfg,
            &scratch,
            &Fx::fresh_dir("unpinned-work"),
            "t",
            Some(&HostRunner),
        );

        let branches = report.branches.unwrap();
        let outcome = Fx::tested(&branches[0].outcome);
        assert_eq!(
            outcome.check.output, "1.100.1\n",
            "the repo's toolchain key must reach a tree that pins none of its own"
        );
    }

    #[test]
    fn build_report__an_unreachable_remote_is_reported_not_panicked() {
        let forge = FakeForge::unreachable("down");
        let report = BranchReport::build_report(
            &forge,
            "o/r",
            &RepoConfig::default(),
            &Fx::fresh_dir("unreachable-bare"),
            &Fx::fresh_dir("unreachable-work"),
            "t",
            Some(&HostRunner),
        );
        assert!(matches!(
            report.branches,
            Err(ForgeError::Unreachable { .. })
        ));
    }

    #[test]
    fn build_report__a_slash_in_the_branch_name_does_not_escape_work_dir() {
        let fixture = Fx::multi_branch_remote("slash", &[("feat/greet-many", &[("c.txt", "C\n")])]);
        let repo = "o/slash";
        let scratch = Fx::redirecting_scratch_bare("slash", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.heads = BTreeMap::from([("refs/heads/feat/greet-many".to_string(), "a".repeat(40))]);
        let work_dir = Fx::fresh_dir("slash-work");

        let report = BranchReport::build_report(
            &forge,
            repo,
            &RepoConfig::default(),
            &scratch,
            &work_dir,
            "t",
            Some(&HostRunner),
        );

        let branches = report.branches.unwrap();
        assert_eq!(branches[0].name, "feat/greet-many");
        // The scratch directory is named by position (`tree-000`), never by
        // the branch's own name, so a slash in it has nothing to escape
        // into: there is no `work_dir/feat/greet-many` two-segment path for
        // it to land at, and no sibling `work_dir/feat` directory a later
        // branch's own path could collide with.
        assert_eq!(
            std::fs::read_to_string(work_dir.join("tree-000").join("c.txt")).unwrap(),
            "C\n"
        );
        assert!(
            !work_dir.join("feat").exists(),
            "a slash in the branch name must not create a directory segment \
             of its own inside work_dir"
        );
    }

    #[test]
    fn build_report__two_branches_whose_slugs_would_collide_get_distinct_directories() {
        // Under the old `name.replace('/', "_")` scheme, "a/b" and "a_b"
        // both sanitize to "a_b" and would share one scratch directory — the
        // second branch's fetch silently overwriting the first's tree before
        // it was ever checked. Position-keyed directories (`tree-000`,
        // `tree-001`, …) cannot collide this way: two branches never share a
        // position in the same call.
        let fixture = Fx::multi_branch_remote(
            "collide",
            &[
                ("a/b", &[("x.txt", "FROM-A-SLASH-B\n")]),
                ("a_b", &[("x.txt", "FROM-A-UNDERSCORE-B\n")]),
            ],
        );
        let repo = "o/collide";
        let scratch = Fx::redirecting_scratch_bare("collide", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        // `/` (0x2F) sorts before `_` (0x5F), so `BTreeMap` iteration visits
        // "a/b" (index 0) before "a_b" (index 1) — pinning the order this
        // assertion relies on.
        forge.heads = BTreeMap::from([
            ("refs/heads/a/b".to_string(), "a".repeat(40)),
            ("refs/heads/a_b".to_string(), "b".repeat(40)),
        ]);
        let work_dir = Fx::fresh_dir("collide-work");

        let report = BranchReport::build_report(
            &forge,
            repo,
            &RepoConfig::default(),
            &scratch,
            &work_dir,
            "t",
            Some(&HostRunner),
        );

        let branches = report.branches.unwrap();
        assert_eq!(branches[0].name, "a/b");
        assert_eq!(branches[1].name, "a_b");
        assert_eq!(
            std::fs::read_to_string(work_dir.join("tree-000").join("x.txt")).unwrap(),
            "FROM-A-SLASH-B\n",
            "branch \"a/b\"'s tree must not be clobbered by \"a_b\"'s fetch"
        );
        assert_eq!(
            std::fs::read_to_string(work_dir.join("tree-001").join("x.txt")).unwrap(),
            "FROM-A-UNDERSCORE-B\n",
            "branch \"a_b\"'s tree must not be clobbered by \"a/b\"'s fetch"
        );
    }

    #[test]
    fn build_report__honors_the_repos_configured_timeout() {
        let fixture = Fx::multi_branch_remote("timeout", &[("main", &[("a.txt", "A\n")])]);
        let repo = "o/timeout";
        let scratch = Fx::redirecting_scratch_bare("timeout", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.heads = BTreeMap::from([("refs/heads/main".to_string(), "a".repeat(40))]);
        let cfg = RepoConfig {
            check: Some("sleep 2".to_string()),
            timeout: Some(Duration::from_millis(50)),
            ..RepoConfig::default()
        };

        let report = BranchReport::build_report(
            &forge,
            repo,
            &cfg,
            &scratch,
            &Fx::fresh_dir("timeout-work"),
            "t",
            Some(&HostRunner),
        );

        let branches = report.branches.unwrap();
        let outcome = Fx::tested(&branches[0].outcome);
        assert!(outcome.check.timed_out);
    }

    #[test]
    fn limits__refs_past_the_limit_are_counted_not_fetched() {
        let (forge, scratch, repo) = Fx::limited("lim-refs", &["a", "b", "c"], &[("x.txt", "x\n")]);
        let cfg = RepoConfig {
            check: Some("true".into()),
            verify: Some("true".into()),
            ..RepoConfig::default()
        };
        let report = BranchReport::build_report_within(
            &forge,
            &repo,
            &cfg,
            &scratch,
            &Fx::fresh_dir("lim-refs-work"),
            "t",
            &Fx::budget(|l| l.refs = 2),
            Some(&HostRunner),
        );
        assert_eq!(report.unchecked, 1);
        assert!(report.has_failure());
        assert_eq!(report.branches.as_ref().unwrap().len(), 2);
        let text = report.to_string();
        assert!(text.contains("1 more ref was not checked"), "{text}");
    }

    #[test]
    fn limits__a_tree_with_too_many_files_is_refused_before_extraction() {
        let (forge, scratch, repo) = Fx::limited(
            "lim-files",
            &["main"],
            &[("a.txt", "a\n"), ("b.txt", "b\n"), ("c.txt", "c\n")],
        );
        let work = Fx::fresh_dir("lim-files-work");
        let report = BranchReport::build_report_within(
            &forge,
            &repo,
            &RepoConfig::default(),
            &scratch,
            &work,
            "t",
            &Fx::budget(|l| l.files = 2),
            Some(&HostRunner),
        );
        let branches = report.branches.unwrap();
        match &branches[0].outcome {
            BranchOutcome::Error(e) => assert!(e.to_string().contains("3 files"), "{e}"),
            _ => panic!("expected the tree refused"),
        }
        assert!(!work.join("tree-000").join("a.txt").exists());
    }

    #[test]
    fn limits__a_tree_with_too_many_bytes_is_refused_before_extraction() {
        let big = "x".repeat(100);
        let (forge, scratch, repo) = Fx::limited("lim-bytes", &["main"], &[("big.txt", &big)]);
        let work = Fx::fresh_dir("lim-bytes-work");
        let report = BranchReport::build_report_within(
            &forge,
            &repo,
            &RepoConfig::default(),
            &scratch,
            &work,
            "t",
            &Fx::budget(|l| l.bytes = 10),
            Some(&HostRunner),
        );
        let branches = report.branches.unwrap();
        match &branches[0].outcome {
            BranchOutcome::Error(e) => assert!(e.to_string().contains("100 bytes"), "{e}"),
            _ => panic!("expected the tree refused"),
        }
        assert!(!work.join("tree-000").join("big.txt").exists());
    }

    #[test]
    fn limits__a_ref_reached_after_the_deadline_is_not_fetched() {
        let (forge, scratch, repo) = Fx::limited("lim-late", &["main"], &[("x.txt", "x\n")]);
        let work = Fx::fresh_dir("lim-late-work");
        let report = BranchReport::build_report_within(
            &forge,
            &repo,
            &RepoConfig::default(),
            &scratch,
            &work,
            "t",
            &Fx::budget(|l| l.run = Duration::ZERO),
            Some(&HostRunner),
        );
        let branches = report.branches.unwrap();
        assert!(
            matches!(
                &branches[0].outcome,
                BranchOutcome::Error(BranchReportError::Deadline { .. })
            ),
            "expected Deadline"
        );
        assert!(!work.join("tree-000").exists());
    }

    #[test]
    fn limits__a_command_never_runs_past_the_runs_deadline() {
        let (forge, scratch, repo) = Fx::limited("lim-cmd", &["main"], &[("x.txt", "x\n")]);
        let cfg = RepoConfig {
            check: Some("sleep 20".into()),
            ..RepoConfig::default()
        };
        let began = std::time::Instant::now();
        let report = BranchReport::build_report_within(
            &forge,
            &repo,
            &cfg,
            &scratch,
            &Fx::fresh_dir("lim-cmd-work"),
            "t",
            &Fx::budget(|l| l.run = Duration::from_secs(1)),
            Some(&HostRunner),
        );
        assert!(
            began.elapsed() < Duration::from_secs(8),
            "{:?}",
            began.elapsed()
        );
        let branches = report.branches.unwrap();
        assert!(Fx::tested(&branches[0].outcome).check.timed_out);
    }

    #[test]
    fn build_report__the_rendered_sha_is_the_one_actually_fetched_not_the_stale_ls_remote_one() {
        // C1: `Forge::remote_heads` is a snapshot taken once, before any
        // branch is fetched; a push between that snapshot and this
        // branch's own fetch would make the two disagree, and the SHA
        // that was actually built is the one the report must carry.
        // Simulating that disagreement directly — handing `forge.heads` a
        // SHA the real remote never had — is simpler than racing a real
        // push, and proves the same thing.
        let fixture = Fx::multi_branch_remote("staleish", &[("main", &[("a.txt", "A\n")])]);
        let repo = "o/staleish";
        let scratch = Fx::redirecting_scratch_bare("staleish", repo, &fixture);
        let real_sha = Fx::git(&fixture, &["rev-parse", "main"]).trim().to_string();
        let stale_sha = "f".repeat(40);
        assert_ne!(
            stale_sha, real_sha,
            "the fixture must disagree with the stale SHA for this test to mean anything"
        );
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.heads = BTreeMap::from([("refs/heads/main".to_string(), stale_sha.clone())]);

        let report = BranchReport::build_report(
            &forge,
            repo,
            &RepoConfig::default(),
            &scratch,
            &Fx::fresh_dir("staleish-work"),
            "t",
            Some(&HostRunner),
        );

        let branches = report.branches.unwrap();
        assert_eq!(
            branches[0].sha, real_sha,
            "the reported SHA must be the one fetch_branch_tree actually tested, \
             not remote_heads' stale snapshot"
        );
        assert_ne!(branches[0].sha, stale_sha);
    }

    #[test]
    fn build_report__without_a_runner_fetched_code_never_runs() {
        // Aikido 1156678557: a fetched ref's `check` is the ref's code. Without
        // `--run-fetched-code` there is no runner, and nothing of it runs.
        let marks = Fx::fresh_dir("notrun-sentinel");
        std::fs::create_dir_all(&marks).unwrap();
        let sentinel = marks.join("ran");
        let mark = format!("touch {}\n", sentinel.display());
        let fixture = Fx::multi_branch_remote("notrun", &[("main", &[("mark.sh", &mark)])]);
        let repo = "o/notrun";
        let scratch = Fx::redirecting_scratch_bare("notrun", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.heads = BTreeMap::from([("refs/heads/main".to_string(), "a".repeat(40))]);
        let cfg = RepoConfig {
            check: Some("sh mark.sh".to_string()),
            verify: Some("sh mark.sh".to_string()),
            ..RepoConfig::default()
        };

        let report = BranchReport::build_report(
            &forge,
            repo,
            &cfg,
            &scratch,
            &Fx::fresh_dir("notrun-work"),
            "t",
            None,
        );

        assert!(!sentinel.exists(), "the ref's check ran");
        assert!(!report.has_failure(), "nothing ran, so nothing failed");
        let branches = report.branches.as_ref().unwrap();
        assert!(
            matches!(branches[0].outcome, BranchOutcome::NotRun),
            "expected NotRun"
        );
        // The tree was still fetched: the row names the SHA fetched, not
        // the listing's snapshot.
        assert_eq!(
            branches[0].sha,
            Fx::git(&fixture, &["rev-parse", "main"]).trim()
        );
        let shown = report.to_string();
        assert!(shown.contains("| NOT RUN | NOT RUN |"), "{shown}");
        assert!(shown.contains("--run-fetched-code"), "{shown}");
    }

    #[test]
    fn build_report__with_a_runner_fetched_code_runs() {
        let marks = Fx::fresh_dir("run-sentinel");
        std::fs::create_dir_all(&marks).unwrap();
        let sentinel = marks.join("ran");
        let mark = format!("touch {}\n", sentinel.display());
        let fixture = Fx::multi_branch_remote("run", &[("main", &[("mark.sh", &mark)])]);
        let repo = "o/run";
        let scratch = Fx::redirecting_scratch_bare("run", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.heads = BTreeMap::from([("refs/heads/main".to_string(), "a".repeat(40))]);
        let cfg = RepoConfig {
            check: Some("sh mark.sh".to_string()),
            verify: Some("true".to_string()),
            ..RepoConfig::default()
        };

        let report = BranchReport::build_report(
            &forge,
            repo,
            &cfg,
            &scratch,
            &Fx::fresh_dir("run-work"),
            "t",
            Some(&HostRunner),
        );

        assert!(sentinel.exists(), "the ref's check did not run: {report}");
        assert!(!report.has_failure());
        assert!(!report.to_string().contains("--run-fetched-code"));
    }

    #[test]
    fn build_report__the_configured_site_branch_is_skipped_not_fetched_or_checked() {
        // I1: every real book's `bower.toml` sets `site_branch = "gh-pages"`.
        // `cargo check`ing a rendered HTML site has no `Cargo.toml` and
        // fails every time, so without this skip every real book's report
        // would always be red.
        let fixture = Fx::multi_branch_remote(
            "site",
            &[
                (
                    "main",
                    &[
                        ("Cargo.toml", CARGO_TOML),
                        ("src/lib.rs", "pub fn x() {}\n"),
                    ],
                ),
                ("gh-pages", &[("index.html", "<html></html>\n")]),
            ],
        );
        let repo = "o/site";
        let scratch = Fx::redirecting_scratch_bare("site", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        // "gh-pages" < "main" byte-for-byte, so `BTreeMap` iteration visits
        // it first (index 0); `main` is index 1.
        forge.heads = BTreeMap::from([
            ("refs/heads/gh-pages".to_string(), "a".repeat(40)),
            ("refs/heads/main".to_string(), "b".repeat(40)),
        ]);
        let cfg = RepoConfig {
            site_branch: Some("gh-pages".to_string()),
            ..RepoConfig::default()
        };
        let work_dir = Fx::fresh_dir("site-work");

        let report = BranchReport::build_report(
            &forge,
            repo,
            &cfg,
            &scratch,
            &work_dir,
            "t",
            Some(&HostRunner),
        );

        assert!(
            !report.has_failure(),
            "a skipped site branch must not count as a failure"
        );

        let branches = report.branches.unwrap();
        assert_eq!(branches[0].name, "gh-pages");
        assert!(
            matches!(branches[0].outcome, BranchOutcome::SiteBranch),
            "the site branch must be skipped, not run"
        );
        assert_eq!(branches[1].name, "main");
        let outcome = Fx::tested(&branches[1].outcome);
        assert!(outcome.check.success, "check: {}", outcome.check.output);

        assert!(
            !work_dir.join("tree-000").exists(),
            "the site branch (index 0) must never be fetched"
        );
        assert!(
            work_dir.join("tree-001").join("Cargo.toml").exists(),
            "main (index 1) must still be fetched and tested"
        );
    }

    #[test]
    fn build_report__tags_follow_the_branches_in_their_own_scratch_directories() {
        let fixture = Fx::multi_branch_remote(
            "tags",
            &[
                ("main", &[("x.txt", "FROM-MAIN\n")]),
                ("release", &[("x.txt", "FROM-TAG\n")]),
            ],
        );
        Fx::git(&fixture, &["tag", "-a", "-m", "v1", "v1", "release"]);
        let repo = "o/tags";
        let scratch = Fx::redirecting_scratch_bare("tags", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.heads = BTreeMap::from([("refs/heads/main".to_string(), "a".repeat(40))]);
        forge.tags = BTreeMap::from([("refs/tags/v1".to_string(), "b".repeat(40))]);
        let cfg = RepoConfig {
            check: Some("true".to_string()),
            verify: Some("true".to_string()),
            ..RepoConfig::default()
        };
        let work_dir = Fx::fresh_dir("tags-work");

        let report = BranchReport::build_report(
            &forge,
            repo,
            &cfg,
            &scratch,
            &work_dir,
            "t",
            Some(&HostRunner),
        );

        let refs = report.branches.unwrap();
        assert_eq!(refs.len(), 2);
        assert_eq!(
            (refs[0].kind, refs[0].name.as_str()),
            (RefKind::Branch, "main")
        );
        assert_eq!((refs[1].kind, refs[1].name.as_str()), (RefKind::Tag, "v1"));
        assert_eq!(
            refs[1].sha,
            Fx::git(&fixture, &["rev-parse", "v1^{commit}"]).trim()
        );
        assert!(Fx::tested(&refs[1].outcome).check.success);
        assert_eq!(
            std::fs::read_to_string(work_dir.join("tree-001").join("x.txt")).unwrap(),
            "FROM-TAG\n",
            "a tag's scratch directory continues the branches' numbering"
        );
    }

    #[test]
    fn build_report__a_tag_named_like_the_site_branch_is_still_tested() {
        let fixture = Fx::multi_branch_remote("sitetag", &[("main", &[("x.txt", "X\n")])]);
        Fx::git(&fixture, &["tag", "gh-pages", "main"]);
        let repo = "o/sitetag";
        let scratch = Fx::redirecting_scratch_bare("sitetag", repo, &fixture);
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.heads = BTreeMap::new();
        forge.tags = BTreeMap::from([("refs/tags/gh-pages".to_string(), "a".repeat(40))]);
        let cfg = RepoConfig {
            site_branch: Some("gh-pages".to_string()),
            check: Some("true".to_string()),
            verify: Some("true".to_string()),
            ..RepoConfig::default()
        };

        let report = BranchReport::build_report(
            &forge,
            repo,
            &cfg,
            &scratch,
            &Fx::fresh_dir("sitetag-work"),
            "t",
            Some(&HostRunner),
        );

        let refs = report.branches.unwrap();
        assert!(
            matches!(refs[0].outcome, BranchOutcome::Tested(_)),
            "`site_branch` names a branch, never a tag"
        );
    }

    #[test]
    fn cli__branch_report_never_calls_a_mutating_forge_method() {
        // Redirected the same way every other `build_report` test is, so the
        // fetch this triggers resolves against the local fixture instead of
        // attempting a real `git fetch https://github.com/o/r.git …` — which
        // this assertion does not need, and which would risk hanging rather
        // than failing fast on a sandboxed or air-gapped runner.
        let fixture = Fx::multi_branch_remote("calls", &[("main", &[("a.txt", "A\n")])]);
        let repo = "o/calls";
        let scratch = Fx::redirecting_scratch_bare("calls", repo, &fixture);
        let forge = FakeForge::new(RemoteState::HasContent, None);
        let _ = BranchReport::build_report(
            &forge,
            repo,
            &RepoConfig::default(),
            &scratch,
            &Fx::fresh_dir("calls-work"),
            "t",
            Some(&HostRunner),
        );
        for call in forge.calls() {
            assert!(
                call.starts_with("remote_heads") || call.starts_with("remote_tags"),
                "branch-report must be read-only: {call}"
            );
        }
    }

    // --- `Display` ----------------------------------------------------------

    #[test]
    fn branch_report__renders_one_row_per_branch_with_a_log_excerpt_on_failure() {
        let main_sha = "a".repeat(40);
        let shout_sha = "b".repeat(40);
        let report = BranchReport {
            repo: "o/r".into(),
            generated_at: "2026-10-24T00:00:00Z".into(),
            unchecked: 0,
            branches: Ok(vec![
                BranchResult {
                    kind: RefKind::Branch,
                    name: "main".into(),
                    sha: main_sha.clone(),
                    outcome: BranchOutcome::Tested(TreeOutcome {
                        check: Fx::ok_outcome("cargo check"),
                        verify: Some(Fx::ok_outcome("cargo test")),
                    }),
                },
                BranchResult {
                    kind: RefKind::Branch,
                    name: "try/shout".into(),
                    sha: shout_sha.clone(),
                    outcome: BranchOutcome::Tested(TreeOutcome {
                        check: Fx::ok_outcome("cargo check"),
                        verify: Some(Fx::fail_outcome("cargo test", "assertion failed")),
                    }),
                },
            ]),
        };
        let text = report.to_string();

        // I2: a real Markdown table, not two-space-indented prose — GitHub's
        // CommonMark renderer folds the old shape into one run-on paragraph.
        assert!(
            text.contains("| ref | kind | sha | check | verify |"),
            "{text}"
        );
        assert!(
            text.contains(&format!("| main | branch | {main_sha} | PASS | PASS |")),
            "{text}"
        );
        assert!(
            text.contains(&format!(
                "| try/shout | branch | {shout_sha} | PASS | FAIL |"
            )),
            "{text}"
        );
        assert!(
            text.contains("### branch try/shout — failure output"),
            "{text}"
        );
        // C1: the SHA that was actually tested is rendered, not merely
        // stored on the struct.
        assert!(text.contains(&main_sha));
        assert!(text.contains(&shout_sha));
        // The failing branch's own excerpt trails the table, fenced.
        assert!(text.contains("```text"));
        assert!(text.contains("assertion failed"));
    }

    #[test]
    fn branch_report__a_pipe_in_a_branch_name_is_escaped_in_its_table_cell() {
        // `git check-ref-format` does not forbid `|` in a ref name, and an
        // unescaped one would be read as a Markdown table cell boundary,
        // splitting the row.
        let report = BranchReport {
            repo: "o/r".into(),
            generated_at: "t".into(),
            unchecked: 0,
            branches: Ok(vec![BranchResult {
                kind: RefKind::Branch,
                name: "weird|name".into(),
                sha: "a".repeat(40),
                outcome: BranchOutcome::Tested(TreeOutcome {
                    check: Fx::ok_outcome("cargo check"),
                    verify: Some(Fx::ok_outcome("cargo test")),
                }),
            }]),
        };
        let text = report.to_string();
        assert!(
            text.contains("weird\\|name"),
            "a literal `|` in a branch name must be escaped: {text}"
        );
    }

    #[test]
    fn branch_report__a_branch_and_a_tag_of_one_name_get_distinct_rows_and_excerpts() {
        let failing = || {
            BranchOutcome::Tested(TreeOutcome {
                check: Fx::fail_outcome("cargo check", "error[E0308]"),
                verify: None,
            })
        };
        let report = BranchReport {
            repo: "o/r".into(),
            generated_at: "t".into(),
            unchecked: 0,
            branches: Ok(vec![
                BranchResult {
                    kind: RefKind::Branch,
                    name: "kata".into(),
                    sha: "a".repeat(40),
                    outcome: failing(),
                },
                BranchResult {
                    kind: RefKind::Tag,
                    name: "kata".into(),
                    sha: "b".repeat(40),
                    outcome: failing(),
                },
            ]),
        };
        let text = report.to_string();
        assert!(
            text.contains(&format!("| kata | tag | {} | FAIL | - |", "b".repeat(40))),
            "{text}"
        );
        assert!(text.contains("### branch kata — failure output"), "{text}");
        assert!(text.contains("### tag kata — failure output"), "{text}");
    }

    // --- `run_branch_report` -------------------------------------------------

    #[test]
    fn run_branch_report__skips_a_repo_with_no_github_key_when_unnamed() {
        let mut repos = BTreeMap::new();
        repos.insert("local-only".to_string(), RepoConfig::default());
        repos.insert(
            "published".to_string(),
            RepoConfig {
                github: Some("o/published".to_string()),
                ..RepoConfig::default()
            },
        );
        // No heads: build_report never needs to fetch anything, so this test
        // needs no fixture remote.
        let forge = FakeForge::new(RemoteState::Empty, None);
        let out = Fx::fresh_dir("skip-unnamed-out").join("BRANCH_REPORT.md");
        let work = Fx::fresh_dir("skip-unnamed-work");

        let reports = BranchReport::run_branch_report(
            &forge,
            &repos,
            None,
            &out,
            &work,
            "t",
            Some(&HostRunner),
        )
        .unwrap();

        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].repo, "o/published");
    }

    #[test]
    fn run_branch_report__naming_a_repo_with_no_github_key_is_an_error() {
        let mut repos = BTreeMap::new();
        repos.insert("local-only".to_string(), RepoConfig::default());
        repos.insert(
            "published".to_string(),
            RepoConfig {
                github: Some("o/published".to_string()),
                ..RepoConfig::default()
            },
        );
        let forge = FakeForge::new(RemoteState::Empty, None);
        let out = Fx::fresh_dir("naming-error-out").join("BRANCH_REPORT.md");
        let work = Fx::fresh_dir("naming-error-work");

        match BranchReport::run_branch_report(
            &forge,
            &repos,
            Some("local-only"),
            &out,
            &work,
            "t",
            Some(&HostRunner),
        ) {
            Err(BranchReportRunError::NotConfigured(name)) => assert_eq!(name, "local-only"),
            Err(other) => panic!("expected NotConfigured, got: {other}"),
            Ok(_) => panic!("expected NotConfigured, got Ok"),
        }
    }

    #[test]
    fn run_branch_report__two_matched_repos_write_two_distinct_files() {
        let fixture_a = Fx::multi_branch_remote("rbr-a", &[("main", &[("x.txt", "FROM-A\n")])]);
        let fixture_b = Fx::multi_branch_remote("rbr-b", &[("main", &[("x.txt", "FROM-B\n")])]);
        let work = Fx::fresh_dir("rbr-two-work");

        // Pre-seed each repo's scratch bare at the exact path
        // `run_branch_report` will compute internally: `work.join("<name>.git")`.
        Fx::redirecting_scratch_bare_at(&work.join("repo-a.git"), "o/a", &fixture_a);
        Fx::redirecting_scratch_bare_at(&work.join("repo-b.git"), "o/b", &fixture_b);

        let mut repos = BTreeMap::new();
        repos.insert(
            "repo-a".to_string(),
            RepoConfig {
                github: Some("o/a".to_string()),
                ..RepoConfig::default()
            },
        );
        repos.insert(
            "repo-b".to_string(),
            RepoConfig {
                github: Some("o/b".to_string()),
                ..RepoConfig::default()
            },
        );

        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.heads = BTreeMap::from([("refs/heads/main".to_string(), "a".repeat(40))]);

        let out_dir = Fx::fresh_dir("rbr-two-out");
        // `out` is a *file* path by default (`BRANCH_REPORT.md`), the same as
        // the real CLI's default — with more than one repo selected, each
        // report's name is joined onto it, mirroring `run_push`'s own
        // single/multi split.
        let out = out_dir.join("BRANCH_REPORT.md");

        let reports = BranchReport::run_branch_report(
            &forge,
            &repos,
            None,
            &out,
            &work,
            "t",
            Some(&HostRunner),
        )
        .unwrap();

        assert_eq!(reports.len(), 2);
        let path_a = out.join("repo-a-BRANCH_REPORT.md");
        let path_b = out.join("repo-b-BRANCH_REPORT.md");
        assert!(path_a.exists(), "repo-a's report must be written");
        assert!(path_b.exists(), "repo-b's report must be written");
        let text_a = std::fs::read_to_string(&path_a).unwrap();
        let text_b = std::fs::read_to_string(&path_b).unwrap();
        assert!(text_a.contains("o/a"));
        assert!(text_b.contains("o/b"));
        assert_ne!(
            text_a, text_b,
            "neither repo's report may overwrite the other's"
        );
    }

    // --- `fresh_work_dir` / ownership guard ----------------------------------

    #[test]
    fn fresh_work_dir__returns_two_distinct_freshly_created_directories() {
        let base = Fx::fresh_dir("fresh-work-base");

        let a = BranchReport::fresh_work_dir(&base).unwrap();
        let b = BranchReport::fresh_work_dir(&base).unwrap();

        assert_ne!(a, b, "two calls must never return the same directory");
        assert!(a.is_dir(), "{} must have been created", a.display());
        assert!(b.is_dir(), "{} must have been created", b.display());
    }

    #[cfg(unix)]
    #[test]
    fn fresh_work_dir__creates_the_directory_owner_only_on_unix() {
        use std::os::unix::fs::PermissionsExt;
        let base = Fx::fresh_dir("fresh-work-private");

        let dir = BranchReport::fresh_work_dir(&base).unwrap();

        let mode = std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o700);
    }

    #[test]
    fn fresh_work_dir__base_need_not_pre_exist() {
        // `base` is `std::env::temp_dir()` in production, which always
        // exists — but `create_dir_all` tolerates a `base` that does not
        // (this test's own `fresh_dir` never creates one), so a caller
        // passing some other, not-yet-created directory still works.
        let base = Fx::fresh_dir("fresh-work-missing-base");
        assert!(!base.exists());

        let dir = BranchReport::fresh_work_dir(&base).unwrap();

        assert!(dir.is_dir());
        assert!(dir.starts_with(&base));
    }

    #[cfg(unix)]
    #[test]
    fn current_uid__is_consistent_across_calls() {
        // Proves the fail-closed `create_new` probe actually reports a
        // stable, sane value for the one case this test can exercise
        // without a second OS user: calling it twice in the same process
        // must agree with itself. A real "probe path collided with a file
        // owned by someone else" scenario needs multi-user test
        // infrastructure this project does not have — see
        // `uids_match__is_a_plain_equality_on_synthetic_values` below for
        // what *is* tested of that logic.
        let a = BranchReport::current_uid().unwrap();
        let b = BranchReport::current_uid().unwrap();
        assert_eq!(a, b);
    }

    #[cfg(unix)]
    #[test]
    fn uids_match__is_a_plain_equality_on_synthetic_values() {
        // A real "different OS user" cannot be simulated without multi-user
        // test infrastructure this project does not have, so only the pure
        // comparison `ensure_owned_by_us` relies on is tested directly; the
        // OS-level wiring around it (reading a real file's uid, denying
        // reuse on a mismatch) is covered by code reading, not a test — the
        // same tradeoff Task 2 already made for its redundant-probe case.
        assert!(BranchReport::uids_match(1000, 1000));
        assert!(!BranchReport::uids_match(1000, 1001));
        assert!(!BranchReport::uids_match(0, 1000));
    }

    #[cfg(unix)]
    #[test]
    fn ensure_scratch_bare__reused_by_the_same_process_is_allowed() {
        // Not a new test of a new behavior by itself — `ensure_scratch_bare`
        // was already exercised twice over the same directory by
        // `fetch_branch_tree__reuses_the_scratch_bare_repo_across_branches`
        // above. Spelled out here under its own name so the ownership
        // guard's "same owner, allow it" branch has a test that says so
        // explicitly, rather than only as a side effect of a test written
        // for something else.
        let scratch = Fx::fresh_dir("ensure-scratch-bare-reuse");
        BranchReport::ensure_scratch_bare(&scratch).unwrap();
        BranchReport::ensure_scratch_bare(&scratch).unwrap();
    }
}
