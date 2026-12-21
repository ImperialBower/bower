//! Where book code runs (EPIC-29 Phase 5).
//!
//! A book is untrusted input, and its `check`, `verify`, run outputs and REPL
//! programs are its code. Every place inside `bower` that runs one goes
//! through [`Runner`]: `verify`, `branch-report` and `repl_build`, all by way
//! of [`crate::verify::Verifier`]. [`HostRunner`] is today's behaviour, a
//! child process on this machine. EPIC-30 adds a sandbox behind the same
//! trait.
//!
//! `bower-follow check` stays outside: it runs a reader's own clone, for the
//! reason given under `ChildEnv` (EPIC-29 § Design).

use std::fmt::Write as _;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, mpsc};
use std::time::Duration;

use crate::child_env::ChildEnv;
use crate::verify::{Outcome, VerifyError};

/// One book-controlled command, and everything it runs with.
#[derive(Clone, Copy)]
pub struct BookCommand<'a> {
    /// The command line. Split on whitespace, not handed to a shell: a book
    /// needing a pipeline puts it in a script, the way `bin/security-scan`
    /// already does.
    pub line: &'a str,
    /// The materialized tree it runs in.
    pub tree: &'a Path,
    /// Its cargo target directory, `CARGO_TARGET_DIR`.
    pub target_dir: &'a Path,
    /// Variables set on top of [`ChildEnv::KEEP`]: the step's
    /// [`crate::verify::Verifier::step_env`].
    pub env: &'a [(&'a str, String)],
    /// How long it may run before it, and all it started, is killed.
    pub timeout: Duration,
    /// Written to its input, which is then closed: a REPL transcript's inputs
    /// (EPIC-25). `None` leaves the input empty.
    pub stdin: Option<&'a str>,
}

