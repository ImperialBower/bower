//! The network, behind one door.
//!
//! Everything `bower push` does that reaches outside this machine goes through
//! [`Forge`]. The decisions — the safety gate, the preconditions, what gets
//! pushed — are made against the trait and tested against a fake, so only the
//! last inch is untested.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use crate::display::Shown;
use crate::schedule::{ForgePr, ForgePrState, MAIN};

/// What is at a remote before we touch it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RemoteState {
    /// No such repository. Nothing to destroy.
    Absent,
    /// The repository exists but holds nothing. Nothing to destroy.
    Empty,
    /// The repository holds commits. Whether they are ours is the whole
    /// question `push`'s gate answers.
    HasContent,
}

/// A release to create or refresh, with the files to hang off it.
///
/// A struct rather than five arguments because it crosses the [`Forge`]
/// boundary, and a boundary with five positional strings is one a caller gets
/// wrong exactly once, silently.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Release {
    /// The git tag the release hangs on — `v0.1.0`.
    pub tag: String,
    pub title: String,
    pub notes: String,
    /// Files to attach. Existing files of the same name are replaced.
    pub assets: Vec<std::path::PathBuf>,
}

/// One ref of an atomic push ([`Forge::push_refs`]): the commit `src` names
/// in the built repository, pushed to the remote ref `dst`, leased against
/// `lease` — or a plain push when `None`, for a ref the remote does not have.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefPush {
    pub src: String,
    pub dst: String,
    pub lease: Option<String>,
}

/// What a push moved.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PushOutcome {
    pub commits: usize,
    pub tags: usize,
}

#[derive(Debug)]
pub enum ForgeError {
    /// A required tool is not installed.
    MissingTool { tool: String, install: String },
    /// The remote could not be reached, or refused us.
    Unreachable { repo: String, reason: String },
    /// The command ran and failed.
    Failed { what: String, stderr: String },
    /// A repository's `.git/config` holds keys bower did not write, so git
    /// run there could start a program or reach another remote
    /// ([`ForgeCli::foreign_config`]).
    ForeignConfig {
        dir: std::path::PathBuf,
        keys: Vec<String>,
    },
}

impl fmt::Display for ForgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingTool { tool, install } => {
                write!(f, "`{tool}` is not installed; try: {install}")
            }
            Self::Unreachable { repo, reason } => {
                write!(f, "cannot reach {repo}: {reason}")
            }
            Self::Failed { what, stderr } => write!(f, "{what} failed: {stderr}"),
            Self::ForeignConfig { dir, keys } => {
                let keys: Vec<String> = keys.iter().map(|k| format!("`{}`", Shown(k))).collect();
                write!(
                    f,
                    "{}'s git config sets {}, which bower never writes; refusing to \
                     run git there, since it could start a program or push somewhere \
                     else. Rebuild the repository with `bower build`.",
                    Shown(&dir.display().to_string()),
                    keys.join(", ")
                )
            }
        }
    }
}

impl std::error::Error for ForgeError {}

/// A place a generated repository can be published to.
pub trait Forge {
    /// Whether `owner/name` exists, and whether it holds anything.
    ///
    /// # Errors
    ///
    /// If the remote cannot be reached. An unknown remote is never assumed
    /// absent: that assumption is how a guard becomes a hazard.
    fn probe(&self, repo: &str) -> Result<RemoteState, ForgeError>;

    /// The remote's `STEPS.md` at its default branch, if it has one.
    ///
    /// # Errors
    ///
    /// If the remote cannot be read. `Ok(None)` means the file is genuinely
    /// absent — a different thing entirely, and the gate treats it so.
    fn read_steps_md(&self, repo: &str) -> Result<Option<String>, ForgeError>;

    /// Create `owner/name`. Only ever called for a remote that does not exist.
    ///
    /// # Errors
    ///
    /// If creation fails or is not permitted.
    fn create(&self, repo: &str, description: &str) -> Result<(), ForgeError>;

    /// Whether `branch` exists on `owner/name`, and whether it holds anything.
    ///
    /// Distinct from [`Forge::probe`], which answers about the repository. A
    /// site branch can be absent on a repository full of code, and *absent* is
    /// safe to create while *present without a marker* must be refused —
    /// collapsing the two is how a guard stops guarding.
    ///
    /// # Errors
    ///
    /// If the remote cannot be reached. Never assume absence from silence.
    fn probe_branch(&self, repo: &str, branch: &str) -> Result<RemoteState, ForgeError>;

    /// The `.bower-site` marker on `branch`, if it has one.
    ///
    /// # Errors
    ///
    /// If the remote cannot be read. `Ok(None)` means the file is genuinely
    /// absent, which the gate treats very differently from a failure to look.
    fn read_site_marker(&self, repo: &str, branch: &str) -> Result<Option<String>, ForgeError>;

    /// Publish `dir`'s files as the entire content of `branch`.
    ///
    /// The rendered book is a plain folder, not a git repository, and has no
    /// history worth keeping — each publish replaces it wholesale, exactly as a
    /// replayed repo replaces its own. Implemented as a single orphan commit,
    /// so the site branch never accumulates a thousand commits of regenerated
    /// HTML that cost clone time and tell nobody anything.
    ///
    /// What is pushed is a staged copy of `dir`, and only if that copy's
    /// [`crate::seal::SiteSeal::digest`] is `sealed`, the digest the plan
    /// checked (EPIC-29 Phase 6): a file changed between the plan and the
    /// push is never published.
    ///
    /// # Errors
    ///
    /// If the directory cannot be staged, no longer matches `sealed`, or the
    /// push is rejected.
    fn push_tree(
        &self,
        dir: &Path,
        repo: &str,
        branch: &str,
        sealed: &str,
    ) -> Result<PushOutcome, ForgeError>;

    /// Every branch head on `owner/name`, as full ref → SHA. Empty for an
    /// empty repository. Read-only; `plan_push` calls it after the gate.
    ///
    /// # Errors
    ///
    /// If the remote cannot be read. An unread remote is never "no heads".
    fn remote_heads(&self, repo: &str) -> Result<BTreeMap<String, String>, ForgeError>;

    /// Every tag on `owner/name`, as full ref (`refs/tags/<name>`) → the
    /// commit it names: an annotated tag is peeled, so the SHA means the same
    /// thing it does in [`Forge::remote_heads`]. Read-only.
    ///
    /// # Errors
    ///
    /// If the remote cannot be read. An unread remote is never "no tags".
    fn remote_tags(&self, repo: &str) -> Result<BTreeMap<String, String>, ForgeError>;

    /// Every pull request against main, in any state (EPIC-09 Decision 22).
    /// Read-only; `plan_push` calls it after the gate.
    ///
    /// # Errors
    ///
    /// If the forge cannot be read.
    fn pull_requests(&self, repo: &str) -> Result<Vec<ForgePr>, ForgeError>;

    /// Push the commit `src` names in `dir` to the remote ref `dst`, leased
    /// against `lease`, or a plain push when `None`. Returns the SHA pushed,
    /// which the next push of the same ref leases against.
    ///
    /// # Errors
    ///
    /// If `src` does not resolve, or the push is refused — a lease trip
    /// included.
    fn push_ref(
        &self,
        dir: &Path,
        repo: &str,
        src: &str,
        dst: &str,
        lease: Option<&str>,
    ) -> Result<String, ForgeError>;

    /// Push every ref in `refs` in one `git push --atomic`, each leased
    /// against its own `lease` (a plain push when `None`): all of them go
    /// out, or none do. Returns the SHAs pushed, in `refs`' order.
    ///
    /// One push because an open PR survives a rebuild only when its branch
    /// and main move together (`docs/spikes/pr-remote`, Q2b); pushed apart,
    /// there is a moment when the PR's head is new history and its base old.
    ///
    /// # Errors
    ///
    /// If a `src` does not resolve, or the push is refused — a lease trip on
    /// any one ref included, in which case no ref moved.
    fn push_refs(
        &self,
        dir: &Path,
        repo: &str,
        refs: &[RefPush],
    ) -> Result<Vec<String>, ForgeError>;

    /// Push every tag, forced. Returns how many tags `dir` holds.
    ///
    /// # Errors
    ///
    /// If the push is refused.
    fn push_tags(&self, dir: &Path, repo: &str) -> Result<usize, ForgeError>;

    /// Make `branch` the repository's default (EPIC-09 Decision 26). Only
    /// ever scheduled for a remote that had no main.
    ///
    /// # Errors
    ///
    /// If the forge refuses.
    fn set_default_branch(&self, repo: &str, branch: &str) -> Result<(), ForgeError>;

    /// Open a PR from `branch` into main. Returns its number.
    ///
    /// # Errors
    ///
    /// If the forge refuses — for instance, a branch with no commits ahead.
    fn open_pull_request(
        &self,
        repo: &str,
        branch: &str,
        title: &str,
        body: &str,
    ) -> Result<u64, ForgeError>;

    /// Set an open PR's title and body.
    ///
    /// # Errors
    ///
    /// If the forge refuses.
    fn edit_pull_request(
        &self,
        repo: &str,
        number: u64,
        title: &str,
        body: &str,
    ) -> Result<(), ForgeError>;

    /// Create the release at `release.tag`, or refresh the one already there.
    ///
    /// Additive, unlike everything else on this trait: it hangs files off a tag
    /// and destroys no history. Refreshing replaces same-named assets, which is
    /// safe precisely because this project's artifacts are byte-reproducible —
    /// re-shipping an unchanged book uploads the same bytes.
    ///
    /// # Errors
    ///
    /// If the remote cannot be reached, or the upload is refused.
    fn publish_release(&self, repo: &str, release: &Release) -> Result<(), ForgeError>;

    /// Make `branch` the site GitHub actually serves, and ask for one build.
    ///
    /// Pushing a site branch is not publishing a site. Pages has to be told
    /// which branch to read, and it builds on a *push* to that branch — which
    /// has already happened by the time it is listening. Reports what it did so
    /// the caller can print it; a repository already serving something is left
    /// alone, which is a result and not a failure.
    ///
    /// # Errors
    ///
    /// If the remote cannot be reached, or the change is refused.
    fn enable_pages(&self, repo: &str, branch: &str) -> Result<PagesAction, ForgeError>;

    /// What `repo`'s Pages is set to, or `None` when it has none. Read-only:
    /// the plan asks it so the dry run can say what [`Forge::enable_pages`]
    /// will do, and so a site branch whose Pages never took is noticed.
    ///
    /// # Errors
    ///
    /// If the remote cannot be read. A repository with no Pages is `Ok(None)`.
    fn pages(&self, repo: &str) -> Result<Option<PagesState>, ForgeError>;
}

