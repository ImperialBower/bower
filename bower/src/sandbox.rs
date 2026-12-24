//! Running book code in a container (EPIC-30).
//!
//! [`Engine`] is the container CLI: podman first, docker as the fallback
//! (EPIC-30 Q1). The image is built locally by `make sandbox-image` and never
//! pulled (Q2), so [`Engine::require_image`] refuses rather than fetch one.
//! [`SandboxRunner`] turns one [`BookCommand`] into one `run` of that image.

use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::child_env::ChildEnv;
use crate::publish::Publish;
use crate::runner::{BookCommand, HostRunner, Runner};
use crate::scratch::UserCache;
use crate::verify::{Outcome, VerifyError};

pub mod fetch;

/// The container CLI. Both take the same `run` arguments the sandbox uses.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Engine {
    Podman,
    Docker,
}

/// Why the sandbox cannot run at all. Never a reason to fall back to the
/// host: the operator asked for a sandbox (EPIC-30 § Scope).
#[derive(Debug)]
pub enum SandboxError {
    /// `BOWER_SANDBOX_ENGINE` names something other than podman or docker.
    UnknownEngine(String),
    /// Neither podman nor docker answers `--version`, or the one
    /// `BOWER_SANDBOX_ENGINE` names does not.
    NoEngine { wanted: Option<Engine> },
    /// The engine has no `bower-sandbox:<version>` image, or could not be
    /// asked: a stopped podman machine fails the same way.
    MissingImage {
        engine: Engine,
        image: String,
        said: String,
    },
    /// A tree, target or cache path `--volume` cannot carry: not UTF-8, or
    /// holding the `:` it splits on.
    UnsafePath(PathBuf),
    /// The engine itself failed ([`SandboxRunner::engine_failed`]): what was
    /// printed is the engine's, not the book's.
    EngineFailed { engine: Engine, output: String },
    /// A tree's toolchain file that the fetch pass will not hand rustup.
    ToolchainFile { file: PathBuf, problem: String },
    /// `BOWER_RUNNER` names something other than host or sandbox.
    UnknownRunner(String),
    /// An image reference the engine would misread: empty, or starting with
    /// `-`, which it would take for an option.
    BadImage(String),
    /// The per-user sandbox cache, or this process's ids, could not be had.
    Cache(std::io::Error),
    /// `cargo fetch` failed in the fetch pass: the network, or a dependency
    /// that does not resolve. The run pass, offline, could only fail after.
    FetchFailed { tree: PathBuf, output: String },
}

impl fmt::Display for SandboxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownEngine(value) => write!(
                f,
                "{} must be podman or docker, not `{value}`",
                Engine::VARIABLE
            ),
            Self::NoEngine {
                wanted: Some(engine),
            } => write!(
                f,
                "{} names {}, which is not installed; try: {}",
                Engine::VARIABLE,
                engine.program(),
                engine.install()
            ),
            Self::NoEngine { wanted: None } => write!(
                f,
                "the sandbox needs podman or docker, and neither is installed; \
                 try: {}",
                Engine::Podman.install()
            ),
            Self::MissingImage {
                engine,
                image,
                said,
            } => {
                write!(
                    f,
                    "{} has no image `{image}`; build it with `make sandbox-image`",
                    engine.program()
                )?;
                let said = said.trim();
                if !said.is_empty() {
                    write!(f, ". {} said:", engine.program())?;
                    for line in said.lines() {
                        write!(f, "\n    {line}")?;
                    }
                }
                Ok(())
            }
            Self::ToolchainFile { file, problem } => {
                write!(f, "the sandbox refuses {}: {problem}", file.display())
            }
            Self::UnknownRunner(value) => write!(
                f,
                "{} must be host or sandbox, not `{value}`",
                RunnerKind::VARIABLE
            ),
            Self::BadImage(image) => write!(
                f,
                "`{image}` is not an image reference the engine can take: it is \
                 empty or starts with `-`"
            ),
            Self::Cache(e) => write!(f, "the sandbox cache cannot be used: {e}"),
            Self::FetchFailed { tree, output } => {
                write!(
                    f,
                    "`cargo fetch` failed for the tree at {}, so nothing ran; cargo said:",
                    tree.display()
                )?;
                let tail: Vec<&str> = output.lines().rev().take(8).collect();
                for line in tail.iter().rev() {
                    write!(f, "\n    {line}")?;
                }
                Ok(())
            }
            Self::UnsafePath(path) => write!(
                f,
                "the sandbox cannot mount {}: a path must be UTF-8 and hold no `:`",
                path.display()
            ),
            Self::EngineFailed { engine, output } => {
                write!(
                    f,
                    "{} could not run the command, so nothing it printed was judged; {} said:",
                    engine.program(),
                    engine.program()
                )?;
                let tail: Vec<&str> = output.lines().rev().take(8).collect();
                for line in tail.iter().rev() {
                    write!(f, "\n    {line}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for SandboxError {}

impl Engine {
    /// `BOWER_SANDBOX_ENGINE` if set, else the first of podman, docker that
    /// answers `--version`.
    ///
    /// # Errors
    ///
    /// [`SandboxError::UnknownEngine`] for a value that is not `podman` or
    /// `docker`, and [`SandboxError::NoEngine`] when the engine wanted is not
    /// installed.
    pub fn detect() -> Result<Self, SandboxError> {
        Self::choose(
            std::env::var(Self::VARIABLE).ok().as_deref(),
            Publish::tool_present,
        )
    }

    /// [`Engine::detect`] with the variable's value and the `--version` probe
    /// passed in, so a test needs neither engine installed.
    ///
    /// # Errors
    ///
    /// As [`Engine::detect`].
    pub fn choose(
        named: Option<&str>,
        present: impl Fn(&str) -> bool,
    ) -> Result<Self, SandboxError> {
        let wanted = match named.filter(|v| !v.is_empty()) {
            None => None,
            Some(value) => Some(
                Self::ALL
                    .into_iter()
                    .find(|e| e.program() == value)
                    .ok_or_else(|| SandboxError::UnknownEngine(value.to_string()))?,
            ),
        };
        Self::ALL
            .into_iter()
            .filter(|e| wanted.is_none_or(|w| w == *e))
            .find(|e| present(e.program()))
            .ok_or(SandboxError::NoEngine { wanted })
    }

    #[must_use]
    pub fn program(self) -> &'static str {
        match self {
            Self::Podman => "podman",
            Self::Docker => "docker",
        }
    }

    /// How to install it, for the refusal when it is missing.
    fn install(self) -> &'static str {
        match self {
            Self::Podman => "brew install podman (or your package manager's podman)",
            Self::Docker => "https://docs.docker.com/engine/install/",
        }
    }

    /// The image this bower runs: `bower-sandbox:<version>`, the tag
    /// `make sandbox-image` builds.
    #[must_use]
    pub fn image() -> String {
        format!("bower-sandbox:{}", env!("CARGO_PKG_VERSION"))
    }

    /// The arguments that ask the engine whether it holds `image`.
    /// `image inspect` rather than podman's `image exists`, which docker lacks.
    #[must_use]
    pub fn image_args(image: &str) -> [&str; 3] {
        ["image", "inspect", image]
    }

    /// Refuse unless the engine holds `image`. Never pulls it.
    ///
    /// # Errors
    ///
    /// [`SandboxError::MissingImage`], carrying what the engine said.
    pub fn require_image(self, image: &str) -> Result<(), SandboxError> {
        let missing = |said: String| SandboxError::MissingImage {
            engine: self,
            image: image.to_string(),
            said,
        };
        let out = std::process::Command::new(self.program())
            .args(Self::image_args(image))
            .stdin(std::process::Stdio::null())
            .output()
            .map_err(|e| missing(e.to_string()))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(missing(String::from_utf8_lossy(&out.stderr).into_owned()))
        }
    }

    /// In the order [`Engine::detect`] tries them.
    const ALL: [Self; 2] = [Self::Podman, Self::Docker];

    /// A line to print once when this engine runs the sandbox: docker's
    /// daemon runs as root unless set up rootless (EPIC-30 Q1).
    #[must_use]
    pub fn notice(self) -> Option<&'static str> {
        match self {
            Self::Podman => None,
            Self::Docker => Some(
                "bower: the sandbox runs on docker, whose daemon runs as root unless set \
                 up rootless; podman is rootless by default",
            ),
        }
    }

    /// The variable that picks the engine, the one `make sandbox-image` reads.
    pub const VARIABLE: &str = "BOWER_SANDBOX_ENGINE";
}

/// Which runner a book's commands go through (EPIC-30 § Choosing a runner).
/// Chosen by the operator, never by `bower.toml`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunnerKind {
    /// [`crate::runner::HostRunner`]: this machine, as the operator.
    Host,
    /// [`SandboxRunner`].
    Sandbox,
}

impl std::str::FromStr for RunnerKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "host" => Ok(Self::Host),
            "sandbox" => Ok(Self::Sandbox),
            other => Err(format!("unknown runner `{other}`: host or sandbox")),
        }
    }
}

impl RunnerKind {
    /// The variable `bower verify` reads when `--runner` is not given.
    pub const VARIABLE: &str = "BOWER_RUNNER";

