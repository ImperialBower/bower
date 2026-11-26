//! The verbs. Each one reads `.bower/steps` off `main`, never off the working
//! tree (Decision 1), so it works at any checkout, and each returns the text
//! the reader sees.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use bower_core::branch::Line;
use bower_core::follow::{MANIFEST_PATH, Manifest, ManifestStep, Marker};
use bower_core::verdict::{Role, Verdict, Which};

use crate::args::Verb;
use crate::error::FollowError;
use crate::git::Git;
use crate::run::Runner;
use crate::state::State;
use crate::worktree::{Change, Worktree};

/// The reader's walk through one repository.
pub struct Follow<G: Git, R: Runner> {
    pub git: G,
    pub runner: R,
}

/// What a verb printed, and the exit code it asks for: 0, or 1 when `check`
/// found the step's claim does not hold. A refusal is a [`FollowError`]
/// instead, and exits 2.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    pub text: String,
    pub code: u8,
}

impl Report {
    fn ok(text: String) -> Report {
        Report { text, code: 0 }
    }
}

impl<G: Git, R: Runner> Follow<G, R> {
    /// The branch `start` creates: the only ref `bower-follow` ever moves.
    pub const BRANCH: &str = "follow";

    /// Where the manifest and `STEPS.md` are read from.
    pub const MAIN: &str = "main";

    /// Files the final tree has and no step's tree does. `diff` leaves them out,
    /// so a reader on the last step does not see the book's index as a change.
    pub const NOT_DIFFED: [&str; 2] = ["STEPS.md", MANIFEST_PATH];

    #[must_use]
    pub fn new(git: G, runner: R) -> Follow<G, R> {
        Follow { git, runner }
    }

