//! The reader's position (Decision 9): one small file in the git directory,
//! never committed, never pushed.

use std::fmt::Write as _;
use std::path::PathBuf;

use crate::error::FollowError;
use crate::git::Git;

/// Where the reader is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct State {
    /// The repo name from the manifest, so a state file is never read
    /// against a different book.
    pub repo: String,
    /// The step whose tree the reader last landed on.
    pub at: String,
    /// The step the reader is writing, after `next --hands-on`.
    pub attempting: Option<String>,
}

impl State {
    /// The file's name inside `$(git rev-parse --git-dir)`.
    pub const FILE: &str = "bower-follow";

    /// The file's text: `key value` lines. Repo names and step ids are slugs,
    /// so nothing needs quoting.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = format!("repo {}\nat {}\n", self.repo, self.at);
        if let Some(a) = &self.attempting {
            let _ = writeln!(out, "attempting {a}");
        }
        out
    }

    /// Read [`State::text`] back.
    ///
    /// # Errors
    ///
    /// [`FollowError::State`] for an unknown key or a missing `repo` or `at`.
    pub fn parse(text: &str) -> Result<State, FollowError> {
        let (mut repo, mut at, mut attempting) = (None, None, None);
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let (key, value) = line.split_once(' ').unwrap_or((line, ""));
            let value = Some(value.trim().to_string()).filter(|v| !v.is_empty());
            match key {
                "repo" => repo = value,
                "at" => at = value,
                "attempting" => attempting = value,
                other => return Err(Self::broken(&format!("unknown key `{other}`"))),
            }
        }
        Ok(State {
            repo: repo.ok_or_else(|| Self::broken("no `repo` line"))?,
            at: at.ok_or_else(|| Self::broken("no `at` line"))?,
            attempting,
        })
    }

    /// The saved position, or `None` before `start`.
    ///
    /// # Errors
    ///
    /// When the file is there and cannot be read or parsed.
    pub fn load(git: &impl Git) -> Result<Option<State>, FollowError> {
        let path = Self::path(git)?;
        match std::fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text).map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(FollowError::Io(format!("{}: {e}", path.display()))),
        }
    }

    /// Write the position.
    ///
    /// # Errors
    ///
    /// When the git directory cannot be found or written.
    pub fn save(&self, git: &impl Git) -> Result<(), FollowError> {
        let path = Self::path(git)?;
        std::fs::write(&path, self.text())
            .map_err(|e| FollowError::Io(format!("{}: {e}", path.display())))
    }

    fn path(git: &impl Git) -> Result<PathBuf, FollowError> {
        Ok(git.git_dir()?.join(Self::FILE))
    }

    fn broken(why: &str) -> FollowError {
        FollowError::State(format!(
            "the state file .git/{} is damaged ({why}); run `bower-follow start --restart`",
            Self::FILE
        ))
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn state__round_trips_with_and_without_attempting() {
        for attempting in [None, Some("test-that-passes".to_string())] {
            let s = State {
                repo: "hello-playbook".into(),
                at: "test-that-fails".into(),
                attempting,
            };
            assert_eq!(State::parse(&s.text()).unwrap(), s);
        }
    }

    #[test]
    fn state__refuses_a_damaged_file() {
        assert!(matches!(
            State::parse("repo x\n"),
            Err(FollowError::State(_))
        ));
        assert!(matches!(
            State::parse("repo x\nat y\nwhen now\n"),
            Err(FollowError::State(_))
        ));
    }
}