/// Runs one book-controlled command against a materialized tree.
///
/// `Sync`, because `verify` shares one runner between its workers.
pub trait Runner: Sync {
    /// Run `cmd` and report what it printed and how it ended. A command that
    /// failed is an [`Outcome`] with `success: false`, not an error.
    ///
    /// # Errors
    ///
    /// [`VerifyError::EmptyCommand`] for a blank line, and
    /// [`VerifyError::Io`] when the command could not be started or read.
    fn run(&self, cmd: &BookCommand<'_>) -> Result<Outcome, VerifyError>;

    /// Cargo's home as the command's output spells it, for the scrub that
    /// turns it into `$CARGO_HOME`. The host's own by default; a runner
    /// that moves it, as the sandbox does, says where.
    fn cargo_home(&self) -> Option<PathBuf> {
        crate::verify::Verifier::cargo_home()
    }
}

/// Today's behaviour: a child process on this machine, with [`ChildEnv`] and
/// its own process group.
pub struct HostRunner;

impl Runner for HostRunner {
    fn run(&self, book: &BookCommand<'_>) -> Result<Outcome, VerifyError> {
        let BookCommand {
            line: command,
            tree: dir,
            target_dir,
            env,
            ..
        } = *book;
        let mut parts = command.split_whitespace();
        let Some(program) = parts.next() else {
            return Err(VerifyError::EmptyCommand);
        };
        let mut cmd = Command::new(program);
        // A book is untrusted input: its command starts from `ChildEnv::KEEP`,
        // not the operator's whole environment (EPIC-29 Phase 3). That also
        // drops the `RUSTUP_TOOLCHAIN` rustup's cargo proxy exports to every
        // child, which would hand the workspace's toolchain to the tree and
        // override the tree's `rust-toolchain.toml`.
        ChildEnv::apply(&mut cmd);
        cmd.args(parts)
            .current_dir(dir)
            .env("CARGO_TARGET_DIR", target_dir)
            .envs(env.iter().map(|(k, v)| (*k, v.as_str())));
        Self::supervise(cmd, book, program, Self::kill_group).map(|(outcome, _)| outcome)
    }
}

impl HostRunner {
    /// Spawn `cmd`, feed it `book`'s input, read its output through one pipe,
    /// and wait for it until `book`'s timeout, when `kill` is called on it.
    /// Shared with [`crate::sandbox::SandboxRunner`], whose `cmd` is the
    /// engine's `run` and whose `kill` also stops the container.
    ///
    /// `program` names the command in an I/O error. Beside the outcome comes
    /// the exit code, `None` when a signal ended it.
    ///
    /// # Errors
    ///
    /// [`VerifyError::Io`] when `cmd` could not be started or read.
    pub(crate) fn supervise(
        mut cmd: Command,
        book: &BookCommand<'_>,
        program: &str,
        kill: impl FnOnce(&mut std::process::Child),
    ) -> Result<(Outcome, Option<i32>), VerifyError> {
        let BookCommand {
            line: command,
            timeout,
            stdin,
            ..
        } = *book;
        let io = |source| VerifyError::Io {
            path: PathBuf::from(program),
            source,
        };

        // One pipe for both streams, so the text keeps the order it was written
        // in: the order a reader's terminal shows (EPIC-11 Decision 2).
        let (reader, writer) = std::io::pipe().map_err(io)?;
        cmd.stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(writer.try_clone().map_err(io)?)
        .stderr(writer);
        // Its own process group, so a timeout can kill what the command started
        // too: cargo's test binary, a script's `sleep`. Killing cargo alone would
        // leave its child holding the pipe open, and the read below waiting.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
        let mut child = cmd.spawn().map_err(io)?;
        // Fed from its own thread, so a program that answers before it has read
        // everything cannot fill its output pipe while this side is still
        // writing. A program that exits without reading is not an error here:
        // what it printed is judged like any other output.
        let feeder = child.stdin.take().zip(stdin).map(|(mut pipe, text)| {
            let bytes = text.as_bytes().to_vec();
            std::thread::spawn(move || {
                let _ = std::io::Write::write_all(&mut pipe, &bytes);
            })
        });
        // `cmd` still holds both write ends. Until it is gone the read below never
        // sees end-of-file, and waits for ever.
        drop(cmd);
        let (read, drained_rx) = Self::drain(reader);

        let deadline = std::time::Instant::now() + timeout;
        let mut kill = Some(kill);
        let (status, timed_out) = loop {
            if let Some(status) = child.try_wait().map_err(io)? {
                break (status, false);
            }
            if std::time::Instant::now() >= deadline {
                if let Some(kill) = kill.take() {
                    kill(&mut child);
                }
                break (child.wait().map_err(io)?, true);
            }
            std::thread::sleep(POLL);
        };
        // A feeder still writing is blocked on a pipe nobody reads; it goes
        // when that pipe does. Its result was never used.
        if let Some(feeder) = feeder.filter(std::thread::JoinHandle::is_finished) {
            let _ = feeder.join();
        }
        // Bounded (EPIC-29 Phase 3): a command that finished may leave
        // something writing until its deadline, as it always could; past that,
        // and past a kill, only `OUTPUT_GRACE` more.
        let now = std::time::Instant::now();
        let stop_reading = if timed_out { now } else { deadline.max(now) } + OUTPUT_GRACE;
        let held_open = match drained_rx.recv_timeout(stop_reading.saturating_duration_since(now)) {
            Ok(end) => {
                end.map_err(io)?;
                false
            }
            Err(mpsc::RecvTimeoutError::Timeout) => true,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err(io(std::io::Error::other("the output reader panicked")));
            }
        };
        let mut bytes = std::mem::take(
            &mut *read
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        let cut = bytes.len() > OUTPUT_LIMIT;
        bytes.truncate(OUTPUT_LIMIT);
        let mut output = String::from_utf8_lossy(&bytes).into_owned();
        Self::note_ending(&mut output, *book, cut, timed_out, held_open);

        Ok((
            Outcome {
                command: command.to_string(),
                success: status.success() && !timed_out,
                timed_out,
                output,
            },
            status.code(),
        ))
    }
    /// Add a `bower:` line to `output` for each way the run ended early:
    /// output cut at [`OUTPUT_LIMIT`], killed at its deadline, or a pipe
    /// something it started still held open.
    fn note_ending(
        output: &mut String,
        cmd: BookCommand<'_>,
        cut: bool,
        timed_out: bool,
        held_open: bool,
    ) {
        let BookCommand {
            line: command,
            timeout,
            ..
        } = cmd;
        let mut note = |line: String| {
            if !output.is_empty() && !output.ends_with('\n') {
                output.push('\n');
            }
            let _ = writeln!(output, "{line}");
        };
        if cut {
            note(format!(
                "bower: `{command}` printed more than {OUTPUT_LIMIT} bytes; the rest was dropped"
            ));
        }
        if timed_out {
            note(format!(
                "bower: `{command}` did not finish within {timeout:?} and was killed"
            ));
        }
        if held_open {
            note(format!(
                "bower: something `{command}` started still holds its output open; \
                 stopped reading"
            ));
        }
    }