    /// Run a verb that touches the repository. `help` and `version` are the
    /// caller's: they need no repository.
    ///
    /// # Errors
    ///
    /// Whatever the verb refuses or fails at.
    pub fn run(&self, verb: &Verb) -> Result<Report, FollowError> {
        match verb {
            Verb::Start {
                url,
                dir,
                from,
                restart,
            } => self
                .start(url.as_deref(), dir.as_deref(), from.as_deref(), *restart)
                .map(Report::ok),
            Verb::Where => self.here().map(Report::ok),
            Verb::Diff { stat } => self.diff(*stat).map(Report::ok),
            Verb::Next { force, no_check } => self.next(*force, *no_check),
            Verb::Check => self.check(),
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
        let cloned = Follow::new(self.git.clone_into(url, &dir)?, &self.runner);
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
        if out.is_empty() {
            let _ = writeln!(out, "your tree matches {}", step.tag);
        }
        Ok(out)
    }

    /// `check`: the book's own verification against the reader's tree, for
    /// the target step's claim — one [`Verdict::judge`], the function
    /// `bower verify` uses (requirement 4). Exit 1 when the claim does not
    /// hold. On the book's own tree a failure can only mean the reader's
    /// toolchain differs from the book's (Decision 3), and `check` says so.
    ///
    /// # Errors
    ///
    /// As [`Follow::here`], or a command that cannot be started.
    pub fn check(&self) -> Result<Report, FollowError> {
        let (manifest, state) = self.position()?;
        let target = state.attempting.as_deref().unwrap_or(&state.at);
        let step = Self::step(&manifest, target)?;
        let top = self.git.top()?;
        let role = Self::role(&manifest, &step.id);
        let header = &manifest.header;
        let verdict = Verdict::judge(step.expect, role.as_ref(), |which| {
            let command = match which {
                Which::Check => &header.check,
                Which::Verify => &header.verify,
            };
            self.runner.run(command, &top)
        })?;
        let canonical = self.is_canonical(&step.tag)?;
        Ok(Self::verdict_report(step, &verdict, canonical))
    }

    /// `next`: show the next step's diff, write the files it changes, move the
    /// position, and run `check` unless `no_check`. A file the reader changed —
    /// neither the step before's nor the next step's — is refused by name
    /// unless `force` (requirement 2).
    ///
    /// # Errors
    ///
    /// As [`Follow::here`]; [`FollowError::AtTheEnd`] at the last step of a
    /// line; [`FollowError::WouldOverwrite`]; a file that cannot be written.
    pub fn next(&self, force: bool, no_check: bool) -> Result<Report, FollowError> {
        let (manifest, state) = self.position()?;
        let at = Self::step(&manifest, &state.at)?;
        let Some(next) = manifest.next_after(&at.id) else {
            return Err(FollowError::AtTheEnd {
                tag: at.tag.clone(),
                branch: match &at.line {
                    Line::Main => None,
                    Line::Branch(b) => Some(b.clone()),
                },
            });
        };
        let changes = Change::between(&self.git.tree(&at.tag)?, &self.git.tree(&next.tag)?);
        let worktree = Worktree::at(self.git.top()?);
        let mut mine = Vec::new();
        for c in &changes {
            if worktree.changed_by_reader(c)? {
                mine.push(c.path.clone());
            }
        }
        if !mine.is_empty() && !force {
            return Err(FollowError::WouldOverwrite(mine));
        }

        let mut text = self.git.diff_between(&at.tag, &next.tag, true)?;
        text.push_str(&self.git.diff_between(&at.tag, &next.tag, false)?);
        for c in &changes {
            worktree.apply(c)?;
        }
        let state = State {
            at: next.id.clone(),
            attempting: None,
            ..state
        };
        state.save(&self.git)?;
        if !mine.is_empty() {
            let _ = writeln!(text, "overwrote your changes to:");
            for p in &mine {
                let _ = writeln!(text, "  {p}");
            }
        }
        text.push_str(&Self::describe(&manifest, &state)?);
        if no_check {
            return Ok(Report::ok(text));
        }
        let check = self.check()?;
        text.push_str(&check.text);
        Ok(Report {
            text,
            code: check.code,
        })
    }

    /// A strict exercise's part for the step (EPIC-13): its named tests must
    /// fail at the exercise and pass at the answer.
    fn role(manifest: &Manifest, id: &str) -> Option<Role> {
        manifest.steps.iter().find_map(|s| {
            let x = s.exercise.as_ref().filter(|x| !x.tests.is_empty())?;
            if s.id == id {
                Some(Role::Exercise(x.tests.clone()))
            } else if x.answer == id {
                Some(Role::Solution(x.tests.clone()))
            } else {
                None
            }
        })
    }

    /// Whether the working tree is the step's tree, as `diff` would show it.
    fn is_canonical(&self, tag: &str) -> Result<bool, FollowError> {
        Ok(self.git.diff(tag, true, &Self::NOT_DIFFED)?.is_empty())
    }

    fn verdict_report(step: &ManifestStep, verdict: &Verdict, canonical: bool) -> Report {
        match verdict {
            Verdict::Upheld => Report::ok(format!(
                "ok: {} claims {}, and on your tree it holds\n",
                step.tag, step.expect
            )),
            Verdict::Skipped => Report::ok(format!(
                "{} claims nothing (expect none); there is nothing to check\n",
                step.tag
            )),
            Verdict::Broken {
                happened, command, ..
            } => {
                let mut text = format!(
                    "not yet: {} claims {}, but {happened} (`{command}`)\n",
                    step.tag, step.expect
                );
                if canonical {
                    let _ = writeln!(
                        text,
                        "your tree is the book's own tree for this step, so your toolchain \
                         differs from the one the book was verified with"
                    );
                } else {
                    let _ = writeln!(
                        text,
                        "`bower-follow diff` shows how your tree differs from the book's"
                    );
                }
                Report { text, code: 1 }
            }
        }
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
    use crate::run::fake::FakeRunner;

    struct Fx;

    impl Fx {
        const MANIFEST: &str = r#"format 1
book "hp"
repo "hp"
check "cargo check"
verify "cargo test"

001 init tag=step-001-init expect=pass line=main chapter=src/ch01-start.md anchor=step-init url=https://x.test/ch01-start.html#step-init yours=src/lib.rs msg="init"
002 fails tag=step-002-fails expect=test_fail line=main chapter=src/ch02-tests.md anchor=step-fails given=src/lib.rs msg="test: fails"
    exercise answer=passes reveal=fold test=t_greets task="Make it pass"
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
                .file("step-001-init", "src/lib.rs", "v1")
                .file("step-001-init", "old.txt", "old")
                .file("step-002-fails", "src/lib.rs", "v2")
                .file("step-003-passes", "src/lib.rs", "v3")
                .file("step-003-passes", "src/new.rs", "new")
        }

        fn follow(git: FakeGit) -> Follow<FakeGit, FakeRunner> {
            Follow::new(git, FakeRunner::default())
        }

        fn started(dir: &Path, from: Option<&str>) -> Follow<FakeGit, FakeRunner> {
            let f = Self::follow(Self::bower_repo(dir));
            f.start(None, None, from, false).unwrap();
            f
        }
    }

    #[test]
    fn follow__refuses_a_repo_not_generated_by_bower() {
        let tmp = tempfile::tempdir().unwrap();
        let git = FakeGit::with_git_dir(tmp.path()).file("main", "README.md", "# mine");
        let err = Fx::follow(git).start(None, None, None, false).unwrap_err();
        assert!(matches!(err, FollowError::NotBower), "{err}");
    }

    #[test]
    fn follow__refuses_a_repo_without_a_manifest() {
        let tmp = tempfile::tempdir().unwrap();
        let git = FakeGit::with_git_dir(tmp.path()).file("main", "STEPS.md", &Marker::line("hp"));
        let err = Fx::follow(git).start(None, None, None, false).unwrap_err();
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
        let f = Fx::follow(git);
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
        let err = Fx::follow(Fx::bower_repo(tmp.path()))
            .start(None, None, Some("nope"), false)
            .unwrap_err();
        assert!(matches!(err, FollowError::UnknownStep(s) if s == "nope"));
    }

    #[test]
    fn follow__where_needs_a_start() {
        let tmp = tempfile::tempdir().unwrap();
        let err = Fx::follow(Fx::bower_repo(tmp.path())).here().unwrap_err();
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
    fn follow__check_off_the_books_tree_points_at_diff() {
        let tmp = tempfile::tempdir().unwrap();
        let mut git = Fx::bower_repo(tmp.path());
        git.diff = " src/lib.rs | 1 +\n".into();
        let mut f = Fx::follow(git);
        f.start(None, None, None, false).unwrap();
        f.runner = FakeRunner::with(&[("cargo test", false)]);
        let r = f.check().unwrap();
        assert!(
            r.text.contains("`bower-follow diff` shows how"),
            "{}",
            r.text
        );
        assert!(!r.text.contains("toolchain"), "{}", r.text);
    }

    #[test]
    fn follow__start_with_a_url_clones_first() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::follow(Fx::bower_repo(tmp.path()));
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

    #[test]
    fn follow__check_runs_check_then_verify_and_exits_0_when_the_claim_holds() {
        let tmp = tempfile::tempdir().unwrap();
        let mut f = Fx::started(tmp.path(), None);
        let r = f.check().unwrap();
        assert_eq!(r.code, 0, "{}", r.text);
        assert!(
            r.text
                .contains("step-001-init claims pass, and on your tree it holds")
        );
        assert_eq!(*f.runner.ran.borrow(), ["cargo check", "cargo test"]);

        f.runner = FakeRunner::with(&[("cargo test", false)]);
        let r = f.check().unwrap();
        assert_eq!(r.code, 1);
        assert!(
            r.text.contains("but its tests failed (`cargo test`)"),
            "{}",
            r.text
        );
        assert!(r.text.contains("your toolchain differs"), "{}", r.text);
    }

    #[test]
    fn follow__check_reads_a_strict_exercises_named_tests() {
        let tmp = tempfile::tempdir().unwrap();
        let mut f = Fx::started(tmp.path(), Some("fails"));
        // The exercise's verify fails, but prints no libtest lines: the plain
        // matrix would uphold it, the named-tests verdict does not.
        f.runner = FakeRunner::with(&[("cargo test", false)]);
        let r = f.check().unwrap();
        assert_eq!(r.code, 1, "{}", r.text);
        assert!(r.text.contains("no test results"), "{}", r.text);
    }

    #[test]
    fn follow__next_writes_the_next_tree_and_moves_the_position() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::started(tmp.path(), None);
        f.git.check_out("step-001-init");
        let r = f.next(false, true).unwrap();
        assert_eq!(r.code, 0);
        assert!(
            r.text.contains("step 2 of 3 · step-002-fails"),
            "{}",
            r.text
        );
        assert_eq!(
            std::fs::read_to_string(tmp.path().join("src/lib.rs")).unwrap(),
            "v2"
        );
        assert!(!tmp.path().join("old.txt").exists());
        assert_eq!(State::load(&f.git).unwrap().unwrap().at, "fails");
        assert!(f.runner.ran.borrow().is_empty(), "--no-check runs nothing");

        f.next(false, false).unwrap();
        assert_eq!(
            std::fs::read_to_string(tmp.path().join("src/new.rs")).unwrap(),
            "new"
        );
        assert_eq!(*f.runner.ran.borrow(), ["cargo check", "cargo test"]);
    }

    #[test]
    fn follow__next_refuses_to_overwrite_a_reader_change() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::started(tmp.path(), None);
        f.git.check_out("step-001-init");
        std::fs::write(tmp.path().join("src/lib.rs"), "mine").unwrap();
        let err = f.next(false, true).unwrap_err();
        assert!(
            matches!(&err, FollowError::WouldOverwrite(p) if p == &["src/lib.rs"]),
            "{err}"
        );
        assert_eq!(
            std::fs::read_to_string(tmp.path().join("src/lib.rs")).unwrap(),
            "mine"
        );
        assert!(
            tmp.path().join("old.txt").exists(),
            "a refusal writes nothing"
        );
        assert_eq!(State::load(&f.git).unwrap().unwrap().at, "init");
    }

    #[test]
    fn follow__next_force_overwrites_and_names_the_files() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::started(tmp.path(), None);
        f.git.check_out("step-001-init");
        std::fs::write(tmp.path().join("src/lib.rs"), "mine").unwrap();
        let r = f.next(true, true).unwrap();
        assert!(
            r.text
                .contains("overwrote your changes to:\n  src/lib.rs\n"),
            "{}",
            r.text
        );
        assert_eq!(
            std::fs::read_to_string(tmp.path().join("src/lib.rs")).unwrap(),
            "v2"
        );
    }

    #[test]
    fn follow__next_at_the_last_step_says_so() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::started(tmp.path(), Some("passes"));
        let err = f.next(false, true).unwrap_err();
        assert!(
            err.to_string()
                .contains("step-003-passes is the book's last step"),
            "{err}"
        );
    }
}
