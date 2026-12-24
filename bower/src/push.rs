//! `bower push` — publishing a generated repository, and refusing to publish
//! over anything else.
//!
//! This is the only command in the project that can destroy something
//! irreplaceable. A generated repository *is* a build artifact — edit chapter 3
//! and every commit after it takes a new SHA — so the remote is replaced rather
//! than appended to, every time. `--force-with-lease` protects against a remote
//! that moved. It does nothing about a remote that was never yours.
//!
//! Hence the gate in [`PushPlan::marker_verdict`]: before any push to a remote that holds
//! anything, Bower reads that remote's `STEPS.md` and refuses unless it says the
//! repository was generated from *this* book.
//!
//! One remote of ours has no `STEPS.md`: one whose push was killed while main
//! stood on a stepping stone. It is known by its commit instead. If main is
//! exactly a stone of the built repository, the push goes on
//! (`PushPlan::left_on_a_stone`).
//!
//! **There is no override.** No flag, no environment variable, no configuration
//! key. A guard with a documented bypass is a guard that gets bypassed at 2am,
//! and the thing on the other side of it is somebody's years of work. To adopt
//! an existing repository, push a `STEPS.md` to it by hand first — deliberate,
//! visible, and hard to do by accident.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use bower_core::branch::BranchSummary;
use bower_core::prelude::RepoPlan;

use crate::config::BookConfig;
use crate::display::Shown;
use crate::forge::{Forge, ForgeCli, ForgeError, PagesAction, PagesState, RefPush, RemoteState};
use crate::materialize::BookPath;
use crate::replay::{BRANCH, Replayer};
use crate::schedule::{Move, Schedule};
use crate::seal::SiteSeal;
use crate::status::{RepoDrift, SiteDrift, StatusError, StatusReport};
use crate::trailers::Trailers;

/// Whether it is safe to force-push over a remote.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MarkerVerdict {
    /// Absent or empty: there is nothing to destroy.
    SafeNew,
    /// Ours, and generated from this book.
    SafeOurs,
    /// Refuse, carrying the reason a human needs in order to act.
    Refuse(String),
}

impl MarkerVerdict {
    #[must_use]
    pub fn is_safe(&self) -> bool {
        matches!(self, Self::SafeNew | Self::SafeOurs)
    }
}

/// What a push would do, decided without doing any of it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PushPlan {
    /// The book declares no `github` key for this repo. Not an error: a book
    /// that does not publish is a normal book.
    NotConfigured { repo: String },
    /// Publishing is not possible, and why.
    Blocked { repo: String, reason: String },
    /// Ready to publish.
    Ready {
        repo: String,
        remote: String,
        branch: String,
        tags: usize,
        /// Everything the push will do, in order (EPIC-09 Decision 21): the
        /// dry run prints it and `execute` carries it out.
        ///
        /// Boxed for the same reason `release` is: `Blocked` is the common
        /// path, and clippy's `large_enum_variant` is right that it should
        /// not pay for a struct only `Ready` ever fills in.
        schedule: Box<Schedule>,
        /// What the remote's branches pointed at when planned — the first
        /// lease of every ref `execute` pushes.
        remote_heads: BTreeMap<String, String>,
        /// The remote does not exist yet and must be created first.
        create: bool,
        /// The site push, when this book ships one. `None` means the book
        /// declares no `site_branch`, which is a normal book.
        site: Option<SitePush>,
        /// The release, when this book publishes one. `None` means the book
        /// declares no `version` or no `assets`, which is a normal book.
        ///
        /// Boxed: this variant already carries every field the other two
        /// combined don't, and a release is the rarest of them — clippy's
        /// `large_enum_variant` is right that the common `Blocked` path
        /// should not pay for a struct only `Ready` ever fills in.
        release: Option<Box<ReleasePush>>,
    },
}

/// What publishing a release would do.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReleasePush {
    pub tag: String,
    pub title: String,
    pub notes: String,
    /// Every `.pdf` and `.epub` found, in a fixed order.
    pub assets: Vec<PathBuf>,
}

impl ReleasePush {
    /// Copy every asset into `into`, re-reading each one through
    /// [`BookPath`] under `book_root`, and return the copies' paths, in the
    /// same order and with the same file names.
    ///
    /// The plan lists the assets before the push, and the upload comes after
    /// it. A file, or the `assets` directory, swapped for a symbolic link in
    /// between would otherwise be uploaded through the link (Aikido
    /// 1156678526, 1271006222). Here every part of each path is checked
    /// again, the file must still be the one `resolve` saw, and `gh` is
    /// handed the copies, which nothing else can change.
    ///
    /// # Errors
    ///
    /// `InvalidInput` for an asset that is not under `book_root`, a path
    /// [`BookPath::resolve`] refuses, or the error from reading or writing.
    pub fn stage(&self, book_root: &Path, into: &Path) -> std::io::Result<Vec<PathBuf>> {
        let refused = |asset: &Path, why: &str| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("release asset {}: {why}", asset.display()),
            )
        };
        let mut staged = Vec::with_capacity(self.assets.len());
        for asset in &self.assets {
            let rel = asset
                .strip_prefix(book_root)
                .map_err(|_| refused(asset, "not under the book"))?;
            let spelled = rel
                .components()
                .map(|c| c.as_os_str().to_str())
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| refused(asset, "not UTF-8"))?
                .join("/");
            let name = asset
                .file_name()
                .ok_or_else(|| refused(asset, "no file name"))?;
            let bytes = BookPath::resolve(book_root, &spelled)?.read()?;
            let to = into.join(name);
            std::fs::write(&to, bytes)?;
            staged.push(to);
        }
        Ok(staged)
    }
}

/// What publishing the rendered book would do.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SitePush {
    pub branch: String,
    pub dir: PathBuf,
    pub files: usize,
    /// The seal `dir` matched when the plan was made. The push compares its
    /// staged copy against it once more (EPIC-29 Phase 6).
    pub digest: String,
    /// The branch does not exist yet.
    pub create: bool,
    /// What the push will ask of Pages after the branch goes out, or `None`
    /// when Pages needs nothing (`planned_pages`).
    pub pages: Option<PagesAction>,
}

/// The rendered site a push would publish (its directory), and what it must
/// match: the seal taken when it was rendered, and the fingerprint of the
/// plan the book produces now.
#[derive(Clone, Copy)]
struct RenderedSite<'a>(&'a Path, &'a SiteSeal, &'a str);

#[derive(Debug)]
pub enum PushError {
    Forge(ForgeError),
    Status(StatusError),
}

impl fmt::Display for PushError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Forge(e) => write!(f, "{e}"),
            Self::Status(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for PushError {}

/// A push that stopped partway: what went out, and why it stopped.
#[derive(Debug)]
pub struct ExecuteError {
    /// Every move that went out before the one that failed, described the
    /// same way `execute`'s `Ok` return does, plus a line naming the head
    /// when main was successfully put back after standing on a stone.
    pub done: Vec<String>,
    /// The failure that stopped the schedule.
    pub error: ForgeError,
    /// Set only when main was standing on a stepping stone and the attempt
    /// to put it back on its head also failed: the stone's tag, the head it
    /// could not be restored to, and that second failure. Boxed because it
    /// is the rare case and clippy's `result_large_err` is right that the
    /// common, stoneless error should not pay for it. `None` when no
    /// recovery was needed, or when it succeeded — that case is already
    /// named in `done`.
    pub stranded: Option<Box<(String, String, ForgeError)>>,
}

impl fmt::Display for ExecuteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.error)?;
        if !self.done.is_empty() {
            write!(f, "\n  already done: {}", self.done.join("; "))?;
        }
        if let Some((stone, head, err)) = self.stranded.as_deref() {
            write!(
                f,
                "\n  main may be left on the stepping stone {stone}; putting it back on {head} failed: {err}"
            )?;
            write!(
                f,
                "\n  run bower push again before changing the book: it will move main to {head}"
            )?;
        }
        Ok(())
    }
}

impl std::error::Error for ExecuteError {}

/// Where `execute` has put the remote's main so far: the lease its next push
/// carries, and the step tag it stands on once Bower has moved it.
struct MainAt {
    lease: Option<String>,
    at: Option<String>,
}

/// What the gate decided.
enum GateDecision {
    Blocked(String),
    Pass {
        state: RemoteState,
        /// The remote's branch heads, when main was recognized as a stepping
        /// stone by them.
        stone_heads: Option<BTreeMap<String, String>>,
    },
}

/// What the release half of a push decided.
enum ReleaseDecision {
    /// The book declares no `version`, or the repo no `assets`.
    None,
    Blocked(String),
    Publish(ReleasePush),
}

/// What the site half of a push decided.
enum SiteDecision {
    /// The book declares no `site_branch`.
    None,
    Blocked(String),
    Push(SitePush),
}

impl PushPlan {
    /// The gate.
    ///
    /// Pure by design: state and text in, verdict out, no I/O. A safety check
    /// tangled with network code is one nobody can test every branch of, and this
    /// is the one place in this project where a missed branch is measured in
    /// somebody else's lost work.
    ///
    /// `steps_md` is `None` when the remote genuinely has no such file. A remote
    /// that could not be *read* must never reach this function as `None` — the
    /// caller reports that as an error, because an unknown remote is not a safe one.
    #[must_use]
    pub fn marker_verdict(
        remote: &str,
        state: RemoteState,
        steps_md: Option<&str>,
        book_name: &str,
        marker_file: &str,
    ) -> MarkerVerdict {
        match state {
            RemoteState::Absent | RemoteState::Empty => MarkerVerdict::SafeNew,
            RemoteState::HasContent => match steps_md.and_then(Trailers::book_named_in) {
                Some(found) if found == book_name => MarkerVerdict::SafeOurs,
                Some(found) => MarkerVerdict::Refuse(format!(
                    "{remote} was generated from the book `{}`, not `{book_name}`. \
                     Two books are configured to publish to one repository; fix the \
                     `github` key in one of them.",
                    Shown(found)
                )),
                None => MarkerVerdict::Refuse(format!(
                    "{remote} has commits but no Bower marker in `{marker_file}`, so it \
                     was not generated by this tool. Refusing to force-push over it. If \
                     it really should become a generated repository, push a \
                     `{marker_file}` to it by hand first."
                )),
            },
        }
    }