    /// Read `reader` on its own thread into a buffer this side can still
    /// take from if the reading never ends: a daemon the command left behind,
    /// in a session of its own, escapes the group kill and can hold the pipe
    /// open for ever. The receiver hears once, when the pipe closes.
    fn drain(mut reader: std::io::PipeReader) -> Drain {
        let read = std::sync::Arc::new(Mutex::new(Vec::new()));
        let (drained, drained_rx) = mpsc::channel();
        let sink = std::sync::Arc::clone(&read);
        std::thread::spawn(move || {
            let mut chunk = [0u8; 8192];
            let end = loop {
                match reader.read(&mut chunk) {
                    Ok(0) => break Ok(()),
                    Ok(n) => {
                        // One byte past the limit, so `run` can tell a cut
                        // from output that was exactly the limit.
                        let mut kept = sink
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        let room = (OUTPUT_LIMIT + 1).saturating_sub(kept.len());
                        kept.extend_from_slice(&chunk[..n.min(room)]);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(e) => break Err(e),
                }
            };
            let _ = drained.send(end);
        });
        (read, drained_rx)
    }

    /// Kill a timed-out command and everything it started. `run` made it a
    /// process-group leader, so its id is also its group's. Shells out to
    /// `kill`, not to `libc`, for one call on a path only a hung step reaches.
    pub(crate) fn kill_group(child: &mut std::process::Child) {
        #[cfg(unix)]
        {
            let _ = Command::new("kill")
                // `--` so the negative id is read as a group, not as an option:
                // procps' `kill`, the one on Linux, reads `-KILL -1234` as two
                // signals and kills nothing. BSD's reads it either way.
                .args(["-s", "KILL", "--", &format!("-{}", child.id())])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        // Whatever the group kill did, the direct child must go, or `wait` hangs.
        let _ = child.kill();
    }
}

/// What [`HostRunner::drain`] hands back: the bytes read so far, and word of
/// the pipe closing.
type Drain = (
    std::sync::Arc<Mutex<Vec<u8>>>,
    mpsc::Receiver<std::io::Result<()>>,
);

/// How often `run` checks whether its command has finished.
const POLL: Duration = Duration::from_millis(20);

/// How long `run` keeps reading once its command is over, for output still
/// in the pipe (EPIC-29 Phase 3).
pub(crate) const OUTPUT_GRACE: Duration = Duration::from_secs(2);

/// The most of a command's output `run` keeps (EPIC-29, Aikido 1156678555).
/// Past it the rest is read and dropped, so the command never blocks on a
/// full pipe, and a `bower:` line says so.
pub(crate) const OUTPUT_LIMIT: usize = 16 * 1024 * 1024;
