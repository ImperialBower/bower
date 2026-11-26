//! The verbs. Each one reads `.bower/steps` off `main`, never off the working
//! tree (Decision 1), so it works at any checkout, and each returns the text
//! the reader sees.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use bower_core::branch::Line;
use bower_core::follow::{MANIFEST_PATH, Manifest, ManifestStep, Marker};

use crate::args::Verb;
use crate::error::FollowError;
use crate::git::Git;
use crate::state::State;

/// The reader's walk through one repository.
pub struct Follow<G: Git> {
    pub git: G,
}

impl<G: Git> Follow<G> {
    /// The branch `start` creates: the only ref `bower-follow` ever moves.
    pub const BRANCH: &str = "follow";

    /// Where the manifest and `STEPS.md` are read from.
    pub const MAIN: &str = "main";

    /// Files the final tree has and no step's tree does. `diff` leaves them out,
    /// so a reader on the last step does not see the book's index as a change.
    pub const NOT_DIFFED: [&str; 2] = ["STEPS.md", MANIFEST_PATH];

    #[must_use]
    pub fn new(git: G) -> Follow<G> {
        Follow { git }
    }

    /// Run a verb that touches the repository. `help` and `version` are the
    /// caller's: they need no repository.
    ///
    /// # Errors
    ///
    /// Whatever the verb refuses or fails at.
    pub fn run(&self, verb: &Verb) -> Result<String, FollowError> {
        match verb {
            Verb::Start {
                url,
                dir,
                from,
                restart,
            } => self.start(url.as_deref(), dir.as_deref(), from.as_deref(), *restart),
            Verb::Where => self.here(),
            Verb::Diff { stat } => self.diff(*stat),
            Verb::Help | Verb::Version => Err(FollowError::Usage(
                "help and version need no repository".to_string(),
            )),
        }
    }

    /// The manifest on `main`, after checking `STEPS.md` names a book: a repo
    /// Bower did not write is refused before a missing manifest is blamed on
    /// Bower's version.
    ///
    /// # Errors
    ///
    /// [`FollowError::NotBower`], [`FollowError::NoManifest`], or a manifest
    /// that does not parse.
    pub fn manifest(&self) -> Result<Manifest, FollowError> {
        let steps_md = self
            .git
            .show(Self::MAIN, "STEPS.md")?
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        let Some(book) = Marker::book_in(&steps_md) else {
            return Err(FollowError::NotBower);
        };
        let Some(text) = self.git.show(Self::MAIN, MANIFEST_PATH)? else {
            return Err(FollowError::NoManifest {
                book: book.to_string(),
            });
        };
        Ok(Manifest::parse(&String::from_utf8_lossy(&text))?)
    }

    /// `start`: clone if given a URL, then branch `follow` at the step.
    ///
    /// # Errors
    ///
    /// A failed clone, or anything [`Follow::manifest`] refuses; a dirty tree;
    /// an existing `follow` branch without `restart`; an unknown `from`.
    pub fn start(
        &self,
        url: Option<&str>,
        dir: Option<&Path>,
        from: Option<&str>,
        restart: bool,
    ) -> Result<String, FollowError> {
        let Some(url) = url else {
            return self.start_here(from, restart);
        };
        let dir = dir.map_or_else(|| Self::clone_dir(url), Path::to_path_buf);
        let cloned = Follow::new(self.git.clone_into(url, &dir)?);
        let report = cloned.start_here(from, restart)?;
        Ok(format!("cloned into {}\n{report}", dir.display()))
    }

    /// `where`: the step, its chapter and URL, the exercise, and the mode.
    ///
    /// # Errors
    ///
    /// [`FollowError::NotFollowing`] before `start`; a manifest or state file
    /// that cannot be read.
    pub fn here(&self) -> Result<String, FollowError> {
        let (manifest, state) = self.position()?;
        Self::describe(&manifest, &state)
    }

