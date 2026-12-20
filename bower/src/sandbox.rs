//! Running book code in a container (EPIC-30).
//!
//! [`Engine`] is the container CLI: podman first, docker as the fallback
//! (EPIC-30 Q1). The image is built locally by `make sandbox-image` and never
//! pulled (Q2), so [`Engine::require_image`] refuses rather than fetch one.
//! [`SandboxRunner`] turns one [`BookCommand`] into one `run` of that image.

use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};

use crate::child_env::ChildEnv;
use crate::publish::Publish;
use crate::runner::BookCommand;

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

    /// The variable that picks the engine, the one `make sandbox-image` reads.
    pub const VARIABLE: &str = "BOWER_SANDBOX_ENGINE";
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
    /// A cache rooted at `root`, taken as given.
    #[must_use]
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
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
#[derive(Clone, Debug)]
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
}

impl SandboxRunner {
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
        args.extend(cmd.line.split_whitespace().map(str::to_string));
        args
    }

    /// A path as the engine's arguments spell it. Item 2c refuses a tree,
    /// target or cache whose path is not UTF-8 or holds a `:`, which
    /// `--volume` would split on, before it gets here.
    fn path(path: &Path) -> String {
        path.to_string_lossy().into_owned()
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

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod sandbox_tests {
    use super::*;

    struct Fx;

    impl Fx {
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
        // As `HostRunner` runs it, so a verdict cannot differ by runner.
        let args = Fx::args(Engine::Podman, Pass::Run);
        assert_eq!(
            args[args.len() - 4..],
            ["bower-sandbox:9.9.9", "cargo", "test", "--quiet"],
            "{args:?}"
        );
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
    #[ignore = "needs podman or docker"]
    fn sandbox__require_image_refuses_a_tag_nobody_built() {
        let engine = Engine::detect().unwrap();
        let err = engine
            .require_image("bower-sandbox:0.0.0-never-built")
            .unwrap_err();
        assert!(matches!(err, SandboxError::MissingImage { .. }), "{err}");
    }
}
