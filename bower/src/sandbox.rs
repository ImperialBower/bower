//! Running book code in a container (EPIC-30).
//!
//! [`Engine`] is the container CLI: podman first, docker as the fallback
//! (EPIC-30 Q1). The image is built locally by `make sandbox-image` and never
//! pulled (Q2), so [`Engine::require_image`] refuses rather than fetch one.

use std::fmt;

use crate::publish::Publish;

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