/// A [`Forge`] that talks to nothing, and remembers everything it was asked.
///
/// Public, not `#[cfg(test)]`: it is the controllability half of this boundary,
/// the same way `bower-testkit` is for the kernel. Integration tests need it as
/// much as unit tests do, and the assertion that matters most in this crate —
/// that `push` was never *called* — can only be made by something that counts
/// calls.
pub struct FakeForge {
    pub state: RemoteState,
    pub steps_md: Option<String>,
    /// The site branch's state, independent of the repository's.
    pub site_state: RemoteState,
    /// The site branch's `.bower-site`, if it has one.
    pub site_marker: Option<String>,
    /// When set, `probe` and `read_steps_md` fail with this reason. An
    /// unreachable remote must never be mistaken for an empty one.
    pub unreachable: Option<String>,
    /// What GitHub would say about this repository's Pages. `None` is a
    /// repository with no Pages at all.
    pub pages: Option<PagesState>,
    /// The remote's branch heads, as `remote_heads` reports them.
    pub heads: BTreeMap<String, String>,
    /// The remote's tags, as `remote_tags` reports them — already peeled.
    pub tags: BTreeMap<String, String>,
    /// The forge's PRs, as `pull_requests` reports them.
    pub prs: Vec<ForgePr>,
    /// When set, any call whose record starts with it fails — how a test
    /// makes one move of a schedule fail.
    pub fail_on: Option<String>,
    next_pr: std::cell::Cell<u64>,
    calls: std::cell::RefCell<Vec<String>>,
    releases: std::cell::RefCell<Vec<Release>>,
}

impl FakeForge {
    #[must_use]
    pub fn new(state: RemoteState, steps_md: Option<String>) -> Self {
        let heads = if state == RemoteState::HasContent {
            BTreeMap::from([(crate::replay::BRANCH.to_string(), "0".repeat(40))])
        } else {
            BTreeMap::new()
        };
        Self {
            state,
            steps_md,
            site_state: RemoteState::Absent,
            site_marker: None,
            unreachable: None,
            pages: None,
            heads,
            tags: BTreeMap::new(),
            prs: Vec::new(),
            fail_on: None,
            next_pr: std::cell::Cell::new(101),
            calls: std::cell::RefCell::new(Vec::new()),
            releases: std::cell::RefCell::new(Vec::new()),
        }
    }

    /// The same fake, with a site branch in the given state.
    #[must_use]
    pub fn with_site(mut self, site_state: RemoteState, site_marker: Option<String>) -> Self {
        self.site_state = site_state;
        self.site_marker = site_marker;
        self
    }

    #[must_use]
    pub fn unreachable(reason: &str) -> Self {
        let mut forge = Self::new(RemoteState::HasContent, None);
        forge.site_state = RemoteState::HasContent;
        forge.unreachable = Some(reason.to_string());
        forge
    }

    /// Every method called on this forge, in order.
    #[must_use]
    pub fn calls(&self) -> Vec<String> {
        self.calls.borrow().clone()
    }

    /// Every release this forge was asked to publish, in order.
    #[must_use]
    pub fn releases(&self) -> Vec<Release> {
        self.releases.borrow().clone()
    }

    /// Whether anything that changes the remote was called.
    ///
    /// A release counts. It creates nothing destructive, but a dry run that
    /// uploaded a PDF would still have reached out — and "nothing was sent" has
    /// to mean nothing.
    #[must_use]
    pub fn mutated(&self) -> bool {
        self.calls().iter().any(|c| {
            c.starts_with("push")
                || c.starts_with("create")
                || c.starts_with("release")
                || c.starts_with("set_default_branch")
                || c.starts_with("open_pr")
                || c.starts_with("edit_pr")
        })
    }

    fn record(&self, what: &str) {
        self.calls.borrow_mut().push(what.to_string());
    }

    /// Record `what`, then fail if `fail_on` names it.
    fn call(&self, what: &str) -> Result<(), ForgeError> {
        self.record(what);
        match &self.fail_on {
            Some(prefix) if what.starts_with(prefix.as_str()) => Err(ForgeError::Failed {
                what: what.to_string(),
                stderr: "refused by FakeForge".to_string(),
            }),
            _ => Ok(()),
        }
    }

    fn reachable(&self, repo: &str) -> Result<(), ForgeError> {
        match &self.unreachable {
            Some(reason) => Err(ForgeError::Unreachable {
                repo: repo.to_string(),
                reason: reason.clone(),
            }),
            None => Ok(()),
        }
    }
}

impl Forge for FakeForge {
    fn probe(&self, repo: &str) -> Result<RemoteState, ForgeError> {
        self.record("probe");
        self.reachable(repo)?;
        Ok(self.state)
    }

    fn read_steps_md(&self, repo: &str) -> Result<Option<String>, ForgeError> {
        self.record("read_steps_md");
        self.reachable(repo)?;
        Ok(self.steps_md.clone())
    }

    fn probe_branch(&self, repo: &str, _branch: &str) -> Result<RemoteState, ForgeError> {
        self.record("probe_branch");
        self.reachable(repo)?;
        Ok(self.site_state)
    }

    fn read_site_marker(&self, repo: &str, _branch: &str) -> Result<Option<String>, ForgeError> {
        self.record("read_site_marker");
        self.reachable(repo)?;
        Ok(self.site_marker.clone())
    }

    fn enable_pages(&self, repo: &str, branch: &str) -> Result<PagesAction, ForgeError> {
        self.record("enable_pages");
        self.reachable(repo)?;
        let action = ForgeCli::pages_action(self.pages.as_ref(), branch);
        if !matches!(action, PagesAction::LeaveAlone { .. }) {
            self.record("pages_mutated");
        }
        Ok(action)
    }

    fn pages(&self, repo: &str) -> Result<Option<PagesState>, ForgeError> {
        self.call("pages")?;
        self.reachable(repo)?;
        Ok(self.pages.clone())
    }

    fn create(&self, _repo: &str, _description: &str) -> Result<(), ForgeError> {
        self.record("create");
        Ok(())
    }

    fn push_tree(
        &self,
        _dir: &Path,
        _repo: &str,
        _branch: &str,
        _sealed: &str,
    ) -> Result<PushOutcome, ForgeError> {
        self.record("push_tree");
        Ok(PushOutcome {
            commits: 1,
            tags: 0,
        })
    }

    fn publish_release(&self, repo: &str, release: &Release) -> Result<(), ForgeError> {
        self.record("release");
        self.reachable(repo)?;
        self.releases.borrow_mut().push(release.clone());
        Ok(())
    }

    fn remote_heads(&self, repo: &str) -> Result<BTreeMap<String, String>, ForgeError> {
        self.call("remote_heads")?;
        self.reachable(repo)?;
        Ok(self.heads.clone())
    }

    fn remote_tags(&self, repo: &str) -> Result<BTreeMap<String, String>, ForgeError> {
        self.call("remote_tags")?;
        self.reachable(repo)?;
        Ok(self.tags.clone())
    }

    fn pull_requests(&self, repo: &str) -> Result<Vec<ForgePr>, ForgeError> {
        self.call("pull_requests")?;
        self.reachable(repo)?;
        Ok(self.prs.clone())
    }

    fn push_ref(
        &self,
        _dir: &Path,
        _repo: &str,
        src: &str,
        dst: &str,
        lease: Option<&str>,
    ) -> Result<String, ForgeError> {
        self.call(&format!(
            "push_ref {src} -> {dst} lease={}",
            lease.unwrap_or("-")
        ))?;
        Ok(format!("sha:{src}"))
    }

    fn push_refs(
        &self,
        _dir: &Path,
        _repo: &str,
        refs: &[RefPush],
    ) -> Result<Vec<String>, ForgeError> {
        let each: Vec<String> = refs
            .iter()
            .map(|r| {
                format!(
                    "{} -> {} lease={}",
                    r.src,
                    r.dst,
                    r.lease.as_deref().unwrap_or("-")
                )
            })
            .collect();
        self.call(&format!("push_refs {}", each.join("; ")))?;
        Ok(refs.iter().map(|r| format!("sha:{}", r.src)).collect())
    }

    fn push_tags(&self, _dir: &Path, _repo: &str) -> Result<usize, ForgeError> {
        self.call("push_tags")?;
        Ok(0)
    }

    fn set_default_branch(&self, _repo: &str, branch: &str) -> Result<(), ForgeError> {
        self.call(&format!("set_default_branch {branch}"))
    }

    fn open_pull_request(
        &self,
        _repo: &str,
        branch: &str,
        _title: &str,
        _body: &str,
    ) -> Result<u64, ForgeError> {
        self.call(&format!("open_pr {branch}"))?;
        let n = self.next_pr.get();
        self.next_pr.set(n + 1);
        Ok(n)
    }

    fn edit_pull_request(
        &self,
        _repo: &str,
        number: u64,
        _title: &str,
        _body: &str,
    ) -> Result<(), ForgeError> {
        self.call(&format!("edit_pr #{number}"))
    }
}

/// GitHub, reached through `git` and `gh`.
///
/// Shelling out rather than linking a network stack is deliberate. `git`'s
/// credential handling is battle-tested and already configured on every machine
/// that has a book to publish, and `gh` already holds a token. Reimplementing
/// either would mean *owning* authentication, and owning authentication badly
/// is how this command's risk gets worse rather than better.
///
/// The cost is two runtime dependencies on binaries rather than crates, checked
/// for before anything else runs. [`Forge`] is the seam that makes a native
/// implementation a later swap rather than a rewrite.
pub struct GitHubForge;

impl GitHubForge {
    /// `git ls-remote --tags` lists an annotated tag twice — its tag object
    /// against `refs/tags/<name>`, then the commit it points at against
    /// `refs/tags/<name>^{}` — and a lightweight tag once, already a commit.
    /// Keep one entry per tag, the commit winning. `<name>` sorts before
    /// `<name>^{}`, so the peeled line is always visited second.
    fn peel_tags(raw: BTreeMap<String, String>) -> BTreeMap<String, String> {
        let mut tags = BTreeMap::new();
        for (name, sha) in raw {
            match name.strip_suffix("^{}") {
                Some(tag) => {
                    tags.insert(tag.to_string(), sha);
                }
                None => {
                    tags.insert(name, sha);
                }
            }
        }
        tags
    }

    /// What GitHub currently believes about `repo`'s Pages, or `None` when
    /// there are none.
    ///
    /// A `404` is the answer "no Pages"; anything else is a refusal to answer
    /// and must not be read as absence — the same rule the repository probe
    /// follows, and for the same reason.
    fn pages_state(repo: &str) -> Result<Option<PagesState>, ForgeError> {
        let (ok, body, stderr) = ForgeCli::gh(&["api", &format!("repos/{repo}/pages")])?;
        if !ok {
            if ForgeCli::is_not_found(&stderr) {
                return Ok(None);
            }
            return Err(ForgeError::Failed {
                what: format!("gh api repos/{repo}/pages"),
                stderr: stderr.trim().to_string(),
            });
        }
        Ok(Some(ForgeCli::parse_pages_state(&body)))
    }