    /// Decide everything; touch nothing.
    ///
    /// The checks run cheapest-and-safest first, and each one that fails stops
    /// before the next. In particular **the local preconditions are checked before
    /// the forge is contacted at all**: an unbuilt or stale repository is settled
    /// without a single network call, so a mistake costs nothing and reveals
    /// nothing.
    ///
    /// # Errors
    ///
    /// [`PushError`] if the local repository cannot be inspected, or the remote
    /// cannot be reached. A remote that cannot be *read* is an error and never a
    /// verdict — treating "could not look" as "nothing there" is how a guard turns
    /// into a hazard.
    #[allow(clippy::too_many_arguments)] // every input the plan reads, none of them derivable
    pub fn plan_push(
        forge: &dyn Forge,
        cfg: &BookConfig,
        fingerprint: &str,
        plan: &RepoPlan,
        dir: &Path,
        site_dir: &Path,
        seal: &SiteSeal,
        book_root: &Path,
    ) -> Result<PushPlan, PushError> {
        let repo = plan.repo.0.clone();

        let Some(remote) = cfg.repos.get(&repo).and_then(|r| r.github.clone()) else {
            return Ok(PushPlan::NotConfigured { repo });
        };

        let book = Replayer::book_name(book_root, &repo);
        // The same scaffolding `build` commits, or a published repo would look
        // stale the moment it was pushed.
        let scaffold = Replayer::scaffolding(cfg, book_root, &repo).map_err(|source| {
            PushError::Status(StatusError::Io {
                path: book_root.to_path_buf(),
                source,
            })
        })?;
        let expected = Replayer::final_blobs(plan, &book, cfg, &scaffold);

        let blocked = |reason: String| {
            Ok(PushPlan::Blocked {
                repo: repo.clone(),
                reason,
            })
        };

        if let Some(why) = Self::site_branch_problem(cfg, &repo, plan) {
            return blocked(why);
        }

        match StatusReport::repo_drift(dir, plan, &expected).map_err(PushError::Status)? {
            RepoDrift::NeverBuilt => {
                return blocked(format!(
                    "{} has not been built; run `bower build` first",
                    dir.display()
                ));
            }
            RepoDrift::Stale { .. } => {
                return blocked(
                    "the built repository is out of date; run `bower status` to see what, \
                     then `bower build`"
                        .to_string(),
                );
            }
            RepoDrift::TagsPacked => {
                return blocked(
                    "the built repository's tags are packed and cannot be checked; \
                     rebuild it with `bower build`"
                        .to_string(),
                );
            }
            RepoDrift::InSync => {}
        }

        let (state, stone_heads) = match Self::plan_gate(forge, &remote, plan, dir, &book)? {
            GateDecision::Blocked(why) => return blocked(why),
            GateDecision::Pass { state, stone_heads } => (state, stone_heads),
        };

        // The site half, decided separately: it is its own question, with its own
        // gate, and inlining it pushed this function past the line limit — which
        // was the compiler noticing before I did.
        let rendered = RenderedSite(site_dir, seal, fingerprint);
        let site = match Self::plan_site(forge, cfg, &repo, &book, &rendered, &remote)? {
            SiteDecision::None => None,
            SiteDecision::Blocked(why) => return blocked(why),
            SiteDecision::Push(s) => Some(s),
        };

        // The release half, last: it hangs files off a tag, so it has nothing to
        // say about whether the push itself is safe.
        let release = match Self::plan_release(cfg, &repo, &book, book_root, plan.steps.len()) {
            ReleaseDecision::None => None,
            ReleaseDecision::Blocked(why) => return blocked(why),
            ReleaseDecision::Publish(r) => Some(Box::new(r)),
        };

        // Read only now, after the gate: a remote that is not ours has nothing
        // of its PRs read, let alone written (Decision 21). Heads the gate judged
        // a stone by are kept, so main is leased at the commit it recognized.
        let remote_heads = match stone_heads {
            Some(heads) => heads,
            None if state == RemoteState::Absent => BTreeMap::new(),
            None => forge.remote_heads(&remote).map_err(PushError::Forge)?,
        };
        let on_forge =
            if state == RemoteState::HasContent && plan.branches.iter().any(|b| b.pr.is_some()) {
                forge.pull_requests(&remote).map_err(PushError::Forge)?
            } else {
                Vec::new()
            };
        let site = site
            .map(|s| Self::with_pages(forge, &remote, state, s))
            .transpose()?;
        let schedule = Schedule::new(
            plan,
            &remote_heads,
            &Self::local_branch_heads(dir, plan),
            &on_forge,
            &book,
        );

        Ok(PushPlan::Ready {
            repo,
            remote,
            branch: BRANCH.to_string(),
            tags: Replayer::expected_tags(plan).len(),
            schedule: Box::new(schedule),
            remote_heads,
            create: state == RemoteState::Absent,
            site,
            release,
        })
    }

    /// Read the remote and put it through the gate: the marker, and for a
    /// remote with no `STEPS.md`, whether an interrupted push left it on a
    /// stepping stone.
    fn plan_gate(
        forge: &dyn Forge,
        remote: &str,
        plan: &RepoPlan,
        dir: &Path,
        book: &str,
    ) -> Result<GateDecision, PushError> {
        let state = forge.probe(remote).map_err(PushError::Forge)?;
        let steps_md = match state {
            // Nothing to read, and nothing to destroy.
            RemoteState::Absent | RemoteState::Empty => None,
            RemoteState::HasContent => forge.read_steps_md(remote).map_err(PushError::Forge)?,
        };
        let MarkerVerdict::Refuse(why) =
            Self::marker_verdict(remote, state, steps_md.as_deref(), book, "STEPS.md")
        else {
            return Ok(GateDecision::Pass {
                state,
                stone_heads: None,
            });
        };

        let stones = Schedule::stones(plan);
        // A `STEPS.md` that is there has already answered.
        if steps_md.is_some() || stones.is_empty() {
            return Ok(GateDecision::Blocked(why));
        }
        let heads = forge.remote_heads(remote).map_err(PushError::Forge)?;
        if Self::left_on_a_stone(dir, &stones, &heads) {
            Ok(GateDecision::Pass {
                state,
                stone_heads: Some(heads),
            })
        } else {
            Ok(GateDecision::Blocked(format!(
                "{why} If an interrupted push of this book left it so, build the \
                 same sources with the same bower version that push used, and push again."
            )))
        }
    }

    /// Whether the remote's main is exactly one of `stones` as built in `dir`:
    /// where a push killed between `main → <stone>` and `main → <head>` leaves
    /// it.
    ///
    /// A stone has no `STEPS.md`, but its SHA covers its tree, its history and
    /// the book its trailers name, so an equal SHA is stronger proof than the
    /// marker. Nothing weaker counts: a stone built from other sources, or by
    /// another bower version, is another commit, and is refused.
    fn left_on_a_stone(dir: &Path, stones: &[String], heads: &BTreeMap<String, String>) -> bool {
        heads.get(BRANCH).is_some_and(|main| {
            stones
                .iter()
                .any(|s| Replayer::tagged_commit(dir, s).as_ref() == Some(main))
        })
    }

    /// The built repository's branch heads, read as loose refs — how a replay
    /// leaves them (`status` reads them the same way). A branch whose ref is
    /// missing is simply absent from the map.
    fn local_branch_heads(dir: &Path, plan: &RepoPlan) -> BTreeMap<String, String> {
        plan.branches
            .iter()
            .filter_map(|b| {
                let path = dir.join(".git").join("refs").join("heads").join(&b.name);
                let sha = std::fs::read_to_string(path).ok()?;
                Some((b.name.clone(), sha.trim().to_string()))
            })
            .collect()
    }

    /// Carry out a schedule, move by move (EPIC-09 Decision 21).
    ///
    /// Every ref is leased: a branch against what the remote held when planned,
    /// main against that for its first push and then against the commit Bower
    /// itself pushed there. A run of branch moves, with the main move right after
    /// it when there is one, goes out as **one atomic push** — every ref, or none.
    /// An open PR survives a rebuild that changes every SHA only when its branch
    /// and main move together (`docs/spikes/pr-remote`, Q2b): pushed apart, there
    /// is a moment when the PR's head is new history and its base still old. It
    /// stops at the first failure and names what went out — and if main is
    /// standing on a stepping stone when it stops, it first moves main back to
    /// its head. A stone is an older commit with no `STEPS.md`; a remote left
    /// there passes the gate only while the build still holds that same stone.
    ///
    /// # Errors
    ///
    /// [`ExecuteError`] carrying the moves already done and the forge's error —
    /// and, when main was left on a stone and the attempt to put it back on its
    /// head also failed, that second failure too, in `stranded`.
    pub fn execute(
        forge: &dyn Forge,
        dir: &Path,
        remote: &str,
        schedule: &Schedule,
        remote_heads: &BTreeMap<String, String>,
    ) -> Result<Vec<String>, ExecuteError> {
        let mut done = Vec::new();
        let mut main = MainAt {
            lease: remote_heads.get(BRANCH).cloned(),
            at: None,
        };

        let moves = &schedule.moves;
        let mut i = 0;
        while i < moves.len() {
            let (result, next) = match Self::atomic_batch(moves, i) {
                Some(end) => (
                    Self::push_batch(forge, dir, remote, &moves[i..end], remote_heads, &mut main),
                    end,
                ),
                None => (
                    Self::run_move(forge, dir, remote, &moves[i], remote_heads, &mut main)
                        .map(|l| vec![l]),
                    i + 1,
                ),
            };
            match result {
                Ok(lines) => done.extend(lines),
                Err(error) => {
                    // Stranded on a stone: put main back on its head first, and
                    // if that also fails, say so rather than losing it.
                    let mut stranded = None;
                    if let (Some(at), Some(head)) = (&main.at, &schedule.head)
                        && at != head
                    {
                        match forge.push_ref(dir, remote, head, BRANCH, main.lease.as_deref()) {
                            Ok(_) => done.push(format!("main put back on {head}")),
                            Err(put_back) => {
                                stranded = Some(Box::new((at.clone(), head.clone(), put_back)));
                            }
                        }
                    }
                    return Err(ExecuteError {
                        done,
                        error,
                        stranded,
                    });
                }
            }
            i = next;
        }
        Ok(done)
    }

    /// The atomic batch starting at `moves[start]`, as the index just past its
    /// end: the run of branch moves there, plus the main move right after them
    /// when there is one. `None` when `moves[start]` is not a branch move.
    fn atomic_batch(moves: &[Move], start: usize) -> Option<usize> {
        let is_branch = |i: usize| matches!(moves.get(i), Some(Move::Branch { .. }));
        if !is_branch(start) {
            return None;
        }
        let mut end = start;
        while is_branch(end) {
            end += 1;
        }
        if matches!(moves.get(end), Some(Move::Main { .. })) {
            end += 1;
        }
        Some(end)
    }

    /// The ref a branch or main move pushes, leased as `execute` leases it.
    /// `None` for any other move.
    fn ref_push(
        mv: &Move,
        remote_heads: &BTreeMap<String, String>,
        main: &MainAt,
    ) -> Option<RefPush> {
        match mv {
            Move::Branch { name } => {
                let full = format!("refs/heads/{name}");
                Some(RefPush {
                    src: full.clone(),
                    lease: remote_heads.get(&full).cloned(),
                    dst: full,
                })
            }
            Move::Main { at, .. } => Some(RefPush {
                src: at.clone(),
                dst: BRANCH.to_string(),
                lease: main.lease.clone(),
            }),
            _ => None,
        }
    }

    /// Push an [`atomic_batch`] in one [`Forge::push_refs`]: one line per move on
    /// success, and main's new lease and place when main was in it. On failure
    /// nothing in the batch went out, so nothing about main changes.
    fn push_batch(
        forge: &dyn Forge,
        dir: &Path,
        remote: &str,
        batch: &[Move],
        remote_heads: &BTreeMap<String, String>,
        main: &mut MainAt,
    ) -> Result<Vec<String>, ForgeError> {
        let refs: Vec<RefPush> = batch
            .iter()
            .filter_map(|mv| Self::ref_push(mv, remote_heads, main))
            .collect();
        let shas = forge.push_refs(dir, remote, &refs)?;
        if let Some(Move::Main { at, .. }) = batch.last() {
            main.lease = shas.last().cloned();
            main.at = Some(at.clone());
        }
        Ok(batch.iter().map(ToString::to_string).collect())
    }

    /// Carry out one move that is not part of an atomic batch.
    fn run_move(
        forge: &dyn Forge,
        dir: &Path,
        remote: &str,
        mv: &Move,
        remote_heads: &BTreeMap<String, String>,
        main: &mut MainAt,
    ) -> Result<String, ForgeError> {
        match mv {
            // Every branch move starts a batch, so this arm is never taken; a
            // batch of one is still the right answer if it were.
            Move::Branch { .. } => Self::push_batch(
                forge,
                dir,
                remote,
                std::slice::from_ref(mv),
                remote_heads,
                main,
            )
            .map(|_| mv.to_string()),
            Move::Main { at, .. } => forge
                .push_ref(dir, remote, at, BRANCH, main.lease.as_deref())
                .map(|sha| {
                    main.lease = Some(sha);
                    main.at = Some(at.clone());
                    mv.to_string()
                }),
            Move::DefaultMain => forge
                .set_default_branch(remote, crate::schedule::MAIN)
                .map(|()| mv.to_string()),
            Move::OpenPr {
                branch,
                title,
                body,
            } => forge
                .open_pull_request(remote, branch, title, body)
                .map(|n| format!("{mv} → #{n}")),
            Move::EditPr {
                number,
                title,
                body,
                ..
            } => forge
                .edit_pull_request(remote, *number, title, body)
                .map(|()| mv.to_string()),
            Move::Tags => forge.push_tags(dir, remote).map(|n| format!("tags — {n}")),
        }
    }

    /// The dry run's schedule block (EPIC-09 exit criterion 6): the branches, the
    /// numbered moves, and one line per declared PR. Empty for a book without
    /// branches, whose report is unchanged (Decision 13).
    #[must_use]
    pub fn schedule_lines(schedule: &Schedule) -> Vec<String> {
        let branches = schedule.branches();
        if branches.is_empty() {
            return Vec::new();
        }
        let mut out = vec![format!("  branches  {}", branches.join(", "))];
        for (i, mv) in schedule.moves.iter().enumerate() {
            let lead = if i == 0 {
                "  schedule  "
            } else {
                "            "
            };
            out.push(format!("{lead}{}. {mv}", i + 1));
        }
        // The batch `execute` sends first, when there is one worth naming.
        if let Some(k) = Self::atomic_batch(&schedule.moves, 0)
            && k >= 2
        {
            out.push(format!(
                "            (moves 1–{k} go out as one atomic push)"
            ));
        }
        for (branch, action) in &schedule.prs {
            out.push(format!("  pr        {branch} — {action}"));
        }
        out
    }