    /// `bower verify`'s runner: `--runner`, else `BOWER_RUNNER`, else the
    /// host. The author's own book on the author's machine.
    ///
    /// # Errors
    ///
    /// [`SandboxError::UnknownRunner`] for a variable that is not `host` or
    /// `sandbox`.
    pub fn for_verify(flag: Option<Self>, variable: Option<&str>) -> Result<Self, SandboxError> {
        if let Some(kind) = flag {
            return Ok(kind);
        }
        match variable.filter(|v| !v.is_empty()) {
            None => Ok(Self::Host),
            Some(v) => v
                .parse()
                .map_err(|_| SandboxError::UnknownRunner(v.to_string())),
        }
    }

    /// The per-user cache directory `bower verify` keeps this runner's cargo
    /// targets in, under `<cache>/bower/`. Never the same for both: a target
    /// directory the sandbox wrote holds build scripts the book's code chose,
    /// and the host must never run one.
    #[must_use]
    pub fn verify_cache(self) -> &'static str {
        match self {
            Self::Host => "verify",
            Self::Sandbox => "sandbox-verify",
        }
    }

    /// Where the cargo targets go under an explicit `--work`, for the same
    /// reason as [`RunnerKind::verify_cache`].
    #[must_use]
    pub fn work_targets(self, work: &Path) -> PathBuf {
        match self {
            Self::Host => work.to_path_buf(),
            Self::Sandbox => work.join("sandbox"),
        }
    }

    /// `bower branch-report`'s runner: the sandbox, unless the operator
    /// passed `--run-fetched-code`. Fetched refs are code anyone who can push
    /// chose.
    #[must_use]
    pub fn for_branch_report(run_fetched_code: bool) -> Self {
        if run_fetched_code {
            Self::Host
        } else {
            Self::Sandbox
        }
    }
}

/// Which of the two containers a command runs in (EPIC-30 § The fetch pass).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pass {
    /// rustup and cargo fetch, on inputs bower checked, with the network on
    /// and the caches writable.
    Fetch,
    /// The book's commands, with the network off and the caches read-only.
    Run,
}

/// The rustup and cargo homes the sandbox owns, never the host's.
///
/// Phase 3 (item 3c) creates the root `0700` and owner-checks it, as
/// [`crate::scratch::UserCache`] does.
#[derive(Clone, Debug)]
pub struct SandboxCache {
    root: PathBuf,
}

impl SandboxCache {
    /// A cache rooted at `root`, taken as given: for tests and
    /// [`SandboxCache::open_at`], which checks it.
    #[must_use]
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The per-user sandbox cache, `<cache>/bower/sandbox`, with its
    /// `rustup` and `cargo` homes, each created `0700` or, if already there,
    /// checked: a real directory, this user's, closed to group and others.
    /// Never the host's own rustup or cargo home.
    ///
    /// # Errors
    ///
    /// As [`UserCache::dir`]: a directory that fails the check is refused.
    pub fn open() -> std::io::Result<Self> {
        Self::open_at(&UserCache::dir(&["sandbox"])?)
    }

    /// [`SandboxCache::open`] under `root`, whose parent must exist.
    ///
    /// # Errors
    ///
    /// As [`SandboxCache::open`].
    pub fn open_at(root: &Path) -> std::io::Result<Self> {
        let cache = Self::at(root);
        for dir in [cache.root.clone(), cache.rustup(), cache.cargo()] {
            UserCache::private_dir(&dir)?;
        }
        Ok(cache)
    }

    /// Mounted at [`SandboxRunner::RUSTUP_HOME`].
    #[must_use]
    pub fn rustup(&self) -> PathBuf {
        self.root.join("rustup")
    }

    /// Mounted at [`SandboxRunner::CARGO_HOME`].
    #[must_use]
    pub fn cargo(&self) -> PathBuf {
        self.root.join("cargo")
    }
}

/// What the container runtime holds one command to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Limits {
    /// `--memory`, in the engine's notation: `4g`.
    pub memory: String,
    pub cpus: u32,
    pub pids: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            memory: "4g".to_string(),
            cpus: 1,
            pids: 512,
        }
    }
}

/// Runs a book's commands in a rootless container: no network on
/// [`Pass::Run`], no host files but its tree, its target and the read-only
/// caches, and no host variable outside [`ChildEnv::KEEP`].
#[derive(Debug)]
pub struct SandboxRunner {
    engine: Engine,
    image: String,
    cache: SandboxCache,
    limits: Limits,
    /// The host variables carried in, by name: [`SandboxRunner::host_names`].
    host_names: Vec<String>,
    /// The uid and gid docker runs as. Podman maps the caller's own.
    user: (u32, u32),
    /// The `bower.run` label: this process's id, so a later run can find
    /// containers a crashed bower left (item 2e).
    owner: u32,
    /// The digests of the fetch copies already fetched (item 3d). Held
    /// across a fetch, so two workers never run rustup on one cache at once.
    fetched: std::sync::Mutex<std::collections::HashSet<String>>,
}

impl SandboxRunner {
    /// Runs the words after it with stderr joined to stdout inside the
    /// container. The engine carries the two streams apart and joins them
    /// again outside, where a line of one can land inside a line of the other.
    /// The script is fixed: a book's words are its arguments, never parsed as
    /// shell, and `exec` leaves the command as the container's first process.
    const ONE_STREAM: [&str; 4] = ["/bin/sh", "-c", r#"exec "$@" 2>&1"#, "sh"];

    /// The full argument list for one command, after the engine's program.
    ///
    /// Pure, so a test asserts it with no engine installed. Every variable
    /// from the host or the book is passed by name (`--env NAME`), and the
    /// engine reads its value from its own environment: a value on the
    /// command line is visible to every local user in `ps`. Only bower's own
    /// settings carry a value.
    #[must_use]
    pub fn run_args(&self, cmd: &BookCommand<'_>, name: &str, pass: Pass) -> Vec<String> {
        let mut args: Vec<String> = Vec::new();
        let mut push = |items: &[&str]| args.extend(items.iter().map(|a| (*a).to_string()));
        let label = format!("bower.run={}", self.owner);
        push(&["run", "--rm", "--name", name, "--label", &label]);
        if pass == Pass::Run {
            push(&["--network", "none"]);
        }
        push(&[
            "--read-only",
            "--cap-drop",
            "ALL",
            "--security-opt",
            "no-new-privileges",
        ]);
        match self.engine {
            Engine::Podman => push(&["--userns", "keep-id"]),
            Engine::Docker => push(&["--user", &format!("{}:{}", self.user.0, self.user.1)]),
        }
        push(&[
            "--memory",
            &self.limits.memory,
            "--cpus",
            &self.limits.cpus.to_string(),
            "--pids-limit",
            &self.limits.pids.to_string(),
            "--tmpfs",
            "/tmp",
            "--tmpfs",
            Self::HOME,
        ]);
        // Forwarded first: the engine keeps the last `--env` for a name, so
        // bower's own settings below win over a book or host name that
        // repeats one, as they do on the host (`Verifier::step_env`).
        for name in self
            .host_names
            .iter()
            .map(String::as_str)
            .chain(cmd.env.iter().map(|(k, _)| *k))
            .filter(|k| !Self::IMAGE_OWNS.contains(k))
        {
            push(&["--env", name]);
        }
        push(&["--env", &format!("HOME={}", Self::HOME)]);

        let tree = Self::path(cmd.tree);
        push(&["--volume", &format!("{tree}:{tree}:rw")]);
        let caches = match pass {
            Pass::Run => {
                let target = Self::path(cmd.target_dir);
                push(&["--volume", &format!("{target}:{target}:rw")]);
                "ro"
            }
            Pass::Fetch => "rw",
        };
        let rustup = Self::path(&self.cache.rustup());
        let cargo = Self::path(&self.cache.cargo());
        push(&[
            "--volume",
            &format!("{rustup}:{}:{caches}", Self::RUSTUP_HOME),
            "--volume",
            &format!("{cargo}:{}:{caches}", Self::CARGO_HOME),
            "--env",
            &format!("RUSTUP_HOME={}", Self::RUSTUP_HOME),
            "--env",
            &format!("CARGO_HOME={}", Self::CARGO_HOME),
        ]);
        if pass == Pass::Run {
            push(&[
                "--env",
                "CARGO_NET_OFFLINE=true",
                "--env",
                &format!("CARGO_TARGET_DIR={}", Self::path(cmd.target_dir)),
            ]);
        }
        push(&["--workdir", &tree]);
        if cmd.stdin.is_some() {
            push(&["--interactive"]);
        }
        push(&[&self.image]);
        push(&Self::ONE_STREAM);
        args.extend(cmd.line.split_whitespace().map(str::to_string));
        args
    }

    /// A path as the engine's arguments spell it. Item 2c refuses a tree,
    /// target or cache whose path is not UTF-8 or holds a `:`, which
    /// `--volume` would split on, before it gets here.
    fn path(path: &Path) -> String {
        path.to_string_lossy().into_owned()
    }

    /// A runner for `engine` and `image`, carrying in this process's
    /// [`SandboxRunner::host_names`], and running as its uid and gid.
    ///
    /// # Errors
    ///
    /// The I/O error if this process's ids cannot be read.
    pub fn new(
        engine: Engine,
        image: impl Into<String>,
        cache: SandboxCache,
        limits: Limits,
    ) -> std::io::Result<Self> {
        Ok(Self {
            engine,
            image: image.into(),
            cache,
            limits,
            host_names: Self::host_names(std::env::vars_os()),
            user: UserCache::my_ids()?,
            owner: std::process::id(),
            fetched: std::sync::Mutex::default(),
        })
    }

    /// A runner ready to use: the engine detected, `image` (or
    /// [`Engine::image`]) present in it, the per-user cache opened, and a
    /// dead bower's containers swept (item 2e). What `bower verify --runner
    /// sandbox` and `bower branch-report` call once per run.
    ///
    /// # Errors
    ///
    /// Each step's [`SandboxError`]. None of them falls back to the host.
    pub fn ready(image: Option<&str>) -> Result<Self, SandboxError> {
        let image = image.map_or_else(Engine::image, str::to_string);
        if image.is_empty() || image.starts_with('-') {
            return Err(SandboxError::BadImage(image));
        }
        let engine = Engine::detect()?;
        engine.require_image(&image)?;
        let cache = SandboxCache::open().map_err(SandboxError::Cache)?;
        let runner =
            Self::new(engine, image, cache, Limits::default()).map_err(SandboxError::Cache)?;
        runner.sweep()?;
        Ok(runner)
    }

    /// The engine this runner drives.
    #[must_use]
    pub fn engine(&self) -> Engine {
        self.engine
    }

    /// What to print when the sandbox cannot run: `err`, then the one other
    /// way forward, `host_flag`, which runs the book's code on this machine.
    #[must_use]
    pub fn refusal(err: &SandboxError, host_flag: &str) -> String {
        format!(
            "{err}\nbower: without the sandbox, `{host_flag}` runs the book's code on this \
             machine, as you; pass it only for code whose every author you trust"
        )
    }

    /// The warning `verify --record` prints once under the sandbox on macOS
    /// (EPIC-30 Q3), before anything is recorded; `None` anywhere else.
    #[must_use]
    pub fn record_warning(on_macos: bool, record: bool) -> Option<&'static str> {
        (on_macos && record).then_some(
            "bower: recording inside a Linux container on macOS: output that names the \
             platform may differ from what a reader on macOS sees",
        )
    }

