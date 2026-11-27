//! Running the book's `check` and `verify` in the reader's tree.

use std::io::{Read as _, Write as _};
use std::path::Path;
use std::process::{Command, Stdio};

use bower_core::verdict::Outcome;

use crate::error::FollowError;

/// Runs one of the manifest's commands. The seam `check` is tested through.
pub trait Runner {
    /// Run `command` in `dir` and report what happened.
    ///
    /// # Errors
    ///
    /// When the command cannot be started at all: that is `follow` failing,
    /// not the step's claim.
    fn run(&self, command: &str, dir: &Path) -> Result<Outcome, FollowError>;
}

impl<R: Runner + ?Sized> Runner for &R {
    fn run(&self, command: &str, dir: &Path) -> Result<Outcome, FollowError> {
        (**self).run(command, dir)
    }
}

/// [`Runner`] by spawning the command, split on whitespace with no shell in
/// between, exactly as `bower verify` splits it — the reader runs what the
/// verifier ran.
#[derive(Clone, Copy, Debug)]
pub struct ProcessRunner {
    /// Copy the command's output to stderr as it arrives, so a reader watches
    /// cargo work instead of a silent pause.
    pub echo: bool,
}

impl Runner for ProcessRunner {
    fn run(&self, command: &str, dir: &Path) -> Result<Outcome, FollowError> {
        let mut parts = command.split_whitespace();
        let program = parts.next().ok_or(FollowError::EmptyCommand)?;
        let io = |e: std::io::Error| FollowError::Io(format!("cannot run `{command}`: {e}"));

        // One pipe for both streams, so the text keeps the order it was
        // written in, as `bower verify` records it.
        let (mut reader, writer) = std::io::pipe().map_err(io)?;
        let mut cmd = Command::new(program);
        cmd.args(parts)
            .current_dir(dir)
            // rustup's cargo proxy exports its own pin to every child: a
            // `bower-follow` started by `cargo run` must not override the
            // tree's `rust-toolchain.toml`.
            .env_remove("RUSTUP_TOOLCHAIN")
            .stdin(Stdio::null())
            .stdout(writer.try_clone().map_err(io)?)
            .stderr(writer);
        if self.echo {
            eprintln!("bower-follow: running `{command}`");
        }
        let mut child = cmd.spawn().map_err(io)?;
        // `cmd` holds both write ends; until it is gone the read never ends.
        drop(cmd);

        let mut bytes = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = reader.read(&mut buf).map_err(io)?;
            if n == 0 {
                break;
            }
            if self.echo {
                let _ = std::io::stderr().write_all(&buf[..n]);
            }
            bytes.extend_from_slice(&buf[..n]);
        }
        let status = child.wait().map_err(io)?;
        Ok(Outcome {
            command: command.to_string(),
            success: status.success(),
            timed_out: false,
            output: String::from_utf8_lossy(&bytes).into_owned(),
        })
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn run__reports_success_failure_and_merged_output() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join("s.sh"), "echo out\necho err >&2\nexit 3\n").unwrap();
        let quiet = ProcessRunner { echo: false };
        let o = quiet.run("sh s.sh", tmp.path()).unwrap();
        assert!(!o.success);
        assert_eq!(o.output, "out\nerr\n");
        assert_eq!(o.command, "sh s.sh");
        assert!(quiet.run("true", tmp.path()).unwrap().success);
    }

    #[test]
    fn run__a_missing_program_is_follows_failure_not_a_verdict() {
        let tmp = tempfile::tempdir().unwrap();
        let err = ProcessRunner { echo: false }
            .run("no-such-program-xyz", tmp.path())
            .unwrap_err();
        assert!(matches!(err, FollowError::Io(_)), "{err}");
        assert!(matches!(
            ProcessRunner { echo: false }.run("  ", tmp.path()),
            Err(FollowError::EmptyCommand)
        ));
    }
}

/// A [`Runner`] that runs nothing: each command succeeds or fails as the test
/// says, and every run is recorded.
#[cfg(test)]
pub(crate) mod fake {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::path::Path;

    use bower_core::verdict::Outcome;

    use super::Runner;
    use crate::error::FollowError;

    #[derive(Default)]
    pub(crate) struct FakeRunner {
        /// Command → whether it succeeds. A command not listed succeeds.
        pub succeeds: BTreeMap<String, bool>,
        pub ran: RefCell<Vec<String>>,
    }

    impl FakeRunner {
        pub(crate) fn with(pairs: &[(&str, bool)]) -> FakeRunner {
            FakeRunner {
                succeeds: pairs
                    .iter()
                    .map(|(c, ok)| ((*c).to_string(), *ok))
                    .collect(),
                ..FakeRunner::default()
            }
        }
    }

    impl Runner for FakeRunner {
        fn run(&self, command: &str, _dir: &Path) -> Result<Outcome, FollowError> {
            self.ran.borrow_mut().push(command.to_string());
            Ok(Outcome {
                command: command.to_string(),
                success: self.succeeds.get(command).copied().unwrap_or(true),
                timed_out: false,
                output: String::new(),
            })
        }
    }
}