    /// Decide whether, and what, to publish as a release.
    ///
    /// Entirely local: a release is decided from the book's own configuration and
    /// its own artifacts, and contacts nothing. Half-configured is an error rather
    /// than a silence — a book that declares `assets` and gets no release would
    /// look published and not be.
    fn plan_release(
        cfg: &BookConfig,
        repo: &str,
        book: &str,
        book_root: &Path,
        steps: usize,
    ) -> ReleaseDecision {
        let dir = cfg.repos.get(repo).and_then(|r| r.assets.clone());
        match (cfg.version.as_deref(), dir) {
            // No `assets` is no release, with or without a version: declaring an
            // edition is not the same as shipping downloads.
            (_, None) => ReleaseDecision::None,
            (None, Some(_)) => ReleaseDecision::Blocked(
                "this repo declares `assets`, but the book declares no `version`, \
                 so there is nothing to name a release. Add `version` under \
                 `[book]`, or drop `assets`."
                    .to_string(),
            ),
            (Some(version), Some(rel)) => {
                let dir = match Self::assets_dir(book_root, &rel) {
                    Ok(dir) => dir,
                    Err(why) => return ReleaseDecision::Blocked(why),
                };
                let assets = match Self::collect_assets(&dir) {
                    Ok(assets) => assets,
                    Err(e) => return ReleaseDecision::Blocked(e.to_string()),
                };
                if assets.is_empty() {
                    return ReleaseDecision::Blocked(format!(
                        "{} holds no `.pdf` or `.epub`; render them there first, \
                         with `bower publish --target pdf -o {}` and the same for epub",
                        dir.display(),
                        dir.display()
                    ));
                }
                let tag = Self::release_tag(version);
                ReleaseDecision::Publish(ReleasePush {
                    title: format!("{book} {tag}"),
                    notes: Self::release_notes(book, steps, cfg.site.as_deref()),
                    tag,
                    assets,
                })
            }
        }
    }

    /// The git tag a declared version hangs on.
    ///
    /// A dotted number gets the near-universal `v`: `0.1.0` becomes `v0.1.0`.
    /// Anything else is used exactly as written, because a book that calls its
    /// edition `2e` did not mean `v2e`, and one that already wrote `v1.0` did not
    /// mean `vv1.0`.
    #[must_use]
    pub fn release_tag(version: &str) -> String {
        let dotted_number = version.starts_with(|c: char| c.is_ascii_digit())
            && version.chars().all(|c| c.is_ascii_digit() || c == '.');
        if dotted_number {
            format!("v{version}")
        } else {
            version.to_string()
        }
    }

    /// The release body. Short, factual, and the same every time for one book: a
    /// release note that changed on every publish would make an unchanged book look
    /// like a new edition.
    #[must_use]
    pub fn release_notes(book: &str, steps: usize, site: Option<&str>) -> String {
        let online = site.map_or(String::new(), |url| format!("\nRead it online: {url}\n"));
        format!("Generated from the book `{book}` — {steps} steps.\n{online}")
    }