    /// A container name no other command of this process has used.
    fn next_name(&self) -> String {
        static SERIAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let serial = SERIAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        format!("bower-{}-{serial}", self.owner)
    }

    /// Whether `run` ended because the engine failed, not the command: exit
    /// code 125 for both podman and docker, or 126 with one of podman's own
    /// messages last in `output`. Those two are races podman loses when
    /// containers start at once: crun cannot set the container up, or `--rm`
    /// removes a quick container before podman reads its status. A command
    /// that fakes either is read the same way, which fails closed: an error,
    /// never a pass.
    #[must_use]
    pub fn engine_failed(code: Option<i32>, output: &str) -> bool {
        match code {
            Some(125) => true,
            Some(126) => output.lines().next_back().is_some_and(|last| {
                last.starts_with("Error: ")
                    && (last.ends_with(": OCI runtime error")
                        || last.ends_with(": no such container"))
            }),
            _ => false,
        }
    }

    /// How many times one command is started before an engine failure is
    /// reported. Podman 5.1 in its macOS VM lost about one start in twenty
    /// with four at once, and its client drops a request now and then (125).
    /// A real refusal is repeated too, which costs a second.
    const STARTS: u32 = 5;

    /// Refuse a path `--volume` would misread.
    fn mountable(path: &Path) -> Result<(), VerifyError> {
        match path.to_str() {
            Some(text) if !text.contains(':') => Ok(()),
            _ => Err(VerifyError::Sandbox(SandboxError::UnsafePath(
                path.to_path_buf(),
            ))),
        }
    }

    /// Stop a timed-out command. Killing the engine's client does not stop
    /// its container, so ask the engine to kill it by name, give the client
    /// [`SandboxRunner::KILL_WAIT`] to see it go and remove it (`--rm`), and
    /// only then kill the client's process group. Each step is bounded, so a
    /// wedged engine cannot hang bower; a container that outlives all three
    /// carries the `bower.run` label for item 2e's sweep.
    fn stop(&self, name: &str, client: &mut std::process::Child) {
        if let Ok(mut kill) = Command::new(self.engine.program())
            .args(["kill", name])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            && !Self::exits_within(&mut kill, Self::KILL_WAIT)
        {
            let _ = kill.kill();
            let _ = kill.wait();
        }
        if !Self::exits_within(client, Self::KILL_WAIT) {
            HostRunner::kill_group(client);
        }
    }

    /// Whether `child` exits within `limit`.
    fn exits_within(child: &mut std::process::Child, limit: Duration) -> bool {
        let deadline = Instant::now() + limit;
        loop {
            match child.try_wait() {
                Ok(Some(_)) => return true,
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                _ => return false,
            }
        }
    }

    /// How long each step of [`SandboxRunner::stop`] may take.
    const KILL_WAIT: Duration = Duration::from_secs(10);