    /// Ask for one Pages build. See [`pages_build_args`] for why it is needed.
    fn request_pages_build(repo: &str) -> Result<(), ForgeError> {
        let args = ForgeCli::pages_build_args(repo);
        let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
        let (ok, _, stderr) = ForgeCli::gh(&borrowed)?;
        if ok {
            return Ok(());
        }
        Err(ForgeError::Failed {
            what: format!("gh api POST repos/{repo}/pages/builds"),
            stderr: stderr.trim().to_string(),
        })
    }

    /// Confirm `git` and `gh` are installed.
    ///
    /// # Errors
    ///
    /// [`ForgeError::MissingTool`] naming the install command.
    pub fn preflight() -> Result<Self, ForgeError> {
        for (tool, install) in [
            ("git", "xcode-select --install, or your package manager"),
            ("gh", "brew install gh — then `gh auth login`"),
        ] {
            let found = std::process::Command::new(tool)
                .arg("--version")
                .output()
                .is_ok_and(|o| o.status.success());
            if !found {
                return Err(ForgeError::MissingTool {
                    tool: tool.to_string(),
                    install: install.to_string(),
                });
            }
        }
        Ok(Self)
    }
}

impl Forge for GitHubForge {
    fn probe(&self, repo: &str) -> Result<RemoteState, ForgeError> {
        let (found, _, stderr) = ForgeCli::gh(&["api", &format!("repos/{repo}"), "--silent"])?;
        if !found && !ForgeCli::is_not_found(&stderr) {
            return Err(ForgeError::Unreachable {
                repo: repo.to_string(),
                reason: stderr.trim().to_string(),
            });
        }
        if !found {
            return Ok(RemoteState::Absent);
        }

        let (ok, _, stderr) = ForgeCli::gh(&[
            "api",
            &format!("repos/{repo}/commits?per_page=1"),
            "--silent",
        ])?;
        // 409 is GitHub's "the repository is empty" — an answer, not a failure.
        if !ok && !stderr.contains("409") && !ForgeCli::is_not_found(&stderr) {
            return Err(ForgeError::Unreachable {
                repo: repo.to_string(),
                reason: stderr.trim().to_string(),
            });
        }
        Ok(ForgeCli::state_from(true, ok))
    }

    fn read_steps_md(&self, repo: &str) -> Result<Option<String>, ForgeError> {
        let (ok, body, stderr) = ForgeCli::gh(&[
            "api",
            "-H",
            "Accept: application/vnd.github.raw",
            &format!("repos/{repo}/contents/STEPS.md"),
        ])?;
        if ok {
            return Ok(Some(body));
        }
        if ForgeCli::is_not_found(&stderr) {
            return Ok(None);
        }
        Err(ForgeError::Unreachable {
            repo: repo.to_string(),
            reason: stderr.trim().to_string(),
        })
    }

    fn probe_branch(&self, repo: &str, branch: &str) -> Result<RemoteState, ForgeError> {
        let (found, _, stderr) = ForgeCli::gh(&[
            "api",
            &format!("repos/{repo}/branches/{branch}"),
            "--silent",
        ])?;
        if !found && !ForgeCli::is_not_found(&stderr) {
            return Err(ForgeError::Unreachable {
                repo: format!("{repo}#{branch}"),
                reason: stderr.trim().to_string(),
            });
        }
        // A branch that exists always points at a commit, so there is no
        // "empty branch" to distinguish here.
        Ok(if found {
            RemoteState::HasContent
        } else {
            RemoteState::Absent
        })
    }

    fn read_site_marker(&self, repo: &str, branch: &str) -> Result<Option<String>, ForgeError> {
        let (ok, body, stderr) = ForgeCli::gh(&[
            "api",
            "-H",
            "Accept: application/vnd.github.raw",
            &format!("repos/{repo}/contents/.bower-site?ref={branch}"),
        ])?;
        if ok {
            return Ok(Some(body));
        }
        if ForgeCli::is_not_found(&stderr) {
            return Ok(None);
        }
        Err(ForgeError::Unreachable {
            repo: format!("{repo}#{branch}"),
            reason: stderr.trim().to_string(),
        })
    }

    fn enable_pages(&self, repo: &str, branch: &str) -> Result<PagesAction, ForgeError> {
        let action = ForgeCli::pages_action(Self::pages_state(repo)?.as_ref(), branch);
        let create = match &action {
            // Somebody's live site. Read-only from here.
            PagesAction::LeaveAlone { .. } => return Ok(action),
            PagesAction::BuildOnly => {
                Self::request_pages_build(repo)?;
                return Ok(action);
            }
            PagesAction::Create => true,
            PagesAction::Repoint => false,
        };

        let args = ForgeCli::pages_source_args(repo, branch, create);
        let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
        let (ok, _, stderr) = ForgeCli::gh(&borrowed)?;
        if !ok {
            return Err(ForgeError::Failed {
                what: format!(
                    "gh api {} repos/{repo}/pages",
                    if create { "POST" } else { "PUT" }
                ),
                stderr: stderr.trim().to_string(),
            });
        }
        Self::request_pages_build(repo)?;
        Ok(action)
    }

    fn pages(&self, repo: &str) -> Result<Option<PagesState>, ForgeError> {
        Self::pages_state(repo)
    }

    fn create(&self, repo: &str, description: &str) -> Result<(), ForgeError> {
        let (ok, _, stderr) =
            ForgeCli::gh(&["repo", "create", repo, "--public", "-d", description])?;
        if ok {
            Ok(())
        } else {
            Err(ForgeError::Failed {
                what: format!("gh repo create {repo}"),
                stderr: stderr.trim().to_string(),
            })
        }
    }

    fn push_tree(
        &self,
        dir: &Path,
        repo: &str,
        branch: &str,
        sealed: &str,
    ) -> Result<PushOutcome, ForgeError> {
        let fail = |what: &str, stderr: String| ForgeError::Failed {
            what: what.to_string(),
            stderr,
        };

        // Staged in a scratch copy so no `.git` is ever left inside the book's
        // own rendered output.
        let staged = ForgeCli::stage_site(dir, &std::env::temp_dir(), sealed)
            .map_err(|e| fail("staging the site", e.to_string()))?;
        let staging = staged.path().to_path_buf();

        ForgeCli::commit_site(&staging, &[])?;

        // Force, without a lease: an orphan commit shares no history with what
        // is there, so a lease could only ever say no. The gate has already
        // established that this branch is ours.
        let (ok, _, stderr) = ForgeCli::git_in(
            &staging,
            &ForgeCli::site_push_args(&ForgeCli::remote_url(repo), branch),
        )?;
        if !ok {
            return Err(fail("git push --force (site)", stderr));
        }

        let files = ForgeCli::count_files(&staging);
        Ok(PushOutcome {
            commits: 1,
            tags: files,
        })
    }

    fn publish_release(&self, repo: &str, release: &Release) -> Result<(), ForgeError> {
        let paths: Vec<String> = release
            .assets
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();

        // `gh release create` fails outright on an existing tag, so which
        // command to run is a question that has to be asked first.
        let (found, _, stderr) = ForgeCli::gh(&["release", "view", &release.tag, "--repo", repo])?;
        if !found && !ForgeCli::release_absent(&stderr) {
            return Err(ForgeError::Unreachable {
                repo: repo.to_string(),
                reason: stderr.trim().to_string(),
            });
        }

        let mut args: Vec<&str> = if found {
            // `--clobber` is what makes a re-ship idempotent rather than a
            // duplicate-filename error.
            vec![
                "release",
                "upload",
                &release.tag,
                "--repo",
                repo,
                "--clobber",
            ]
        } else {
            vec![
                "release",
                "create",
                &release.tag,
                "--repo",
                repo,
                "--title",
                &release.title,
                "--notes",
                &release.notes,
            ]
        };
        args.extend(paths.iter().map(String::as_str));

        let (ok, _, stderr) = ForgeCli::gh(&args)?;
        if !ok {
            return Err(ForgeError::Failed {
                what: format!("gh release {}", if found { "upload" } else { "create" }),
                stderr: stderr.trim().to_string(),
            });
        }
        Ok(())
    }

    fn remote_heads(&self, repo: &str) -> Result<BTreeMap<String, String>, ForgeError> {
        let out = std::process::Command::new("git")
            .args(["ls-remote", "--heads", &ForgeCli::remote_url(repo)])
            .output()
            .map_err(|e| ForgeError::Failed {
                what: "git ls-remote --heads".to_string(),
                stderr: e.to_string(),
            })?;
        if !out.status.success() {
            return Err(ForgeError::Unreachable {
                repo: repo.to_string(),
                reason: String::from_utf8_lossy(&out.stderr).trim().to_string(),
            });
        }
        Ok(ForgeCli::parse_ls_remote(&String::from_utf8_lossy(
            &out.stdout,
        )))
    }

    fn remote_tags(&self, repo: &str) -> Result<BTreeMap<String, String>, ForgeError> {
        let out = std::process::Command::new("git")
            .args(["ls-remote", "--tags", &ForgeCli::remote_url(repo)])
            .output()
            .map_err(|e| ForgeError::Failed {
                what: "git ls-remote --tags".to_string(),
                stderr: e.to_string(),
            })?;
        if !out.status.success() {
            return Err(ForgeError::Unreachable {
                repo: repo.to_string(),
                reason: String::from_utf8_lossy(&out.stderr).trim().to_string(),
            });
        }
        Ok(Self::peel_tags(ForgeCli::parse_ls_remote(
            &String::from_utf8_lossy(&out.stdout),
        )))
    }

    fn pull_requests(&self, repo: &str) -> Result<Vec<ForgePr>, ForgeError> {
        let args = ForgeCli::pr_list_args(repo);
        let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
        let (ok, body, stderr) = ForgeCli::gh(&borrowed)?;
        if !ok {
            return Err(ForgeError::Unreachable {
                repo: repo.to_string(),
                reason: stderr.trim().to_string(),
            });
        }
        Ok(ForgeCli::parse_pr_list(&body))
    }

    fn push_ref(
        &self,
        dir: &Path,
        repo: &str,
        src: &str,
        dst: &str,
        lease: Option<&str>,
    ) -> Result<String, ForgeError> {
        // Resolve first: the refspec carries a SHA, and the SHA is what the
        // next push of `dst` leases against.
        let (ok, stdout, stderr) =
            ForgeCli::git_in(dir, &["rev-parse".into(), format!("{src}^{{commit}}")])?;
        if !ok {
            return Err(ForgeError::Failed {
                what: format!("git rev-parse {src}"),
                stderr: stderr.trim().to_string(),
            });
        }
        let sha = stdout.trim().to_string();
        let args = ForgeCli::push_ref_args(&ForgeCli::remote_url(repo), &sha, dst, lease);
        let (ok, _, stderr) = ForgeCli::git_in(dir, &args)?;
        if !ok {
            return Err(ForgeError::Failed {
                what: format!("git push {src} → {dst}"),
                stderr: stderr.trim().to_string(),
            });
        }
        Ok(sha)
    }