    /// `diff`: the working tree against the book's tree for the target step —
    /// the step being attempted, else the position.
    ///
    /// # Errors
    ///
    /// As [`Follow::here`], or a failing `git diff`.
    pub fn diff(&self, stat: bool) -> Result<String, FollowError> {
        let (manifest, state) = self.position()?;
        let target = state.attempting.as_deref().unwrap_or(&state.at);
        let step = Self::step(&manifest, target)?;
        let mut out = self.git.diff(&step.tag, stat, &Self::NOT_DIFFED)?;
        let untracked: Vec<String> = self
            .git
            .untracked()?
            .into_iter()
            .filter(|p| !Self::NOT_DIFFED.contains(&p.as_str()))
            .collect();
        if !untracked.is_empty() {
            let _ = writeln!(out, "untracked, so not in any diff against {}:", step.tag);
            for p in untracked {
                let _ = writeln!(out, "  {p}");
            }
        }
        if out.is_empty() {
            let _ = writeln!(out, "your tree matches {}", step.tag);
        }
        Ok(out)
    }

    fn start_here(&self, from: Option<&str>, restart: bool) -> Result<String, FollowError> {
        let manifest = self.manifest()?;
        let dirty = self.git.dirty()?;
        if !dirty.is_empty() {
            return Err(FollowError::Dirty(dirty));
        }
        if !restart && self.git.branch_exists(Self::BRANCH)? {
            return Err(FollowError::AlreadyFollowing);
        }
        let step = match from {
            Some(name) => manifest
                .find(name)
                .ok_or_else(|| FollowError::UnknownStep(name.to_string()))?,
            None => manifest
                .steps
                .iter()
                .find(|s| s.line == Line::Main)
                .ok_or_else(|| FollowError::UnknownStep("(the first step)".to_string()))?,
        };
        self.git.switch_new(Self::BRANCH, &step.tag, restart)?;
        let state = State {
            repo: manifest.header.repo.clone(),
            at: step.id.clone(),
            attempting: None,
        };
        state.save(&self.git)?;
        Self::describe(&manifest, &state)
    }

    /// The manifest and the saved position, checked against each other.
    fn position(&self) -> Result<(Manifest, State), FollowError> {
        let manifest = self.manifest()?;
        let state = State::load(&self.git)?.ok_or(FollowError::NotFollowing)?;
        if state.repo != manifest.header.repo {
            return Err(FollowError::State(format!(
                "the state file follows `{}`, but this repository is `{}`; \
                 run `bower-follow start --restart`",
                state.repo, manifest.header.repo
            )));
        }
        Ok((manifest, state))
    }