    /// Remove the containers a crashed bower left: those whose `bower.run`
    /// label names a process that is gone. Containers of a bower still
    /// running, this one included, are left alone, so two runs at once do
    /// not remove each other's. Run at the start of every sandboxed run.
    ///
    /// Returns how many it removed.
    ///
    /// # Errors
    ///
    /// [`SandboxError::EngineFailed`] if the engine cannot list containers.
    pub fn sweep(&self) -> Result<usize, SandboxError> {
        let failed = |output: String| SandboxError::EngineFailed {
            engine: self.engine,
            output,
        };
        let listing = Command::new(self.engine.program())
            .args(Self::ps_args())
            .stdin(Stdio::null())
            .output()
            .map_err(|e| failed(e.to_string()))?;
        if !listing.status.success() {
            return Err(failed(
                String::from_utf8_lossy(&listing.stderr).into_owned(),
            ));
        }
        let stale = Self::stale(
            &String::from_utf8_lossy(&listing.stdout),
            self.owner,
            Self::alive,
        );
        if stale.is_empty() {
            return Ok(0);
        }
        let removed = Command::new(self.engine.program())
            .args(["rm", "-f", "--"])
            .args(&stale)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| failed(e.to_string()))?;
        if removed.status.success() {
            Ok(stale.len())
        } else {
            Err(failed(
                String::from_utf8_lossy(&removed.stderr).into_owned(),
            ))
        }
    }

    /// Whether process `pid` exists, whoever owns it. `ps -p` rather than
    /// `kill -0`, which says no for another user's process.
    fn alive(pid: u32) -> bool {
        Command::new("ps")
            .args(["-p", &pid.to_string(), "-o", "pid="])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    /// The arguments that list every bower container as `<id> <name>`. The
    /// name holds the owner (`bower-<pid>-<n>`); the label would
    /// need `{{.Label}}`, which podman 4.9, Ubuntu 24.04's, does not have.
    #[must_use]
    pub fn ps_args() -> [&'static str; 6] {
        [
            "ps",
            "-a",
            "--filter",
            "label=bower.run",
            "--format",
            "{{.ID}} {{.Names}}",
        ]
    }

    /// The ids in `listing`, [`SandboxRunner::ps_args`]'s output, whose owner
    /// is neither `me` nor `alive`. A line that does not parse is skipped:
    /// a container bower cannot read the owner of is not bower's to remove.
    #[must_use]
    pub fn stale(listing: &str, me: u32, alive: impl Fn(u32) -> bool) -> Vec<String> {
        listing
            .lines()
            .filter_map(|line| {
                let (id, name) = line.trim().split_once(' ')?;
                let (owner, _) = name.trim().strip_prefix("bower-")?.split_once('-')?;
                let owner: u32 = owner.parse().ok()?;
                let id_ok = !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric());
                (id_ok && owner != me && !alive(owner)).then(|| id.to_string())
            })
            .collect()
    }

    /// The commands the fetch pass runs, in order, each in its own
    /// container: the toolchain, then the crates. A tree's own toolchain
    /// file is read by `rustup toolchain install` from the fetch copy; the
    /// repo's `toolchain` key arrives as `channel`; a tree that pins neither
    /// gets `stable` as the default, which the image lacks. A tree with no
    /// `Cargo.toml` fetches no crates, and needs nothing at all if it pins
    /// nothing.
    #[must_use]
    pub fn fetch_commands(pinned: bool, channel: Option<&str>, has_manifest: bool) -> Vec<String> {
        // `--no-self-update`: rustup lives in the image's read-only
        // `/usr/local/bin`, and checks it can write there after an install.
        const INSTALL: &str = "rustup toolchain install --no-self-update";
        let toolchain: Vec<String> = match (pinned, channel) {
            (true, _) => vec![INSTALL.to_string()],
            (false, Some(c)) => vec![format!("{INSTALL} {c}")],
            (false, None) if has_manifest => vec![
                format!("{INSTALL} stable"),
                "rustup default stable".to_string(),
            ],
            (false, None) => Vec::new(),
        };
        toolchain
            .into_iter()
            .chain(has_manifest.then(|| "cargo fetch".to_string()))
            .collect()
    }

    /// Run the fetch pass for `cmd`'s tree unless a copy with the same
    /// digest was already fetched (EPIC-30 § The fetch pass).
    ///
    /// # Errors
    ///
    /// [`SandboxError::ToolchainFile`] for a toolchain file or a repo
    /// `toolchain` the sandbox refuses, [`VerifyError::Toolchain`] when
    /// rustup fails, [`SandboxError::FetchFailed`] when `cargo fetch` does,
    /// and [`VerifyError::Io`] for the copy.
    fn prepare(&self, cmd: &BookCommand<'_>) -> Result<(), VerifyError> {
        let toolchain = fetch::ToolchainFile::checked(cmd.tree).map_err(VerifyError::Sandbox)?;
        // The repo's `toolchain` key, which `step_env` hands on only when the
        // tree pins none. It comes from `bower.toml`, so it is checked too.
        let channel = cmd
            .env
            .iter()
            .rev()
            .find(|(k, _)| *k == "RUSTUP_TOOLCHAIN")
            .map(|(_, v)| v.as_str());
        if let Some(c) = channel
            && !fetch::ToolchainFile::channel_ok(c)
        {
            return Err(VerifyError::Sandbox(SandboxError::ToolchainFile {
                file: PathBuf::from("bower.toml"),
                problem: format!("`toolchain = \"{c}\"` is not a release, beta or nightly"),
            }));
        }
        let io = |source| VerifyError::Io {
            path: cmd.tree.to_path_buf(),
            source,
        };
        let has_manifest = cmd.tree.join("Cargo.toml").is_file();
        let commands = Self::fetch_commands(toolchain.is_some(), channel, has_manifest);
        if commands.is_empty() {
            return Ok(());
        }

        let mut fetched = self
            .fetched
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let copy = crate::scratch::Scratch::new("bower-fetch-").map_err(io)?;
        let digest =
            fetch::FetchCopy::write(cmd.tree, toolchain.as_ref(), copy.path()).map_err(io)?;
        let key = format!("{digest} {}", channel.unwrap_or(""));
        if fetched.contains(&key) {
            return Ok(());
        }
        let env: Vec<(&str, String)> = channel
            .map(|c| ("RUSTUP_TOOLCHAIN", c.to_string()))
            .into_iter()
            .collect();
        for line in &commands {
            let target = copy.path().join("target");
            let out = self.run_in(
                &BookCommand {
                    line,
                    tree: copy.path(),
                    target_dir: &target,
                    env: &env,
                    timeout: cmd.timeout,
                    stdin: None,
                },
                Pass::Fetch,
            )?;
            if !out.success {
                return Err(if line.starts_with("cargo") {
                    VerifyError::Sandbox(SandboxError::FetchFailed {
                        tree: cmd.tree.to_path_buf(),
                        output: out.output,
                    })
                } else {
                    VerifyError::Toolchain {
                        tree: cmd.tree.to_path_buf(),
                        output: out.output,
                    }
                });
            }
        }
        fetched.insert(key);
        Ok(())
    }

    /// Run `cmd` in one container of `pass`.
    fn run_in(&self, cmd: &BookCommand<'_>, pass: Pass) -> Result<Outcome, VerifyError> {
        // Cargo makes its target directory when it first needs one; the
        // engine will not mount one that is not there yet.
        if pass == Pass::Run {
            std::fs::create_dir_all(cmd.target_dir).map_err(|source| VerifyError::Io {
                path: cmd.target_dir.to_path_buf(),
                source,
            })?;
        }
        Self::retrying(cmd.timeout, |timeout| {
            self.start(&BookCommand { timeout, ..*cmd }, pass)
        })?
        .map_err(|output| {
            VerifyError::Sandbox(SandboxError::EngineFailed {
                engine: self.engine,
                output,
            })
        })
    }

    /// Call `start` until the engine does not fail, at most
    /// [`SandboxRunner::STARTS`] times and never past `timeout` in all: each
    /// start is given what is left of it. The inner error is what the engine
    /// said the last time.
    fn retrying(
        timeout: Duration,
        mut start: impl FnMut(Duration) -> Result<(Outcome, Option<i32>), VerifyError>,
    ) -> Result<Result<Outcome, String>, VerifyError> {
        let began = Instant::now();
        let mut left = timeout;
        let mut starts = 1;
        loop {
            let (outcome, code) = start(left)?;
            if outcome.timed_out || !Self::engine_failed(code, &outcome.output) {
                return Ok(Ok(outcome));
            }
            let pause = Duration::from_millis(100) * starts;
            left = timeout.saturating_sub(began.elapsed() + pause);
            if starts == Self::STARTS || left.is_zero() {
                return Ok(Err(outcome.output));
            }
            std::thread::sleep(pause);
            starts += 1;
        }
    }

    /// Start one container for `cmd` and wait for it. Beside the outcome
    /// comes the engine's exit code.
    fn start(
        &self,
        cmd: &BookCommand<'_>,
        pass: Pass,
    ) -> Result<(Outcome, Option<i32>), VerifyError> {
        let name = self.next_name();
        let program = self.engine.program();
        let mut engine = Command::new(program);
        // The engine keeps the operator's environment: podman and docker need
        // theirs (`CONTAINER_HOST`, `DOCKER_HOST`, `XDG_RUNTIME_DIR`). The
        // container sees only the names `run_args` forwards, and the step's
        // values are set here, never on the command line.
        engine
            .args(self.run_args(cmd, &name, pass))
            .envs(cmd.env.iter().map(|(k, v)| (*k, v.as_str())));
        HostRunner::supervise(engine, cmd, program, |client| self.stop(&name, client))
    }

    /// The names of `parent`'s variables carried into the container:
    /// [`ChildEnv::KEEP`], less [`SandboxRunner::IMAGE_OWNS`].
    #[must_use]
    pub fn host_names(parent: impl IntoIterator<Item = (OsString, OsString)>) -> Vec<String> {
        let mut names: Vec<String> = ChildEnv::kept(parent)
            .into_iter()
            .filter_map(|(k, _)| k.into_string().ok())
            .filter(|k| !Self::IMAGE_OWNS.contains(&k.as_str()))
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// Kept by [`ChildEnv`] on the host, but set by the image or by bower
    /// inside the container: the host's values name paths that are not there.
    pub const IMAGE_OWNS: &[&str] = &["PATH", "HOME", "TMPDIR", "RUSTUP_HOME", "CARGO_HOME"];

    /// Where [`SandboxCache::rustup`] is mounted.
    pub const RUSTUP_HOME: &str = "/opt/rustup";

    /// Where [`SandboxCache::cargo`] is mounted.
    pub const CARGO_HOME: &str = "/opt/cargo";

    /// The container's `HOME`, a tmpfs.
    pub const HOME: &str = "/home/bower";
}

impl Runner for SandboxRunner {
    fn run(&self, cmd: &BookCommand<'_>) -> Result<Outcome, VerifyError> {
        // Before the engine: an empty line would run the image's own command.
        if cmd.line.split_whitespace().next().is_none() {
            return Err(VerifyError::EmptyCommand);
        }
        for path in [
            cmd.tree.to_path_buf(),
            cmd.target_dir.to_path_buf(),
            self.cache.rustup(),
            self.cache.cargo(),
        ] {
            Self::mountable(&path)?;
        }
        self.prepare(cmd)?;
        self.run_in(cmd, Pass::Run)
    }

