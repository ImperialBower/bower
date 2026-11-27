//! The verbs. Each one reads `.bower/steps` off `main`, never off the working
//! tree (Decision 1), so it works at any checkout, and each returns the text
//! the reader sees.

use std::cell::RefCell;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use bower_core::branch::Line;
use bower_core::directive::Reveal;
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
    /// Warnings gathered on the way — a stale clone, a recovered position —
    /// printed ahead of the verb's own text.
    notes: RefCell<Vec<String>>,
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

/// Why `check` judges the step it does (Decision 7).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Aim {
    /// A plain step: its own claim, on its own tree.
    Position,
    /// An exercise: its answer's claim, on the reader's attempt.
    Exercise,
    /// After `next --hands-on`: the step being written.
    HandsOn,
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
        Follow {
            git,
            runner,
            notes: RefCell::new(Vec::new()),
        }
    }

    /// Run a verb that touches the repository. `help` and `version` are the
    /// caller's: they need no repository.
    ///
    /// # Errors
    ///
    /// Whatever the verb refuses or fails at.
    pub fn run(&self, verb: &Verb) -> Result<Report, FollowError> {
        let mut report = self.dispatch(verb)?;
        let notes = self.notes.take();
        if !notes.is_empty() {
            report.text.insert_str(0, &(notes.join("\n") + "\n"));
        }
        Ok(report)
    }

    fn dispatch(&self, verb: &Verb) -> Result<Report, FollowError> {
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
            Verb::Next {
                force,
                no_check,
                reveal,
                hands_on: false,
            } => self.next(*force, *no_check, *reveal),
            Verb::Next {
                force,
                no_check,
                hands_on: true,
                ..
            } => self.next_hands_on(*force, *no_check),
            Verb::Check { at: None } => self.check(),
            Verb::Check { at: Some(step) } => self.check_at(step),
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

    /// `diff`: the working tree against the book's tree for the step being
    /// attempted, else the position. An answer the book keeps hidden is never
    /// the other side: the diff is then against where the reader started.
    ///
    /// # Errors
    ///
    /// As [`Follow::here`], or a failing `git diff`.
    pub fn diff(&self, stat: bool) -> Result<String, FollowError> {
        let (manifest, state) = self.position()?;
        let at = Self::step(&manifest, &state.at)?;
        let mut out = String::new();
        let target = match &state.attempting {
            Some(a) if Self::is_hidden(&manifest, a) => {
                let _ = writeln!(
                    out,
                    "the book keeps {a}'s answer hidden, so this is your work since {}",
                    at.tag
                );
                at
            }
            Some(a) => Self::step(&manifest, a)?,
            None => at,
        };
        let diff = self.git.diff(&target.tag, stat, &Self::NOT_DIFFED)?;
        if diff.is_empty() {
            let _ = writeln!(out, "your tree matches {}", target.tag);
        }
        out.push_str(&diff);
        Ok(out)
    }

    /// `check`: the book's own verification against the reader's tree — one
    /// [`Verdict::judge`], the function `bower verify` uses (requirement 4).
    /// It judges the step being attempted: after `next --hands-on`, that
    /// step; on an exercise, its answer, since judging the exercise's own
    /// `test_fail` would call a reader who did nothing correct; otherwise the
    /// position. Exit 1 when the claim does not hold. On the book's own tree a
    /// failure can only mean the reader's toolchain differs (Decision 3).
    ///
    /// # Errors
    ///
    /// As [`Follow::here`], or a command that cannot be started.
    pub fn check(&self) -> Result<Report, FollowError> {
        let (manifest, state) = self.position()?;
        self.check_from(&manifest, &state)
    }

    /// `check --at <step>`: judge as if the reader were at `step`, with no
    /// `start` and no state file — what a fork's CI runs (open question 3).
    ///
    /// # Errors
    ///
    /// As [`Follow::check`]; [`FollowError::UnknownStep`].
    pub fn check_at(&self, name: &str) -> Result<Report, FollowError> {
        let manifest = self.manifest()?;
        let step = manifest
            .find(name)
            .ok_or_else(|| FollowError::UnknownStep(name.to_string()))?;
        let state = State {
            repo: manifest.header.repo.clone(),
            at: step.id.clone(),
            attempting: None,
        };
        self.check_from(&manifest, &state)
    }

    fn check_from(&self, manifest: &Manifest, state: &State) -> Result<Report, FollowError> {
        let (target, aim) = Self::aim(manifest, state)?;
        let verdict = self.judge(manifest, target)?;
        let canonical = aim == Aim::Position && self.is_canonical(&target.tag)?;
        Ok(Self::verdict_report(target, aim, &verdict, canonical))
    }

    /// `next`. While the reader is attempting a step — after `next
    /// --hands-on`, or on an exercise they have started — a tree that passes
    /// `check` is *accepted*: the position moves to the attempted step and the
    /// reader's files stay. A failing attempt is not taken over unless
    /// `force`. Otherwise: show the next step's diff, write the files it
    /// changes, move the position, and run `check` unless `no_check`. A file
    /// the reader changed is refused by name unless `force` (requirement 2),
    /// and an answer the book keeps hidden needs `reveal` (Decision 8).
    ///
    /// # Errors
    ///
    /// As [`Follow::here`]; [`FollowError::AtTheEnd`]; [`FollowError::Hidden`];
    /// [`FollowError::WouldOverwrite`]; a file that cannot be written.
    pub fn next(&self, force: bool, no_check: bool, reveal: bool) -> Result<Report, FollowError> {
        let (manifest, state) = self.position()?;
        let at = Self::step(&manifest, &state.at)?;
        let (target, aim) = Self::aim(&manifest, &state)?;
        // An exercise nobody has touched is read past, not judged.
        let started = match aim {
            Aim::Position => false,
            Aim::HandsOn => true,
            Aim::Exercise => !self.is_canonical(&at.tag)?,
        };
        if started && !no_check {
            let verdict = self.judge(&manifest, target)?;
            if verdict == Verdict::Upheld {
                return self.accept(&manifest, state, target);
            }
            if !force {
                let mut report = Self::verdict_report(target, aim, &verdict, false);
                report.text.push_str(
                    "`next` accepts your tree once it holds; `next --force` takes the book's \
                     version instead\n",
                );
                return Ok(report);
            }
        }
        self.advance(&manifest, state, at, force, no_check, reveal)
    }

    /// `next --hands-on`: write only the next step's *given* files and leave
    /// the rest to the reader, then run `check` once. A green result there is
    /// the *trivial* case — the step proves nothing — and `follow` says so
    /// and leaves the reader reading. A mixed step is refused by name; a step
    /// with nothing of the reader's is followed as reading.
    ///
    /// # Errors
    ///
    /// As [`Follow::next`]; [`FollowError::Mixed`];
    /// [`FollowError::AlreadyAttempting`].
    pub fn next_hands_on(&self, force: bool, no_check: bool) -> Result<Report, FollowError> {
        let (manifest, state) = self.position()?;
        if let Some(a) = &state.attempting {
            return Err(FollowError::AlreadyAttempting(a.clone()));
        }
        let at = Self::step(&manifest, &state.at)?;
        let next = Self::next_of(&manifest, at)?;
        let split = &next.hands_on;
        if !split.mixed.is_empty() {
            return Err(FollowError::Mixed {
                tag: next.tag.clone(),
                files: split.mixed.clone(),
            });
        }
        if split.is_reading() {
            let mut report = self.advance(&manifest, state, at, force, no_check, false)?;
            report.text.insert_str(
                0,
                &format!(
                    "nothing in {} is yours to write, so it is followed as reading\n",
                    next.tag
                ),
            );
            return Ok(report);
        }

        let changes: Vec<Change> =
            Change::between(&self.git.tree(&at.tag)?, &self.git.tree(&next.tag)?)
                .into_iter()
                .filter(|c| split.given.contains(&c.path))
                .collect();
        let worktree = Worktree::at(self.git.top()?);
        let mine = Self::readers_changes(&worktree, &changes)?;
        if !mine.is_empty() && !force {
            return Err(FollowError::WouldOverwrite(mine));
        }
        let given: Vec<String> = changes.iter().map(|c| c.path.clone()).collect();
        let mut text = if given.is_empty() {
            String::new()
        } else {
            self.git.diff_between(&at.tag, &next.tag, false, &given)?
        };
        for c in &changes {
            worktree.apply(c)?;
        }
        let mut state = State {
            attempting: Some(next.id.clone()),
            ..state
        };
        state.save(&self.git)?;
        if !mine.is_empty() {
            // Hands-on is file-granular (open question 1): a given region
            // brings its whole file, so code of the reader's outside that
            // region went too.
            let _ = writeln!(
                text,
                "overwrote your changes to (the whole file, including any code of yours \
                 outside its given regions):"
            );
            for p in &mine {
                let _ = writeln!(text, "  {p}");
            }
        }
        let _ = writeln!(
            text,
            "given:   {}",
            if given.is_empty() {
                "nothing".to_string()
            } else {
                given.join(", ")
            }
        );
        let _ = writeln!(text, "yours:   {}", split.yours.join(", "));
        if !no_check && self.judge(&manifest, next)? == Verdict::Upheld {
            state.attempting = None;
            state.save(&self.git)?;
            let _ = writeln!(
                text,
                "trivial: {} already holds with only the given files laid down, so it has \
                 nothing for you to prove; `bower-follow next` follows it as reading",
                next.tag
            );
            return Ok(Report::ok(text));
        }
        text.push_str(&Self::describe(&manifest, &state)?);
        let _ = writeln!(
            text,
            "write your part, then `bower-follow check`; `next` accepts your tree once it holds"
        );
        Ok(Report::ok(text))
    }

    /// Move to the next step on the line, writing the book's files.
    fn advance(
        &self,
        manifest: &Manifest,
        state: State,
        at: &ManifestStep,
        force: bool,
        no_check: bool,
        reveal: bool,
    ) -> Result<Report, FollowError> {
        let next = Self::next_of(manifest, at)?;
        let hidden = Self::is_hidden(manifest, &next.id);
        if hidden && !reveal {
            return Err(FollowError::Hidden {
                tag: next.tag.clone(),
            });
        }
        let changes = Change::between(&self.git.tree(&at.tag)?, &self.git.tree(&next.tag)?);
        let worktree = Worktree::at(self.git.top()?);
        let mine = Self::readers_changes(&worktree, &changes)?;
        if !mine.is_empty() && !force {
            return Err(FollowError::WouldOverwrite(mine));
        }

        let mut text = self.git.diff_between(&at.tag, &next.tag, true, &[])?;
        text.push_str(&self.git.diff_between(&at.tag, &next.tag, false, &[])?);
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
        text.push_str(&Self::describe(manifest, &state)?);
        if no_check {
            return Ok(Report::ok(text));
        }
        // Not `self.check()`: that reads the position again and would repeat
        // `position`'s stale-clone warning.
        let check = self.check_from(manifest, &state)?;
        text.push_str(&check.text);
        Ok(Report {
            text,
            code: check.code,
        })
    }

    /// A green attempt becomes the position, and the reader's files stay.
    fn accept(
        &self,
        manifest: &Manifest,
        state: State,
        target: &ManifestStep,
    ) -> Result<Report, FollowError> {
        let state = State {
            at: target.id.clone(),
            attempting: None,
            ..state
        };
        state.save(&self.git)?;
        let mut text = format!(
            "accepted: your tree upholds {} ({}), so you are now at it, with your own \
             version of it; `bower-follow diff` shows how yours differs from the book's\n",
            target.tag, target.expect
        );
        text.push_str(&Self::describe(manifest, &state)?);
        Ok(Report::ok(text))
    }

    /// The step `check` judges, and why.
    fn aim<'m>(
        manifest: &'m Manifest,
        state: &State,
    ) -> Result<(&'m ManifestStep, Aim), FollowError> {
        if let Some(a) = &state.attempting {
            return Ok((Self::step(manifest, a)?, Aim::HandsOn));
        }
        let at = Self::step(manifest, &state.at)?;
        match &at.exercise {
            Some(x) => Ok((Self::step(manifest, &x.answer)?, Aim::Exercise)),
            None => Ok((at, Aim::Position)),
        }
    }

    /// The next step on `at`'s line, or why there is none.
    fn next_of<'m>(
        manifest: &'m Manifest,
        at: &ManifestStep,
    ) -> Result<&'m ManifestStep, FollowError> {
        manifest
            .next_after(&at.id)
            .ok_or_else(|| FollowError::AtTheEnd {
                tag: at.tag.clone(),
                branch: match &at.line {
                    Line::Main => None,
                    Line::Branch(b) => Some(b.clone()),
                },
            })
    }

    /// Whether `id` answers an exercise the book keeps hidden (EPIC-13
    /// `reveal="never"`).
    fn is_hidden(manifest: &Manifest, id: &str) -> bool {
        manifest.steps.iter().any(|s| {
            s.exercise
                .as_ref()
                .is_some_and(|x| x.reveal == Reveal::Never && x.answer == id)
        })
    }

    /// The paths in `changes` whose working copy the reader changed.
    fn readers_changes(
        worktree: &Worktree,
        changes: &[Change],
    ) -> Result<Vec<String>, FollowError> {
        let mut mine = Vec::new();
        for c in changes {
            if worktree.changed_by_reader(c)? {
                mine.push(c.path.clone());
            }
        }
        Ok(mine)
    }

    /// The step's claim against the working tree, with the manifest's commands.
    fn judge(&self, manifest: &Manifest, step: &ManifestStep) -> Result<Verdict, FollowError> {
        let top = self.git.top()?;
        let role = Self::role(manifest, &step.id);
        let header = &manifest.header;
        Verdict::judge(step.expect, role.as_ref(), |which| {
            let command = match which {
                Which::Check => &header.check,
                Which::Verify => &header.verify,
            };
            self.runner.run(command, &top)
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

    fn verdict_report(step: &ManifestStep, aim: Aim, verdict: &Verdict, canonical: bool) -> Report {
        match verdict {
            Verdict::Upheld if aim == Aim::Position => Report::ok(format!(
                "ok: {} claims {}, and on your tree it holds\n",
                step.tag, step.expect
            )),
            Verdict::Upheld => Report::ok(format!(
                "ok: your tree upholds {} ({}); `bower-follow next` accepts it as yours\n",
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
                let why = match (aim, canonical) {
                    (Aim::Position, true) => {
                        "your tree is the book's own tree for this step, so your toolchain \
                         differs from the one the book was verified with"
                    }
                    (Aim::Position, false) => {
                        "`bower-follow diff` shows how your tree differs from the book's"
                    }
                    _ => "that is the exercise: make it hold, then `bower-follow check` again",
                };
                let _ = writeln!(text, "{why}");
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

    /// The manifest and the saved position, checked against each other. A
    /// missing state file is recovered when `HEAD`'s tree is some step's
    /// (Decision 9), and a stale clone is noted, never fetched (Decision 12).
    fn position(&self) -> Result<(Manifest, State), FollowError> {
        let manifest = self.manifest()?;
        let state = match State::load(&self.git)? {
            Some(state) => state,
            None => self.recover(&manifest)?,
        };
        if state.repo != manifest.header.repo {
            return Err(FollowError::State(format!(
                "the state file follows `{}`, but this repository is `{}`; \
                 run `bower-follow start --restart`",
                state.repo, manifest.header.repo
            )));
        }
        self.note_if_stale(Self::step(&manifest, &state.at)?)?;
        Ok((manifest, state))
    }

    /// The position, from `HEAD`'s tree, when the state file is gone. Saved,
    /// so the next command needs no recovery. Only where `start` has been: a
    /// fresh clone's `HEAD` is the last step's tree, and that reader has not
    /// started.
    fn recover(&self, manifest: &Manifest) -> Result<State, FollowError> {
        if !self.git.branch_exists(Self::BRANCH)? {
            return Err(FollowError::NotFollowing);
        }
        let head = self.git.tree_id("HEAD")?.ok_or(FollowError::NotFollowing)?;
        for step in &manifest.steps {
            if self.git.tree_id(&step.tag)?.as_deref() == Some(head.as_str()) {
                let state = State {
                    repo: manifest.header.repo.clone(),
                    at: step.id.clone(),
                    attempting: None,
                };
                state.save(&self.git)?;
                // `next` never commits, so `HEAD` is where the reader started.
                // A clean tree is that step's; a dirty one may be further on.
                let note = if self.git.dirty()?.is_empty() {
                    format!(
                        "note: the state file was gone; HEAD is {}, so that is where you are",
                        step.tag
                    )
                } else {
                    format!(
                        "note: the state file was gone; HEAD is {}, the step you started from, \
                         so you are placed there. Your tree has changes, so you may have moved \
                         past it: `bower-follow diff` shows how far. To be placed elsewhere, \
                         commit or stash your work, then `bower-follow start --restart --from \
                         <step>`",
                        step.tag
                    )
                };
                self.notes.borrow_mut().push(note);
                return Ok(state);
            }
        }
        Err(FollowError::NotFollowing)
    }

    /// A main-line tag that is not an ancestor of `main` means the book was
    /// rebuilt after the clone: `git fetch` never moves an existing tag. The
    /// reader is told what to run; `follow` has no network code.
    fn note_if_stale(&self, step: &ManifestStep) -> Result<(), FollowError> {
        if step.line != Line::Main {
            return Ok(()); // a branch tag is not on main by design
        }
        let current = match self.git.is_ancestor(&step.tag, Self::MAIN) {
            Ok(yes) => yes,
            Err(FollowError::Git { .. }) => false, // the tag itself is missing
            Err(e) => return Err(e),
        };
        if !current {
            self.notes.borrow_mut().push(format!(
                "warning: {} is not on this clone's main, so the book was rebuilt after \
                 you cloned and your tags are stale. Run `git fetch --tags --force` \
                 (bower-follow never fetches)",
                step.tag
            ));
        }
        Ok(())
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
        let mode = match (&state.attempting, &step.exercise) {
            (Some(a), _) => format!("hands-on, writing {a}"),
            (None, Some(x)) => format!("exercise, `check` judges {}", x.answer),
            (None, None) => "reading".to_string(),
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
            Self::bower_repo_with(dir, Self::MANIFEST)
        }

        /// The repo with its manifest edited: `(from, to)` replacements.
        fn bower_repo_edited(dir: &Path, edits: &[(&str, &str)]) -> FakeGit {
            let mut text = Self::MANIFEST.to_string();
            for (from, to) in edits {
                assert!(text.contains(from), "{from}");
                text = text.replacen(from, to, 1);
            }
            Self::bower_repo_with(dir, &text)
        }

        fn bower_repo_with(dir: &Path, manifest: &str) -> FakeGit {
            FakeGit::with_git_dir(dir)
                .file(
                    "main",
                    "STEPS.md",
                    &format!("# Steps\n\n{}\n", Marker::line("hp")),
                )
                .file("main", MANIFEST_PATH, manifest)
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
        assert!(text.contains("mode      exercise, `check` judges passes"));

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
        let f = Fx::started(tmp.path(), Some("fails"));
        // At the exercise, `check` judges the answer, a strict solution: its
        // verify passes but names no test, so the named-tests verdict refuses.
        let r = f.check().unwrap();
        assert_eq!(r.code, 1, "{}", r.text);
        assert!(r.text.contains("step-003-passes claims pass"), "{}", r.text);
        assert!(r.text.contains("no test results"), "{}", r.text);
    }

    #[test]
    fn follow__next_writes_the_next_tree_and_moves_the_position() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::started(tmp.path(), None);
        f.git.check_out("step-001-init");
        let r = f.next(false, true, false).unwrap();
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

        f.next(false, false, false).unwrap();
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
        let err = f.next(false, true, false).unwrap_err();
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
        let r = f.next(true, true, false).unwrap();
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
        let err = f.next(false, true, false).unwrap_err();
        assert!(
            err.to_string()
                .contains("step-003-passes is the book's last step"),
            "{err}"
        );
    }

    #[test]
    fn follow__check_on_an_exercise_judges_the_answer_not_the_exercise() {
        let tmp = tempfile::tempdir().unwrap();
        let mut f = Fx::started(tmp.path(), Some("fails"));
        f.runner = FakeRunner::with(&[("cargo test", false)]);
        let r = f.check().unwrap();
        assert_eq!(
            r.code, 1,
            "the exercise's own test_fail holding is not an answer"
        );
        assert!(
            r.text
                .contains("step-003-passes claims pass, but its tests failed"),
            "{}",
            r.text
        );
        assert!(r.text.contains("that is the exercise"), "{}", r.text);
        assert!(
            f.here()
                .unwrap()
                .contains("exercise, `check` judges passes")
        );
    }

    #[test]
    fn follow__green_attempt_is_accepted_and_diff_shows_the_readers_version() {
        let tmp = tempfile::tempdir().unwrap();
        let mut git = Fx::bower_repo_edited(tmp.path(), &[(" test=t_greets", "")]);
        git.diff = " src/lib.rs | 1 +\n".into(); // the reader has started
        let f = Fx::follow(git);
        f.start(None, None, Some("fails"), false).unwrap();
        f.git.check_out("step-002-fails");
        std::fs::write(tmp.path().join("src/lib.rs"), "mine").unwrap();
        let r = f.next(false, false, false).unwrap();
        assert_eq!(r.code, 0, "{}", r.text);
        assert!(
            r.text
                .starts_with("accepted: your tree upholds step-003-passes"),
            "{}",
            r.text
        );
        assert_eq!(
            std::fs::read_to_string(tmp.path().join("src/lib.rs")).unwrap(),
            "mine"
        );
        assert_eq!(State::load(&f.git).unwrap().unwrap().at, "passes");
        f.diff(false).unwrap();
        assert!(
            f.git
                .calls
                .borrow()
                .iter()
                .any(|c| c.starts_with("diff step-003-passes"))
        );
    }

    #[test]
    fn follow__red_attempt_needs_force_to_take_the_books_answer() {
        let tmp = tempfile::tempdir().unwrap();
        let mut git = Fx::bower_repo(tmp.path());
        git.diff = " src/lib.rs | 1 +\n".into();
        let mut f = Fx::follow(git);
        f.start(None, None, Some("fails"), false).unwrap();
        f.git.check_out("step-002-fails");
        f.runner = FakeRunner::with(&[("cargo test", false)]);
        let r = f.next(false, false, false).unwrap();
        assert_eq!(r.code, 1);
        assert!(
            r.text.contains("`next --force` takes the book's"),
            "{}",
            r.text
        );
        assert_eq!(State::load(&f.git).unwrap().unwrap().at, "fails");
        f.next(true, true, false).unwrap();
        assert_eq!(State::load(&f.git).unwrap().unwrap().at, "passes");
    }

    #[test]
    fn follow__an_untouched_exercise_is_read_past() {
        let tmp = tempfile::tempdir().unwrap();
        let mut f = Fx::started(tmp.path(), Some("fails"));
        f.git.check_out("step-002-fails");
        f.runner = FakeRunner::with(&[("cargo test", false)]);
        f.next(false, false, false).unwrap();
        assert_eq!(State::load(&f.git).unwrap().unwrap().at, "passes");
        assert_eq!(
            std::fs::read_to_string(tmp.path().join("src/lib.rs")).unwrap(),
            "v3"
        );
    }

    #[test]
    fn follow__hidden_solution_needs_reveal() {
        let tmp = tempfile::tempdir().unwrap();
        let git = Fx::bower_repo_edited(tmp.path(), &[("reveal=fold", "reveal=never")]);
        let f = Fx::follow(git);
        f.start(None, None, Some("fails"), false).unwrap();
        f.git.check_out("step-002-fails");
        let err = f.next(false, true, false).unwrap_err();
        assert!(
            matches!(&err, FollowError::Hidden { tag } if tag == "step-003-passes"),
            "{err}"
        );
        assert!(
            !f.git
                .calls
                .borrow()
                .iter()
                .any(|c| c.starts_with("diff_between"))
        );
        f.next(false, true, true).unwrap();
        assert_eq!(State::load(&f.git).unwrap().unwrap().at, "passes");
    }

    #[test]
    fn follow__hands_on_writes_only_the_given_files_and_attempts_the_step() {
        let tmp = tempfile::tempdir().unwrap();
        let git = Fx::bower_repo_edited(
            tmp.path(),
            &[(
                "yours=src/lib.rs msg=\"fix: passes\"",
                "given=src/new.rs yours=src/lib.rs msg=\"fix: passes\"",
            )],
        );
        let mut f = Fx::follow(git);
        f.start(None, None, Some("fails"), false).unwrap();
        f.git.check_out("step-002-fails");
        f.runner = FakeRunner::with(&[("cargo test", false)]);
        let r = f.next_hands_on(false, false).unwrap();
        assert!(r.text.contains("given:   src/new.rs"), "{}", r.text);
        assert!(r.text.contains("yours:   src/lib.rs"), "{}", r.text);
        assert_eq!(
            std::fs::read_to_string(tmp.path().join("src/new.rs")).unwrap(),
            "new"
        );
        assert_eq!(
            std::fs::read_to_string(tmp.path().join("src/lib.rs")).unwrap(),
            "v2"
        );
        let state = State::load(&f.git).unwrap().unwrap();
        assert_eq!(state.attempting.as_deref(), Some("passes"));
        assert!(f.here().unwrap().contains("hands-on, writing passes"));
        assert!(matches!(
            f.next_hands_on(false, false).unwrap_err(),
            FollowError::AlreadyAttempting(_)
        ));
    }

    #[test]
    fn follow__hands_on_force_names_the_whole_files_it_replaced() {
        let tmp = tempfile::tempdir().unwrap();
        let git = Fx::bower_repo_edited(
            tmp.path(),
            &[(
                "yours=src/lib.rs msg=\"fix: passes\"",
                "given=src/new.rs yours=src/lib.rs msg=\"fix: passes\"",
            )],
        );
        let mut f = Fx::follow(git);
        f.start(None, None, Some("fails"), false).unwrap();
        f.git.check_out("step-002-fails");
        std::fs::write(tmp.path().join("src/new.rs"), "mine").unwrap();
        f.runner = FakeRunner::with(&[("cargo test", false)]);
        let err = f.next_hands_on(false, true).unwrap_err();
        assert!(err.to_string().contains("whole file"), "{err}");
        let r = f.next_hands_on(true, true).unwrap();
        assert!(r.text.contains("overwrote your changes to"), "{}", r.text);
        assert!(r.text.contains("  src/new.rs"), "{}", r.text);
        assert!(r.text.contains("whole file"), "{}", r.text);
    }

    #[test]
    fn follow__hands_on_reports_a_trivial_step() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::follow(Fx::bower_repo_edited(tmp.path(), &[(" test=t_greets", "")]));
        f.start(None, None, Some("fails"), false).unwrap();
        f.git.check_out("step-002-fails");
        let r = f.next_hands_on(false, false).unwrap();
        assert!(
            r.text.contains("trivial: step-003-passes already holds"),
            "{}",
            r.text
        );
        let state = State::load(&f.git).unwrap().unwrap();
        assert_eq!((state.at.as_str(), state.attempting), ("fails", None));
    }

    #[test]
    fn follow__hands_on_on_a_mixed_step_is_refused_by_name() {
        let tmp = tempfile::tempdir().unwrap();
        let git = Fx::bower_repo_edited(
            tmp.path(),
            &[("yours=src/lib.rs msg=\"fix", "mixed=src/lib.rs msg=\"fix")],
        );
        let f = Fx::follow(git);
        f.start(None, None, Some("fails"), false).unwrap();
        let err = f.next_hands_on(false, false).unwrap_err();
        assert!(
            matches!(&err, FollowError::Mixed { files, .. } if files == &["src/lib.rs"]),
            "{err}"
        );
        assert!(
            err.to_string()
                .contains("step-003-passes cannot be followed hands-on")
        );
    }

    #[test]
    fn follow__hands_on_onto_a_reading_step_follows_it() {
        let tmp = tempfile::tempdir().unwrap();
        let f = Fx::started(tmp.path(), None);
        f.git.check_out("step-001-init");
        let r = f.next_hands_on(false, true).unwrap();
        assert!(
            r.text.starts_with("nothing in step-002-fails is yours"),
            "{}",
            r.text
        );
        assert_eq!(State::load(&f.git).unwrap().unwrap().at, "fails");
    }

    #[test]
    fn follow__stale_tags_are_detected_not_fetched() {
        let tmp = tempfile::tempdir().unwrap();
        let mut git = Fx::bower_repo(tmp.path());
        git.stale = true;
        let f = Fx::follow(git);
        f.start(None, None, None, false).unwrap();
        let text = f.run(&Verb::Where).unwrap().text;
        assert!(
            text.starts_with("warning: step-001-init is not on this clone's main"),
            "{text}"
        );
        assert!(text.contains("git fetch --tags --force"), "{text}");
        assert!(text.contains("step 1 of 3"), "where still answers: {text}");
        assert!(!f.git.calls.borrow().iter().any(|c| c.contains("fetch")));
    }

    #[test]
    fn follow__next_on_a_stale_clone_warns_once() {
        let tmp = tempfile::tempdir().unwrap();
        let mut git = Fx::bower_repo(tmp.path());
        git.stale = true;
        let f = Fx::follow(git);
        f.start(None, None, None, false).unwrap();
        f.git.check_out("step-001-init");
        let text = f
            .run(&Verb::Next {
                force: false,
                no_check: false,
                reveal: false,
                hands_on: false,
            })
            .unwrap()
            .text;
        assert_eq!(text.matches("warning:").count(), 1, "{text}");
    }

    #[test]
    fn follow__a_lost_state_file_with_a_dirty_tree_is_not_claimed_as_the_position() {
        let tmp = tempfile::tempdir().unwrap();
        let mut git = Fx::bower_repo(tmp.path());
        git.branches.borrow_mut().insert("follow".into());
        git.dirty = vec!["src/lib.rs".into()];
        git.tree_ids = [
            ("HEAD".to_string(), "t1".to_string()),
            ("step-001-init".to_string(), "t1".to_string()),
        ]
        .into();
        let f = Fx::follow(git);
        let text = f.run(&Verb::Where).unwrap().text;
        assert!(
            text.starts_with(
                "note: the state file was gone; HEAD is step-001-init, the step you started from"
            ),
            "{text}"
        );
        assert!(!text.contains("so that is where you are"), "{text}");
        assert!(text.contains("start --restart --from"), "{text}");
    }

    #[test]
    fn follow__a_lost_state_file_is_recovered_from_head() {
        let tmp = tempfile::tempdir().unwrap();
        let mut git = Fx::bower_repo(tmp.path());
        git.branches.borrow_mut().insert("follow".into());
        git.tree_ids = [
            ("HEAD".to_string(), "t2".to_string()),
            ("step-001-init".to_string(), "t1".to_string()),
            ("step-002-fails".to_string(), "t2".to_string()),
        ]
        .into();
        let f = Fx::follow(git);
        let text = f.run(&Verb::Where).unwrap().text;
        assert!(
            text.starts_with("note: the state file was gone; HEAD is step-002-fails"),
            "{text}"
        );
        assert_eq!(State::load(&f.git).unwrap().unwrap().at, "fails", "saved");
    }

    #[test]
    fn follow__no_state_and_no_matching_head_is_not_following() {
        let tmp = tempfile::tempdir().unwrap();
        let mut git = Fx::bower_repo(tmp.path());
        git.branches.borrow_mut().insert("follow".into());
        git.tree_ids = [("HEAD".to_string(), "elsewhere".to_string())].into();
        assert!(matches!(
            Fx::follow(git).here().unwrap_err(),
            FollowError::NotFollowing
        ));
    }

    #[test]
    fn follow__check_at_needs_no_start() {
        let tmp = tempfile::tempdir().unwrap();
        let mut f = Fx::follow(Fx::bower_repo(tmp.path()));
        f.runner = FakeRunner::with(&[("cargo test", false)]);
        let r = f.check_at("1").unwrap();
        assert_eq!(r.code, 1, "{}", r.text);
        assert!(r.text.contains("step-001-init claims pass"), "{}", r.text);
        assert!(State::load(&f.git).unwrap().is_none(), "nothing saved");
        assert!(matches!(
            f.check_at("nope"),
            Err(FollowError::UnknownStep(_))
        ));
    }
}