    /// Whether a file is something a reader would download from a release.
    ///
    /// A closed list. Attaching whatever happens to sit in the directory is how a
    /// scratch file becomes a published artifact.
    #[must_use]
    pub fn is_release_asset(path: &Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "pdf" | "epub"))
    }

    /// Every attachable file directly inside `dir`, in a fixed order.
    ///
    /// Not recursive: the render's own scratch directories (`.typst`, `.chapters`)
    /// live under the same roof, and a release is not the place to find out what
    /// else was in there. Sorted, because two runs must produce the same release.
    /// A missing directory has none.
    ///
    /// # Errors
    ///
    /// `InvalidInput` for a symbolic link with a release asset's name
    /// (EPIC-29, Q1): it would upload whatever it points at.
    pub fn collect_assets(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let mut out = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if !Self::is_release_asset(&path) {
                continue;
            }
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    format!(
                        "{} is a symbolic link; a release uploads files, not links",
                        path.display()
                    ),
                ));
            }
            if kind.is_file() {
                out.push(path);
            }
        }
        out.sort();
        Ok(out)
    }

    /// The repo's `assets` directory under `book_root`, through [`BookPath`]:
    /// refused when it leaves the book or passes through a symbolic link. A
    /// directory that is not there yet is returned as is, so the caller can
    /// say there is nothing in it.
    ///
    /// This check is for the plan's message. What is uploaded is checked
    /// again, file by file, by [`ReleasePush::stage`], so a directory created
    /// or swapped after this call is never uploaded unchecked.
    ///
    /// # Errors
    ///
    /// Why the directory is refused, as a sentence for the plan.
    pub fn assets_dir(book_root: &Path, rel: &Path) -> Result<PathBuf, String> {
        let refused = |why: String| format!("`assets = \"{}\"` is refused: {why}", rel.display());
        let spelled = rel
            .to_str()
            .ok_or_else(|| refused("it is not UTF-8".to_string()))?;
        match BookPath::resolve(book_root, spelled) {
            Ok(p) => Ok(p.path().to_path_buf()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(book_root.join(rel)),
            Err(e) => Err(refused(e.to_string())),
        }
    }

    /// Why the repo's `site_branch` cannot be published: it names a branch the
    /// push also sends — `main` or one of the book's own — or it is not a name a
    /// book's own branch could have.
    ///
    /// The site is force-pushed after the repository, so a clash would replace
    /// that branch on every push. A name `branch_name_problem` refuses is refused
    /// here for the same reasons it is refused in a chapter: `--mirror` would
    /// reach git as the option and delete every remote ref the site does not carry.
    ///
    /// Decided from the book and its config alone, so it is asked before anything
    /// is asked of the forge.
    fn site_branch_problem(cfg: &BookConfig, repo: &str, plan: &RepoPlan) -> Option<String> {
        let site = cfg.repos.get(repo)?.site_branch.as_deref()?;
        let main = BRANCH.strip_prefix("refs/heads/").unwrap_or(BRANCH);
        if site == main || plan.branches.iter().any(|b| b.name == site) {
            return Some(format!(
                "`{site}` is both a branch this repository pushes and its `site_branch`; \
                 the site would replace the branch on every push — rename one"
            ));
        }
        BranchSummary::branch_name_problem(site)
            .map(|why| format!("`{site}` cannot be this repository's `site_branch`: {why}"))
    }

    /// Decide whether, and what, to publish to the site branch.
    ///
    /// Checks the **local** rendered book before contacting the forge, the same
    /// order the repository half uses: a mistake should cost nothing and reveal
    /// nothing.
    fn plan_site(
        forge: &dyn Forge,
        cfg: &BookConfig,
        repo: &str,
        book: &str,
        rendered: &RenderedSite,
        remote: &str,
    ) -> Result<SiteDecision, PushError> {
        let RenderedSite(site_dir, seal, fingerprint) = *rendered;
        let Some(branch) = cfg.repos.get(repo).and_then(|r| r.site_branch.clone()) else {
            return Ok(SiteDecision::None);
        };

        // One definition of "is this render current", shared with `bower status`.
        let (files, digest) =
            match StatusReport::site_drift(site_dir, book, fingerprint, true, seal) {
                SiteDrift::NotConfigured | SiteDrift::NeverPublished => {
                    return Ok(SiteDecision::Blocked(format!(
                        "{} holds no rendered book; run `bower publish --target html -o {}`",
                        site_dir.display(),
                        site_dir.display()
                    )));
                }
                SiteDrift::Stale { .. } => {
                    return Ok(SiteDecision::Blocked(format!(
                        "the rendered book in {} was built from a different plan; \
                     re-run `bower publish --target html`",
                        site_dir.display()
                    )));
                }
                SiteDrift::Altered => {
                    return Ok(SiteDecision::Blocked(format!(
                        "the rendered book in {} has changed since bower rendered it; \
                     re-run `bower publish --target html`",
                        site_dir.display()
                    )));
                }
                SiteDrift::Unsealed => {
                    return Ok(SiteDecision::Blocked(format!(
                        "there is no record of rendering the book in {} as this user on \
                     this machine; re-run `bower publish --target html`",
                        site_dir.display()
                    )));
                }
                SiteDrift::InSync { files, digest } => (files, digest),
            };

        let state = forge
            .probe_branch(remote, &branch)
            .map_err(PushError::Forge)?;
        let marker = match state {
            RemoteState::Absent | RemoteState::Empty => None,
            RemoteState::HasContent => forge
                .read_site_marker(remote, &branch)
                .map_err(PushError::Forge)?,
        };
        if let MarkerVerdict::Refuse(why) =
            Self::marker_verdict(remote, state, marker.as_deref(), book, ".bower-site")
        {
            return Ok(SiteDecision::Blocked(why));
        }

        Ok(SiteDecision::Push(SitePush {
            branch,
            dir: site_dir.to_path_buf(),
            files,
            digest,
            create: state == RemoteState::Absent,
            // Filled in by `with_pages`, once every gate has passed.
            pages: None,
        }))
    }

    /// Read Pages for a site push the gates have passed, and decide what to ask
    /// of it. A repository that does not exist yet has no Pages to read.
    fn with_pages(
        forge: &dyn Forge,
        remote: &str,
        state: RemoteState,
        mut site: SitePush,
    ) -> Result<SitePush, PushError> {
        let current = if state == RemoteState::Absent {
            None
        } else {
            forge.pages(remote).map_err(PushError::Forge)?
        };
        site.pages = Self::planned_pages(current.as_ref(), &site.branch, site.create);
        Ok(site)
    }

    /// What a site push should ask of Pages, or `None` when nothing.
    ///
    /// A branch this run creates gets whatever [`pages_action`] decides, as it
    /// always has. A branch that is already there gets a call only while Pages is
    /// not serving it — `Create` or `Repoint` — which is how a run that pushed the
    /// branch and then failed to enable Pages is finished by the next one; deciding
    /// from "the branch is new" alone left that repository unserved for good. A
    /// branch Pages already serves needs nothing: the push itself triggers the
    /// build, and asking for another would build twice on every push.
    fn planned_pages(
        current: Option<&PagesState>,
        branch: &str,
        created: bool,
    ) -> Option<PagesAction> {
        let action = ForgeCli::pages_action(current, branch);
        (created || matches!(action, PagesAction::Create | PagesAction::Repoint)).then_some(action)
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]
mod gate_tests {
    use super::*;
    use crate::trailers::Trailers;

    struct Fx;

    impl Fx {
        fn ours() -> String {
            format!("# Steps\n\n{}\n", Trailers::marker_line(BOOK))
        }
    }

    const REMOTE: &str = "ImperialBower/hello-playbook";
    const BOOK: &str = "hello-playbook";

    #[test]
    fn marker_verdict__a_remote_book_name_with_controls_is_shown_escaped() {
        // Aikido 1156678488: the book name in a remote's marker is the remote's
        // text, and the refusal printed it raw.
        let steps = format!(
            "# Steps\n\n{}\n",
            Trailers::marker_line("evil\x1b]0;pwned\x07")
        );
        let MarkerVerdict::Refuse(why) = PushPlan::marker_verdict(
            REMOTE,
            RemoteState::HasContent,
            Some(&steps),
            BOOK,
            "STEPS.md",
        ) else {
            panic!("a marker for another book must refuse");
        };
        assert!(!why.contains('\x1b') && !why.contains('\x07'), "{why:?}");
        assert!(why.contains("evil\\x1b]0;pwned\\x07"), "{why}");
    }
    #[test]
    fn release_tag__prefixes_a_number_and_leaves_anything_else_alone() {
        assert_eq!(PushPlan::release_tag("0.1.0"), "v0.1.0");
        assert_eq!(PushPlan::release_tag("2026.09"), "v2026.09");
        // A book that calls its edition `2e` did not mean `v2e`.
        assert_eq!(PushPlan::release_tag("2e"), "2e");
        assert_eq!(PushPlan::release_tag("v1.0"), "v1.0");
    }

    #[test]
    fn is_release_asset__is_a_closed_list() {
        assert!(PushPlan::is_release_asset(Path::new("book.pdf")));
        assert!(PushPlan::is_release_asset(Path::new("book.epub")));
        assert!(PushPlan::is_release_asset(Path::new("BOOK.EPUB")));
        // The render's own leftovers share the directory. None of them ship.
        assert!(!PushPlan::is_release_asset(Path::new("body.typ")));
        assert!(!PushPlan::is_release_asset(Path::new("001-ch01.md")));
        assert!(!PushPlan::is_release_asset(Path::new("notes")));
    }

    #[test]
    fn collect_assets__takes_only_the_top_level_and_sorts_it() {
        let dir = std::env::temp_dir()
            .join("bower-push-assets")
            .join("published");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".typst")).unwrap();
        for name in ["b.epub", "a.pdf", "body.typ"] {
            std::fs::write(dir.join(name), "x").unwrap();
        }
        // A scratch subdirectory full of intermediate files must not ship.
        std::fs::write(dir.join(".typst").join("deep.pdf"), "x").unwrap();

        let names: Vec<String> = PushPlan::collect_assets(&dir)
            .unwrap()
            .iter()
            .filter_map(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, vec!["a.pdf", "b.epub"], "sorted, and top level only");
    }

    #[test]
    fn collect_assets__a_missing_directory_is_empty_not_a_panic() {
        assert_eq!(
            PushPlan::collect_assets(Path::new("/no/such/place")).unwrap(),
            Vec::<PathBuf>::new()
        );
    }

    /// EPIC-29 Q1: a release asset is uploaded to a public release, so a link
    /// named `book.pdf` pointing at a private file would publish it.
    #[cfg(unix)]
    #[test]
    fn collect_assets__a_symlinked_release_asset_is_refused() {
        let dir = std::env::temp_dir().join("bower-push-assets-link");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let secret = std::env::temp_dir().join("bower-push-assets-secret");
        std::fs::write(&secret, "private").unwrap();
        std::fs::write(dir.join("a.pdf"), "x").unwrap();
        std::os::unix::fs::symlink(&secret, dir.join("b.epub")).unwrap();

        let err = PushPlan::collect_assets(&dir).unwrap_err();
        assert!(err.to_string().contains("symbolic link"), "{err}");
    }

    fn release_with(assets: Vec<PathBuf>) -> ReleasePush {
        ReleasePush {
            tag: "v1".to_string(),
            title: "t".to_string(),
            notes: String::new(),
            assets,
        }
    }

    #[test]
    fn release_stage__copies_each_asset_and_keeps_its_name() {
        let book = tempfile::tempdir().unwrap();
        let dir = book.path().join("published");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("book.pdf"), "pdf").unwrap();
        std::fs::write(dir.join("book.epub"), "epub").unwrap();
        let into = tempfile::tempdir().unwrap();

        let release = release_with(vec![dir.join("book.epub"), dir.join("book.pdf")]);
        let staged = release.stage(book.path(), into.path()).unwrap();

        assert_eq!(
            staged,
            vec![into.path().join("book.epub"), into.path().join("book.pdf")]
        );
        assert_eq!(std::fs::read_to_string(&staged[1]).unwrap(), "pdf");
    }

    #[cfg(unix)]
    #[test]
    fn release_stage__refuses_an_assets_directory_swapped_for_a_link_after_the_plan() {
        // Aikido 1271006222 / 1156678526: the plan listed `published/book.pdf`;
        // before the upload, `published` became a link to a directory outside
        // the book holding a file of the same name.
        let root = tempfile::tempdir().unwrap();
        let book = root.path().join("book");
        let dir = book.join("published");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("book.pdf"), "pdf").unwrap();
        let release = release_with(PushPlan::collect_assets(&dir).unwrap());

        let elsewhere = root.path().join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("book.pdf"), "private").unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &dir).unwrap();

        let into = tempfile::tempdir().unwrap();
        let err = release.stage(&book, into.path()).unwrap_err();
        assert!(err.to_string().contains("symbolic link"), "{err}");
        assert!(!into.path().join("book.pdf").exists());
    }

    #[cfg(unix)]
    #[test]
    fn release_stage__refuses_a_file_swapped_for_a_link_after_the_plan() {
        let root = tempfile::tempdir().unwrap();
        let book = root.path().join("book");
        let dir = book.join("published");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("book.pdf"), "pdf").unwrap();
        let release = release_with(PushPlan::collect_assets(&dir).unwrap());

        let secret = root.path().join("secret");
        std::fs::write(&secret, "private").unwrap();
        std::fs::remove_file(dir.join("book.pdf")).unwrap();
        std::os::unix::fs::symlink(&secret, dir.join("book.pdf")).unwrap();

        let into = tempfile::tempdir().unwrap();
        assert!(release.stage(&book, into.path()).is_err());
        assert!(!into.path().join("book.pdf").exists());
    }

    #[test]
    fn release_stage__refuses_an_asset_outside_the_book() {
        let book = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        std::fs::write(other.path().join("book.pdf"), "x").unwrap();
        let into = tempfile::tempdir().unwrap();
        let release = release_with(vec![other.path().join("book.pdf")]);
        let err = release.stage(book.path(), into.path()).unwrap_err();
        assert!(err.to_string().contains("not under the book"), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn plan_release__a_symlinked_assets_directory_is_blocked() {
        let root = std::env::temp_dir().join("bower-push-assets-dirlink");
        let _ = std::fs::remove_dir_all(&root);
        let elsewhere = root.join("elsewhere");
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("book.pdf"), "private").unwrap();
        let book = root.join("book");
        std::fs::create_dir_all(&book).unwrap();
        std::os::unix::fs::symlink(&elsewhere, book.join("published")).unwrap();

        let dir = PushPlan::assets_dir(&book, Path::new("published")).unwrap_err();
        assert!(dir.contains("symbolic link"), "{dir}");
    }

    #[test]
    fn release_notes__say_the_same_thing_every_time() {
        // An unchanged book must not look like a new edition on re-ship.
        let a = PushPlan::release_notes("hello-playbook", 20, Some("https://example.invalid"));
        let b = PushPlan::release_notes("hello-playbook", 20, Some("https://example.invalid"));
        assert_eq!(a, b);
        assert!(a.contains("20 steps"));
        assert!(a.contains("https://example.invalid"));
    }

    #[test]
    fn gate__absent_remote_is_safe() {
        assert_eq!(
            PushPlan::marker_verdict(REMOTE, RemoteState::Absent, None, BOOK, "STEPS.md"),
            MarkerVerdict::SafeNew
        );
    }

    #[test]
    fn gate__empty_remote_is_safe() {
        assert_eq!(
            PushPlan::marker_verdict(REMOTE, RemoteState::Empty, None, BOOK, "STEPS.md"),
            MarkerVerdict::SafeNew
        );
    }

    #[test]
    fn gate__our_own_book_is_safe() {
        assert_eq!(
            PushPlan::marker_verdict(
                REMOTE,
                RemoteState::HasContent,
                Some(&Fx::ours()),
                BOOK,
                "STEPS.md"
            ),
            MarkerVerdict::SafeOurs
        );
    }

    #[test]
    fn gate__a_different_book_is_refused() {
        // Two books publishing to one repository would otherwise overwrite
        // each other forever, and neither author would ever see it.
        let theirs = format!("# Steps\n\n{}\n", Trailers::marker_line("some-other-book"));
        let v = PushPlan::marker_verdict(
            REMOTE,
            RemoteState::HasContent,
            Some(&theirs),
            BOOK,
            "STEPS.md",
        );
        assert!(!v.is_safe(), "{v:?}");
    }

    #[test]
    fn gate__content_without_steps_md_is_refused() {
        // The typo case: `github = "ImperialBower/pkcore"`.
        let v = PushPlan::marker_verdict(REMOTE, RemoteState::HasContent, None, BOOK, "STEPS.md");
        assert!(!v.is_safe(), "{v:?}");
    }

    #[test]
    fn gate__content_with_unrelated_steps_md_is_refused() {
        // A file of that name proves nothing; the marker does.
        let v = PushPlan::marker_verdict(
            REMOTE,
            RemoteState::HasContent,
            Some("# Steps\n\nOur release checklist.\n"),
            BOOK,
            "STEPS.md",
        );
        assert!(!v.is_safe(), "{v:?}");
    }

    #[test]
    fn gate__refusal_names_the_repository_and_the_reason() {
        // A refusal a reader cannot act on is one they will work around.
        let MarkerVerdict::Refuse(why) =
            PushPlan::marker_verdict(REMOTE, RemoteState::HasContent, None, BOOK, "STEPS.md")
        else {
            panic!("expected a refusal");
        };
        assert!(why.contains(REMOTE), "{why}");
        assert!(why.contains("not generated by this tool"), "{why}");
        assert!(
            why.contains("by hand first"),
            "the way out must be named: {why}"
        );
    }

    #[test]
    fn gate__is_safe_only_for_the_two_safe_verdicts() {
        assert!(MarkerVerdict::SafeNew.is_safe());
        assert!(MarkerVerdict::SafeOurs.is_safe());
        assert!(!MarkerVerdict::Refuse(String::new()).is_safe());
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]
mod plan_tests {
    use super::*;
    use crate::forge::FakeForge;
    use crate::materialize::Materialize;
    use crate::replay::Replayer;
    use crate::schedule::{ForgePr, ForgePrState, Move, Schedule};
    use crate::trailers::Trailers;
    use bower_core::prelude::{BookPlan, BookSource, Chapter, RepoCatalog};
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    struct Fx;

    impl Fx {
        fn scratch(case: &str) -> PathBuf {
            let dir = std::env::temp_dir().join(format!("bower-push-{case}"));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            dir
        }

        /// A book root whose directory name is what the marker will say.
        fn book_root(case: &str) -> PathBuf {
            let dir = Self::scratch(case).join(BOOK_DIR);
            std::fs::create_dir_all(&dir).unwrap();
            dir
        }

        fn one_step_plan() -> RepoPlan {
            let text = concat!(
                "# One\n\n",
                "<!-- bower repo=\"r\" step=\"first\" file=\"src/lib.rs\" -->\n",
                "```rust\npub fn f() {}\n```\n",
            );
            let book = BookSource::from_chapters(vec![Chapter::new("src/ch01.md", text)]);
            BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"]))
                .unwrap()
                .repos
                .remove(0)
        }

        fn config(github: Option<&str>) -> BookConfig {
            let gh = github.map_or(String::new(), |g| format!("github = \"{g}\"\n"));
            let text = format!(
                concat!(
                    "[book]\nepoch = 2026-09-01T00:00:00Z\n\n",
                    "[identity]\nname = \"N\"\nemail = \"e@example.invalid\"\n\n",
                    "[repos.r]\n{}",
                ),
                gh
            );
            BookConfig::parse(&text).unwrap()
        }

        /// A repository shaped like `bower build`'s output, without running git.
        fn built(case: &str, plan: &RepoPlan, root: &Path, cfg: &BookConfig) -> PathBuf {
            let dir = Self::scratch(case).join("repo");
            std::fs::create_dir_all(&dir).unwrap();
            let tags = dir.join(".git").join("refs").join("tags");
            std::fs::create_dir_all(&tags).unwrap();
            for tag in Replayer::expected_tags(plan) {
                std::fs::write(tags.join(tag), "0\n").unwrap();
            }
            for branch in Replayer::expected_branches(plan) {
                let head = dir.join(".git").join("refs").join("heads").join(&branch);
                std::fs::create_dir_all(head.parent().unwrap()).unwrap();
                std::fs::write(head, "0\n").unwrap();
            }
            let name = Replayer::book_name(root, &plan.repo.0);
            let scaffold = Replayer::scaffolding(cfg, root, &plan.repo.0).unwrap();
            Materialize::write_files(&dir, &Replayer::final_blobs(plan, &name, cfg, &scaffold))
                .unwrap();
            dir
        }

        fn ours() -> String {
            format!("# Steps\n\n{}\n", Trailers::marker_line(BOOK_DIR))
        }

        fn branch_plan() -> RepoPlan {
            let text = concat!(
                "<!-- bower repo=\"r\" step=\"base\" file=\"src/lib.rs\" -->\n```rust\npub fn f() {}\n```\n",
                "<!-- bower repo=\"r\" step=\"side\" branch=\"try/side\" file=\"src/side.rs\" -->\n```rust\npub fn g() {}\n```\n",
            );
            let book = BookSource::from_chapters(vec![Chapter::new("src/ch01.md", text)]);
            BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"]))
                .unwrap()
                .repos
                .remove(0)
        }

        /// `Self::branch_plan()`, with a PR declared for its branch.
        fn branch_plan_with_pr() -> RepoPlan {
            let text = concat!(
                "<!-- bower repo=\"r\" step=\"base\" file=\"src/lib.rs\" -->\n```rust\npub fn f() {}\n```\n",
                "<!-- bower repo=\"r\" step=\"side\" branch=\"try/side\" file=\"src/side.rs\" pr=\"A side\" -->\n```rust\npub fn g() {}\n```\n",
            );
            let book = BookSource::from_chapters(vec![Chapter::new("src/ch01.md", text)]);
            BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"]))
                .unwrap()
                .repos
                .remove(0)
        }

        /// A schedule with a stepping stone: two branches, one merged.
        fn stone_schedule() -> Schedule {
            let f = bower_testkit::fixtures::Fixture::branch_saga();
            let p = BookPlan::resolve(&f.book, &f.catalog)
                .unwrap()
                .repos
                .remove(0);
            let heads = BTreeMap::from([(BRANCH.to_string(), "old".to_string())]);
            Schedule::new(&p, &heads, &BTreeMap::new(), &[], "book")
        }

        /// The branch saga, really built, so its tags are commits: what a push
        /// stopped on a stone is recognized by. Its one stone is
        /// `step-003-lib-doc`.
        fn plan_built_saga(
            case: &str,
            forge: &mut FakeForge,
            main_at: Option<&str>,
        ) -> Result<PushPlan, PushError> {
            let f = bower_testkit::fixtures::Fixture::branch_saga();
            let p = BookPlan::resolve(&f.book, &f.catalog)
                .unwrap()
                .repos
                .remove(0);
            let mut cfg = Self::config(Some(REMOTE));
            let repo = cfg.repos.remove("r").unwrap();
            cfg.repos.insert(p.repo.0.clone(), repo);
            let root = Self::book_root(case);
            let dir = Self::scratch(&format!("{case}-repo")).join("repo");
            Replayer {
                config: &cfg,
                book_root: &root,
                out_dir: &dir,
            }
            .run(&p)
            .unwrap();
            if let Some(tag) = main_at {
                let sha = Replayer::tagged_commit(&dir, tag).unwrap();
                forge.heads.insert(BRANCH.to_string(), sha);
            }
            PushPlan::plan_push(
                forge,
                &cfg,
                FP,
                &p,
                &dir,
                Path::new("/no-site"),
                &Self::seal_of(Path::new("/no-site")),
                &root,
            )
        }

        /// A config with a book `version` and/or a repo `assets` directory.
        fn config_with(
            github: Option<&str>,
            version: Option<&str>,
            assets: Option<&str>,
        ) -> BookConfig {
            let gh = github.map_or(String::new(), |g| format!("github = \"{g}\"\n"));
            let v = version.map_or(String::new(), |v| format!("version = \"{v}\"\n"));
            let a = assets.map_or(String::new(), |a| format!("assets = \"{a}\"\n"));
            let text = format!(
                concat!(
                    "[book]\nepoch = 2026-09-01T00:00:00Z\n{}\n",
                    "[identity]\nname = \"N\"\nemail = \"e@example.invalid\"\n\n",
                    "[repos.r]\n{}{}",
                ),
                v, gh, a
            );
            BookConfig::parse(&text).unwrap()
        }

        /// Put artifacts where a book's `assets` key points.
        fn with_artifacts(root: &Path, rel: &str, names: &[&str]) {
            let dir = root.join(rel);
            std::fs::create_dir_all(&dir).unwrap();
            for name in names {
                std::fs::write(dir.join(name), "x").unwrap();
            }
        }

        /// A rendered book on disk, marked as built from `lock`.
        fn rendered(case: &str, book: &str, fingerprint: &str) -> PathBuf {
            let dir = Self::scratch(case).join("site");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("index.html"), "<html/>").unwrap();
            crate::publish::Publish::write_and_seal_site(
                &dir,
                &crate::publish::Publish::site_marker(book, fingerprint),
                &Self::seal_of(&dir),
            )
            .unwrap();
            dir
        }

        /// The seal store a site rendered by `rendered` was sealed in: beside
        /// it, never the user's own cache.
        fn seal_of(site: &Path) -> crate::seal::SiteSeal {
            crate::seal::SiteSeal::at(site.parent().unwrap_or(site).join("records"))
        }

        fn with_site_branch(cfg: &mut BookConfig, branch: &str) {
            cfg.repos.get_mut("r").unwrap().site_branch = Some(branch.to_string());
        }

        fn pages(build_type: &str, branch: &str, ever_built: bool) -> PagesState {
            PagesState {
                build_type: build_type.to_string(),
                branch: Some(branch.to_string()),
                ever_built,
            }
        }
    }

    const BOOK_DIR: &str = "hello-playbook";
    const REMOTE: &str = "ImperialBower/hello-playbook";

    /// A fingerprint standing in for a real book's, so a test can say "this
    /// render matches" or "this one does not" without building a `BookSource`.
    const FP: &str = "0123456789abcdef";
    const OTHER_FP: &str = "fedcba9876543210";

    #[test]
    fn execute__runs_moves_in_order_and_chains_main_leases() {
        let forge = FakeForge::new(RemoteState::HasContent, None);
        let s = Fx::stone_schedule();
        let heads = BTreeMap::from([(BRANCH.to_string(), "old".to_string())]);
        let done = PushPlan::execute(&forge, Path::new("/built"), REMOTE, &s, &heads).unwrap();
        assert_eq!(
            forge.calls(),
            [
                // The branches and main's first move, in one atomic push (spike
                // Q2b); the first push of main leases against what the remote
                // held …
                "push_refs refs/heads/try/lookup-table -> refs/heads/try/lookup-table lease=-; refs/heads/from-char -> refs/heads/from-char lease=-; step-003-lib-doc -> refs/heads/main lease=old",
                "open_pr from-char",
                // … every later one against the stone Bower just pushed.
                "push_ref step-006-merge-from-char -> refs/heads/main lease=sha:step-003-lib-doc",
                "open_pr try/lookup-table",
                "push_tags",
            ]
        );
        assert_eq!(done.len(), 7);
        assert!(done[3].ends_with("→ #101"), "{done:?}");
    }

    #[test]
    fn execute__stops_at_the_first_failure_and_names_what_went_out() {
        // The atomic batch fails: none of its refs went out, so nothing is
        // named as done, main never reached the stone, and there is nothing
        // to put back.
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.fail_on = Some("push_refs".to_string());
        let heads = BTreeMap::from([(BRANCH.to_string(), "old".to_string())]);
        let err = PushPlan::execute(
            &forge,
            Path::new("/built"),
            REMOTE,
            &Fx::stone_schedule(),
            &heads,
        )
        .unwrap_err();
        assert!(err.done.is_empty(), "{:?}", err.done);
        assert!(!err.to_string().contains("already done"), "{err}");
        assert_eq!(forge.calls().len(), 1, "{:?}", forge.calls());
        assert!(forge.calls()[0].starts_with("push_refs "));
        assert!(
            !forge.calls().iter().any(|c| c.starts_with("push_ref ")),
            "no main push, and no put-back: {:?}",
            forge.calls()
        );
        assert!(err.stranded.is_none(), "{:?}", err.stranded);
    }

    #[test]
    fn execute__leases_each_branch_against_its_remote_head() {
        let forge = FakeForge::new(RemoteState::HasContent, None);
        let heads = BTreeMap::from([
            (BRANCH.to_string(), "old".to_string()),
            ("refs/heads/from-char".to_string(), "b1".to_string()),
        ]);
        PushPlan::execute(
            &forge,
            Path::new("/built"),
            REMOTE,
            &Fx::stone_schedule(),
            &heads,
        )
        .unwrap();
        assert_eq!(
            forge.calls()[0],
            "push_refs refs/heads/try/lookup-table -> refs/heads/try/lookup-table lease=-; refs/heads/from-char -> refs/heads/from-char lease=b1; step-003-lib-doc -> refs/heads/main lease=old"
        );
    }

    #[test]
    fn execute__a_fresh_remote_pushes_main_first_then_makes_it_the_default() {
        let f = bower_testkit::fixtures::Fixture::branch_saga();
        let p = BookPlan::resolve(&f.book, &f.catalog)
            .unwrap()
            .repos
            .remove(0);
        let none = BTreeMap::new();
        let s = Schedule::new(&p, &none, &BTreeMap::new(), &[], "book");
        let forge = FakeForge::new(RemoteState::Absent, None);
        let done = PushPlan::execute(&forge, Path::new("/built"), REMOTE, &s, &none).unwrap();
        assert_eq!(
            forge.calls(),
            [
                // Alone: no branch goes before it, so there is no batch.
                "push_ref step-003-lib-doc -> refs/heads/main lease=-",
                "set_default_branch main",
                // The branches together; main's next move waits for the PR.
                "push_refs refs/heads/try/lookup-table -> refs/heads/try/lookup-table lease=-; refs/heads/from-char -> refs/heads/from-char lease=-",
                "open_pr from-char",
                "push_ref step-006-merge-from-char -> refs/heads/main lease=sha:step-003-lib-doc",
                "open_pr try/lookup-table",
                "push_tags",
            ]
        );
        assert_eq!(done.len(), s.moves.len(), "{done:?}");
    }

    #[test]
    fn execute__a_failed_put_back_says_main_is_stranded() {
        // Both the schedule's push of main onto its head *and* the recovery
        // attempt to put it back use the same ref, so one prefix fails both.
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.fail_on = Some("push_ref step-006".to_string());
        let heads = BTreeMap::from([(BRANCH.to_string(), "old".to_string())]);
        let err = PushPlan::execute(
            &forge,
            Path::new("/built"),
            REMOTE,
            &Fx::stone_schedule(),
            &heads,
        )
        .unwrap_err();
        let (stone, head, _) = err.stranded.as_deref().expect("main should be stranded");
        assert_eq!(stone, "step-003-lib-doc");
        assert_eq!(head, "step-006-merge-from-char");
        assert!(
            err.to_string()
                .contains("main may be left on the stepping stone step-003-lib-doc"),
            "{err}"
        );
        assert!(
            !err.done.iter().any(|d| d.starts_with("main put back on")),
            "{:?}",
            err.done
        );
        assert!(
            matches!(&err.error, ForgeError::Failed { what, .. } if what.contains("step-006-merge-from-char")),
            "{:?}",
            err.error
        );
    }

    #[test]
    fn execute__a_failure_after_a_stone_puts_main_back_on_its_head() {
        // A stone has no STEPS.md: a remote left on one is refused once the
        // book is rebuilt with other SHAs.
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.fail_on = Some("open_pr from-char".to_string());
        let heads = BTreeMap::from([(BRANCH.to_string(), "old".to_string())]);
        let err = PushPlan::execute(
            &forge,
            Path::new("/built"),
            REMOTE,
            &Fx::stone_schedule(),
            &heads,
        )
        .unwrap_err();
        assert_eq!(
            forge.calls().last().unwrap(),
            "push_ref step-006-merge-from-char -> refs/heads/main lease=sha:step-003-lib-doc"
        );
        assert!(
            err.to_string()
                .contains("main put back on step-006-merge-from-char"),
            "{err}"
        );
        assert!(
            matches!(&err.error, ForgeError::Failed { what, .. } if what == "open_pr from-char"),
            "{:?}",
            err.error
        );
        assert!(err.stranded.is_none(), "{:?}", err.stranded);
    }

    #[test]
    fn plan__a_remote_left_on_a_stone_is_ours_and_moves_on_to_its_head() {
        // A push killed between main → stone and main → head: the stone has no
        // STEPS.md, but it is a commit only this book's build makes.
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        let got = Fx::plan_built_saga("stone-left", &mut forge, Some("step-003-lib-doc")).unwrap();
        let PushPlan::Ready {
            schedule,
            remote_heads,
            ..
        } = got
        else {
            panic!("expected Ready, got {got:?}");
        };
        assert_eq!(remote_heads, forge.heads, "main is leased at the stone");
        let last_main = schedule.moves.iter().rev().find_map(|m| match m {
            Move::Main { at, .. } => Some(at.as_str()),
            _ => None,
        });
        assert_eq!(last_main, Some("step-006-merge-from-char"));
        assert!(!forge.mutated(), "{:?}", forge.calls());
    }

    #[test]
    fn plan__a_remote_left_on_a_stone_after_its_pr_opened_is_still_ours() {
        // The PR went out before the push died, so this schedule has no stone
        // of its own; the remote is on one all the same.
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.prs = vec![ForgePr {
            number: 5,
            branch: "from-char".to_string(),
            state: ForgePrState::Open,
            head: "0".to_string(),
            digest: None,
        }];
        let got = Fx::plan_built_saga("stone-pr", &mut forge, Some("step-003-lib-doc")).unwrap();
        assert!(matches!(got, PushPlan::Ready { .. }), "{got:?}");
    }

    #[test]
    fn plan__main_on_a_commit_that_is_not_a_stone_is_refused() {
        // Neither a stranger's commit nor a step no push ever stops on.
        for (case, at) in [
            ("stone-stranger", None),
            ("stone-other-step", Some("step-001-rank-enum")),
        ] {
            let mut forge = FakeForge::new(RemoteState::HasContent, None);
            let got = Fx::plan_built_saga(case, &mut forge, at).unwrap();
            let PushPlan::Blocked { reason, .. } = got else {
                panic!("{case}: expected Blocked, got {got:?}");
            };
            assert!(reason.contains("no Bower marker"), "{reason}");
            assert!(reason.contains("interrupted"), "{reason}");
            assert!(!forge.calls().contains(&"pull_requests".to_string()));
            assert!(!forge.mutated(), "{:?}", forge.calls());
        }
    }

    #[test]
    fn plan__a_steps_md_outranks_a_stone() {
        // A STEPS.md that is there has answered the question, whatever main is.
        for (case, text) in [
            ("stone-other-book", Trailers::marker_line("another-book")),
            ("stone-hand-written", "# Steps\n".to_string()),
        ] {
            let mut forge = FakeForge::new(RemoteState::HasContent, Some(text));
            let got = Fx::plan_built_saga(case, &mut forge, Some("step-003-lib-doc")).unwrap();
            assert!(matches!(got, PushPlan::Blocked { .. }), "{got:?}");
        }
    }

    #[test]
    fn plan__unreadable_heads_are_an_error_not_a_refusal() {
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        forge.fail_on = Some("remote_heads".to_string());
        let err =
            Fx::plan_built_saga("stone-unread", &mut forge, Some("step-003-lib-doc")).unwrap_err();
        assert!(matches!(err, PushError::Forge(_)), "{err:?}");
    }

    #[test]
    fn schedule_lines__are_empty_for_a_straight_line() {
        let p = Fx::one_step_plan();
        let heads = BTreeMap::from([(BRANCH.to_string(), "old".to_string())]);
        assert!(
            PushPlan::schedule_lines(&Schedule::new(&p, &heads, &BTreeMap::new(), &[], "book"))
                .is_empty(),
            "{:?}",
            PushPlan::schedule_lines(&Schedule::new(&p, &heads, &BTreeMap::new(), &[], "book"))
        );
    }

    #[test]
    fn schedule_lines__number_every_move_and_name_every_pr() {
        let lines = PushPlan::schedule_lines(&Fx::stone_schedule());
        assert_eq!(lines[0], "  branches  try/lookup-table, from-char");
        assert_eq!(lines[1], "  schedule  1. branch try/lookup-table");
        assert_eq!(
            lines[3],
            "            3. main → step-003-lib-doc (stepping stone for from-char)"
        );
        assert!(
            lines.contains(
                &"  pr        from-char — create, on the stepping stone step-003-lib-doc"
                    .to_string()
            ),
            "{lines:#?}"
        );
    }

    #[test]
    fn schedule_lines__say_which_moves_go_out_as_one_atomic_push() {
        let lines = PushPlan::schedule_lines(&Fx::stone_schedule());
        // After the seven numbered moves, before the first `pr` line.
        assert_eq!(lines[7], "            7. tags");
        assert_eq!(
            lines[8],
            "            (moves 1–3 go out as one atomic push)"
        );
        assert!(lines[9].starts_with("  pr        "), "{lines:#?}");
        assert_eq!(
            lines.iter().filter(|l| l.contains("atomic")).count(),
            1,
            "{lines:#?}"
        );
        // A fresh remote's first move is main alone: no batch to announce.
        let f = bower_testkit::fixtures::Fixture::branch_saga();
        let p = BookPlan::resolve(&f.book, &f.catalog)
            .unwrap()
            .repos
            .remove(0);
        let fresh = Schedule::new(&p, &BTreeMap::new(), &BTreeMap::new(), &[], "book");
        assert!(
            !PushPlan::schedule_lines(&fresh)
                .iter()
                .any(|l| l.contains("atomic")),
            "{:#?}",
            PushPlan::schedule_lines(&fresh)
        );
    }

    #[test]
    fn push__gate_refusal_reads_and_creates_no_pr() {
        let forge = FakeForge::new(RemoteState::HasContent, None);
        let root = Fx::book_root("pr-refused");
        let p = Fx::branch_plan_with_pr();
        let cfg = Fx::config(Some(REMOTE));
        let dir = Fx::built("pr-refused-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        assert!(matches!(got, PushPlan::Blocked { .. }), "{got:?}");
        assert!(
            !forge
                .calls()
                .iter()
                .any(|c| c == "pull_requests" || c == "remote_heads"),
            "{:?}",
            forge.calls()
        );
        assert!(!forge.mutated(), "{:?}", forge.calls());
    }

    #[test]
    fn plan__reads_heads_and_prs_after_the_gate_and_carries_the_schedule() {
        let mut forge = FakeForge::new(RemoteState::HasContent, Some(Fx::ours()));
        forge.prs = vec![ForgePr {
            number: 5,
            branch: "try/side".to_string(),
            state: ForgePrState::Merged,
            head: "0".to_string(),
            digest: None,
        }];
        let root = Fx::book_root("pr-ready");
        let p = Fx::branch_plan_with_pr();
        let cfg = Fx::config(Some(REMOTE));
        let dir = Fx::built("pr-ready-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        let PushPlan::Ready { schedule, .. } = got else {
            panic!("expected Ready, got {got:?}");
        };
        assert_eq!(schedule.branches(), ["try/side"]);
        assert!(
            !schedule.moves.contains(&Move::DefaultMain),
            "main exists already"
        );
        assert_eq!(schedule.prs[0].1.to_string(), "merged #5, left alone");
        assert!(!forge.mutated(), "{:?}", forge.calls());
    }

    #[test]
    fn plan__lists_every_branch() {
        let forge = FakeForge::new(RemoteState::Absent, None);
        let root = Fx::book_root("branches");
        let p = Fx::branch_plan();
        let cfg = Fx::config(Some(REMOTE));
        let dir = Fx::built("branches-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        let PushPlan::Ready { schedule, .. } = got else {
            panic!("expected Ready, got {got:?}");
        };
        assert_eq!(schedule.branches(), ["try/side"]);
        assert!(!forge.mutated(), "{:?}", forge.calls());
    }

    #[test]
    fn push__gate_refusal_pushes_no_branch() {
        // A remote that is not ours: nothing is pushed, branches least of all.
        let forge = FakeForge::new(RemoteState::HasContent, None);
        let root = Fx::book_root("branches-refused");
        let p = Fx::branch_plan();
        let cfg = Fx::config(Some(REMOTE));
        let dir = Fx::built("branches-refused-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        assert!(matches!(got, PushPlan::Blocked { .. }), "{got:?}");
        assert!(!forge.mutated(), "{:?}", forge.calls());
        assert!(
            !forge.calls().iter().any(|c| c.starts_with("push_ref")),
            "{:?}",
            forge.calls()
        );
    }

    #[test]
    fn plan__a_built_repo_missing_a_branch_is_stale() {
        let forge = FakeForge::new(RemoteState::Absent, None);
        let root = Fx::book_root("branches-stale");
        let p = Fx::branch_plan();
        let cfg = Fx::config(Some(REMOTE));
        let dir = Fx::built("branches-stale-repo", &p, &root, &cfg);
        std::fs::remove_file(dir.join(".git/refs/heads/try/side")).unwrap();

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        assert!(matches!(got, PushPlan::Blocked { .. }), "{got:?}");
        assert!(forge.calls().is_empty(), "{:?}", forge.calls());
    }

    #[test]
    fn plan__a_version_and_artifacts_make_a_release() {
        let forge = FakeForge::new(RemoteState::HasContent, Some(Fx::ours()));
        let root = Fx::book_root("rel-ok");
        let p = Fx::one_step_plan();
        let cfg = Fx::config_with(Some(REMOTE), Some("0.1.0"), Some("published"));
        Fx::with_artifacts(&root, "published", &["hello.epub", "hello.pdf", "body.typ"]);
        let dir = Fx::built("rel-ok-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        let PushPlan::Ready {
            release: Some(r), ..
        } = got
        else {
            panic!("expected a release, got {got:?}");
        };
        assert_eq!(r.tag, "v0.1.0");
        assert_eq!(r.title, "hello-playbook v0.1.0");
        assert_eq!(
            r.assets.len(),
            2,
            "only the pdf and the epub: {:?}",
            r.assets
        );
        assert!(
            !forge.mutated(),
            "planning must not publish anything: {:?}",
            forge.calls()
        );
    }

    #[test]
    fn plan__no_version_means_no_release() {
        // Every book that existed before releases did. It must publish exactly
        // as it always has.
        let forge = FakeForge::new(RemoteState::HasContent, Some(Fx::ours()));
        let root = Fx::book_root("rel-none");
        let p = Fx::one_step_plan();
        let cfg = Fx::config(Some(REMOTE));
        let dir = Fx::built("rel-none-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        assert!(
            matches!(got, PushPlan::Ready { release: None, .. }),
            "{got:?}"
        );
    }

    #[test]
    fn plan__a_version_without_assets_is_not_a_release() {
        // Declaring an edition is not the same as shipping downloads. A book
        // may want the first without the second.
        let forge = FakeForge::new(RemoteState::HasContent, Some(Fx::ours()));
        let root = Fx::book_root("rel-nodir");
        let p = Fx::one_step_plan();
        let cfg = Fx::config_with(Some(REMOTE), Some("0.1.0"), None);
        let dir = Fx::built("rel-nodir-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        assert!(
            matches!(got, PushPlan::Ready { release: None, .. }),
            "{got:?}"
        );
    }

    #[test]
    fn plan__assets_without_a_version_is_refused() {
        // Half-configured. Silently skipping would leave the author believing
        // the downloads shipped.
        let forge = FakeForge::new(RemoteState::HasContent, Some(Fx::ours()));
        let root = Fx::book_root("rel-nover");
        let p = Fx::one_step_plan();
        let cfg = Fx::config_with(Some(REMOTE), None, Some("published"));
        Fx::with_artifacts(&root, "published", &["hello.pdf"]);
        let dir = Fx::built("rel-nover-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        let PushPlan::Blocked { reason, .. } = &got else {
            panic!("expected Blocked, got {got:?}");
        };
        assert!(reason.contains("no `version`"), "{reason}");
        // A refusal is prose a human reads at the moment they are stuck. A run
        // of spaces means a wrapped literal lost its continuation and the
        // sentence reached the terminal with the source's indentation in it.
        assert!(
            !reason.contains("  "),
            "refusal has run-together spacing: {reason}"
        );
        assert!(!forge.mutated());
    }

    #[test]
    fn plan__an_empty_assets_directory_is_refused() {
        let forge = FakeForge::new(RemoteState::HasContent, Some(Fx::ours()));
        let root = Fx::book_root("rel-empty");
        let p = Fx::one_step_plan();
        let cfg = Fx::config_with(Some(REMOTE), Some("0.1.0"), Some("published"));
        // Rendered nothing, or rendered somewhere else.
        Fx::with_artifacts(&root, "published", &["body.typ"]);
        let dir = Fx::built("rel-empty-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        let PushPlan::Blocked { reason, .. } = &got else {
            panic!("expected Blocked, got {got:?}");
        };
        assert!(reason.contains("no `.pdf` or `.epub`"), "{reason}");
        assert!(!forge.mutated());
    }

    #[test]
    fn plan__a_refused_gate_never_reaches_the_release() {
        // Ordering, stated as a test: the safety gate decides before anything
        // else, so a repository we must not touch never gets a release either.
        let forge = FakeForge::new(
            RemoteState::HasContent,
            Some("# Steps\n\nno marker\n".into()),
        );
        let root = Fx::book_root("rel-gate");
        let p = Fx::one_step_plan();
        let cfg = Fx::config_with(Some(REMOTE), Some("0.1.0"), Some("published"));
        Fx::with_artifacts(&root, "published", &["hello.pdf"]);
        let dir = Fx::built("rel-gate-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        assert!(matches!(got, PushPlan::Blocked { .. }), "{got:?}");
        assert!(forge.releases().is_empty(), "nothing may be released");
        assert!(!forge.mutated());
    }

    #[test]
    fn fake_forge__records_a_release_and_counts_it_as_a_mutation() {
        // The guard behind every dry-run assertion in this suite: if a release
        // did not count as reaching out, "nothing was sent" would be a lie.
        let forge = FakeForge::new(RemoteState::HasContent, Some(Fx::ours()));
        let release = crate::forge::Release {
            tag: "v0.1.0".into(),
            title: "hello-playbook v0.1.0".into(),
            notes: "n".into(),
            assets: vec![PathBuf::from("a.pdf")],
        };
        forge.publish_release(REMOTE, &release).unwrap();

        assert_eq!(forge.releases(), vec![release]);
        assert!(forge.mutated(), "a release reaches the network");
    }

    #[test]
    fn plan__no_github_key_is_not_an_error() {
        let forge = FakeForge::new(RemoteState::HasContent, None);
        let root = Fx::book_root("nogh");
        let p = Fx::one_step_plan();
        let cfg = Fx::config(None);
        let dir = Fx::built("nogh-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        assert!(matches!(got, PushPlan::NotConfigured { .. }), "{got:?}");
        assert!(
            forge.calls().is_empty(),
            "a book that does not publish must not dial out"
        );
    }

    #[test]
    fn plan__refuses_an_unbuilt_repo() {
        let forge = FakeForge::new(RemoteState::Absent, None);
        let root = Fx::book_root("unbuilt");
        let cfg = Fx::config(Some(REMOTE));

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &Fx::one_step_plan(),
            Path::new("/nonexistent-repo"),
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();

        let PushPlan::Blocked { reason, .. } = got else {
            panic!("expected Blocked, got {got:?}");
        };
        assert!(reason.contains("bower build"), "{reason}");
        assert!(
            forge.calls().is_empty(),
            "local preconditions must settle before any network call"
        );
    }

    #[test]
    fn plan__refuses_a_stale_repo() {
        let forge = FakeForge::new(RemoteState::Absent, None);
        let root = Fx::book_root("stale");
        let p = Fx::one_step_plan();
        let cfg = Fx::config(Some(REMOTE));
        let dir = Fx::built("stale-repo", &p, &root, &cfg);
        std::fs::remove_file(dir.join("src/lib.rs")).unwrap();

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        assert!(matches!(got, PushPlan::Blocked { .. }), "{got:?}");
        assert!(forge.calls().is_empty(), "{:?}", forge.calls());
    }

    #[test]
    fn plan__a_fresh_remote_is_ready_and_marked_for_creation() {
        let forge = FakeForge::new(RemoteState::Absent, None);
        let root = Fx::book_root("fresh");
        let p = Fx::one_step_plan();
        let cfg = Fx::config(Some(REMOTE));
        let dir = Fx::built("fresh-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        let PushPlan::Ready {
            remote,
            branch,
            tags,
            schedule,
            create,
            ..
        } = got
        else {
            panic!("expected Ready, got {got:?}");
        };
        assert_eq!(remote, REMOTE);
        assert_eq!(branch, "refs/heads/main");
        assert_eq!(tags, Replayer::expected_tags(&p).len());
        // A straight line has no branches, so the dry-run report's
        // `branches` line must stay silent — see `report_push`.
        assert!(schedule.branches().is_empty(), "{:?}", schedule.branches());
        assert!(create, "an absent remote must be created");
        assert!(
            schedule.moves.contains(&Move::DefaultMain),
            "an absent remote has no main yet"
        );
        // Deciding is not doing.
        assert!(!forge.mutated(), "{:?}", forge.calls());
    }

    #[test]
    fn plan__our_own_remote_is_ready_without_creation() {
        let forge = FakeForge::new(RemoteState::HasContent, Some(Fx::ours()));
        let root = Fx::book_root("ours");
        let p = Fx::one_step_plan();
        let cfg = Fx::config(Some(REMOTE));
        let dir = Fx::built("ours-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        let PushPlan::Ready {
            create, schedule, ..
        } = got
        else {
            panic!("expected Ready, got {got:?}");
        };
        assert!(!create);
        assert!(
            !schedule.moves.contains(&Move::DefaultMain),
            "main already exists on this remote: {schedule:?}"
        );
    }

    #[test]
    fn plan__an_empty_remote_also_needs_main_first() {
        // `RemoteState::Empty` is a repository GitHub already made (409 on an
        // empty commit history), not one Bower must create — but main is
        // still not there yet, so the order must still put it first.
        let forge = FakeForge::new(RemoteState::Empty, None);
        let root = Fx::book_root("empty-remote");
        let p = Fx::one_step_plan();
        let cfg = Fx::config(Some(REMOTE));
        let dir = Fx::built("empty-remote-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        let PushPlan::Ready {
            create, schedule, ..
        } = got
        else {
            panic!("expected Ready, got {got:?}");
        };
        assert!(!create, "an empty remote already exists");
        assert!(
            schedule.moves.contains(&Move::DefaultMain),
            "main is still absent from it: {schedule:?}"
        );
    }

    #[test]
    fn push__is_not_called_when_the_gate_refuses() {
        // The assertion that matters most in this crate: not that a refusal was
        // reported, but that nothing was sent.
        let forge = FakeForge::new(RemoteState::HasContent, None);
        let root = Fx::book_root("refuse");
        let p = Fx::one_step_plan();
        let cfg = Fx::config(Some(REMOTE));
        let dir = Fx::built("refuse-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        assert!(matches!(got, PushPlan::Blocked { .. }), "{got:?}");
        assert!(
            !forge.mutated(),
            "the forge was mutated despite a refusal: {:?}",
            forge.calls()
        );
    }

    #[test]
    fn plan__unreadable_remote_is_an_error_not_a_verdict() {
        // "Could not look" must never become "nothing there". This is the
        // distinction that keeps the guard a guard.
        let forge = FakeForge::unreachable("401 Unauthorized");
        let root = Fx::book_root("unreadable");
        let p = Fx::one_step_plan();
        let cfg = Fx::config(Some(REMOTE));
        let dir = Fx::built("unreadable-repo", &p, &root, &cfg);

        let err = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap_err();
        assert!(err.to_string().contains("401"), "{err}");
        assert!(!forge.mutated(), "{:?}", forge.calls());
    }

    #[test]
    fn site_gate__absent_branch_is_safe() {
        // No `gh-pages` yet: nothing to destroy, create it.
        assert_eq!(
            PushPlan::marker_verdict(REMOTE, RemoteState::Absent, None, BOOK_DIR, ".bower-site"),
            MarkerVerdict::SafeNew
        );
    }

    #[test]
    fn site_gate__our_own_book_is_safe() {
        // The gate is `marker_verdict`, unchanged. Only the file it reads
        // differs: `.bower-site` here, `STEPS.md` on the code branch.
        let marker = crate::publish::Publish::site_marker(BOOK_DIR, "001 a expect=pass\n");
        assert_eq!(
            PushPlan::marker_verdict(
                REMOTE,
                RemoteState::HasContent,
                Some(&marker),
                BOOK_DIR,
                ".bower-site"
            ),
            MarkerVerdict::SafeOurs
        );
    }

    #[test]
    fn site_gate__content_without_a_marker_is_refused() {
        // Somebody's hand-built `gh-pages`. Overwriting it would be the worst
        // thing this tool could do.
        let v = PushPlan::marker_verdict(
            REMOTE,
            RemoteState::HasContent,
            None,
            BOOK_DIR,
            ".bower-site",
        );
        assert!(!v.is_safe(), "{v:?}");
    }

    #[test]
    fn site_gate__a_different_books_site_is_refused() {
        let theirs = crate::publish::Publish::site_marker("some-other-book", "lock\n");
        let v = PushPlan::marker_verdict(
            REMOTE,
            RemoteState::HasContent,
            Some(&theirs),
            BOOK_DIR,
            ".bower-site",
        );
        assert!(!v.is_safe(), "{v:?}");
    }

    #[test]
    fn site_probe__absent_and_unmarked_are_different_answers() {
        // The distinction the whole gate rests on. A fake with no site branch
        // reports `Absent`; one with content and no marker reports
        // `HasContent`, and only the first is safe.
        use crate::forge::Forge;
        let none = FakeForge::new(RemoteState::HasContent, None);
        assert_eq!(
            none.probe_branch(REMOTE, "gh-pages").unwrap(),
            RemoteState::Absent
        );

        let theirs =
            FakeForge::new(RemoteState::HasContent, None).with_site(RemoteState::HasContent, None);
        assert_eq!(
            theirs.probe_branch(REMOTE, "gh-pages").unwrap(),
            RemoteState::HasContent
        );
        assert_eq!(theirs.read_site_marker(REMOTE, "gh-pages").unwrap(), None);
    }

    #[test]
    fn site_probe__an_unreachable_remote_errors_rather_than_reporting_absent() {
        // "Could not look" must never become "nothing there" — absent is the
        // safe verdict, so silence would open the gate.
        use crate::forge::Forge;
        let f = FakeForge::unreachable("401 Unauthorized");
        assert!(f.probe_branch(REMOTE, "gh-pages").is_err());
        assert!(f.read_site_marker(REMOTE, "gh-pages").is_err());
    }

    #[test]
    fn plan__site_not_configured_is_not_an_error() {
        // A book that ships no site is a normal book, and the forge is never
        // asked about a branch that was never declared.
        let forge = FakeForge::new(RemoteState::Absent, None);
        let root = Fx::book_root("nosite");
        let p = Fx::one_step_plan();
        let cfg = Fx::config(Some(REMOTE));
        let dir = Fx::built("nosite-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        assert!(matches!(got, PushPlan::Ready { site: None, .. }), "{got:?}");
        assert!(
            !forge.calls().iter().any(|c| c == "probe_branch"),
            "{:?}",
            forge.calls()
        );
    }

    #[test]
    fn plan__a_missing_rendered_book_blocks_and_names_the_fix() {
        let forge = FakeForge::new(RemoteState::Absent, None);
        let root = Fx::book_root("norender");
        let p = Fx::one_step_plan();
        let mut cfg = Fx::config(Some(REMOTE));
        Fx::with_site_branch(&mut cfg, "gh-pages");
        let dir = Fx::built("norender-repo", &p, &root, &cfg);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            Path::new("/no-site"),
            &Fx::seal_of(Path::new("/no-site")),
            &root,
        )
        .unwrap();
        let PushPlan::Blocked { reason, .. } = got else {
            panic!("expected Blocked, got {got:?}");
        };
        assert!(reason.contains("publish --target html"), "{reason}");
    }

    #[test]
    fn plan__a_stale_rendered_book_blocks() {
        // Publishing yesterday's HTML beside today's code is the exact failure
        // this EPIC exists to prevent — and it would serve HTTP 200 forever.
        let forge = FakeForge::new(RemoteState::Absent, None);
        let root = Fx::book_root("stale-site");
        let p = Fx::one_step_plan();
        let mut cfg = Fx::config(Some(REMOTE));
        Fx::with_site_branch(&mut cfg, "gh-pages");
        let dir = Fx::built("stale-site-repo", &p, &root, &cfg);
        let site = Fx::rendered("stale-site-render", "hello-playbook", OTHER_FP);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            &site,
            &Fx::seal_of(&site),
            &root,
        )
        .unwrap();
        let PushPlan::Blocked { reason, .. } = got else {
            panic!("expected Blocked, got {got:?}");
        };
        assert!(reason.contains("different plan"), "{reason}");
    }

    #[test]
    fn plan__a_current_render_is_ready() {
        let forge = FakeForge::new(RemoteState::Absent, None);
        let root = Fx::book_root("cur");
        let p = Fx::one_step_plan();
        let mut cfg = Fx::config(Some(REMOTE));
        Fx::with_site_branch(&mut cfg, "gh-pages");
        let dir = Fx::built("cur-repo", &p, &root, &cfg);
        let site = Fx::rendered("cur-render", "hello-playbook", FP);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            &site,
            &Fx::seal_of(&site),
            &root,
        )
        .unwrap();
        let PushPlan::Ready { site: Some(s), .. } = got else {
            panic!("expected Ready with a site, got {got:?}");
        };
        assert_eq!(s.branch, "gh-pages");
        assert!(s.create, "the branch does not exist yet");
        assert_eq!(s.pages, Some(PagesAction::Create));
        assert!(s.files >= 2, "index.html plus the two marker files");
        assert!(
            !forge.mutated(),
            "deciding is not doing: {:?}",
            forge.calls()
        );
    }

    #[test]
    fn plan__a_book_branch_named_like_the_site_branch_blocks() {
        // `execute` would push the book's branch, then `publish_site` would
        // force the site over it: the branch never survives on the remote, and
        // a PR opened for it has the site as its head.
        let forge = FakeForge::new(RemoteState::Absent, None);
        let root = Fx::book_root("site-clash");
        let p = Fx::branch_plan();
        let mut cfg = Fx::config(Some(REMOTE));
        Fx::with_site_branch(&mut cfg, "try/side");
        let dir = Fx::built("site-clash-repo", &p, &root, &cfg);
        let site = Fx::rendered("site-clash-render", "hello-playbook", FP);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            &site,
            &Fx::seal_of(&site),
            &root,
        )
        .unwrap();
        let PushPlan::Blocked { reason, .. } = got else {
            panic!("expected Blocked, got {got:?}");
        };
        assert!(
            reason.contains("`try/side`") && reason.contains("site_branch"),
            "{reason}"
        );
        assert!(
            forge.calls().is_empty(),
            "a clash the book alone decides should cost the forge nothing: {:?}",
            forge.calls()
        );
    }

    #[test]
    fn plan__a_site_branch_named_main_blocks() {
        // The same clash with the one branch every book pushes.
        let forge = FakeForge::new(RemoteState::Absent, None);
        let root = Fx::book_root("site-main");
        let p = Fx::one_step_plan();
        let mut cfg = Fx::config(Some(REMOTE));
        Fx::with_site_branch(&mut cfg, "main");
        let dir = Fx::built("site-main-repo", &p, &root, &cfg);
        let site = Fx::rendered("site-main-render", "hello-playbook", FP);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            &site,
            &Fx::seal_of(&site),
            &root,
        )
        .unwrap();
        let PushPlan::Blocked { reason, .. } = got else {
            panic!("expected Blocked, got {got:?}");
        };
        assert!(reason.contains("`main`"), "{reason}");
    }

    #[test]
    fn plan__a_site_branch_git_would_read_as_an_option_blocks() {
        // `git push --force <url> --mirror` deletes every branch and tag on
        // the remote that the push does not carry. A book's own branch names
        // are refused for this at plan time; the site branch comes from
        // `bower.toml` and must be held to the same rule before any forge call.
        for bad in ["--mirror", "-x", "gh pages", "gh..pages"] {
            let forge = FakeForge::new(RemoteState::Absent, None);
            let root = Fx::book_root("site-option");
            let p = Fx::one_step_plan();
            let mut cfg = Fx::config(Some(REMOTE));
            Fx::with_site_branch(&mut cfg, bad);
            let dir = Fx::built("site-option-repo", &p, &root, &cfg);
            let site = Fx::rendered("site-option-render", "hello-playbook", FP);

            let got = PushPlan::plan_push(
                &forge,
                &cfg,
                FP,
                &p,
                &dir,
                &site,
                &Fx::seal_of(&site),
                &root,
            )
            .unwrap();
            let PushPlan::Blocked { reason, .. } = got else {
                panic!("`{bad}`: expected Blocked, got {got:?}");
            };
            assert!(
                reason.contains(&format!("`{bad}`")) && reason.contains("site_branch"),
                "{reason}"
            );
            assert!(
                forge.calls().is_empty(),
                "`{bad}`: a name the config alone refuses should cost the forge nothing: {:?}",
                forge.calls()
            );
        }
    }

    #[test]
    fn planned_pages__a_new_branch_gets_whatever_pages_action_decides() {
        // Unchanged from before the plan read Pages: a branch this run creates
        // has always been handed to `enable_pages`, whatever it then decided.
        let cases = [
            (None, PagesAction::Create),
            (
                Some(Fx::pages("workflow", "main", false)),
                PagesAction::Repoint,
            ),
            (
                Some(Fx::pages("legacy", "gh-pages", true)),
                PagesAction::BuildOnly,
            ),
        ];
        for (current, want) in cases {
            assert_eq!(
                PushPlan::planned_pages(current.as_ref(), "gh-pages", true),
                Some(want)
            );
        }
        let theirs = Fx::pages("legacy", "docs", true);
        assert!(matches!(
            PushPlan::planned_pages(Some(&theirs), "gh-pages", true),
            Some(PagesAction::LeaveAlone { .. })
        ));
    }

    #[test]
    fn planned_pages__an_existing_branch_is_retried_only_while_pages_is_not_serving_it() {
        // The run that created the branch pushed it, then failed to enable
        // Pages: the next run finds the branch there and must finish the job.
        assert_eq!(
            PushPlan::planned_pages(None, "gh-pages", false),
            Some(PagesAction::Create)
        );
        assert_eq!(
            PushPlan::planned_pages(
                Some(&Fx::pages("workflow", "main", false)),
                "gh-pages",
                false
            ),
            Some(PagesAction::Repoint)
        );
        // Served already: the push itself triggers the build, and asking for
        // another would build twice on every push.
        assert_eq!(
            PushPlan::planned_pages(
                Some(&Fx::pages("legacy", "gh-pages", true)),
                "gh-pages",
                false
            ),
            None
        );
        // Somebody else's site: nothing to do, and nothing to say every push.
        assert_eq!(
            PushPlan::planned_pages(Some(&Fx::pages("legacy", "docs", true)), "gh-pages", false),
            None
        );
    }

    #[test]
    fn plan__an_existing_site_branch_whose_pages_never_took_plans_to_enable_them() {
        // The partial failure: a run pushed the site branch, then its
        // `enable_pages` call failed. The branch is there and marked ours, so
        // the site is not new — and Pages is still not set up.
        let marker = crate::publish::Publish::site_marker(BOOK_DIR, FP);
        let forge = FakeForge::new(RemoteState::HasContent, Some(Fx::ours()))
            .with_site(RemoteState::HasContent, Some(marker));
        let root = Fx::book_root("pages-retry");
        let p = Fx::one_step_plan();
        let mut cfg = Fx::config(Some(REMOTE));
        Fx::with_site_branch(&mut cfg, "gh-pages");
        let dir = Fx::built("pages-retry-repo", &p, &root, &cfg);
        let site = Fx::rendered("pages-retry-render", BOOK_DIR, FP);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            &site,
            &Fx::seal_of(&site),
            &root,
        )
        .unwrap();
        let PushPlan::Ready { site: Some(s), .. } = got else {
            panic!("expected Ready with a site, got {got:?}");
        };
        assert!(!s.create, "the branch is already there");
        assert_eq!(s.pages, Some(PagesAction::Create));
        assert!(
            !forge.mutated(),
            "reading Pages is not changing it: {:?}",
            forge.calls()
        );
    }

    #[test]
    fn plan__a_site_changed_after_its_render_is_blocked() {
        // Aikido 1156678481: the marker and its plan digest still match, so
        // only the seal can tell.
        let forge = FakeForge::new(RemoteState::HasContent, Some(Fx::ours()))
            .with_site(RemoteState::Absent, None);
        let root = Fx::book_root("site-altered");
        let p = Fx::one_step_plan();
        let mut cfg = Fx::config(Some(REMOTE));
        Fx::with_site_branch(&mut cfg, "gh-pages");
        let dir = Fx::built("site-altered-repo", &p, &root, &cfg);
        let site = Fx::rendered("site-altered-render", BOOK_DIR, FP);
        std::fs::write(site.join("index.html"), "<script>evil()</script>").unwrap();

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            &site,
            &Fx::seal_of(&site),
            &root,
        )
        .unwrap();
        let PushPlan::Blocked { reason: why, .. } = got else {
            panic!("expected Blocked, got {got:?}");
        };
        assert!(why.contains("changed since"), "{why}");
    }

    #[test]
    fn plan__a_site_with_no_seal_is_blocked() {
        let forge = FakeForge::new(RemoteState::HasContent, Some(Fx::ours()))
            .with_site(RemoteState::Absent, None);
        let root = Fx::book_root("site-unsealed");
        let p = Fx::one_step_plan();
        let mut cfg = Fx::config(Some(REMOTE));
        Fx::with_site_branch(&mut cfg, "gh-pages");
        let dir = Fx::built("site-unsealed-repo", &p, &root, &cfg);
        let site = Fx::rendered("site-unsealed-render", BOOK_DIR, FP);
        let elsewhere = crate::seal::SiteSeal::at(site.with_extension("no-records"));

        let got =
            PushPlan::plan_push(&forge, &cfg, FP, &p, &dir, &site, &elsewhere, &root).unwrap();
        let PushPlan::Blocked { reason: why, .. } = got else {
            panic!("expected Blocked, got {got:?}");
        };
        assert!(why.contains("no record"), "{why}");
    }

    #[test]
    fn plan__a_site_push_carries_the_digest_it_was_checked_at() {
        let forge = FakeForge::new(RemoteState::HasContent, Some(Fx::ours()))
            .with_site(RemoteState::Absent, None);
        let root = Fx::book_root("site-digest");
        let p = Fx::one_step_plan();
        let mut cfg = Fx::config(Some(REMOTE));
        Fx::with_site_branch(&mut cfg, "gh-pages");
        let dir = Fx::built("site-digest-repo", &p, &root, &cfg);
        let site = Fx::rendered("site-digest-render", BOOK_DIR, FP);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            &site,
            &Fx::seal_of(&site),
            &root,
        )
        .unwrap();
        let PushPlan::Ready { site: Some(s), .. } = got else {
            panic!("expected Ready with a site, got {got:?}");
        };
        assert_eq!(s.digest, crate::seal::SiteSeal::digest(&site).unwrap());
    }

    #[test]
    fn plan__a_site_branch_pages_already_serves_plans_no_pages_call() {
        let marker = crate::publish::Publish::site_marker(BOOK_DIR, FP);
        let mut forge = FakeForge::new(RemoteState::HasContent, Some(Fx::ours()))
            .with_site(RemoteState::HasContent, Some(marker));
        forge.pages = Some(Fx::pages("legacy", "gh-pages", true));
        let root = Fx::book_root("pages-served");
        let p = Fx::one_step_plan();
        let mut cfg = Fx::config(Some(REMOTE));
        Fx::with_site_branch(&mut cfg, "gh-pages");
        let dir = Fx::built("pages-served-repo", &p, &root, &cfg);
        let site = Fx::rendered("pages-served-render", BOOK_DIR, FP);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            &site,
            &Fx::seal_of(&site),
            &root,
        )
        .unwrap();
        let PushPlan::Ready { site: Some(s), .. } = got else {
            panic!("expected Ready with a site, got {got:?}");
        };
        assert_eq!(s.pages, None, "{s:?}");
    }

    #[test]
    fn site_push__is_not_called_when_the_gate_refuses() {
        // The assertion that matters: not that a refusal was printed, but that
        // somebody's hand-built `gh-pages` was never touched.
        let forge =
            FakeForge::new(RemoteState::Absent, None).with_site(RemoteState::HasContent, None);
        let root = Fx::book_root("refuse-site");
        let p = Fx::one_step_plan();
        let mut cfg = Fx::config(Some(REMOTE));
        Fx::with_site_branch(&mut cfg, "gh-pages");
        let dir = Fx::built("refuse-site-repo", &p, &root, &cfg);
        let site = Fx::rendered("refuse-site-render", "hello-playbook", FP);

        let got = PushPlan::plan_push(
            &forge,
            &cfg,
            FP,
            &p,
            &dir,
            &site,
            &Fx::seal_of(&site),
            &root,
        )
        .unwrap();
        assert!(matches!(got, PushPlan::Blocked { .. }), "{got:?}");
        assert!(
            !forge.mutated(),
            "the site was touched despite a refusal: {:?}",
            forge.calls()
        );
        assert!(
            !forge.calls().iter().any(|c| c == "pages"),
            "a refused site has nothing of its Pages read: {:?}",
            forge.calls()
        );
    }
}