    /// Where the cache is mounted, so the scrub turns `/opt/cargo` into
    /// `$CARGO_HOME`, as it turns the host's own on the host.
    fn cargo_home(&self) -> Option<PathBuf> {
        Some(PathBuf::from(Self::CARGO_HOME))
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod sandbox_tests {
    use super::*;

    struct Fx;

    impl Fx {
        const MINUTE: Duration = Duration::from_mins(1);
        const LOST: &'static str = "Error: x: OCI runtime error";

        /// A start that ended with `code` after printing `output`.
        fn ended(code: Option<i32>, output: &str) -> (Outcome, Option<i32>) {
            let outcome = Outcome {
                command: "true".to_string(),
                success: code == Some(0),
                timed_out: false,
                output: output.to_string(),
            };
            (outcome, code)
        }

        fn both(_: &str) -> bool {
            true
        }

        fn neither(_: &str) -> bool {
            false
        }

        fn docker_only(tool: &str) -> bool {
            tool == "docker"
        }
    }

    #[test]
    fn choose__podman_when_both_answer() {
        assert_eq!(Engine::choose(None, Fx::both).unwrap(), Engine::Podman);
    }

    #[test]
    fn choose__docker_when_podman_is_absent() {
        assert_eq!(
            Engine::choose(None, Fx::docker_only).unwrap(),
            Engine::Docker
        );
    }

    #[test]
    fn choose__the_variable_wins() {
        assert_eq!(
            Engine::choose(Some("docker"), Fx::both).unwrap(),
            Engine::Docker
        );
    }

    #[test]
    fn choose__an_empty_variable_is_unset() {
        // As `make sandbox-image`'s `$(or …)` reads it.
        assert_eq!(Engine::choose(Some(""), Fx::both).unwrap(), Engine::Podman);
    }

    #[test]
    fn choose__an_unknown_variable_is_an_error_not_a_fallback() {
        let err = Engine::choose(Some("lxc"), Fx::both).unwrap_err();
        assert!(matches!(&err, SandboxError::UnknownEngine(v) if v == "lxc"));
        let text = err.to_string();
        assert!(text.contains("BOWER_SANDBOX_ENGINE"), "{text}");
        assert!(text.contains("lxc"), "{text}");
    }

    #[test]
    fn choose__a_named_engine_that_is_absent_is_an_error_not_a_fallback() {
        let err = Engine::choose(Some("podman"), Fx::docker_only).unwrap_err();
        assert!(matches!(
            err,
            SandboxError::NoEngine {
                wanted: Some(Engine::Podman)
            }
        ));
    }

    #[test]
    fn choose__no_engine_names_the_install() {
        let err = Engine::choose(None, Fx::neither).unwrap_err();
        assert!(matches!(err, SandboxError::NoEngine { wanted: None }));
        let text = err.to_string();
        assert!(text.contains("brew install podman"), "{text}");
    }

    #[test]
    fn program__is_the_cli_name() {
        assert_eq!(Engine::Podman.program(), "podman");
        assert_eq!(Engine::Docker.program(), "docker");
    }

    #[test]
    fn image__is_the_tag_make_sandbox_image_builds() {
        assert_eq!(
            Engine::image(),
            format!("bower-sandbox:{}", env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn image_args__inspects_without_pulling() {
        assert_eq!(
            Engine::image_args("bower-sandbox:9.9.9"),
            ["image", "inspect", "bower-sandbox:9.9.9"]
        );
    }

    #[test]
    fn missing_image__names_make_sandbox_image_and_what_the_engine_said() {
        let text = SandboxError::MissingImage {
            engine: Engine::Podman,
            image: "bower-sandbox:9.9.9".into(),
            said: "Cannot connect to Podman".into(),
        }
        .to_string();
        assert!(text.contains("bower-sandbox:9.9.9"), "{text}");
        assert!(text.contains("make sandbox-image"), "{text}");
        assert!(text.contains("Cannot connect to Podman"), "{text}");
    }

    impl Fx {
        fn runner(engine: Engine) -> SandboxRunner {
            SandboxRunner {
                engine,
                image: "bower-sandbox:9.9.9".into(),
                cache: SandboxCache::at("/cache/sandbox"),
                limits: Limits::default(),
                host_names: vec!["LANG".into(), "USER".into()],
                user: (501, 20),
                owner: 4242,
                fetched: std::sync::Mutex::default(),
            }
        }

        const ENV: &[(&str, String)] = &[];

        fn cmd<'a>(line: &'a str, env: &'a [(&'a str, String)]) -> BookCommand<'a> {
            BookCommand {
                line,
                tree: Path::new("/scratch/tree"),
                target_dir: Path::new("/scratch/target"),
                env,
                timeout: std::time::Duration::from_secs(1),
                stdin: None,
            }
        }

        fn args(engine: Engine, pass: Pass) -> Vec<String> {
            Self::runner(engine).run_args(
                &Self::cmd("cargo test --quiet", Self::ENV),
                "bower-x",
                pass,
            )
        }

        /// Whether `args` holds `pair` side by side: a flag and its value.
        fn has(args: &[String], pair: &[&str]) -> bool {
            args.windows(pair.len())
                .any(|w| w.iter().zip(pair).all(|(a, b)| a == b))
        }
    }

    #[test]
    fn run_args__run_has_no_network() {
        assert!(Fx::has(
            &Fx::args(Engine::Podman, Pass::Run),
            &["--network", "none"]
        ));
    }

    #[test]
    fn run_args__fetch_keeps_the_network() {
        let args = Fx::args(Engine::Podman, Pass::Fetch);
        assert!(!args.iter().any(|a| a == "--network"), "{args:?}");
    }

    #[test]
    fn run_args__run_mounts_the_caches_read_only() {
        let args = Fx::args(Engine::Podman, Pass::Run);
        assert!(
            Fx::has(&args, &["--volume", "/cache/sandbox/rustup:/opt/rustup:ro"]),
            "{args:?}"
        );
        assert!(
            Fx::has(&args, &["--volume", "/cache/sandbox/cargo:/opt/cargo:ro"]),
            "{args:?}"
        );
    }

    #[test]
    fn run_args__fetch_mounts_the_caches_writable_and_no_target() {
        let args = Fx::args(Engine::Podman, Pass::Fetch);
        assert!(
            Fx::has(&args, &["--volume", "/cache/sandbox/rustup:/opt/rustup:rw"]),
            "{args:?}"
        );
        assert!(
            Fx::has(&args, &["--volume", "/cache/sandbox/cargo:/opt/cargo:rw"]),
            "{args:?}"
        );
        assert!(
            !args.iter().any(|a| a.contains("/scratch/target")),
            "{args:?}"
        );
    }

    #[test]
    fn run_args__tree_and_target_are_mounted_at_their_host_paths() {
        // So `Verifier::scrub_for` removes the same strings it does on the host.
        let args = Fx::args(Engine::Podman, Pass::Run);
        assert!(
            Fx::has(&args, &["--volume", "/scratch/tree:/scratch/tree:rw"]),
            "{args:?}"
        );
        assert!(
            Fx::has(&args, &["--volume", "/scratch/target:/scratch/target:rw"]),
            "{args:?}"
        );
        assert!(Fx::has(&args, &["--workdir", "/scratch/tree"]), "{args:?}");
        assert!(
            Fx::has(&args, &["--env", "CARGO_TARGET_DIR=/scratch/target"]),
            "{args:?}"
        );
    }

    #[test]
    fn run_args__offline_only_on_run() {
        let offline = ["--env", "CARGO_NET_OFFLINE=true"];
        assert!(Fx::has(&Fx::args(Engine::Podman, Pass::Run), &offline));
        assert!(!Fx::has(&Fx::args(Engine::Podman, Pass::Fetch), &offline));
    }

    #[test]
    fn run_args__the_caches_are_the_homes_inside() {
        let args = Fx::args(Engine::Podman, Pass::Run);
        assert!(
            Fx::has(&args, &["--env", "RUSTUP_HOME=/opt/rustup"]),
            "{args:?}"
        );
        assert!(
            Fx::has(&args, &["--env", "CARGO_HOME=/opt/cargo"]),
            "{args:?}"
        );
        assert!(Fx::has(&args, &["--env", "HOME=/home/bower"]), "{args:?}");
    }

    #[test]
    fn run_args__is_hardened_on_both_passes() {
        for pass in [Pass::Run, Pass::Fetch] {
            let args = Fx::args(Engine::Podman, pass);
            assert_eq!(args[..2], ["run", "--rm"], "{args:?}");
            for pair in [
                &["--name", "bower-x"][..],
                &["--label", "bower.run=4242"],
                &["--read-only"],
                &["--cap-drop", "ALL"],
                &["--security-opt", "no-new-privileges"],
                &["--memory", "4g"],
                &["--cpus", "1"],
                &["--pids-limit", "512"],
                &["--tmpfs", "/tmp"],
                &["--tmpfs", "/home/bower"],
            ] {
                assert!(Fx::has(&args, pair), "{pass:?} lacks {pair:?}: {args:?}");
            }
        }
    }

    #[test]
    fn run_args__podman_keeps_the_callers_id_and_docker_names_it() {
        let podman = Fx::args(Engine::Podman, Pass::Run);
        assert!(Fx::has(&podman, &["--userns", "keep-id"]), "{podman:?}");
        assert!(!podman.iter().any(|a| a == "--user"), "{podman:?}");
        let docker = Fx::args(Engine::Docker, Pass::Run);
        assert!(Fx::has(&docker, &["--user", "501:20"]), "{docker:?}");
        assert!(!docker.iter().any(|a| a == "--userns"), "{docker:?}");
    }

    #[test]
    fn run_args__the_command_is_split_not_handed_to_a_shell() {
        // As `HostRunner` runs it, so a verdict cannot differ by runner. The
        // `sh` only joins the streams: its script is fixed, and the book's
        // words are its arguments, which it never parses.
        let cmd = Fx::cmd("cargo test && echo $HOME", Fx::ENV);
        for pass in [Pass::Run, Pass::Fetch] {
            let args = Fx::runner(Engine::Podman).run_args(&cmd, "bower-x", pass);
            let image = args.iter().position(|a| a == "bower-sandbox:9.9.9");
            assert_eq!(
                args[image.unwrap() + 1..],
                [
                    "/bin/sh",
                    "-c",
                    r#"exec "$@" 2>&1"#,
                    "sh",
                    "cargo",
                    "test",
                    "&&",
                    "echo",
                    "$HOME"
                ],
                "{pass:?}: {args:?}"
            );
        }
    }

    #[test]
    fn run_args__variables_go_by_name_never_by_value() {
        let env = [("API_TOKEN", "s3cret".to_string())];
        let args =
            Fx::runner(Engine::Podman).run_args(&Fx::cmd("make", &env), "bower-x", Pass::Run);
        assert!(Fx::has(&args, &["--env", "API_TOKEN"]), "{args:?}");
        assert!(Fx::has(&args, &["--env", "LANG"]), "{args:?}");
        assert!(Fx::has(&args, &["--env", "USER"]), "{args:?}");
        assert!(!args.iter().any(|a| a.contains("s3cret")), "{args:?}");
    }

    #[test]
    fn run_args__bowers_own_settings_come_after_the_books() {
        // The engine takes the last `--env` for a name, as `step_env`'s caller
        // does on the host: a book naming CARGO_HOME must not point the
        // container at the host's.
        let env = [("CARGO_HOME", String::new()), ("HOME", String::new())];
        let args =
            Fx::runner(Engine::Podman).run_args(&Fx::cmd("make", &env), "bower-x", Pass::Run);
        let last = |prefix: &str| {
            args.iter()
                .rposition(|a| a == prefix || a.starts_with(&format!("{prefix}=")))
                .map(|i| args[i].as_str())
        };
        assert_eq!(
            last("CARGO_HOME"),
            Some("CARGO_HOME=/opt/cargo"),
            "{args:?}"
        );
        assert_eq!(last("HOME"), Some("HOME=/home/bower"), "{args:?}");
    }

    #[test]
    fn run_args__a_book_cannot_forward_what_the_image_owns() {
        // The host's PATH or TMPDIR names directories the container lacks.
        let env = [("PATH", String::new()), ("TMPDIR", String::new())];
        let args =
            Fx::runner(Engine::Podman).run_args(&Fx::cmd("make", &env), "bower-x", Pass::Run);
        assert!(!Fx::has(&args, &["--env", "PATH"]), "{args:?}");
        assert!(!Fx::has(&args, &["--env", "TMPDIR"]), "{args:?}");
    }

    #[test]
    fn run_args__interactive_only_with_stdin() {
        let runner = Fx::runner(Engine::Podman);
        let mut cmd = Fx::cmd("pkio", Fx::ENV);
        let args = runner.run_args(&cmd, "bower-x", Pass::Run);
        assert!(!args.iter().any(|a| a == "--interactive"), "{args:?}");
        cmd.stdin = Some("deal\n");
        let args = runner.run_args(&cmd, "bower-x", Pass::Run);
        assert!(args.iter().any(|a| a == "--interactive"), "{args:?}");
    }

    #[test]
    fn host_names__only_the_allowlist_and_none_the_image_owns() {
        let parent = [
            "GITHUB_TOKEN",
            "PATH",
            "HOME",
            "LANG",
            "LC_ALL",
            "USER",
            "CARGO_HOME",
            "TMPDIR",
        ]
        .map(|n| (OsString::from(n), OsString::from("v")));
        assert_eq!(
            SandboxRunner::host_names(parent),
            ["LANG", "LC_ALL", "USER"]
        );
    }

    #[test]
    fn run__a_blank_line_is_refused_before_any_engine_runs() {
        let err = Fx::runner(Engine::Podman)
            .run(&Fx::cmd("  ", Fx::ENV))
            .unwrap_err();
        assert!(matches!(err, VerifyError::EmptyCommand), "{err}");
    }

    #[test]
    fn run__a_tree_holding_a_colon_is_refused() {
        let mut cmd = Fx::cmd("make", Fx::ENV);
        cmd.tree = Path::new("/scratch/a:b");
        let err = Fx::runner(Engine::Podman).run(&cmd).unwrap_err();
        assert!(
            matches!(&err, VerifyError::Sandbox(SandboxError::UnsafePath(p)) if p == Path::new("/scratch/a:b")),
            "{err}"
        );
    }

    #[test]
    fn run__a_cache_holding_a_colon_is_refused() {
        let mut runner = Fx::runner(Engine::Podman);
        runner.cache = SandboxCache::at("/cache:x");
        let err = runner.run(&Fx::cmd("make", Fx::ENV)).unwrap_err();
        assert!(
            matches!(err, VerifyError::Sandbox(SandboxError::UnsafePath(_))),
            "{err}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn run__a_target_that_is_not_utf8_is_refused() {
        use std::os::unix::ffi::OsStrExt;
        let target = Path::new(std::ffi::OsStr::from_bytes(b"/scratch/t\xff"));
        let mut cmd = Fx::cmd("make", Fx::ENV);
        cmd.target_dir = target;
        let err = Fx::runner(Engine::Podman).run(&cmd).unwrap_err();
        assert!(
            matches!(err, VerifyError::Sandbox(SandboxError::UnsafePath(_))),
            "{err}"
        );
    }

    #[test]
    fn next_name__is_new_each_time_and_carries_the_owner() {
        let runner = Fx::runner(Engine::Podman);
        let (a, b) = (runner.next_name(), runner.next_name());
        assert_ne!(a, b);
        assert!(a.starts_with("bower-4242-"), "{a}");
    }

    #[test]
    fn cargo_home__is_where_the_cache_is_mounted() {
        assert_eq!(
            Fx::runner(Engine::Podman).cargo_home(),
            Some(PathBuf::from("/opt/cargo"))
        );
    }

    #[test]
    fn ps_args__lists_bower_containers_with_their_owner() {
        assert_eq!(
            SandboxRunner::ps_args(),
            [
                "ps",
                "-a",
                "--filter",
                "label=bower.run",
                "--format",
                "{{.ID}} {{.Names}}",
            ]
        );
    }

    #[test]
    fn stale__only_containers_whose_owner_is_gone() {
        let listing = "aaa111 bower-100-0\nbbb222 bower-200-7\nccc333 bower-300-1\n";
        let alive = |pid| pid == 200;
        assert_eq!(SandboxRunner::stale(listing, 300, alive), ["aaa111"]);
    }

    #[test]
    fn stale__skips_what_it_cannot_read() {
        // No name, a name bower does not give, an owner that is not a number,
        // an id that could pass for an option, and a blank line.
        let listing = "aaa111\nbbb222 other-100-0\nccc333 bower-x-0\n\
                       -rf bower-100-0\n\nddd444 bower-100-0\n";
        assert_eq!(SandboxRunner::stale(listing, 1, |_| false), ["ddd444"]);
    }

    #[test]
    #[ignore = "needs podman or docker, and make sandbox-image"]
    fn sandbox__sweep_removes_only_what_a_dead_bower_left() {
        let live = Live::new();
        let engine = live.runner.engine.program();
        // A process id that was just used and is gone.
        let mut gone = std::process::Command::new("true").spawn().unwrap();
        let dead = gone.id();
        gone.wait().unwrap();
        let create = |owner: u32| {
            let out = std::process::Command::new(engine)
                .args(["create", "--name"])
                .arg(format!("bower-{owner}-0"))
                .arg("--label")
                .arg(format!("bower.run={owner}"))
                .args([Engine::image().as_str(), "true"])
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        };
        let orphan = create(dead);
        let mine = create(live.runner.owner);
        let exists = |id: &str| {
            std::process::Command::new(engine)
                .args(["container", "inspect", id])
                .output()
                .unwrap()
                .status
                .success()
        };
        // Owned by this test: `owner` is a made-up id, so pin it as alive by
        // sweeping as that owner.
        let removed = live.runner.sweep().unwrap();
        let (orphan_left, mine_left) = (exists(&orphan), exists(&mine));
        let _ = std::process::Command::new(engine)
            .args(["rm", "-f", &orphan, &mine])
            .output();
        assert!(removed >= 1, "{removed}");
        assert!(!orphan_left, "the dead bower's container is still there");
        assert!(mine_left, "this bower's own container was removed");
    }

    #[cfg(unix)]
    #[test]
    fn open_at__creates_both_homes_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let under = tempfile::tempdir().unwrap();
        let cache = SandboxCache::open_at(&under.path().join("sandbox")).unwrap();
        for dir in [cache.root.clone(), cache.rustup(), cache.cargo()] {
            let mode = std::fs::metadata(&dir).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700, "{}", dir.display());
        }
        // A second open finds them there and accepts them.
        SandboxCache::open_at(&under.path().join("sandbox")).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn open_at__refuses_a_home_others_can_write() {
        use std::os::unix::fs::PermissionsExt;
        let under = tempfile::tempdir().unwrap();
        let root = under.path().join("sandbox");
        SandboxCache::open_at(&root).unwrap();
        std::fs::set_permissions(root.join("cargo"), std::fs::Permissions::from_mode(0o777))
            .unwrap();
        let err = SandboxCache::open_at(&root).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied, "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn open_at__refuses_a_home_that_is_a_link() {
        let under = tempfile::tempdir().unwrap();
        let root = under.path().join("sandbox");
        std::fs::create_dir(&root).unwrap();
        std::fs::set_permissions(&root, std::os::unix::fs::PermissionsExt::from_mode(0o700))
            .unwrap();
        let elsewhere = under.path().join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, root.join("rustup")).unwrap();
        let err = SandboxCache::open_at(&root).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied, "{err}");
    }

    #[test]
    fn fetch_commands__a_tree_that_pins_its_toolchain() {
        assert_eq!(
            SandboxRunner::fetch_commands(true, None, true),
            ["rustup toolchain install --no-self-update", "cargo fetch"]
        );
        assert_eq!(
            SandboxRunner::fetch_commands(true, None, false),
            ["rustup toolchain install --no-self-update"]
        );
    }

    #[test]
    fn fetch_commands__the_repos_toolchain_key() {
        assert_eq!(
            SandboxRunner::fetch_commands(false, Some("1.98.1"), true),
            [
                "rustup toolchain install --no-self-update 1.98.1",
                "cargo fetch"
            ]
        );
    }

    #[test]
    fn fetch_commands__no_pin_gets_stable_and_no_manifest_needs_nothing() {
        assert_eq!(
            SandboxRunner::fetch_commands(false, None, true),
            [
                "rustup toolchain install --no-self-update stable",
                "rustup default stable",
                "cargo fetch"
            ]
        );
        assert_eq!(
            SandboxRunner::fetch_commands(false, None, false),
            Vec::<String>::new()
        );
    }

    #[test]
    fn run__a_refused_toolchain_file_stops_before_the_engine() {
        let tree = tempfile::tempdir().unwrap();
        std::fs::write(
            tree.path().join("rust-toolchain.toml"),
            "[toolchain]\npath = \"/x\"\n",
        )
        .unwrap();
        let mut cmd = Fx::cmd("cargo check", Fx::ENV);
        cmd.tree = tree.path();
        let err = Fx::runner(Engine::Podman).run(&cmd).unwrap_err();
        assert!(
            matches!(
                err,
                VerifyError::Sandbox(SandboxError::ToolchainFile { .. })
            ),
            "{err}"
        );
    }

    #[test]
    fn run__a_repo_toolchain_that_is_not_a_channel_stops_before_the_engine() {
        let tree = tempfile::tempdir().unwrap();
        let env = [("RUSTUP_TOOLCHAIN", "my-own".to_string())];
        let mut cmd = Fx::cmd("cargo check", &env);
        cmd.tree = tree.path();
        let err = Fx::runner(Engine::Podman).run(&cmd).unwrap_err();
        assert!(
            matches!(&err, VerifyError::Sandbox(SandboxError::ToolchainFile { problem, .. }) if problem.contains("my-own")),
            "{err}"
        );
    }

    #[test]
    #[ignore = "needs podman or docker, make sandbox-image, and the network"]
    fn sandbox__fetches_once_then_builds_offline() {
        // A real crate with a real dependency, pinned to a toolchain the
        // fetch pass installs into the per-user sandbox cache.
        let dir = tempfile::tempdir().unwrap();
        let (tree, target) = (dir.path().join("tree"), dir.path().join("target"));
        for (path, text) in [
            (
                "Cargo.toml",
                "[package]\nname = \"t\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
                 [dependencies]\nitoa = \"=1.0.11\"\n",
            ),
            (
                "src/main.rs",
                "fn main() { println!(\"{}\", itoa::Buffer::new().format(42)); }\n",
            ),
            (
                "rust-toolchain.toml",
                "[toolchain]\nchannel = \"1.85.0\"\nprofile = \"minimal\"\n",
            ),
            ("build.rs", "fn main() {}\n"),
        ] {
            let file = tree.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        std::fs::create_dir_all(&target).unwrap();
        let engine = Engine::detect().unwrap();
        let runner = SandboxRunner::new(
            engine,
            Engine::image(),
            SandboxCache::open().unwrap(),
            Limits::default(),
        )
        .unwrap();
        let run = |line: &str| {
            runner
                .run(&BookCommand {
                    line,
                    tree: &tree,
                    target_dir: &target,
                    env: &[],
                    timeout: std::time::Duration::from_mins(15),
                    stdin: None,
                })
                .unwrap()
        };
        let out = run("cargo run --quiet");
        assert!(out.success, "{}", out.output);
        assert_eq!(out.output, "42\n");
        // `cargo run` wrote the tree a `Cargo.lock`, which changes the fetch
        // copy, so the next command fetches once more. After that the tree
        // stands still, and so does the fetch.
        let out = run("rustc --version");
        assert!(out.output.starts_with("rustc 1.85.0"), "{}", out.output);
        let fetches = runner.fetched.lock().unwrap().len();
        run("rustc --version");
        assert_eq!(runner.fetched.lock().unwrap().len(), fetches);
    }

    #[test]
    fn runner_kind__parses_host_and_sandbox_only() {
        assert_eq!("host".parse::<RunnerKind>().unwrap(), RunnerKind::Host);
        assert_eq!(
            "sandbox".parse::<RunnerKind>().unwrap(),
            RunnerKind::Sandbox
        );
        let err = "vm".parse::<RunnerKind>().unwrap_err();
        assert!(
            err.contains("vm") && err.contains("host") && err.contains("sandbox"),
            "{err}"
        );
    }

    #[test]
    fn for_verify__the_host_unless_asked() {
        assert_eq!(
            RunnerKind::for_verify(None, None).unwrap(),
            RunnerKind::Host
        );
        assert_eq!(
            RunnerKind::for_verify(None, Some("")).unwrap(),
            RunnerKind::Host
        );
        assert_eq!(
            RunnerKind::for_verify(None, Some("sandbox")).unwrap(),
            RunnerKind::Sandbox
        );
    }

    #[test]
    fn for_verify__the_flag_wins_over_the_variable() {
        assert_eq!(
            RunnerKind::for_verify(Some(RunnerKind::Host), Some("sandbox")).unwrap(),
            RunnerKind::Host
        );
        assert_eq!(
            RunnerKind::for_verify(Some(RunnerKind::Sandbox), Some("host")).unwrap(),
            RunnerKind::Sandbox
        );
    }

    #[test]
    fn for_verify__an_unknown_variable_is_an_error() {
        let err = RunnerKind::for_verify(None, Some("vm")).unwrap_err();
        assert!(matches!(&err, SandboxError::UnknownRunner(v) if v == "vm"));
        let text = err.to_string();
        assert!(
            text.contains("BOWER_RUNNER") && text.contains("vm"),
            "{text}"
        );
    }

    #[test]
    fn verify_cache__the_sandbox_never_shares_the_hosts_targets() {
        assert_eq!(RunnerKind::Host.verify_cache(), "verify");
        assert_ne!(
            RunnerKind::Sandbox.verify_cache(),
            RunnerKind::Host.verify_cache()
        );
        let work = Path::new("/w");
        assert_eq!(RunnerKind::Host.work_targets(work), work);
        assert_ne!(RunnerKind::Sandbox.work_targets(work), work);
        assert!(RunnerKind::Sandbox.work_targets(work).starts_with(work));
    }

    #[test]
    fn for_branch_report__the_sandbox_unless_the_operator_says_otherwise() {
        assert_eq!(RunnerKind::for_branch_report(false), RunnerKind::Sandbox);
        assert_eq!(RunnerKind::for_branch_report(true), RunnerKind::Host);
    }

    #[test]
    fn notice__only_for_docker() {
        assert_eq!(Engine::Podman.notice(), None);
        let text = Engine::Docker.notice().unwrap();
        assert!(text.contains("docker") && text.contains("root"), "{text}");
    }

    #[test]
    fn refusal__names_both_ways_out() {
        let text = SandboxRunner::refusal(
            &SandboxError::NoEngine { wanted: None },
            "--run-fetched-code",
        );
        assert!(text.contains("brew install podman"), "{text}");
        assert!(text.contains("--run-fetched-code"), "{text}");
    }

    #[test]
    fn record_warning__only_recording_on_macos() {
        let text = SandboxRunner::record_warning(true, true).unwrap();
        assert!(text.contains("macOS") && text.contains("Linux"), "{text}");
        assert_eq!(SandboxRunner::record_warning(true, false), None);
        assert_eq!(SandboxRunner::record_warning(false, true), None);
    }

    #[test]
    fn ready__refuses_an_image_that_reads_as_an_option() {
        for image in ["", "--privileged"] {
            let err = SandboxRunner::ready(Some(image)).unwrap_err();
            assert!(matches!(err, SandboxError::BadImage(_)), "{image:?}: {err}");
        }
    }

    #[test]
    fn errors__say_what_to_do() {
        let text = SandboxError::BadImage("-x".into()).to_string();
        assert!(text.contains("-x"), "{text}");
        let text = SandboxError::Cache(std::io::Error::other("owned by another user")).to_string();
        assert!(text.contains("owned by another user"), "{text}");
    }

    #[test]
    #[ignore = "needs podman or docker, and make sandbox-image"]
    fn sandbox__ready_with_the_built_image_and_not_without() {
        let runner = SandboxRunner::ready(None).unwrap();
        assert_eq!(runner.owner, std::process::id());
        let err = SandboxRunner::ready(Some("bower-sandbox:0.0.0-never-built")).unwrap_err();
        assert!(matches!(err, SandboxError::MissingImage { .. }), "{err}");
    }

    #[test]
    fn engine_failed__on_125_whatever_was_printed() {
        assert!(SandboxRunner::engine_failed(Some(125), ""));
        for code in [Some(0), Some(1), Some(126), Some(127), None] {
            assert!(!SandboxRunner::engine_failed(code, ""), "{code:?}");
        }
    }

    #[test]
    fn engine_failed__on_126_only_with_the_engines_own_message() {
        // Both seen on podman 5.1.1 when four containers start at once.
        for said in [
            "Error: preparing container 99eb for attach: crun: write to \
             `/proc/sys/net/ipv4/ping_group_range`: Invalid argument: OCI runtime error\n",
            "Error: wait for container: no container with name or ID \"e765\" found: \
             no such container\n",
        ] {
            assert!(SandboxRunner::engine_failed(Some(126), said), "{said}");
            // The same words from a command that ended any other way are its own.
            assert!(!SandboxRunner::engine_failed(Some(1), said), "{said}");
        }
        // A command that is there but cannot be executed is the book's.
        assert!(!SandboxRunner::engine_failed(
            Some(126),
            "sh: 1: ./x: Permission denied\n"
        ));
    }

    #[test]
    fn retrying__starts_again_after_an_engine_failure_and_stops_at_a_verdict() {
        for lost in [125, 126] {
            let mut codes = vec![Some(1), Some(lost), Some(lost)];
            let out = SandboxRunner::retrying(Fx::MINUTE, |_| {
                Ok(Fx::ended(codes.pop().unwrap(), Fx::LOST))
            });
            // The third start is the book's own failure: a verdict, not retried.
            assert!(!out.unwrap().unwrap().success);
            assert_eq!(codes, Vec::<Option<i32>>::new());
        }
    }

    #[test]
    fn retrying__gives_up_with_what_the_engine_said() {
        let mut starts = 0;
        let out = SandboxRunner::retrying(Fx::MINUTE, |_| {
            starts += 1;
            Ok(Fx::ended(Some(125), Fx::LOST))
        });
        assert_eq!(out.unwrap().unwrap_err(), Fx::LOST);
        assert_eq!(starts, SandboxRunner::STARTS);
    }

    #[test]
    fn retrying__never_outlives_the_commands_timeout() {
        // A ref that fakes an engine failure must not buy itself more time.
        let timeout = Duration::from_millis(250);
        let mut given = Vec::new();
        let out = SandboxRunner::retrying(timeout, |left| {
            given.push(left);
            std::thread::sleep(Duration::from_millis(100));
            Ok(Fx::ended(Some(126), Fx::LOST))
        });
        assert!(out.unwrap().is_err());
        assert!(given.len() < SandboxRunner::STARTS as usize, "{given:?}");
        assert!(given.windows(2).all(|w| w[1] < w[0]), "{given:?}");
    }

    #[test]
    fn engine_failed__quotes_the_engine() {
        let text = SandboxError::EngineFailed {
            engine: Engine::Podman,
            output: "Error: no such image".into(),
        }
        .to_string();
        assert!(text.contains("podman"), "{text}");
        assert!(text.contains("no such image"), "{text}");
    }

    #[test]
    fn new__carries_this_process_and_no_secret() {
        let runner = SandboxRunner::new(
            Engine::Docker,
            "img",
            SandboxCache::at("/c"),
            Limits::default(),
        )
        .unwrap();
        assert_eq!(runner.owner, std::process::id());
        assert!(
            !runner.host_names.iter().any(|n| n == "PATH"),
            "{:?}",
            runner.host_names
        );
    }

    /// A tree, target and cache under a temp directory, and a runner on the
    /// engine this machine has, under an owner label of its own.
    struct Live {
        dir: tempfile::TempDir,
        runner: SandboxRunner,
    }

    impl Live {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            for sub in ["tree", "target", "cache/rustup", "cache/cargo"] {
                std::fs::create_dir_all(dir.path().join(sub)).unwrap();
            }
            let engine = Engine::detect().unwrap();
            engine.require_image(&Engine::image()).unwrap();
            let mut runner = SandboxRunner::new(
                engine,
                Engine::image(),
                SandboxCache::at(dir.path().join("cache")),
                Limits::default(),
            )
            .unwrap();
            // Unique to this test, so the leftover check sees only its own.
            runner.owner = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .subsec_nanos();
            Self { dir, runner }
        }

        fn run(
            &self,
            line: &str,
            env: &[(&str, String)],
            stdin: Option<&str>,
            secs: u64,
        ) -> Outcome {
            let tree = self.dir.path().join("tree");
            let target = self.dir.path().join("target");
            self.runner
                .run(&BookCommand {
                    line,
                    tree: &tree,
                    target_dir: &target,
                    env,
                    timeout: std::time::Duration::from_secs(secs),
                    stdin,
                })
                .unwrap()
        }

        /// Containers still carrying this runner's label.
        fn leftovers(&self) -> String {
            let out = std::process::Command::new(self.runner.engine.program())
                .args(["ps", "-a", "-q", "--filter"])
                .arg(format!("label=bower.run={}", self.runner.owner))
                .output()
                .unwrap();
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        }
    }

    #[test]
    #[ignore = "needs podman or docker, and make sandbox-image"]
    fn sandbox__runs_a_command_and_reads_its_output() {
        let live = Live::new();
        let out = live.run("echo hello", Fx::ENV, None, 60);
        assert!(out.success, "{}", out.output);
        assert_eq!(out.output, "hello\n");
        assert_eq!(live.leftovers(), "");
    }

    #[test]
    #[ignore = "needs podman or docker, and make sandbox-image"]
    fn sandbox__a_failing_command_is_an_outcome() {
        let out = Live::new().run("false", Fx::ENV, None, 60);
        assert!(!out.success);
        assert!(!out.timed_out);
    }

    #[test]
    #[ignore = "needs podman or docker, and make sandbox-image"]
    fn sandbox__output_keeps_its_lines_whole_and_in_order() {
        // The engine carries stdout and stderr apart and joins them again
        // outside. Cargo's stderr used to land inside a libtest result line,
        // and the test it named then "never ran" (CI, 24 December 2026).
        const ROUNDS: usize = 4000;
        let live = Live::new();
        std::fs::write(
            live.dir.path().join("tree/mix.sh"),
            format!(
                "i=0\nwhile [ $i -lt {ROUNDS} ]; do\n\
                 echo \"     Running tests/n$i.rs\" >&2\n\
                 printf 'test n%s ... ' $i; echo FAILED\n\
                 i=$((i+1))\ndone\n"
            ),
        )
        .unwrap();
        let out = live.run("sh mix.sh", Fx::ENV, None, 60);
        assert!(out.success, "{}", out.output);
        let wrong = (0..ROUNDS)
            .flat_map(|i| {
                [
                    format!("     Running tests/n{i}.rs"),
                    format!("test n{i} ... FAILED"),
                ]
            })
            .zip(out.output.lines())
            .find(|(want, got)| want != got);
        assert_eq!(wrong, None);
        assert_eq!(out.output.lines().count(), 2 * ROUNDS);
    }

    #[test]
    #[ignore = "needs podman or docker, and make sandbox-image"]
    fn sandbox__a_command_the_image_lacks_is_an_outcome() {
        // `sh` reports it now, not the engine: still a failure of the command
        // that names it, never of the engine.
        let out = Live::new().run("no-such-program --flag", Fx::ENV, None, 60);
        assert!(!out.success);
        assert!(out.output.contains("no-such-program"), "{}", out.output);
    }

    #[test]
    #[ignore = "needs podman or docker, and make sandbox-image"]
    fn sandbox__many_quick_commands_at_once_all_succeed() {
        // What `verify`'s four workers do. Podman loses some of these races;
        // none may reach the book as a failure.
        let live = Live::new();
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    for _ in 0..20 {
                        let out = live.run("true", Fx::ENV, None, 60);
                        assert!(out.success, "{}", out.output);
                    }
                });
            }
        });
    }

    #[test]
    #[ignore = "needs podman or docker, and make sandbox-image"]
    fn sandbox__feeds_its_input() {
        let out = Live::new().run("cat", Fx::ENV, Some("deal\n"), 60);
        assert_eq!(out.output, "deal\n");
    }

    #[test]
    #[ignore = "needs podman or docker, and make sandbox-image"]
    fn sandbox__a_step_variable_reaches_the_container() {
        let env = [("BOWER_PROBE", "from-the-step".to_string())];
        let out = Live::new().run("printenv BOWER_PROBE", &env, None, 60);
        assert_eq!(out.output, "from-the-step\n");
    }

    #[test]
    #[ignore = "needs podman or docker, and make sandbox-image"]
    fn sandbox__a_timeout_kills_the_container() {
        let live = Live::new();
        let started = std::time::Instant::now();
        let out = live.run("sleep 60", Fx::ENV, None, 3);
        assert!(out.timed_out, "{}", out.output);
        assert!(!out.success);
        assert!(
            started.elapsed() < std::time::Duration::from_secs(30),
            "{:?}",
            started.elapsed()
        );
        assert_eq!(live.leftovers(), "");
    }

    #[test]
    #[ignore = "needs podman or docker"]
    fn sandbox__require_image_refuses_a_tag_nobody_built() {
        let engine = Engine::detect().unwrap();
        let err = engine
            .require_image("bower-sandbox:0.0.0-never-built")
            .unwrap_err();
        assert!(matches!(err, SandboxError::MissingImage { .. }), "{err}");
    }
}