    fn step<'m>(manifest: &'m Manifest, id: &str) -> Result<&'m ManifestStep, FollowError> {
        manifest.step(id).ok_or_else(|| {
            FollowError::State(format!(
                "the state file names step `{id}`, which this repository no longer has; \
                 run `bower-follow start --restart`"
            ))
        })
    }

    fn describe(manifest: &Manifest, state: &State) -> Result<String, FollowError> {
        let step = Self::step(manifest, &state.at)?;
        let on_line: Vec<&ManifestStep> = manifest
            .steps
            .iter()
            .filter(|s| s.line == step.line)
            .collect();
        let k = on_line.iter().position(|s| s.id == step.id).unwrap_or(0) + 1;
        let mut out = String::new();
        let _ = writeln!(
            out,
            "step {k} of {} · {} · {}",
            on_line.len(),
            step.tag,
            Self::chapter_stem(&step.chapter)
        );
        if let Line::Branch(b) = &step.line {
            let _ = writeln!(out, "  line      {b} (follow ends at its head)");
        }
        let _ = writeln!(out, "  expect    {}", step.expect);
        let _ = writeln!(out, "  subject   {}", step.msg);
        match &step.url {
            Some(url) => {
                let _ = writeln!(out, "  read      {url}");
            }
            None => {
                let _ = writeln!(out, "  read      {} (the book has no site)", step.chapter);
            }
        }
        if let Some(x) = &step.exercise {
            let _ = writeln!(
                out,
                "  exercise  {} (the answer is step {})",
                x.task, x.answer
            );
        }
        let mode = match &state.attempting {
            Some(a) => format!("hands-on, writing {a}"),
            None => "reading".to_string(),
        };
        let _ = writeln!(out, "  mode      {mode}");
        Ok(out)
    }

    /// `src/ch04-tests.md` → `ch04-tests`.
    fn chapter_stem(chapter: &str) -> &str {
        let name = chapter.rsplit('/').next().unwrap_or(chapter);
        name.strip_suffix(".md").unwrap_or(name)
    }

    /// `https://host/owner/name.git` → `name`, as `git clone` would choose.
    fn clone_dir(url: &str) -> PathBuf {
        let last = url
            .trim_end_matches('/')
            .rsplit(['/', ':'])
            .next()
            .unwrap_or(url);
        PathBuf::from(last.strip_suffix(".git").unwrap_or(last))
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::git::fake::FakeGit;

    struct Fx;

    impl Fx {
        const MANIFEST: &str = r#"format 1
book "hp"
repo "hp"
check "cargo check"
verify "cargo test"

001 init tag=step-001-init expect=pass line=main chapter=src/ch01-start.md anchor=step-init url=https://x.test/ch01-start.html#step-init yours=src/lib.rs msg="init"
002 fails tag=step-002-fails expect=test_fail line=main chapter=src/ch02-tests.md anchor=step-fails given=src/lib.rs msg="test: fails"
    exercise answer=passes reveal=fold task="Make it pass"
003 passes tag=step-003-passes expect=pass line=main chapter=src/ch02-tests.md anchor=step-passes yours=src/lib.rs msg="fix: passes"
"#;

        fn bower_repo(dir: &Path) -> FakeGit {
            FakeGit::with_git_dir(dir)
                .file(
                    "main",
                    "STEPS.md",
                    &format!("# Steps\n\n{}\n", Marker::line("hp")),
                )
                .file("main", MANIFEST_PATH, Self::MANIFEST)
        }

        fn started(dir: &Path, from: Option<&str>) -> Follow<FakeGit> {
            let f = Follow::new(Self::bower_repo(dir));
            f.start(None, None, from, false).unwrap();
            f
        }
    }

    #[test]
    fn follow__refuses_a_repo_not_generated_by_bower() {
        let tmp = tempfile::tempdir().unwrap();
        let git = FakeGit::with_git_dir(tmp.path()).file("main", "README.md", "# mine");
        let err = Follow::new(git).start(None, None, None, false).unwrap_err();
        assert!(matches!(err, FollowError::NotBower), "{err}");
    }

    #[test]
    fn follow__refuses_a_repo_without_a_manifest() {
        let tmp = tempfile::tempdir().unwrap();
        let git = FakeGit::with_git_dir(tmp.path()).file("main", "STEPS.md", &Marker::line("hp"));
        let err = Follow::new(git).start(None, None, None, false).unwrap_err();
        assert!(
            matches!(&err, FollowError::NoManifest { book } if book == "hp"),
            "{err}"
        );
        assert!(err.to_string().contains("predates bower-follow"));
    }

    #[test]
    fn follow__start_refuses_a_dirty_tree() {
        let tmp = tempfile::tempdir().unwrap();
        let mut git = Fx::bower_repo(tmp.path());
        git.dirty = vec!["src/lib.rs".into()];
        let f = Follow::new(git);
        let err = f.start(None, None, None, false).unwrap_err();
        assert!(err.to_string().contains("src/lib.rs"), "{err}");
        assert!(
            !f.git
                .calls
                .borrow()
                .iter()
                .any(|c| c.starts_with("switch_new"))
        );
    }

    #[test]
    fn follow__start_twice_needs_restart() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::started(tmp.path(), None);
        let err = f.start(None, None, Some("2"), false).unwrap_err();
        assert!(matches!(err, FollowError::AlreadyFollowing));
        f.start(None, None, Some("2"), true).unwrap();
        assert_eq!(State::load(&f.git).unwrap().unwrap().at, "fails");
        assert!(
            f.git
                .calls
                .borrow()
                .contains(&"switch_new follow step-002-fails true".to_string())
        );
    }

    #[test]
    fn follow__start_defaults_to_the_first_step_and_saves_state() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::started(tmp.path(), None);
        assert_eq!(
            State::load(&f.git).unwrap().unwrap(),
            State {
                repo: "hp".into(),
                at: "init".into(),
                attempting: None
            }
        );
    }

    #[test]
    fn follow__start_from_names_a_step_by_id_tag_or_number() {
        for name in ["fails", "step-002-fails", "2", "002"] {
            let tmp = tempfile::tempdir().unwrap();
            let f = Fx::started(tmp.path(), Some(name));
            assert_eq!(State::load(&f.git).unwrap().unwrap().at, "fails", "{name}");
        }
        let tmp = tempfile::tempdir().unwrap();
        let err = Follow::new(Fx::bower_repo(tmp.path()))
            .start(None, None, Some("nope"), false)
            .unwrap_err();
        assert!(matches!(err, FollowError::UnknownStep(s) if s == "nope"));
    }

    #[test]
    fn follow__where_needs_a_start() {
        let tmp = tempfile::tempdir().unwrap();
        let err = Follow::new(Fx::bower_repo(tmp.path())).here().unwrap_err();
        assert!(matches!(err, FollowError::NotFollowing));
    }

    #[test]
    fn follow__where_names_the_step_chapter_url_and_exercise() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::started(tmp.path(), Some("fails"));
        let text = f.here().unwrap();
        assert!(
            text.starts_with("step 2 of 3 · step-002-fails · ch02-tests\n"),
            "{text}"
        );
        assert!(text.contains("expect    test_fail"));
        assert!(text.contains("src/ch02-tests.md (the book has no site)"));
        assert!(text.contains("exercise  Make it pass (the answer is step passes)"));
        assert!(text.contains("mode      reading"));

        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::started(tmp.path(), None);
        assert!(
            f.here()
                .unwrap()
                .contains("https://x.test/ch01-start.html#step-init")
        );
    }

    #[test]
    fn follow__where_refuses_a_state_file_for_another_repo() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::started(tmp.path(), None);
        State {
            repo: "other".into(),
            at: "init".into(),
            attempting: None,
        }
        .save(&f.git)
        .unwrap();
        assert!(matches!(f.here().unwrap_err(), FollowError::State(_)));
    }

    #[test]
    fn follow__diff_targets_the_attempted_step_and_leaves_out_the_index() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::started(tmp.path(), Some("fails"));
        assert_eq!(f.diff(false).unwrap(), "your tree matches step-002-fails\n");
        State {
            repo: "hp".into(),
            at: "fails".into(),
            attempting: Some("passes".into()),
        }
        .save(&f.git)
        .unwrap();
        f.diff(true).unwrap();
        assert!(
            f.git
                .calls
                .borrow()
                .contains(&"diff step-003-passes true STEPS.md,.bower/steps".to_string())
        );
    }

    #[test]
    fn follow__diff_names_untracked_files() {
        let tmp = tempfile::tempdir().unwrap();
        let mut git = Fx::bower_repo(tmp.path());
        git.untracked = vec!["src/new.rs".into(), "STEPS.md".into()];
        let f = Follow::new(git);
        f.start(None, None, None, false).unwrap();
        let text = f.diff(false).unwrap();
        assert!(text.contains("  src/new.rs\n"), "{text}");
        assert!(!text.contains("  STEPS.md"), "{text}");
    }

    #[test]
    fn follow__start_with_a_url_clones_first() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Follow::new(Fx::bower_repo(tmp.path()));
        let text = f
            .start(Some("https://github.com/o/hp.git"), None, None, false)
            .unwrap();
        assert!(text.starts_with("cloned into hp\n"), "{text}");
        assert_eq!(
            f.git.calls.borrow()[0],
            "clone_into https://github.com/o/hp.git hp"
        );
    }

    #[test]
    fn follow__never_invokes_push_fetch_or_commit() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::started(tmp.path(), None);
        f.here().unwrap();
        f.diff(true).unwrap();
        f.start(None, None, Some("3"), true).unwrap();
        for call in f.git.calls.borrow().iter() {
            let verb = call.split_whitespace().next().unwrap();
            assert!(
                !["push", "fetch", "commit", "pull", "reset"].contains(&verb),
                "{call}"
            );
        }
    }
}