    fn push_refs(
        &self,
        dir: &Path,
        repo: &str,
        refs: &[RefPush],
    ) -> Result<Vec<String>, ForgeError> {
        // Resolve every src first, as `push_ref` does: the refspecs carry
        // SHAs, and each SHA is what the next push of its ref leases against.
        let mut shas = Vec::with_capacity(refs.len());
        for r in refs {
            let (ok, stdout, stderr) =
                ForgeCli::git_in(dir, &["rev-parse".into(), format!("{}^{{commit}}", r.src)])?;
            if !ok {
                return Err(ForgeError::Failed {
                    what: format!("git rev-parse {}", r.src),
                    stderr: stderr.trim().to_string(),
                });
            }
            shas.push(stdout.trim().to_string());
        }
        let spec: Vec<(&str, &str, Option<&str>)> = refs
            .iter()
            .zip(&shas)
            .map(|(r, sha)| (sha.as_str(), r.dst.as_str(), r.lease.as_deref()))
            .collect();
        let args = ForgeCli::push_refs_args(&ForgeCli::remote_url(repo), &spec);
        let (ok, _, stderr) = ForgeCli::git_in(dir, &args)?;
        if !ok {
            let names: Vec<String> = refs
                .iter()
                .map(|r| format!("{} → {}", r.src, r.dst))
                .collect();
            return Err(ForgeError::Failed {
                what: format!("git push --atomic {}", names.join(", ")),
                stderr: stderr.trim().to_string(),
            });
        }
        Ok(shas)
    }

    fn push_tags(&self, dir: &Path, repo: &str) -> Result<usize, ForgeError> {
        // Plainly forced: a replay recreates every tag with the same name and
        // a new SHA, and the gate has already said this remote is ours.
        let args: Vec<String> = vec![
            "push".into(),
            "--force".into(),
            ForgeCli::remote_url(repo),
            "--tags".into(),
        ];
        let (ok, _, stderr) = ForgeCli::git_in(dir, &args)?;
        if !ok {
            return Err(ForgeError::Failed {
                what: "git push --force --tags".to_string(),
                stderr: stderr.trim().to_string(),
            });
        }
        Ok(ForgeCli::count(dir, &["tag", "--list"]))
    }

    fn set_default_branch(&self, repo: &str, branch: &str) -> Result<(), ForgeError> {
        let args = ForgeCli::default_branch_args(repo, branch);
        let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
        let (ok, _, stderr) = ForgeCli::gh(&borrowed)?;
        if ok {
            Ok(())
        } else {
            Err(ForgeError::Failed {
                what: format!("gh api -X PATCH repos/{repo} default_branch={branch}"),
                stderr: stderr.trim().to_string(),
            })
        }
    }

    fn open_pull_request(
        &self,
        repo: &str,
        branch: &str,
        title: &str,
        body: &str,
    ) -> Result<u64, ForgeError> {
        // `--flag=value`, so a body that starts with `---` (Decision 23's
        // footer, when the book gives no description) is never read as a flag.
        let (title, body) = (format!("--title={title}"), format!("--body={body}"));
        let (ok, stdout, stderr) = ForgeCli::gh(&[
            "pr", "create", "-R", repo, "--base", MAIN, "--head", branch, &title, &body,
        ])?;
        if !ok {
            return Err(ForgeError::Failed {
                what: format!("gh pr create --head {branch}"),
                stderr: stderr.trim().to_string(),
            });
        }
        ForgeCli::pr_number_from_url(&stdout).ok_or_else(|| ForgeError::Failed {
            what: format!("gh pr create --head {branch}"),
            stderr: format!("no PR number in `{}`", stdout.trim()),
        })
    }

    fn edit_pull_request(
        &self,
        repo: &str,
        number: u64,
        title: &str,
        body: &str,
    ) -> Result<(), ForgeError> {
        let n = number.to_string();
        let (title, body) = (format!("--title={title}"), format!("--body={body}"));
        let (ok, _, stderr) = ForgeCli::gh(&["pr", "edit", &n, "-R", repo, &title, &body])?;
        if ok {
            Ok(())
        } else {
            Err(ForgeError::Failed {
                what: format!("gh pr edit #{number}"),
                stderr: stderr.trim().to_string(),
            })
        }
    }
}

/// What GitHub currently believes about a repository's Pages.
///
/// Only the three fields a decision turns on. `ever_built` is the important
/// one: it separates "configured" from "serving", and a repository can sit in
/// the first state forever without anybody noticing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PagesState {
    /// `build_type`: `legacy` deploys from a branch, `workflow` waits for an
    /// Actions workflow.
    pub build_type: String,
    /// `source.branch`, when there is one.
    pub branch: Option<String>,
    /// Whether Pages has ever produced a build. `status: null` and an empty
    /// build list both mean no.
    pub ever_built: bool,
}

/// What to do about a repository's Pages before calling a site published.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PagesAction {
    /// Pages is not set up at all. Create it, pointing at the site branch.
    Create,
    /// Pages exists but has never served a page, so nothing can break by
    /// repointing it at the branch Bower just pushed.
    Repoint,
    /// Already pointed here. It only needs the build that the push could not
    /// trigger.
    BuildOnly,
    /// Somebody is serving something else from this repository. Change
    /// nothing, and say so.
    LeaveAlone { serving: String },
}

/// The `jq` program `gh pr list` runs: one tab-separated line per PR —
/// number, state, head branch, head SHA, and the `bower-pr:` digest or `-`.
/// A filter rather than JSON, because the base binary parses no JSON.
///
/// PRs from forks are filtered out (`isCrossRepository`). `--base main` lists
/// them too, and they are matched by head branch name alone: a reader's fork
/// PR from a branch named like the book's would otherwise be edited as if
/// Bower had opened it, or — once closed — block the book's own PR forever.
/// Bower only ever acts on PRs from branches of the repository itself.
pub const PR_LIST_JQ: &str = r#".[] | select(.isCrossRepository | not) | [(.number|tostring), .state, .headRefName, .headRefOid, ((.body // "") | (capture("bower-pr: (?<d>[0-9a-f]+)").d // "-"))] | join("\t")"#;

/// The `git` and `gh` command lines a forge runs, and the parsers for what
/// they print.
pub struct ForgeCli;

impl ForgeCli {
    /// The HTTPS remote for `owner/name`.
    ///
    /// Pure so it can be tested; the network cannot.
    #[must_use]
    pub fn remote_url(repo: &str) -> String {
        format!("https://github.com/{repo}.git")
    }

    /// Turn two API answers into a state.
    ///
    /// `repo_found` is whether `repos/{repo}` returned successfully; `has_commits`
    /// whether `repos/{repo}/commits` did. GitHub answers `409 Git Repository is
    /// empty` for the second on a repository with no commits, which is a different
    /// thing from a repository that is not there.
    #[must_use]
    pub fn state_from(repo_found: bool, has_commits: bool) -> RemoteState {
        match (repo_found, has_commits) {
            (false, _) => RemoteState::Absent,
            (true, false) => RemoteState::Empty,
            (true, true) => RemoteState::HasContent,
        }
    }

    fn gh(args: &[&str]) -> Result<(bool, String, String), ForgeError> {
        let out = std::process::Command::new("gh")
            .args(args)
            .output()
            .map_err(|e| ForgeError::Failed {
                what: format!("gh {}", args.join(" ")),
                stderr: e.to_string(),
            })?;
        Ok((
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        ))
    }

    /// Distinguish "this is not there" from "we could not look".
    ///
    /// A `404` is an answer. Anything else — a `401`, a `403`, a network failure —
    /// is a refusal to answer, and must never be reported as absence.
    fn is_not_found(stderr: &str) -> bool {
        stderr.contains("404") || stderr.contains("Not Found")
    }

    /// Whether `gh release view` failed because there is no such release.
    ///
    /// The same distinction this module draws for repositories, and drawn for
    /// the same reason: "no release yet" means create one, while "we could not
    /// look" must never be mistaken for it and quietly create a second.
    #[must_use]
    pub fn release_absent(stderr: &str) -> bool {
        let lower = stderr.to_ascii_lowercase();
        lower.contains("release not found") || lower.contains("no release found")
    }

    /// Copy the rendered site `from` into a fresh staging directory under `under`.
    ///
    /// The directory gets a random name and is created, mode `0700` on Unix, in
    /// one step that fails if the path exists. A predictable name in a shared
    /// `/tmp` let another local user create it first, then read or add to what
    /// is force-pushed to a public Pages branch. Dropping the returned
    /// `Scratch` removes it, so an error on any path cleans up too.
    ///
    /// The copy is refused unless its digest is `sealed` (EPIC-29 Phase 6,
    /// Aikido 1156678481). The copy is what is pushed, and nobody else can
    /// write to it, so this is the last point at which a change is caught.
    fn stage_site(
        from: &Path,
        under: &Path,
        sealed: &str,
    ) -> std::io::Result<crate::scratch::Scratch> {
        let staged = crate::scratch::Scratch::new_in("bower-site-", under)?;
        Self::copy_tree(from, staged.path())?;
        if crate::seal::SiteSeal::digest(staged.path())? != sealed {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!(
                    "{} changed after it was checked; nothing was pushed",
                    from.display()
                ),
            ));
        }
        Ok(staged)
    }

    /// Commit everything in `staging` as the site's one orphan commit.
    ///
    /// The operator's own git config does not apply: a global ignore file
    /// would drop part of the site without a word, and commit signing or a
    /// global hook would stop the commit. Pointing the global and system
    /// config at `/dev/null` is not enough for `$XDG_CONFIG_HOME/git/ignore`
    /// and `attributes`, which git reads by default. So `add` is forced, which
    /// also covers a `.gitignore` in the site, and `core.attributesFile` is
    /// set. The push is separate and keeps the operator's config, for its
    /// credential helper.
    ///
    /// `env` is set on each git command first, so nothing in it can undo this.
    fn commit_site(staging: &Path, env: &[(&str, &Path)]) -> Result<(), ForgeError> {
        // The staging branch's own name never leaves this directory: the push
        // names the remote branch in its refspec (`site_push_args`).
        let steps: [&[&str]; 3] = [
            &["init", "-q", "-b", "site"],
            &["-c", "core.attributesFile=/dev/null", "add", "-A", "-f"],
            // The same fixed identity every generated commit uses, so a site
            // commit is not stamped with whoever happened to run the command.
            &[
                "-c",
                "user.name=bower",
                "-c",
                "user.email=bower@invalid",
                "commit",
                "-q",
                "-m",
                "docs: rendered book",
            ],
        ];
        for args in steps {
            let fail = |stderr: String| ForgeError::Failed {
                what: format!("git {}", args.join(" ")),
                stderr,
            };
            let out = std::process::Command::new("git")
                .arg("-C")
                .arg(staging)
                .args(args)
                .envs(env.iter().copied())
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_CONFIG_SYSTEM", "/dev/null")
                .output()
                .map_err(|e| fail(e.to_string()))?;
            if !out.status.success() {
                return Err(fail(String::from_utf8_lossy(&out.stderr).into_owned()));
            }
        }
        Ok(())
    }

    /// Recursively copy `from` into `to`, skipping any `.git` already present.
    ///
    /// Symbolic links are refused, not followed. This tree is pushed to a public
    /// Pages branch, so a link in the rendered output pointing at `~/.ssh` or `/`
    /// would otherwise publish whatever it points at (and a link cycle would
    /// recurse forever). `DirEntry::file_type` does not follow links, unlike
    /// `Path::is_dir` and `fs::copy`.
    fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            let name = entry.file_name();
            if name == ".git" {
                continue;
            }
            let path = entry.path();
            let kind = entry.file_type()?;
            // `name` is one directory entry's own name: never empty, `.`, `..`,
            // or containing a separator, so `to.join(name)` stays inside `to`.
            let target = to.join(&name);
            if kind.is_symlink() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    format!("refusing to publish symbolic link {}", path.display()),
                ));
            } else if kind.is_dir() {
                Self::copy_tree(&path, &target)?;
            } else if kind.is_file() {
                std::fs::copy(&path, &target)?;
            }
            // Sockets, FIFOs and devices are skipped: nothing to publish.
        }
        Ok(())
    }

    fn count_files(dir: &Path) -> usize {
        let mut n = 0;
        let mut stack = vec![dir.to_path_buf()];
        while let Some(d) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&d) else {
                continue;
            };
            for e in entries.flatten() {
                let p = e.path();
                if p.file_name().is_some_and(|f| f == ".git") {
                    continue;
                }
                if p.is_dir() {
                    stack.push(p);
                } else {
                    n += 1;
                }
            }
        }
        n
    }

    /// Decide what a site push should do about Pages.
    ///
    /// The rule is "never take a served site away from its owner". A repository
    /// with no Pages, or with Pages that has never built, is nobody's yet —
    /// GitHub hands out a `build_type: "workflow"` default that waits on an
    /// Actions workflow this project never writes, so a book pushed to a fresh
    /// repository would 404 forever unless something repoints it. A repository
    /// that is genuinely serving pages is left alone, whatever it is serving.
    #[must_use]
    pub fn pages_action(current: Option<&PagesState>, want_branch: &str) -> PagesAction {
        match current {
            None => PagesAction::Create,
            Some(s) if !s.ever_built => PagesAction::Repoint,
            Some(s) if s.build_type == "legacy" && s.branch.as_deref() == Some(want_branch) => {
                PagesAction::BuildOnly
            }
            Some(s) => PagesAction::LeaveAlone {
                serving: match (&s.branch, s.build_type.as_str()) {
                    (_, "workflow") => "a GitHub Actions workflow".to_string(),
                    (Some(b), _) => format!("branch `{b}`"),
                    (None, t) => format!("`{t}`"),
                },
            },
        }
    }

    /// The value of a top-level JSON string field, or `None` for `null`/absent.
    ///
    /// Three fields out of a twelve-field object do not justify pulling
    /// `serde_json` into the base binary, where it is an optional dependency of
    /// the preprocessor and nothing else.
    fn json_str<'a>(body: &'a str, key: &str) -> Option<&'a str> {
        let after = body.split(&format!("\"{key}\":")).nth(1)?.trim_start();
        let rest = after.strip_prefix('"')?;
        rest.split('"').next()
    }

    /// Read a `GET /repos/{repo}/pages` body into the three fields a decision needs.
    ///
    /// `source.branch` is read after the `"source"` key so a `branch` field
    /// somewhere else in the object could never be mistaken for it.
    #[must_use]
    pub fn parse_pages_state(body: &str) -> PagesState {
        let source = body.split("\"source\":").nth(1).unwrap_or("");
        PagesState {
            build_type: Self::json_str(body, "build_type")
                .unwrap_or_default()
                .to_string(),
            branch: Self::json_str(source, "branch").map(str::to_string),
            // `"status": null` is the state that matters: configured, never served.
            ever_built: Self::json_str(body, "status").is_some(),
        }
    }

    /// The `gh` arguments that point `repo`'s Pages at `branch`.
    ///
    /// `build_type=legacy` is "deploy from a branch". The default on a repository
    /// nobody has configured is `workflow`, which waits for an Actions workflow
    /// this project never writes and reads the wrong branch regardless.
    ///
    /// `create` chooses the verb: Pages that does not exist is `POST`ed into being,
    /// Pages that does is `PUT` over. The payload is identical either way.
    #[must_use]
    pub fn pages_source_args(repo: &str, branch: &str, create: bool) -> Vec<String> {
        vec![
            "api".into(),
            "-X".into(),
            if create { "POST".into() } else { "PUT".into() },
            format!("repos/{repo}/pages"),
            "-f".into(),
            "build_type=legacy".into(),
            "-f".into(),
            format!("source[branch]={branch}"),
            "-f".into(),
            "source[path]=/".into(),
        ]
    }

    /// The `gh` arguments that ask for one Pages build.
    ///
    /// Pages builds on a *push* to its source branch, and Bower pushes the branch
    /// before it can configure Pages — so the push that would have triggered the
    /// first build has already happened by the time Pages is listening. Without
    /// this the settings read correctly, the build list is empty, and the URL 404s
    /// indefinitely. Later pushes need no such help.
    #[must_use]
    pub fn pages_build_args(repo: &str) -> Vec<String> {
        vec![
            "api".into(),
            "-X".into(),
            "POST".into(),
            format!("repos/{repo}/pages/builds"),
        ]
    }

    /// The arguments that push commit `src` to the remote ref `dst`, leased
    /// against `lease` — what the remote held when Bower last looked, or the
    /// commit Bower itself pushed there a moment ago (EPIC-09 Decision 21).
    ///
    /// `src` is a SHA, resolved in the built repository before the push, so a
    /// tag name can never be misread as a branch. A ref that is not there yet
    /// needs no force and has nothing to protect.
    #[must_use]
    pub fn push_ref_args(url: &str, src: &str, dst: &str, lease: Option<&str>) -> Vec<String> {
        Self::push_args(url, &[(src, dst, lease)], false)
    }

    /// The arguments that force the staged site commit onto the remote `branch`.
    ///
    /// The branch is named only inside an explicit `HEAD:refs/heads/<branch>`
    /// refspec, never as a bare argument: git reads a bare `--mirror` there as the
    /// option, and a mirror push deletes every remote ref the staging repository
    /// does not have — every branch and tag the book published. `plan_push`
    /// refuses such a name before any forge call; this is the guard behind it.
    #[must_use]
    pub fn site_push_args(url: &str, branch: &str) -> Vec<String> {
        vec![
            "push".into(),
            "--force".into(),
            url.into(),
            format!("HEAD:refs/heads/{branch}"),
        ]
    }

    /// The arguments that push every `(sha, dst, lease)` in one atomic push
    /// ([`Forge::push_refs`]): `--atomic`, one `--force-with-lease=<dst>:<lease>`
    /// per ref that has a lease, in ref order, the URL, then one `<sha>:<dst>`
    /// refspec per ref. As in [`ForgeCli::push_ref_args`], a ref with no lease is one the
    /// remote does not have: no force, and no lease flag.
    #[must_use]
    pub fn push_refs_args(url: &str, refs: &[(&str, &str, Option<&str>)]) -> Vec<String> {
        Self::push_args(url, refs, true)
    }

    /// [`push_ref_args`] and [`push_refs_args`]: one shape, with or without
    /// `--atomic`.
    fn push_args(url: &str, refs: &[(&str, &str, Option<&str>)], atomic: bool) -> Vec<String> {
        let mut args = vec!["push".to_string()];
        if atomic {
            args.push("--atomic".into());
        }
        args.extend(
            refs.iter().filter_map(|(_, dst, lease)| {
                lease.map(|l| format!("--force-with-lease={dst}:{l}"))
            }),
        );
        args.push(url.to_string());
        args.extend(refs.iter().map(|(sha, dst, _)| format!("{sha}:{dst}")));
        args
    }

    /// `git ls-remote --heads` output, as full ref → SHA. An empty repository
    /// prints nothing, which is an empty map.
    #[must_use]
    pub fn parse_ls_remote(text: &str) -> BTreeMap<String, String> {
        text.lines()
            .filter_map(|l| {
                let (sha, name) = l.split_once('\t')?;
                Some((name.trim().to_string(), sha.trim().to_string()))
            })
            .collect()
    }

    /// The `gh` arguments that list every PR against main, in any state.
    #[must_use]
    pub fn pr_list_args(repo: &str) -> Vec<String> {
        [
            "pr",
            "list",
            "-R",
            repo,
            "--base",
            MAIN,
            "--state",
            "all",
            "--limit",
            "1000",
            "--json",
            "number,state,headRefName,headRefOid,body,isCrossRepository",
            "--jq",
            PR_LIST_JQ,
        ]
        .iter()
        .map(ToString::to_string)
        .collect()
    }

    /// Read [`PR_LIST_JQ`]'s lines. A line that does not have its shape is
    /// skipped rather than guessed at.
    #[must_use]
    pub fn parse_pr_list(text: &str) -> Vec<ForgePr> {
        text.lines()
            .filter_map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                let [number, state, branch, head, digest] = f.as_slice() else {
                    return None;
                };
                let state = match *state {
                    "OPEN" => ForgePrState::Open,
                    "MERGED" => ForgePrState::Merged,
                    "CLOSED" => ForgePrState::Closed,
                    _ => return None,
                };
                Some(ForgePr {
                    number: number.parse().ok()?,
                    branch: (*branch).to_string(),
                    state,
                    head: (*head).to_string(),
                    digest: (*digest != "-").then(|| (*digest).to_string()),
                })
            })
            .collect()
    }

    /// The PR number at the end of the URL `gh pr create` prints.
    #[must_use]
    pub fn pr_number_from_url(url: &str) -> Option<u64> {
        let url = url.trim();
        let (rest, number) = url.rsplit_once('/')?;
        rest.ends_with("/pull").then(|| number.parse().ok())?
    }

    /// The `gh` arguments that make `branch` the repository's default
    /// (EPIC-09 Decision 26).
    #[must_use]
    pub fn default_branch_args(repo: &str, branch: &str) -> Vec<String> {
        vec![
            "api".into(),
            "-X".into(),
            "PATCH".into(),
            format!("repos/{repo}"),
            "-f".into(),
            format!("default_branch={branch}"),
        ]
    }

    /// `args`, made safe to run in an output repository: a `push` runs with
    /// no hooks (`-c core.hooksPath=/dev/null` and `--no-verify`), whatever the
    /// repository's own `.git/hooks` or `core.hooksPath` say (EPIC-29 Phase 3).
    /// Anything else is unchanged.
    ///
    /// Not `GIT_CONFIG_NOSYSTEM`: the operator's credential helper lives in
    /// their global config. The rest of the output repository is safe because
    /// `bower build` initializes it fresh on every replay.
    #[must_use]
    pub fn isolated(args: &[String]) -> Vec<String> {
        match args.split_first() {
            Some((verb, rest)) if verb == "push" => {
                let mut out: Vec<String> =
                    ["-c", "core.hooksPath=/dev/null", "push", "--no-verify"]
                        .map(String::from)
                        .to_vec();
                out.extend(rest.iter().cloned());
                out
            }
            _ => args.to_vec(),
        }
    }

    /// The keys `git init` and `gix::init` write into a new repository's
    /// `.git/config`, lowercased as `git config --list` prints them. The two
    /// `extensions` follow the operator's own `init.default*` settings.
    pub const INIT_KEYS: &[&str] = &[
        "core.repositoryformatversion",
        "core.filemode",
        "core.bare",
        "core.logallrefupdates",
        "core.ignorecase",
        "core.precomposeunicode",
        "core.symlinks",
        "extensions.objectformat",
        "extensions.refstorage",
    ];

    /// The keys in `listing`, the output of `git config --local --no-includes
    /// --list -z`, that are not on [`Self::INIT_KEYS`], as git printed them
    /// (EPIC-29, Aikido 1156678535).
    ///
    /// Turning hooks off was not enough: a repository's own config can name a
    /// program git runs (`core.sshCommand`, `credential.helper`,
    /// `core.fsmonitor`), send a push elsewhere (`url.*.insteadOf`), or pull
    /// in another file (`include.path`). There is no switch for the
    /// repository's config the way there is for global and system config, so
    /// a repository bower did not leave as `init` made it is refused. The
    /// operator's own global and system config still apply.
    #[must_use]
    pub fn foreign_config(listing: &str) -> Vec<String> {
        listing
            .split('\0')
            .filter_map(|entry| entry.split('\n').next())
            .filter(|key| !key.is_empty())
            .filter(|key| !Self::INIT_KEYS.contains(&key.to_ascii_lowercase().as_str()))
            .map(String::from)
            .collect()
    }

    /// Refuse `dir` if its `.git/config` holds a key [`Self::foreign_config`]
    /// names. Reading the config runs nothing it names.
    fn check_config(dir: &Path) -> Result<(), ForgeError> {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(["config", "--local", "--no-includes", "--list", "-z"])
            .output()
            .map_err(|e| ForgeError::Failed {
                what: "git config --list".to_string(),
                stderr: e.to_string(),
            })?;
        if !out.status.success() {
            return Err(ForgeError::Failed {
                what: "git config --list".to_string(),
                stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
            });
        }
        let keys = Self::foreign_config(&String::from_utf8_lossy(&out.stdout));
        if keys.is_empty() {
            Ok(())
        } else {
            Err(ForgeError::ForeignConfig {
                dir: dir.to_path_buf(),
                keys,
            })
        }
    }

    /// Run `git -C dir args…`, [isolated](Self::isolated), in a repository
    /// whose config [passes](Self::check_config): success, stdout, stderr.
    fn git_in(dir: &Path, args: &[String]) -> Result<(bool, String, String), ForgeError> {
        Self::check_config(dir)?;
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(Self::isolated(args))
            .output()
            .map_err(|e| ForgeError::Failed {
                what: format!("git {}", args.join(" ")),
                stderr: e.to_string(),
            })?;
        Ok((
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        ))
    }

    /// Best-effort count for the report. A wrong count is cosmetic; refusing to
    /// report a successful push because counting failed would not be.
    fn count(dir: &Path, args: &[&str]) -> usize {
        std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map_or(0, |o| {
                let text = String::from_utf8_lossy(&o.stdout);
                let trimmed = text.trim();
                trimmed
                    .parse::<usize>()
                    .unwrap_or_else(|_| trimmed.lines().count())
            })
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod forge_tests {
    use super::*;

    struct Fx;

    impl Fx {
        fn pages(build_type: &str, branch: Option<&str>, ever_built: bool) -> PagesState {
            PagesState {
                build_type: build_type.to_string(),
                branch: branch.map(str::to_string),
                ever_built,
            }
        }

        /// `git -C dir args…`, with an identity of its own: CI has none.
        fn git(dir: &Path, args: &[&str]) {
            let ok = std::process::Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(["-c", "user.name=T", "-c", "user.email=t@example.invalid"])
                .args(args)
                .status()
                .unwrap()
                .success();
            assert!(ok, "git {args:?}");
        }

        /// An output repository with one commit and a `pre-push` hook that
        /// leaves `sentinel` behind, and an empty bare remote beside it.
        fn hooked_repo(case: &str) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
            let root = std::env::temp_dir()
                .join(format!("bower-forge-hook-{case}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            let (repo, bare) = (root.join("repo"), root.join("remote.git"));
            let sentinel = root.join("sentinel");
            std::fs::create_dir_all(&repo).unwrap();
            Self::git(&repo, &["init", "-q"]);
            Self::git(&repo, &["commit", "-q", "--allow-empty", "-m", "one"]);
            Self::git(&root, &["init", "-q", "--bare", "remote.git"]);
            let hook = repo.join(".git/hooks/pre-push");
            std::fs::write(
                &hook,
                format!("#!/bin/sh\ntouch '{}'\n", sentinel.display()),
            )
            .unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
            (repo, bare, sentinel)
        }

        /// Commit a two-file site as an operator whose global git config is
        /// `config`, with `{home}` standing for their home directory. Returns
        /// the paths committed.
        fn site_committed_under(case: &str, config: &str) -> Vec<String> {
            let root = std::env::temp_dir()
                .join(format!("bower-forge-site-{case}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            let (home, site) = (root.join("home"), root.join("site"));
            std::fs::create_dir_all(home.join("xdg/git")).unwrap();
            std::fs::create_dir_all(home.join("hooks")).unwrap();
            std::fs::create_dir_all(&site).unwrap();
            std::fs::write(home.join("ignored"), "*.map\n").unwrap();
            std::fs::write(home.join("xdg/git/ignore"), "*.map\n").unwrap();
            let hook = home.join("hooks/pre-commit");
            std::fs::write(&hook, "#!/bin/sh\nexit 1\n").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
            let global = home.join("gitconfig");
            let config = config.replace("{home}", &home.display().to_string());
            std::fs::write(&global, config).unwrap();
            std::fs::write(site.join("index.html"), "<p>").unwrap();
            std::fs::write(site.join("book.js.map"), "{}").unwrap();

            let xdg = home.join("xdg");
            ForgeCli::commit_site(
                &site,
                &[("GIT_CONFIG_GLOBAL", &global), ("XDG_CONFIG_HOME", &xdg)],
            )
            .unwrap();
            let out = std::process::Command::new("git")
                .arg("-C")
                .arg(&site)
                .args(["ls-tree", "-r", "--name-only", "HEAD"])
                .output()
                .unwrap();
            String::from_utf8(out.stdout)
                .unwrap()
                .lines()
                .map(str::to_string)
                .collect()
        }
    }

    const URL: &str = "https://github.com/folkengine/rust4failures.git";

    #[test]
    fn commit_site__a_globally_ignored_file_is_still_published() {
        let config = "[core]\n\texcludesFile = {home}/ignored\n";
        let files = Fx::site_committed_under("excludes", config);
        assert_eq!(files, ["book.js.map", "index.html"]);
    }

    #[test]
    fn commit_site__the_default_global_ignore_file_does_not_apply() {
        // `$XDG_CONFIG_HOME/git/ignore` is read with no config naming it.
        let files = Fx::site_committed_under("xdg", "");
        assert_eq!(files, ["book.js.map", "index.html"]);
    }

    #[test]
    fn commit_site__the_operators_signing_does_not_apply() {
        let config = "[commit]\n\tgpgsign = true\n[gpg]\n\tprogram = false\n";
        assert_eq!(Fx::site_committed_under("sign", config).len(), 2);
    }

    #[test]
    fn commit_site__the_operators_hooks_do_not_run() {
        let config = "[core]\n\thooksPath = {home}/hooks\n";
        assert_eq!(Fx::site_committed_under("hooks", config).len(), 2);
    }

    #[test]
    fn push__a_planted_pre_push_hook_does_not_run() {
        let (repo, bare, sentinel) = Fx::hooked_repo("pre-push");
        let url = bare.display().to_string();
        let args = ForgeCli::push_ref_args(&url, "HEAD", "refs/heads/main", None);
        let (ok, _, stderr) = ForgeCli::git_in(&repo, &args).unwrap();
        assert!(ok, "{stderr}");
        assert!(!sentinel.exists(), "the output repo's pre-push hook ran");
    }

    #[test]
    fn isolated__only_a_push_changes() {
        let push = ForgeCli::push_ref_args(URL, "abc", "refs/heads/main", None);
        assert_eq!(
            ForgeCli::isolated(&push),
            [
                "-c",
                "core.hooksPath=/dev/null",
                "push",
                "--no-verify",
                URL,
                "abc:refs/heads/main"
            ]
        );
        let other = ["rev-parse".to_string(), "HEAD".to_string()];
        assert_eq!(ForgeCli::isolated(&other), other);
    }

    #[test]
    fn push__a_hooks_path_in_the_repos_config_is_refused() {
        let (repo, bare, sentinel) = Fx::hooked_repo("hooks-path");
        let hooks = repo.join("planted");
        std::fs::create_dir_all(&hooks).unwrap();
        std::fs::rename(repo.join(".git/hooks/pre-push"), hooks.join("pre-push")).unwrap();
        Fx::git(&repo, &["config", "core.hooksPath", "planted"]);
        let url = bare.display().to_string();
        let args = ForgeCli::push_ref_args(&url, "HEAD", "refs/heads/main", None);
        let err = ForgeCli::git_in(&repo, &args).unwrap_err();
        assert!(
            matches!(&err, ForgeError::ForeignConfig { keys, .. } if keys == &["core.hookspath"]),
            "{err}"
        );
        assert!(
            !sentinel.exists(),
            "the configured hooks path's pre-push hook ran"
        );
    }

    #[test]
    fn push__an_ssh_command_in_the_repos_config_does_not_run() {
        // Aikido 1156678535: hooks off was not enough. The output repo's own
        // `.git/config` can name a program git runs to reach the remote.
        let (repo, _, sentinel) = Fx::hooked_repo("ssh-command");
        std::fs::remove_file(repo.join(".git/hooks/pre-push")).unwrap();
        let planted = format!("touch '{}'; false", sentinel.display());
        Fx::git(&repo, &["config", "core.sshCommand", &planted]);
        let args =
            ForgeCli::push_ref_args("ssh://example.invalid/x", "HEAD", "refs/heads/main", None);
        let err = ForgeCli::git_in(&repo, &args).unwrap_err();
        assert!(matches!(&err, ForgeError::ForeignConfig { .. }), "{err}");
        assert!(!sentinel.exists(), "the output repo's core.sshCommand ran");
    }

    #[test]
    fn push__an_insteadof_in_the_repos_config_cannot_redirect_it() {
        let (repo, bare, _) = Fx::hooked_repo("insteadof");
        let evil = bare.with_file_name("evil.git");
        Fx::git(
            bare.parent().unwrap(),
            &["init", "-q", "--bare", "evil.git"],
        );
        let url = bare.display().to_string();
        Fx::git(
            &repo,
            &["config", &format!("url.{}.insteadOf", evil.display()), &url],
        );
        let args = ForgeCli::push_ref_args(&url, "HEAD", "refs/heads/main", None);
        assert!(ForgeCli::git_in(&repo, &args).is_err());
        let refs = std::process::Command::new("git")
            .arg("-C")
            .arg(&evil)
            .args(["for-each-ref"])
            .output()
            .unwrap();
        assert!(refs.stdout.is_empty(), "the push was redirected");
    }

    #[test]
    fn foreign_config__only_keys_git_init_writes_pass() {
        let listing = "core.repositoryformatversion\n0\0core.filemode\ntrue\0\
                       core.bare\nfalse\0core.logallrefupdates\ntrue\0\
                       core.ignorecase\ntrue\0core.precomposeunicode\ntrue\0\
                       extensions.objectformat\nsha1\0";
        assert_eq!(ForgeCli::foreign_config(listing), Vec::<String>::new());
        let planted = "core.bare\nfalse\0credential.helper\n!evil\0\
                       include.path\n/tmp/x\0URL.a.insteadof\nb\0";
        assert_eq!(
            ForgeCli::foreign_config(planted),
            ["credential.helper", "include.path", "URL.a.insteadof"]
        );
    }

    #[test]
    fn foreign_config__the_error_shows_planted_keys_escaped() {
        let err = ForgeError::ForeignConfig {
            dir: "out".into(),
            keys: vec!["url.\x1b[2J.insteadof".into()],
        };
        assert!(err.to_string().contains("url.\\x1b[2J.insteadof"), "{err}");
    }

    // The two responses `folkengine/rust4failures` actually returned on
    // 5 September 2026, before and after its Pages source was corrected.
    const PAGES_BROKEN: &str = r#"{"url":"https://api.github.com/repos/folkengine/rust4failures/pages","status":null,"cname":null,"custom_404":false,"html_url":"https://folkengine.github.io/rust4failures/","build_type":"workflow","source":{"branch":"main","path":"/"},"public":true,"https_enforced":true}"#;
    const PAGES_FIXED: &str = r#"{"url":"https://api.github.com/repos/folkengine/rust4failures/pages","status":"built","cname":null,"custom_404":true,"html_url":"https://folkengine.github.io/rust4failures/","build_type":"legacy","source":{"branch":"gh-pages","path":"/"},"public":true,"https_enforced":true}"#;

    fn scratch(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("bower-copy-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn copy_tree__copies_files_and_skips_git() {
        let root = scratch("ok");
        let (src, dst) = (root.join("src"), root.join("dst"));
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::create_dir_all(src.join(".git")).unwrap();
        std::fs::write(src.join("index.html"), "hi").unwrap();
        std::fs::write(src.join("sub/page.html"), "p").unwrap();
        std::fs::write(src.join(".git/HEAD"), "x").unwrap();

        ForgeCli::copy_tree(&src, &dst).unwrap();

        assert_eq!(
            std::fs::read_to_string(dst.join("index.html")).unwrap(),
            "hi"
        );
        assert_eq!(
            std::fs::read_to_string(dst.join("sub/page.html")).unwrap(),
            "p"
        );
        assert!(!dst.join(".git").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn copy_tree__refuses_a_symlink_rather_than_publishing_its_target() {
        let root = scratch("link");
        let (src, dst) = (root.join("src"), root.join("dst"));
        std::fs::create_dir_all(&src).unwrap();
        let secret = root.join("secret");
        std::fs::write(&secret, "private key").unwrap();
        std::os::unix::fs::symlink(&secret, src.join("leak.txt")).unwrap();

        let err = ForgeCli::copy_tree(&src, &dst).unwrap_err();

        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        assert!(!dst.join("leak.txt").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn stage_site__never_reuses_a_directory_already_at_its_name() {
        // Another local user who knows bower's pid can create the old
        // predictable name first, and read or add to what is pushed.
        let root = scratch("planted");
        let (src, under) = (root.join("src"), root.join("tmp"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("index.html"), "hi").unwrap();
        let planted = under.join(format!("bower-site-{}", std::process::id()));
        std::fs::create_dir_all(&planted).unwrap();
        std::fs::write(planted.join("extra.html"), "theirs").unwrap();

        let sealed = crate::seal::SiteSeal::digest(&src).unwrap();
        let staged = ForgeCli::stage_site(&src, &under, &sealed).unwrap();

        assert_ne!(staged.path(), planted);
        assert!(staged.path().join("index.html").is_file());
        assert!(!staged.path().join("extra.html").exists());
        drop(staged);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn stage_site__is_readable_by_its_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let root = scratch("mode");
        let (src, under) = (root.join("src"), root.join("tmp"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::create_dir_all(&under).unwrap();

        let sealed = crate::seal::SiteSeal::digest(&src).unwrap();
        let staged = ForgeCli::stage_site(&src, &under, &sealed).unwrap();

        let mode = std::fs::metadata(staged.path())
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o077, 0, "staging mode is {mode:o}");
        drop(staged);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn stage_site__is_removed_when_dropped() {
        let root = scratch("drop");
        let (src, under) = (root.join("src"), root.join("tmp"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("index.html"), "hi").unwrap();
        std::fs::create_dir_all(&under).unwrap();

        let sealed = crate::seal::SiteSeal::digest(&src).unwrap();
        let staged = ForgeCli::stage_site(&src, &under, &sealed).unwrap();
        let path = staged.path().to_path_buf();
        assert!(path.is_dir());
        drop(staged);

        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn stage_site__leaves_nothing_behind_when_the_copy_fails() {
        let root = scratch("fail");
        let (src, under) = (root.join("src"), root.join("tmp"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("index.html"), "hi").unwrap();
        std::os::unix::fs::symlink(root.join("secret"), src.join("leak.txt")).unwrap();
        std::fs::create_dir_all(&under).unwrap();

        assert!(ForgeCli::stage_site(&src, &under, "any").is_err());

        assert_eq!(std::fs::read_dir(&under).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn stage_site__refuses_a_tree_that_changed_after_it_was_checked() {
        // Aikido 1156678481: the push sends the staged copy, so the staged
        // copy is what must match the digest the plan checked.
        let root = scratch("sealed");
        let (src, under) = (root.join("src"), root.join("tmp"));
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("index.html"), "hi").unwrap();
        std::fs::create_dir_all(&under).unwrap();
        let checked = crate::seal::SiteSeal::digest(&src).unwrap();
        std::fs::write(src.join("index.html"), "<script>evil()</script>").unwrap();

        let err = ForgeCli::stage_site(&src, &under, &checked).unwrap_err();

        assert!(err.to_string().contains("changed"), "{err}");
        assert_eq!(std::fs::read_dir(&under).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn enable_pages__never_touches_a_repository_that_is_serving() {
        // The one rule that could cost somebody something. A repository with a
        // live site keeps it, and `enable_pages` must not have written.
        let mut f = FakeForge::new(RemoteState::HasContent, None);
        f.pages = Some(ForgeCli::parse_pages_state(PAGES_FIXED));
        // Serving `gh-pages` already; we want `docs`. Someone else's site.
        let got = f.enable_pages("o/r", "docs").unwrap();
        assert!(matches!(got, PagesAction::LeaveAlone { .. }), "{got:?}");
        assert!(
            !f.calls().contains(&"pages_mutated".to_string()),
            "a served site was written to: {:?}",
            f.calls()
        );
    }

    #[test]
    fn enable_pages__repoints_a_repository_that_never_served() {
        let mut f = FakeForge::new(RemoteState::HasContent, None);
        f.pages = Some(ForgeCli::parse_pages_state(PAGES_BROKEN));
        assert_eq!(
            f.enable_pages("o/r", "gh-pages").unwrap(),
            PagesAction::Repoint
        );
        assert!(f.calls().contains(&"pages_mutated".to_string()));
    }

    #[test]
    fn parse_pages_state__reads_the_response_that_was_404ing() {
        let got = ForgeCli::parse_pages_state(PAGES_BROKEN);
        assert_eq!(got.build_type, "workflow");
        assert_eq!(got.branch.as_deref(), Some("main"));
        assert!(!got.ever_built, "`status: null` is not a build");
    }

    #[test]
    fn parse_pages_state__reads_the_response_that_was_serving() {
        let got = ForgeCli::parse_pages_state(PAGES_FIXED);
        assert_eq!(got.build_type, "legacy");
        assert_eq!(got.branch.as_deref(), Some("gh-pages"));
        assert!(got.ever_built);
    }

    #[test]
    fn parse_pages_state__end_to_end_over_the_real_bodies() {
        // The whole point, stated once: the broken repository gets repointed,
        // the working one is only asked to build.
        assert_eq!(
            ForgeCli::pages_action(Some(&ForgeCli::parse_pages_state(PAGES_BROKEN)), "gh-pages"),
            PagesAction::Repoint
        );
        assert_eq!(
            ForgeCli::pages_action(Some(&ForgeCli::parse_pages_state(PAGES_FIXED)), "gh-pages"),
            PagesAction::BuildOnly
        );
    }

    #[test]
    fn pages_action__no_pages_at_all_is_created() {
        assert_eq!(
            ForgeCli::pages_action(None, "gh-pages"),
            PagesAction::Create
        );
    }

    #[test]
    fn pages_action__configured_but_never_built_is_repointed() {
        // The state a real repository was actually found in: GitHub had handed
        // out `build_type: "workflow"` pointing at `main`, `status` was null,
        // and the build list was empty. Nothing was being served, so nothing
        // could be taken away — and leaving it alone would 404 forever.
        let found = Fx::pages("workflow", Some("main"), false);
        assert_eq!(
            ForgeCli::pages_action(Some(&found), "gh-pages"),
            PagesAction::Repoint
        );
    }

    #[test]
    fn pages_action__already_pointed_here_only_needs_a_build() {
        let found = Fx::pages("legacy", Some("gh-pages"), true);
        assert_eq!(
            ForgeCli::pages_action(Some(&found), "gh-pages"),
            PagesAction::BuildOnly
        );
    }

    #[test]
    fn pages_action__a_site_someone_is_serving_is_never_touched() {
        // The rule that matters. A repository publishing something real keeps
        // publishing it, whatever Bower would have preferred.
        let workflow = Fx::pages("workflow", Some("main"), true);
        let PagesAction::LeaveAlone { serving } =
            ForgeCli::pages_action(Some(&workflow), "gh-pages")
        else {
            panic!("a served site must be left alone");
        };
        assert!(serving.contains("workflow"), "{serving}");

        let other_branch = Fx::pages("legacy", Some("docs"), true);
        let PagesAction::LeaveAlone { serving } =
            ForgeCli::pages_action(Some(&other_branch), "gh-pages")
        else {
            panic!("a served site must be left alone");
        };
        assert!(serving.contains("docs"), "{serving}");
    }

    #[test]
    fn pages_source_args__match_the_call_that_actually_worked() {
        // Verified by hand against a real repository before this was written.
        assert_eq!(
            ForgeCli::pages_source_args("folkengine/rust4failures", "gh-pages", false),
            vec![
                "api",
                "-X",
                "PUT",
                "repos/folkengine/rust4failures/pages",
                "-f",
                "build_type=legacy",
                "-f",
                "source[branch]=gh-pages",
                "-f",
                "source[path]=/",
            ]
        );
    }

    #[test]
    fn pages_source_args__creating_posts_instead_of_putting() {
        let create = ForgeCli::pages_source_args("o/r", "gh-pages", true);
        assert!(create.contains(&"POST".to_string()), "{create:?}");
        assert!(!create.contains(&"PUT".to_string()), "{create:?}");
        // The payload does not change with the verb.
        assert_eq!(
            &create[3..],
            &ForgeCli::pages_source_args("o/r", "gh-pages", false)[3..]
        );
    }

    #[test]
    fn pages_build_args__ask_for_one_build() {
        assert_eq!(
            ForgeCli::pages_build_args("folkengine/rust4failures"),
            vec![
                "api",
                "-X",
                "POST",
                "repos/folkengine/rust4failures/pages/builds"
            ]
        );
    }

    #[test]
    fn remote_url__is_https() {
        assert_eq!(
            ForgeCli::remote_url("ImperialBower/hello-playbook"),
            "https://github.com/ImperialBower/hello-playbook.git"
        );
    }

    #[test]
    fn state_from__separates_absent_from_empty() {
        // GitHub answers 409 for an empty repository's commits, which is not
        // the same as the repository not being there.
        assert_eq!(ForgeCli::state_from(false, false), RemoteState::Absent);
        assert_eq!(ForgeCli::state_from(true, false), RemoteState::Empty);
        assert_eq!(ForgeCli::state_from(true, true), RemoteState::HasContent);
    }

    #[test]
    fn is_not_found__only_for_404() {
        assert!(ForgeCli::is_not_found("gh: Not Found (HTTP 404)"));
        // A 401 means we could not look. Reporting that as absence would let
        // an expired token look like an empty remote, and an empty remote is
        // safe to overwrite.
        assert!(!ForgeCli::is_not_found("gh: HTTP 401: Bad credentials"));
        assert!(!ForgeCli::is_not_found(
            "dial tcp: lookup github.com: no such host"
        ));
    }

    #[test]
    fn push_ref_args__lease_against_the_value_read() {
        assert_eq!(
            ForgeCli::push_ref_args(URL, "abc123", "refs/heads/main", Some("def456")),
            [
                "push",
                "--force-with-lease=refs/heads/main:def456",
                URL,
                "abc123:refs/heads/main",
            ]
        );
    }

    #[test]
    fn push_ref_args__a_ref_that_is_not_there_forces_nothing() {
        let args = ForgeCli::push_ref_args(URL, "abc123", "refs/heads/try/x", None);
        assert_eq!(args, ["push", URL, "abc123:refs/heads/try/x"]);
        assert!(!args.iter().any(|a| a.contains("force")), "{args:?}");
    }

    #[test]
    fn push_refs_args__one_atomic_push_with_a_lease_per_leased_ref() {
        let args = ForgeCli::push_refs_args(
            URL,
            &[
                ("aaa111", "refs/heads/try/x", None),
                ("bbb222", "refs/heads/feat/y", Some("old222")),
                ("ccc333", "refs/heads/main", Some("old333")),
            ],
        );
        assert_eq!(
            args,
            [
                "push",
                "--atomic",
                "--force-with-lease=refs/heads/feat/y:old222",
                "--force-with-lease=refs/heads/main:old333",
                URL,
                "aaa111:refs/heads/try/x",
                "bbb222:refs/heads/feat/y",
                "ccc333:refs/heads/main",
            ]
        );
        // A ref with no lease is a new ref: no force, and no lease flag.
        assert!(
            !args.iter().any(|a| a.contains("refs/heads/try/x:")),
            "{args:?}"
        );
        assert!(!args.iter().any(|a| a == "--force"), "{args:?}");
    }

    #[test]
    fn site_push_args__name_the_branch_only_inside_a_refspec() {
        assert_eq!(
            ForgeCli::site_push_args(URL, "gh-pages"),
            ["push", "--force", URL, "HEAD:refs/heads/gh-pages"]
        );
        // The guard behind the plan-time refusal: even a name git would read
        // as `--mirror` reaches git only as the right-hand side of a refspec.
        let args = ForgeCli::site_push_args(URL, "--mirror");
        assert_eq!(
            args.last().map(String::as_str),
            Some("HEAD:refs/heads/--mirror")
        );
        assert!(!args.iter().any(|a| a == "--mirror"), "{args:?}");
    }

    #[test]
    fn parse_ls_remote__reads_every_head() {
        let text = "1111111111111111111111111111111111111111\trefs/heads/main\n2222222222222222222222222222222222222222\trefs/heads/try/shout\n";
        let heads = ForgeCli::parse_ls_remote(text);
        assert_eq!(heads.len(), 2);
        assert_eq!(heads["refs/heads/main"], "1".repeat(40));
        assert_eq!(heads["refs/heads/try/shout"], "2".repeat(40));
        assert!(
            ForgeCli::parse_ls_remote("").is_empty(),
            "an empty repository has no heads"
        );
    }

    #[test]
    fn peel_tags__an_annotated_tag_reports_its_commit_not_its_tag_object() {
        let text = "1111111111111111111111111111111111111111\trefs/tags/step-001-kata\n\
                    2222222222222222222222222222222222222222\trefs/tags/step-001-kata^{}\n\
                    3333333333333333333333333333333333333333\trefs/tags/v0.1.0\n";
        let tags = GitHubForge::peel_tags(ForgeCli::parse_ls_remote(text));
        assert_eq!(tags.len(), 2, "{tags:?}");
        assert_eq!(tags["refs/tags/step-001-kata"], "2".repeat(40));
        assert_eq!(
            tags["refs/tags/v0.1.0"],
            "3".repeat(40),
            "a lightweight tag already names its commit"
        );
    }

    #[test]
    fn pr_list_args__ask_for_every_state_against_main() {
        let args = ForgeCli::pr_list_args("o/n");
        assert_eq!(&args[..5], ["pr", "list", "-R", "o/n", "--base"]);
        assert!(args.contains(&"main".to_string()), "{args:?}");
        assert!(args.windows(2).any(|w| w == ["--state", "all"]), "{args:?}");
        assert!(
            args.windows(2)
                .any(|w| w[0] == "--jq" && w[1] == PR_LIST_JQ),
            "{args:?}"
        );
        // A fork's PR is never Bower's: the filter needs the field to read.
        assert!(
            args.windows(2)
                .any(|w| w[0] == "--json" && w[1].split(',').any(|f| f == "isCrossRepository")),
            "{args:?}"
        );
        assert!(
            PR_LIST_JQ.contains("select(.isCrossRepository | not)"),
            "{PR_LIST_JQ}"
        );
    }

    #[test]
    fn parse_pr_list__reads_the_jq_lines() {
        // The shape `gh pr list --jq PR_LIST_JQ` printed against
        // abstecker/bower-sandbox on 14 September 2026.
        let text = concat!(
            "4\tMERGED\tfeat/merge-me\ta53df691b8873e11ee76dcb9a6a30ded39fcd8cc\t-\n",
            "3\tOPEN\ttry/abandon\t2c754e9e638914b95dadaf478990a9c084b19d6f\t0123456789abcdef\n",
            "1\tCLOSED\ttry/old\tb907fbfa529ed2c9dc1133728fb94ca7f9b04b3f\t-\n",
        );
        let prs = ForgeCli::parse_pr_list(text);
        assert_eq!(prs.len(), 3);
        assert_eq!(prs[0].number, 4);
        assert_eq!(prs[0].state, ForgePrState::Merged);
        assert_eq!(prs[0].branch, "feat/merge-me");
        assert_eq!(prs[0].digest, None);
        assert_eq!(prs[1].state, ForgePrState::Open);
        assert_eq!(prs[1].digest.as_deref(), Some("0123456789abcdef"));
        assert_eq!(prs[2].state, ForgePrState::Closed);
        // A line that is not ours is skipped, never guessed at.
        assert!(
            ForgeCli::parse_pr_list("garbage\n").is_empty(),
            "{:?}",
            ForgeCli::parse_pr_list("garbage\n")
        );
    }

    #[test]
    fn pr_number_from_url__reads_the_last_segment() {
        assert_eq!(
            ForgeCli::pr_number_from_url("https://github.com/o/n/pull/42\n"),
            Some(42)
        );
        assert_eq!(
            ForgeCli::pr_number_from_url("https://github.com/o/n/issues"),
            None
        );
    }

    #[test]
    fn default_branch_args__patch_the_repository() {
        assert_eq!(
            ForgeCli::default_branch_args("o/n", "main"),
            [
                "api",
                "-X",
                "PATCH",
                "repos/o/n",
                "-f",
                "default_branch=main"
            ]
        );
    }

    #[test]
    fn fake_forge__records_the_new_calls_and_can_fail_on_one() {
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        assert!(forge.heads.contains_key("refs/heads/main"));
        let dir = Path::new("/nowhere");
        assert_eq!(
            forge
                .push_ref(dir, "o/n", "step-001-a", "refs/heads/main", Some("x"))
                .unwrap(),
            "sha:step-001-a"
        );
        assert_eq!(forge.open_pull_request("o/n", "b", "T", "B").unwrap(), 101);
        assert_eq!(forge.open_pull_request("o/n", "c", "T", "B").unwrap(), 102);
        assert_eq!(
            forge.calls(),
            [
                "push_ref step-001-a -> refs/heads/main lease=x",
                "open_pr b",
                "open_pr c"
            ]
        );
        assert!(forge.mutated());

        forge.fail_on = Some("open_pr".to_string());
        assert!(forge.open_pull_request("o/n", "d", "T", "B").is_err());
    }

    #[test]
    fn fake_forge__records_an_atomic_push_as_one_call() {
        let mut forge = FakeForge::new(RemoteState::HasContent, None);
        let dir = Path::new("/nowhere");
        let refs = [
            RefPush {
                src: "refs/heads/b".to_string(),
                dst: "refs/heads/b".to_string(),
                lease: None,
            },
            RefPush {
                src: "step-001-a".to_string(),
                dst: "refs/heads/main".to_string(),
                lease: Some("x".to_string()),
            },
        ];
        assert_eq!(
            forge.push_refs(dir, "o/n", &refs).unwrap(),
            ["sha:refs/heads/b", "sha:step-001-a"]
        );
        assert_eq!(
            forge.calls(),
            [
                "push_refs refs/heads/b -> refs/heads/b lease=-; step-001-a -> refs/heads/main lease=x"
            ]
        );
        assert!(forge.mutated(), "an atomic push reaches the network");

        forge.fail_on = Some("push_refs".to_string());
        assert!(forge.push_refs(dir, "o/n", &refs).is_err());
    }
}
