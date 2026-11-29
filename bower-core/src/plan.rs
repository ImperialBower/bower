//! The kernel's front door: [`BookPlan::resolve`] takes a book and a catalog and
//! returns everything the replay layer, the preprocessor, and the
//! verifier need — or every error it could find, located.

use std::collections::BTreeMap;

use crate::backmatter::IndexPlacement;
use crate::block::Block;
use crate::branch::{self, BranchSummary, Fold, Line};
use crate::capture;
use crate::directive::{Capture, Expect, Op, Reveal};
use crate::display::{self, BlockDisplay};
use crate::home::HomeBlock;
use crate::source::{BookSource, Location, RepoCatalog, RepoName};
use crate::step::{self, Step, StepId, Touch};
use crate::tree::TreeState;
use crate::{BowerError, Errors};

/// The resolved plan for a whole book: one [`RepoPlan`] per repo the book
/// actually feeds, in catalog order.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BookPlan {
    pub repos: Vec<RepoPlan>,
    /// Every `home="…"` directive, in document order (EPIC-28). Never part
    /// of a repo, a step, or the lock: the renderer fills them in.
    pub homes: Vec<HomeBlock>,
    /// Every `index="…"` directive, in document order (EPIC-12). Like a home
    /// block, never part of a repo, a step, or the lock.
    pub indices: Vec<IndexPlacement>,
}

impl BookPlan {
    #[must_use]
    pub fn repo(&self, name: &str) -> Option<&RepoPlan> {
        self.repos.iter().find(|r| r.repo.0 == name)
    }
}

/// One repo's ordered steps, each carrying its full materialized tree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepoPlan {
    pub repo: RepoName,
    pub steps: Vec<PlannedStep>,
    /// Every branch the repo's steps sit on, in the order each first appears
    /// (EPIC-09). Empty for a straight line.
    pub branches: Vec<BranchSummary>,
    /// Whether the rendered book shows region markers in this repo's blocks
    /// ([`crate::source::RepoSpec::show_region_markers`]).
    pub show_region_markers: bool,
}

impl RepoPlan {
    /// Whether `line` of a block feeding this repo is a region marker the
    /// rendered page must not show.
    #[must_use]
    pub fn strips_line(&self, line: &str) -> bool {
        !self.show_region_markers && crate::tree::TreeState::region_marker(line).is_some()
    }
}

/// One commit-to-be, fully resolved: subject, expectation, book anchor,
/// the files it touches, the complete tree after it, and the display
/// data (spans + line ranges) for every block it contains.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedStep {
    /// 1-based position in the repo's history.
    pub seq: usize,
    pub id: StepId,
    pub msg: String,
    pub expect: Expect,
    pub anchor: Location,
    pub files: Vec<String>,
    /// What each block wrote, one per block × path, in document order: the
    /// file, and whether the whole of it, one region, or its end. The repo's
    /// history shows two edits to one file; this says which was the test
    /// (EPIC-14, hands-on classification).
    pub touches: Vec<Touch>,
    /// The materialized tree after this step — what the replay layer
    /// writes and commits.
    pub tree: TreeState,
    pub displays: Vec<BlockDisplay>,
    /// Where every block of this step opens, in document order: its
    /// directive's location. Unlike [`Self::displays`] this counts the blocks
    /// that print nothing — `op="none"`, `"delete"` and `"copy"` — so a
    /// renderer told to hide the step (`reveal="never"`, EPIC-13) can find
    /// all of it.
    pub block_locs: Vec<Location>,
    /// Live notebook cells bound to this step (§ 15), in document order.
    pub play_cells: Vec<PlayCell>,
    /// The "your turn" point on this step, if the book declares one.
    pub exercise: Option<Exercise>,
    /// The exercise this step answers, if any: the inverse of
    /// [`Exercise::answer`] (EPIC-13). A step answers at most one strict
    /// exercise; when plain exercises share it, the first in document order.
    pub solves: Option<StepId>,
    /// What the compiler said at this step, as the book records it: every
    /// `output="…"` block bound here, in document order (EPIC-11).
    pub outputs: Vec<CapturedOutput>,
    /// Transcripts of sessions with this step's own program: every
    /// `repl="…"` block bound here, in document order (EPIC-25).
    pub repls: Vec<ReplCell>,
    /// The line this step's commit sits on (EPIC-09).
    pub line: Line,
    /// Parent seqs: `0` is the scaffolding commit. One, or two for a merge —
    /// main's head, then the branch's.
    pub parents: Vec<usize>,
    /// The branch this step merges, when it is a merge.
    pub merges: Option<String>,
}

/// One `notebook="play"` cell: live code the ipynb target renders as an
/// executable cell against this step's state. Never part of any tree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlayCell {
    pub loc: Location,
    /// The fence info string (`python`, typically).
    pub info: String,
    pub lines: Vec<String>,
}

/// One `repl="…"` block (EPIC-25): a transcript of a session with the bound
/// step's own program. Lines that start with its [`ReplCell::prompt`] are what
/// the reader typed; the lines after one, up to the next, are the program's reply.
/// Never part of any tree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplCell {
    /// The directive: where errors and drift reports point.
    pub loc: Location,
    /// The command whose stdin takes the inputs, whitespace-normalized:
    /// `cargo run -q --example repl`.
    pub command: String,
    /// The author's fence info string.
    pub info: String,
    /// The fence body, as written.
    pub lines: Vec<String>,
    /// What marks a line as input: `prompt="…"`, else [`ReplCell::PROMPT`].
    pub prompt: String,
}

/// One line the reader typed, and what the program said back.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Exchange {
    /// The input, without its prompt.
    pub input: String,
    /// Every line of the reply, in order. May be empty.
    pub reply: Vec<String>,
}

impl ReplCell {
    /// The prompt a transcript uses unless its directive names another.
    pub const PROMPT: &str = ">";

    /// The input on `line`, if it is one: the prompt alone, or the prompt, a
    /// space, and the text.
    #[must_use]
    pub fn input_of<'l>(&self, line: &'l str) -> Option<&'l str> {
        let rest = line.strip_prefix(self.prompt.as_str())?;
        if rest.is_empty() {
            Some("")
        } else {
            rest.strip_prefix(' ')
        }
    }

    /// The transcript as exchanges, in order. Lines before the first input
    /// are not part of any exchange: `plan` refuses them
    /// (`BowerError::ReplReplyBeforeInput`).
    #[must_use]
    pub fn exchanges(&self) -> Vec<Exchange> {
        let mut out: Vec<Exchange> = Vec::new();
        for line in &self.lines {
            if let Some(input) = self.input_of(line) {
                out.push(Exchange {
                    input: input.to_string(),
                    reply: Vec::new(),
                });
            } else if let Some(last) = out.last_mut() {
                last.reply.push(line.clone());
            }
        }
        out
    }

    /// What the program is fed: every input, one per line.
    #[must_use]
    pub fn stdin(&self) -> String {
        let mut fed = String::new();
        for e in self.exchanges() {
            fed.push_str(&e.input);
            fed.push('\n');
        }
        fed
    }

    /// What the program must print for that input: every reply, in order.
    #[must_use]
    pub fn expected(&self) -> Vec<String> {
        self.exchanges().into_iter().flat_map(|e| e.reply).collect()
    }

    /// Attach every `repl` block of `repo` to its step, with the output-block
    /// rule: an explicit `step=`, else the nearest preceding code block. Its
    /// program runs where an `output="run"` program would — only where the
    /// step must compile — so a transcript bound anywhere else is refused.
    fn bind_all(
        blocks: &[Block],
        repo: &RepoName,
        index: &StepIndex,
        planned: &mut [PlannedStep],
        errors: &mut Errors,
    ) {
        for b in blocks.iter().filter(|b| &b.repo == repo) {
            let Some(command) = &b.repl else { continue };
            let idx = match index.locate(b.step.as_deref(), b.seq_in_book) {
                Ok(idx) => idx,
                Err(Unbindable::UnknownStep(step)) => {
                    errors.push(BowerError::ReplUnknownStep {
                        loc: b.loc.clone(),
                        step,
                    });
                    continue;
                }
                Err(Unbindable::NoPrecedingStep) => {
                    errors.push(BowerError::ReplUnbound { loc: b.loc.clone() });
                    continue;
                }
            };
            let step = &mut planned[idx];
            if !Capture::Run.runs_under(step.expect) {
                errors.push(BowerError::ReplNeverRuns {
                    loc: b.loc.clone(),
                    step: step.id.0.clone(),
                    expect: step.expect,
                });
                continue;
            }
            let cell = Self {
                loc: b.loc.clone(),
                command: command.clone(),
                info: b.content.info.clone(),
                lines: b.content.lines.clone(),
                prompt: b.prompt.clone().unwrap_or_else(|| Self::PROMPT.to_string()),
            };
            if cell
                .lines
                .first()
                .is_some_and(|l| cell.input_of(l).is_none())
            {
                errors.push(BowerError::ReplReplyBeforeInput { loc: b.loc.clone() });
                continue;
            }
            step.repls.push(cell);
        }
    }
}

/// One `output="…"` block, bound to a step. Never part of any tree, so
/// recording one moves no SHA (EPIC-11 Decision 9).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapturedOutput {
    /// The directive: where errors point and where `--record` writes.
    pub loc: Location,
    pub capture: Capture,
    /// The command of an `output="run"` block; `None` for `check` and
    /// `verify`, whose commands live in `bower.toml`.
    pub run: Option<String>,
    /// The author's fence info string, kept on rewrite.
    pub info: String,
    /// The fence body, tidied (`capture::Recorded::tidy`). Empty means "not recorded
    /// yet".
    pub lines: Vec<String>,
}

/// One "your turn" point, bound to a step. Never part of any tree. See
/// `docs/superpowers/specs/2026-09-06-exercises-design.md`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Exercise {
    /// The directive that declared it — where errors point.
    pub loc: Location,
    pub form: ExerciseForm,
    /// Where the box renders: the block form's own directive, or the key
    /// form's step's last block in book order.
    pub at: Location,
    /// The `exercise="…"` value: one imperative line.
    pub task: String,
    /// The block form's fenced body, verbatim markdown. Empty for the key
    /// form.
    pub detail: Vec<String>,
    /// The step that carries the answer: `solution=`, else the next step on
    /// the exercise's line.
    pub answer: StepId,
    /// `tests="…"`: the libtest names the reader turns green. Empty when the
    /// exercise names none (EPIC-13).
    pub tests: Vec<String>,
    /// `answer` came from `solution=` rather than the next-step default.
    pub named: bool,
    /// Whether the answer's text is printed.
    pub reveal: Reveal,
}

impl Exercise {
    /// The new keys in the lock, each only when present, so a book that uses
    /// none of them locks byte for byte as before EPIC-13.
    fn lock_suffix(x: &Self) -> String {
        let mut out = String::new();
        if !x.tests.is_empty() {
            out.push_str(" tests=");
            out.push_str(&x.tests.join(","));
        }
        if x.named {
            out.push_str(" solution=named");
        }
        if x.reveal == Reveal::Never {
            out.push_str(" reveal=never");
        }
        out
    }

    /// Names tests or a solution: it carries trailers, and its answer must be
    /// `pass` (EPIC-13 Decision 8, rule 5).
    #[must_use]
    pub fn strict(&self) -> bool {
        !self.tests.is_empty() || self.named
    }
}

/// How an exercise was written: a key on a tree block's directive, or its
/// own directive with a fenced body.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExerciseForm {
    Key,
    Block,
}

impl std::fmt::Display for ExerciseForm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Key => "key",
            Self::Block => "block",
        })
    }
}

impl PlannedStep {
    /// The stable tag name the replay layer creates for this step and the
    /// rendered book links to: `step-012-rank-enum`.
    #[must_use]
    pub fn tag(&self) -> String {
        format!("step-{:03}-{}", self.seq, self.id)
    }
}

/// Where a non-tree block (a play cell, a block-form exercise) attaches: step
/// ids, and the document position of every code block, for the two binding
/// rules of spec § 15.1 — an explicit `step=`, else the nearest preceding
/// code block of the repo.
struct StepIndex {
    by_id: BTreeMap<String, usize>,
    /// (document position of a code block) → index of its planned step,
    /// sorted by position.
    by_doc_pos: Vec<(usize, usize)>,
}

/// Why a non-tree block could not be bound; the caller names the error.
enum Unbindable {
    NoPrecedingStep,
    UnknownStep(String),
}

impl StepIndex {
    fn new(ordered: &[Step], planned: &[PlannedStep]) -> Self {
        let by_id: BTreeMap<String, usize> = planned
            .iter()
            .enumerate()
            .map(|(i, s)| (s.id.0.clone(), i))
            .collect();
        let mut by_doc_pos: Vec<(usize, usize)> = Vec::new();
        for s in ordered {
            if let Some(&idx) = by_id.get(&s.id.0) {
                for b in &s.blocks {
                    by_doc_pos.push((b.seq_in_book, idx));
                }
            }
        }
        by_doc_pos.sort_unstable();
        Self { by_id, by_doc_pos }
    }

    fn locate(&self, explicit: Option<&str>, seq_in_book: usize) -> Result<usize, Unbindable> {
        match explicit {
            Some(id) => self
                .by_id
                .get(id)
                .copied()
                .ok_or_else(|| Unbindable::UnknownStep(id.to_string())),
            None => self
                .by_doc_pos
                .iter()
                .take_while(|(pos, _)| *pos < seq_in_book)
                .last()
                .map(|&(_, idx)| idx)
                .ok_or(Unbindable::NoPrecedingStep),
        }
    }
}

impl BookPlan {
    /// Resolve a book against a repo catalog: extract, group, order, fold,
    /// and line-map — one pass, all errors collected.
    ///
    /// Determinism contract: equal inputs produce an equal [`BookPlan`],
    /// down to every tree byte and line range.
    ///
    /// # Errors
    ///
    /// Returns every [`crate::BowerError`] found anywhere in the pass; a plan
    /// is only produced when there are none.
    pub fn resolve(book: &BookSource, catalog: &RepoCatalog) -> Result<BookPlan, Errors> {
        let mut errors = Errors::default();

        let (blocks, extract_errors) = Block::extract(book, catalog);
        errors.extend(extract_errors);
        let homes = HomeBlock::locate(book, &mut errors);
        let indices = IndexPlacement::locate(book, &mut errors);

        let (pr_blocks, rest): (Vec<_>, Vec<_>) = blocks.into_iter().partition(|b| b.pr_block);
        let (play_blocks, rest): (Vec<_>, Vec<_>) = rest.into_iter().partition(|b| b.play);
        let (repl_blocks, rest): (Vec<_>, Vec<_>) =
            rest.into_iter().partition(|b| b.repl.is_some());
        let (output_blocks, rest): (Vec<_>, Vec<_>) =
            rest.into_iter().partition(|b| b.output.is_some());
        let (exercise_blocks, code_blocks): (Vec<_>, Vec<_>) =
            rest.into_iter().partition(|b| b.exercise_block);

        let steps = step::Step::group(code_blocks, &mut errors);

        let mut repos = Vec::new();
        for (name, spec) in &catalog.0 {
            let mine: Vec<Step> = steps.iter().filter(|s| &s.repo == name).cloned().collect();
            if mine.is_empty() {
                continue;
            }
            let ordered = step::Step::order(name, mine, &mut errors);

            let mut fold = Fold::new(&book.assets);
            let mut planned = Vec::new();
            for (i, s) in ordered.iter().enumerate() {
                let seq = i + 1;
                let folded = fold.step(seq, s, &mut errors);
                let materialized = folded.tree.materialized(spec.keep_region_markers);

                let displays =
                    Self::displays(s, &materialized, spec.keep_region_markers, &mut errors);

                planned.push(PlannedStep {
                    seq,
                    id: s.id.clone(),
                    msg: s.msg.clone(),
                    expect: s.expect,
                    anchor: s.anchor.clone(),
                    files: s.files(),
                    touches: s.blocks.iter().flat_map(Step::touches).collect(),
                    tree: materialized,
                    displays,
                    block_locs: s.blocks.iter().map(|b| b.loc.clone()).collect(),
                    play_cells: Vec::new(),
                    exercise: None,
                    solves: None,
                    outputs: Vec::new(),
                    repls: Vec::new(),
                    line: folded.line,
                    parents: folded.parents,
                    merges: folded.merges,
                });
            }
            let mut branches = fold.finish();
            branch::BranchSummary::bind_prs(&mut branches, &ordered, &pr_blocks, name, &mut errors);
            Self::check_branch_refs(&branches, &planned, &mut errors);

            let index = StepIndex::new(&ordered, &planned);
            Self::bind_play_cells(&play_blocks, name, &index, &mut planned, &mut errors);
            ReplCell::bind_all(&repl_blocks, name, &index, &mut planned, &mut errors);
            Self::bind_exercises(
                &exercise_blocks,
                name,
                &ordered,
                &index,
                &mut planned,
                &mut errors,
            );
            Self::bind_outputs(&output_blocks, name, &index, &mut planned, &mut errors);

            repos.push(RepoPlan {
                repo: name.clone(),
                steps: planned,
                branches,
                show_region_markers: spec.show_region_markers,
            });
        }

        IndexPlacement::check(&indices, catalog, &repos, &mut errors);

        if errors.is_empty() {
            Ok(BookPlan {
                repos,
                homes,
                indices,
            })
        } else {
            Err(errors)
        }
    }

    /// One display per fence of every block of `s` that prints one, its
    /// line ranges resolved against `tree`, the step's materialized tree.
    fn displays(
        s: &Step,
        tree: &TreeState,
        keep_region_markers: bool,
        errors: &mut Errors,
    ) -> Vec<BlockDisplay> {
        let mut displays = Vec::new();
        for b in &s.blocks {
            if matches!(b.op, Op::Prose | Op::Delete | Op::Copy) {
                continue;
            }
            // One display per fence (EPIC-24): a block written in parts
            // gets a header and a line range for each, anchored in order
            // so a short part cannot bind to an earlier match.
            let fences = b.fences();
            let count = fences.len();
            let mut floor = 0;
            for (k, fence) in fences.iter().enumerate() {
                let mut d = display::BlockDisplay::analyze(fence, errors);
                d.resolve_ranges_from(tree, keep_region_markers, &s.id.0, floor, errors);
                floor = d
                    .ranges
                    .iter()
                    .flatten()
                    .map(|r| r.end)
                    .max()
                    .unwrap_or(floor);
                if !b.parts.is_empty() {
                    d.part = Some((k + 1, count));
                }
                displays.push(d);
            }
        }
        displays
    }

    /// Refuse a repo's branches that would collide once they are git refs
    /// (EPIC-09): one a `/`-prefix of another (`refs/heads/a` is a file where
    /// `refs/heads/a/b` needs a directory), or two that are equal ignoring ASCII
    /// case but not identical (a case-insensitive filesystem resolves both to one
    /// ref). `branch_name_problem` already refuses anything under `main/` or
    /// spelled like `main`, so this only ever compares branch to branch.
    ///
    /// Reported once per colliding pair, at the branch whose first step comes
    /// later in plan order — the earlier branch is the one already there.
    fn check_branch_refs(branches: &[BranchSummary], planned: &[PlannedStep], errors: &mut Errors) {
        let first_step = |name: &str| -> Option<&PlannedStep> {
            planned
                .iter()
                .filter(|s| s.line == Line::Branch(name.to_string()))
                .min_by_key(|s| s.seq)
        };
        for (i, a) in branches.iter().enumerate() {
            for b in &branches[..i] {
                // Lowercased: a case-insensitive filesystem resolves `Try/` and
                // `try/` to the same directory, so the prefix test must compare
                // names the way the filesystem would, not byte-for-byte.
                let la = a.name.to_ascii_lowercase();
                let lb = b.name.to_ascii_lowercase();
                let collides = la.starts_with(&format!("{lb}/"))
                    || lb.starts_with(&format!("{la}/"))
                    || (la == lb && a.name != b.name);
                if !collides {
                    continue;
                }
                // The later branch in plan order is the one that collides with
                // what was already there.
                let (later, other) = match (first_step(&a.name), first_step(&b.name)) {
                    (Some(sa), Some(sb)) if sb.seq < sa.seq => (a, b),
                    (Some(_), Some(_)) => (b, a),
                    _ => (a, b),
                };
                let Some(step) = first_step(&later.name) else {
                    continue;
                };
                errors.push(BowerError::InvalidBranchName {
                    loc: step.anchor.clone(),
                    name: later.name.clone(),
                    reason: format!("it collides with branch `{}` as a git ref", other.name),
                });
            }
        }
    }

    /// Attach each play block of `repo` to its step: the explicit `step=` when
    /// given, else the step containing the nearest preceding code block of the
    /// same repo in document order — you play with what you just built.
    fn bind_play_cells(
        play_blocks: &[Block],
        repo: &RepoName,
        index: &StepIndex,
        planned: &mut [PlannedStep],
        errors: &mut Errors,
    ) {
        for p in play_blocks.iter().filter(|p| &p.repo == repo) {
            match index.locate(p.step.as_deref(), p.seq_in_book) {
                Ok(idx) => planned[idx].play_cells.push(PlayCell {
                    loc: p.loc.clone(),
                    info: p.content.info.clone(),
                    lines: p.content.lines.clone(),
                }),
                Err(Unbindable::UnknownStep(step)) => {
                    errors.push(BowerError::PlayCellUnknownStep {
                        loc: p.loc.clone(),
                        step,
                    });
                }
                Err(Unbindable::NoPrecedingStep) => {
                    errors.push(BowerError::PlayCellUnbound { loc: p.loc.clone() });
                }
            }
        }
    }

    /// Attach every exercise of `repo` to its step, in document order so a
    /// duplicate is reported at the second one. Key forms ride on their own
    /// step's blocks; block forms bind exactly as play cells do. The answer is
    /// the next step on the exercise's line (EPIC-09 Decision 11), so the last
    /// step of a line cannot carry one.
    fn bind_exercises(
        exercise_blocks: &[Block],
        repo: &RepoName,
        ordered: &[Step],
        index: &StepIndex,
        planned: &mut [PlannedStep],
        errors: &mut Errors,
    ) {
        // (document position, declaring block, form, bound step index)
        let mut found: Vec<(usize, &Block, ExerciseForm, Option<usize>)> = Vec::new();

        for (idx, s) in ordered.iter().enumerate() {
            for b in s.blocks.iter().filter(|b| b.exercise.is_some()) {
                found.push((b.seq_in_book, b, ExerciseForm::Key, Some(idx)));
            }
        }
        for b in exercise_blocks.iter().filter(|b| &b.repo == repo) {
            let target = match index.locate(b.step.as_deref(), b.seq_in_book) {
                Ok(idx) => Some(idx),
                Err(Unbindable::UnknownStep(step)) => {
                    errors.push(BowerError::ExerciseUnknownStep {
                        loc: b.loc.clone(),
                        step,
                    });
                    None
                }
                Err(Unbindable::NoPrecedingStep) => {
                    errors.push(BowerError::ExerciseUnbound { loc: b.loc.clone() });
                    None
                }
            };
            found.push((b.seq_in_book, b, ExerciseForm::Block, target));
        }
        found.sort_by_key(|(pos, ..)| *pos);

        for (_, b, form, target) in found {
            let Some(idx) = target else { continue };
            let step_id = planned[idx].id.0.clone();
            if planned[idx].exercise.is_some() {
                errors.push(BowerError::ExerciseDuplicate {
                    loc: b.loc.clone(),
                    step: step_id,
                });
                continue;
            }
            let Some(ans) = Self::answer_index(b, index, planned, idx, errors) else {
                continue;
            };
            if !Self::exercise_rules_hold(b, &planned[idx], &planned[ans], errors) {
                continue;
            }
            let at = match form {
                ExerciseForm::Block => b.loc.clone(),
                ExerciseForm::Key => ordered[idx]
                    .blocks
                    .iter()
                    .max_by_key(|x| x.seq_in_book)
                    .map_or_else(|| b.loc.clone(), |x| x.end_loc().clone()),
            };
            if planned[ans].solves.is_none() {
                planned[ans].solves = Some(planned[idx].id.clone());
            }
            planned[idx].exercise = Some(Exercise {
                loc: b.loc.clone(),
                form,
                at,
                task: b.exercise.clone().unwrap_or_default(),
                detail: match form {
                    ExerciseForm::Block => b.content.lines.clone(),
                    ExerciseForm::Key => Vec::new(),
                },
                answer: planned[ans].id.clone(),
                tests: b.tests.clone(),
                named: b.solution.is_some(),
                reveal: b.reveal.unwrap_or_default(),
            });
        }
    }

    /// The index of the step that answers the exercise `b` on `planned[idx]`:
    /// its `solution=`, which must descend from the exercise (EPIC-13 rule 4),
    /// else the next step on its line. Reports why there is none.
    fn answer_index(
        b: &Block,
        index: &StepIndex,
        planned: &[PlannedStep],
        idx: usize,
        errors: &mut Errors,
    ) -> Option<usize> {
        let step = &planned[idx].id.0;
        let ans = if let Some(id) = &b.solution {
            let Some(&ans) = index.by_id.get(id) else {
                errors.push(BowerError::SolutionUnknownStep {
                    loc: b.loc.clone(),
                    step: id.clone(),
                });
                return None;
            };
            if !Self::descends(planned, ans, idx) {
                errors.push(BowerError::SolutionNotAfterExercise {
                    loc: b.loc.clone(),
                    exercise: step.clone(),
                    solution: id.clone(),
                });
                return None;
            }
            ans
        } else {
            let Some(ans) =
                Self::next_on_line(planned, idx).and_then(|s| index.by_id.get(&s.id.0).copied())
            else {
                errors.push(BowerError::ExerciseWithoutAnswer {
                    loc: b.loc.clone(),
                    step: step.clone(),
                });
                return None;
            };
            ans
        };
        // Rule 6 binds strict exercises only. Two plain exercises may share
        // their default answer (a branch head and the main step before its
        // merge both answer with the merge), as they could before EPIC-13;
        // `solves` then names the first.
        if let Some(first) = &planned[ans].solves {
            let first_strict = index
                .by_id
                .get(&first.0)
                .and_then(|&i| planned[i].exercise.as_ref())
                .is_some_and(Exercise::strict);
            let strict = !b.tests.is_empty() || b.solution.is_some();
            if strict || first_strict {
                errors.push(BowerError::SolutionShared {
                    loc: b.loc.clone(),
                    solution: planned[ans].id.0.clone(),
                    first: first.0.clone(),
                });
                return None;
            }
        }
        Some(ans)
    }

    /// Rules 2, 3 and 5 of EPIC-13 for the exercise `b` on `here`, answered by
    /// `answer`. Every broken rule is reported; `false` if any was.
    fn exercise_rules_hold(
        b: &Block,
        here: &PlannedStep,
        answer: &PlannedStep,
        errors: &mut Errors,
    ) -> bool {
        let before = errors.len();
        if !b.tests.is_empty() && here.expect != Expect::TestFail {
            errors.push(BowerError::ExerciseTestsNeedTestFail {
                loc: b.loc.clone(),
                step: here.id.0.clone(),
                expect: here.expect,
            });
        }
        let strict = !b.tests.is_empty() || b.solution.is_some();
        if strict && answer.expect != Expect::Pass {
            errors.push(BowerError::SolutionNotGreen {
                loc: b.loc.clone(),
                solution: answer.id.0.clone(),
                expect: answer.expect,
            });
        }
        for test in &b.tests {
            if !here.tree.defines_fn(test) {
                errors.push(BowerError::ExerciseTestAbsent {
                    loc: b.loc.clone(),
                    step: here.id.0.clone(),
                    test: test.clone(),
                });
            } else if !answer.tree.defines_fn(test) {
                errors.push(BowerError::SolutionDropsTest {
                    loc: b.loc.clone(),
                    solution: answer.id.0.clone(),
                    test: test.clone(),
                });
            }
        }
        errors.len() == before
    }

    /// Is `planned[ancestor]` a proper ancestor of `planned[idx]` on the
    /// parents DAG? Seq `n` is `planned[n - 1]`; seq 0 is the scaffolding.
    fn descends(planned: &[PlannedStep], idx: usize, ancestor: usize) -> bool {
        let target = ancestor + 1;
        let mut stack: Vec<usize> = planned[idx].parents.clone();
        let mut seen = std::collections::BTreeSet::new();
        while let Some(seq) = stack.pop() {
            if seq == target {
                return true;
            }
            if seq == 0 || seq < target || !seen.insert(seq) {
                continue;
            }
            if let Some(p) = planned.get(seq - 1) {
                stack.extend(p.parents.iter().copied());
            }
        }
        false
    }

    /// The step that answers an exercise on `planned[idx]` (EPIC-09 Decision 11):
    /// the next step on the same line — or, for a branch's head, the step that
    /// merges it. An unmerged head has none.
    fn next_on_line(planned: &[PlannedStep], idx: usize) -> Option<&PlannedStep> {
        let here = planned.get(idx)?;
        planned.get(idx + 1..)?.iter().find(|s| {
            s.line == here.line
                || matches!(&here.line, Line::Branch(b) if s.merges.as_deref() == Some(b.as_str()))
        })
    }

    /// Attach every output block of `repo` to its step, with the play-cell rule:
    /// an explicit `step=`, else the nearest preceding code block. Blocks arrive in
    /// document order, so a duplicate — the same capture, and for `run` the same
    /// command — is reported at the second one. A capture the verifier would never
    /// run at that step is refused here, at plan time: a fence nothing could fill
    /// is a typo.
    fn bind_outputs(
        output_blocks: &[Block],
        repo: &RepoName,
        index: &StepIndex,
        planned: &mut [PlannedStep],
        errors: &mut Errors,
    ) {
        for b in output_blocks.iter().filter(|b| &b.repo == repo) {
            let Some(capture) = b.output else { continue };
            let idx = match index.locate(b.step.as_deref(), b.seq_in_book) {
                Ok(idx) => idx,
                Err(Unbindable::UnknownStep(step)) => {
                    errors.push(BowerError::OutputUnknownStep {
                        loc: b.loc.clone(),
                        step,
                    });
                    continue;
                }
                Err(Unbindable::NoPrecedingStep) => {
                    errors.push(BowerError::OutputUnbound { loc: b.loc.clone() });
                    continue;
                }
            };
            let step = &mut planned[idx];
            if !capture.runs_under(step.expect) {
                errors.push(BowerError::OutputNeverRuns {
                    loc: b.loc.clone(),
                    step: step.id.0.clone(),
                    capture,
                    expect: step.expect,
                });
                continue;
            }
            if step
                .outputs
                .iter()
                .any(|o| o.capture == capture && o.run == b.run)
            {
                errors.push(BowerError::OutputDuplicate {
                    loc: b.loc.clone(),
                    step: step.id.0.clone(),
                    capture,
                    run: b.run.clone(),
                });
                continue;
            }
            step.outputs.push(CapturedOutput {
                loc: b.loc.clone(),
                capture,
                run: b.run.clone(),
                info: b.content.info.clone(),
                lines: capture::Recorded::tidy(&b.content.lines),
            });
        }
    }

    /// Render the plan as `bower.lock` text: the human-readable manifest that
    /// makes reordering visible in diffs and code review. Pure string out —
    /// the caller writes the file.
    #[must_use]
    pub fn lock_text(&self) -> String {
        use std::fmt::Write;

        let mut out = String::from("# bower.lock — generated; review, don't edit\n");
        for repo in &self.repos {
            let _ = writeln!(out, "\n[{}]", repo.repo);
            for s in &repo.steps {
                let _ = writeln!(
                    out,
                    "{:03} {} expect={} anchor={} files={}{}{}",
                    s.seq,
                    s.id,
                    s.expect,
                    s.anchor,
                    s.files.join(","),
                    if s.play_cells.is_empty() {
                        String::new()
                    } else {
                        format!(" play={}", s.play_cells.len())
                    },
                    PlannedStep::line_suffix(s)
                );
                if let Some(x) = &s.exercise {
                    let _ = writeln!(
                        out,
                        "    exercise form={} answer={} task={:?}{}",
                        x.form,
                        x.answer,
                        x.task,
                        Exercise::lock_suffix(x)
                    );
                    for line in &x.detail {
                        let _ = writeln!(out, "    | {line}");
                    }
                }
                // Every recorded line, so a rewording shows up in review as a
                // diff of the lock as well as of the chapter.
                for o in &s.outputs {
                    match &o.run {
                        Some(command) => {
                            let _ =
                                writeln!(out, "    output {} {command:?} at={}", o.capture, o.loc);
                        }
                        None => {
                            let _ = writeln!(out, "    output {} at={}", o.capture, o.loc);
                        }
                    }
                    for line in &o.lines {
                        let _ = writeln!(out, "    > {line}");
                    }
                }
                for r in &s.repls {
                    let _ = writeln!(out, "    repl {:?} at={}", r.command, r.loc);
                    for line in &r.lines {
                        let _ = writeln!(out, "    | {line}");
                    }
                }
            }
            // Only for a repo that has one: a straight line's lock gains nothing.
            if !repo.branches.is_empty() {
                let _ = writeln!(out, "\n[{}.branches]", repo.repo);
                for b in &repo.branches {
                    let merged = b
                        .merged_at
                        .map_or_else(|| "no".to_string(), |m| format!("{m:03}"));
                    let pr = b.pr.as_ref().map_or_else(String::new, |p| {
                        format!(" pr={:?} state={}", p.title, p.state)
                    });
                    let _ = writeln!(
                        out,
                        "{} from={:03} head={:03} merged={merged}{pr}",
                        b.name, b.forked_from, b.head
                    );
                    // The description, line by line, so a rewording shows up in
                    // review as a diff of the lock, as an exercise's detail does.
                    for line in b.pr.iter().flat_map(|p| &p.body) {
                        let _ = writeln!(out, "    | {line}");
                    }
                }
            }
        }
        out
    }
}

impl PlannedStep {
    /// A step's line in the lock, where it has one to state (EPIC-09 Decision 13):
    /// a branch step's line and parent, a merge's parents and branch, and nothing
    /// for a main step — so a straight line's lock is what it always was.
    fn line_suffix(s: &PlannedStep) -> String {
        let parents = s
            .parents
            .iter()
            .map(|p| format!("{p:03}"))
            .collect::<Vec<_>>()
            .join(",");
        match (&s.line, &s.merges) {
            (Line::Branch(b), _) => format!(" line={b} parents={parents}"),
            (Line::Main, Some(m)) => format!(" parents={parents} merges={m}"),
            (Line::Main, None) => String::new(),
        }
    }
}

/// Deprecated: kept for one release after the move into [`BookPlan`].
///
/// # Errors
///
/// As [`BookPlan::resolve`].
#[deprecated(since = "0.2.2", note = "use `BookPlan::resolve`")]
pub fn plan(book: &BookSource, catalog: &RepoCatalog) -> Result<BookPlan, Errors> {
    BookPlan::resolve(book, catalog)
}

/// Deprecated: kept for one release after the move into [`BookPlan`].
#[deprecated(since = "0.2.2", note = "use `BookPlan::lock_text`")]
#[must_use]
pub fn lock_text(plan: &BookPlan) -> String {
    plan.lock_text()
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod plan_tests {
    use super::*;
    use crate::source::Chapter;

    struct Fx;

    impl Fx {
        fn catalog() -> RepoCatalog {
            RepoCatalog::from_names(&["failers"])
        }

        fn ranks_chapter() -> Chapter {
            Chapter::new(
                "ch01-ranks.md",
                concat!(
                    "# The Rank enum\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/rank.rs\" step=\"rank-enum\" -->\n",
                    "```rust\n",
                    "pub enum Rank { Ace }\n",
                    "// bower:begin from_char\n",
                    "// bower:end from_char\n",
                    "```\n\n",
                    "## From char\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/rank.rs\" op=\"region\" region=\"from_char\" expect=\"compile_fail\" -->\n",
                    "```rust\n",
                    "impl From<char> for Rank { }\n",
                    "```\n",
                ),
            )
        }

        fn exercise_chapter() -> Chapter {
            Chapter::new(
                "ch02-exercise.md",
                concat!(
                    "# Broken\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" step=\"broken\" expect=\"compile_fail\" exercise=\"Make this compile\" -->\n",
                    "```rust\nfn x() -> u32 { \"42\" }\n```\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" op=\"replace\" step=\"fixed\" -->\n",
                    "```rust\nfn x() -> u32 { 42 }\n```\n\n",
                    "<!-- bower repo=\"failers\" exercise=\"Do it without a literal\" -->\n",
                    "```markdown\nParse it instead.\n\n- `str::parse` is one way.\n```\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" op=\"append\" step=\"last\" -->\n",
                    "```rust\n// the end\n```\n",
                ),
            )
        }

        /// Three steps of `failers`: `ex` (a `test_fail` exercise carrying
        /// `keys`, defining `fn adds`), `mid` and `fix` (writing `fix_body` to
        /// `src/lib.rs`), with `ex_expect` and `fix_expect` as given.
        fn strict(keys: &str, ex_expect: &str, fix_body: &str, fix_expect: &str) -> BookSource {
            Self::one(&format!(
                concat!(
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" step=\"ex\" expect=\"{}\" exercise=\"Make it add\" {} -->\n",
                    "```rust\nfn add() -> u32 {{ 1 }}\n#[test]\nfn adds() {{}}\n```\n",
                    "<!-- bower repo=\"failers\" file=\"notes.txt\" step=\"mid\" -->\n",
                    "```text\nmid\n```\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" op=\"replace\" step=\"fix\" expect=\"{}\" -->\n",
                    "```rust\n{}\n```\n",
                ),
                ex_expect, keys, fix_expect, fix_body
            ))
        }

        const FIXED: &str = "fn add() -> u32 { 2 }\n#[test]\nfn adds() {}";

        fn one(text: &str) -> BookSource {
            BookSource::from_chapters(vec![Chapter::new("ch.md", text)])
        }

        fn output_chapter() -> Chapter {
            Chapter::new(
                "ch03-outputs.md",
                concat!(
                    "# Outputs\n\n", // 1-2
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" step=\"broken\" expect=\"compile_fail\" -->\n", // 3
                    "```rust\nfn x() -> u32 { \"42\" }\n```\n\n", // 4-7
                    "<!-- bower repo=\"failers\" output=\"check\" -->\n", // 8
                    "```text\nerror[E0308]: mismatched types   \n[...]\n\n```\n\n", // 9-14
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" op=\"replace\" step=\"fixed\" -->\n", // 15
                    "```rust\nfn x() -> u32 { 42 }\n```\n\n", // 16-19
                    "<!-- bower repo=\"failers\" output=\"check\" step=\"fixed\" -->\n", // 20
                    "```text\n```\n",                         // 21-22
                ),
            )
        }

        fn output_plan() -> BookPlan {
            BookPlan::resolve(
                &BookSource::from_chapters(vec![Self::output_chapter()]),
                &Self::catalog(),
            )
            .unwrap()
        }
    }

    // ---- EPIC-24: one file written as several fences --------------------

    /// `a.rs` in three parts; the last is a lone `}` that an unanchored
    /// search would bind to line 2.
    const PARTS: &str = concat!(
        "<!-- bower repo=\"failers\" step=\"s\" file=\"a.rs\" part=\"one\" -->\n",
        "```rust\nfn a() {\n}\n```\n\n",
        "Prose between.\n\n",
        "<!-- bower part=\"two\" -->\n",
        "```rust\nfn b() {\n```\n\n",
        "<!-- bower part=\"three\" -->\n",
        "```rust\n}\n```\n",
    );

    /// Helpers for the part-group tests.
    struct Parts;

    impl Parts {
        fn plan_of(text: &str) -> Result<BookPlan, Errors> {
            BookPlan::resolve(
                &BookSource::from_chapters(vec![Chapter::new("ch01.md", text)]),
                &Fx::catalog(),
            )
        }
    }

    #[test]
    fn group__part_group_is_one_touch() {
        let text = format!(
            "{PARTS}\n<!-- bower repo=\"failers\" step=\"s\" file=\"b.rs\" -->\n```rust\nb\n```\n"
        );
        let p = Parts::plan_of(&text).unwrap();
        let repo = p.repo("failers").unwrap();
        assert_eq!(repo.steps.len(), 1);
        let s = &repo.steps[0];
        assert_eq!(s.files, ["a.rs", "b.rs"]);
        assert_eq!(s.tree.text("a.rs").unwrap(), "fn a() {\n}\nfn b() {\n}\n");
    }

    #[test]
    fn plan__part_group_yields_one_display_per_fence_in_order() {
        let p = Parts::plan_of(PARTS).unwrap();
        let s = &p.repo("failers").unwrap().steps[0];
        let at: Vec<usize> = s.displays.iter().map(|d| d.loc.line).collect();
        assert_eq!(at, [1, 9, 14]);
        let ranges: Vec<(usize, usize)> = s
            .displays
            .iter()
            .map(|d| {
                let r = d.ranges[0].as_ref().unwrap();
                (r.start, r.end)
            })
            .collect();
        assert_eq!(ranges, [(1, 2), (3, 3), (4, 4)]);
        let parts: Vec<Option<(usize, usize)>> = s.displays.iter().map(|d| d.part).collect();
        assert_eq!(parts, [Some((1, 3)), Some((2, 3)), Some((3, 3))]);
    }

    #[test]
    fn plan__an_ordinary_block_has_no_part_place() {
        let p = Parts::plan_of("<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n")
            .unwrap();
        assert_eq!(p.repos[0].steps[0].displays[0].part, None);
    }

    #[test]
    fn display__show_span_cannot_cross_parts() {
        let text = concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" part=\"one\" -->\n",
            "```rust\n// bower:show\nx\n```\n",
            "<!-- bower part=\"two\" -->\n",
            "```rust\ny\n// bower:show end\n```\n",
        );
        let errors = Parts::plan_of(text).unwrap_err();
        assert!(
            errors
                .0
                .iter()
                .any(|e| matches!(e, BowerError::UnclosedShowSpan { loc } if loc.line == 1)),
            "{errors}"
        );
        assert!(
            errors
                .0
                .iter()
                .any(|e| matches!(e, BowerError::OrphanShowEnd { loc } if loc.line == 6)),
            "{errors}"
        );
    }

    #[test]
    fn exercise__on_a_part_group_sits_after_its_last_fence() {
        let text = concat!(
            "<!-- bower repo=\"failers\" step=\"q\" file=\"a.rs\" part=\"one\" expect=\"compile_fail\" exercise=\"Fix it\" -->\n",
            "```rust\nx\n```\n",
            "<!-- bower part=\"two\" -->\n",
            "```rust\ny\n```\n",
            "<!-- bower repo=\"failers\" step=\"a\" file=\"a.rs\" op=\"replace\" -->\n",
            "```rust\nz\n```\n",
        );
        let p = Parts::plan_of(text).unwrap();
        let x = p.repos[0].steps[0].exercise.as_ref().unwrap();
        assert_eq!(x.at.line, 5);
    }

    #[test]
    fn plan__two_steps_fold_and_anchor() {
        let book = BookSource::from_chapters(vec![Fx::ranks_chapter()]);
        let p = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        let repo = p.repo("failers").unwrap();
        assert_eq!(repo.steps.len(), 2);

        let first = &repo.steps[0];
        assert_eq!(first.tag(), "step-001-rank-enum");
        assert_eq!(
            first.tree.text("src/rank.rs").unwrap(),
            "pub enum Rank { Ace }\n"
        );

        let second = &repo.steps[1];
        assert_eq!(second.expect, Expect::CompileFail);
        assert_eq!(
            second.tree.text("src/rank.rs").unwrap(),
            "pub enum Rank { Ace }\nimpl From<char> for Rank { }\n"
        );
        assert_eq!(second.msg, "ch01-ranks: From char");
    }

    #[test]
    fn plan__is_deterministic() {
        let book = BookSource::from_chapters(vec![Fx::ranks_chapter()]);
        let a = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        let b = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn plan__line_ranges_land_on_the_region_content() {
        let book = BookSource::from_chapters(vec![Fx::ranks_chapter()]);
        let p = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        let second = &p.repo("failers").unwrap().steps[1];
        let range = second.displays[0].ranges[0].clone().unwrap();
        assert_eq!(range.file, "src/rank.rs");
        assert_eq!((range.start, range.end), (2, 2));
    }

    #[test]
    fn plan__collects_errors_instead_of_stopping() {
        let book = BookSource::from_chapters(vec![Chapter::new(
            "bad.md",
            concat!(
                "<!-- bower repo=\"nope\" file=\"a.rs\" -->\n```rust\nx\n```\n",
                "<!-- bower repo=\"failers\" op=\"append\" file=\"never.rs\" -->\n```rust\ny\n```\n",
            ),
        )]);
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert!(errs.len() >= 2, "{errs}");
    }

    #[test]
    fn plan__touches_name_file_region_and_op() {
        use crate::step::TouchKind;
        let book = BookSource::from_chapters(vec![Fx::ranks_chapter(), Fx::exercise_chapter()]);
        let p = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        let steps = &p.repos[0].steps;
        let touch = |file: &str, kind: TouchKind| Touch {
            file: file.to_string(),
            kind,
        };
        assert_eq!(
            steps[0].touches,
            vec![touch("src/rank.rs", TouchKind::Whole)]
        );
        assert_eq!(
            steps[1].touches,
            vec![touch("src/rank.rs", TouchKind::Region("from_char".into()))]
        );
        let last = steps.iter().find(|s| s.id.0 == "last").unwrap();
        assert_eq!(last.touches, vec![touch("src/lib.rs", TouchKind::Append)]);
        // The lock is unchanged by it: touches are a plan value, not a lock key.
        assert!(!p.lock_text().contains("touch"));
    }

    #[test]
    fn lock_text__is_stable_and_readable() {
        let book = BookSource::from_chapters(vec![Fx::ranks_chapter()]);
        let p = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        let lock = p.lock_text();
        assert!(lock.contains("[failers]"));
        assert!(
            lock.contains("001 rank-enum expect=pass anchor=ch01-ranks.md:3 files=src/rank.rs")
        );
        assert!(lock.contains("002"));
    }

    #[test]
    fn plan__lock_text_of_a_linear_book_is_unchanged() {
        // Byte for byte what the lock said before branches existed (EPIC-09
        // Decision 13): no `line=`, no `parents=`, no branch table.
        let book = BookSource::from_chapters(vec![Fx::ranks_chapter()]);
        assert_eq!(
            BookPlan::resolve(&book, &Fx::catalog())
                .unwrap()
                .lock_text(),
            concat!(
                "# bower.lock — generated; review, don't edit\n",
                "\n[failers]\n",
                "001 rank-enum expect=pass anchor=ch01-ranks.md:3 files=src/rank.rs\n",
                "002 ch01-ranks-from-char expect=compile_fail anchor=ch01-ranks.md:12 files=src/rank.rs\n",
            )
        );
    }

    #[test]
    fn exercise__key_form_binds_to_its_own_step_and_the_next_is_the_answer() {
        let book = BookSource::from_chapters(vec![Fx::exercise_chapter()]);
        let p = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        let steps = &p.repo("failers").unwrap().steps;
        let x = steps[0].exercise.as_ref().unwrap();
        assert_eq!(x.form, ExerciseForm::Key);
        assert_eq!(x.task, "Make this compile");
        assert!(x.detail.is_empty(), "{:?}", x.detail);
        assert_eq!(x.answer, StepId("fixed".to_string()));
        assert_eq!(x.loc, Location::new("ch02-exercise.md", 3));
        assert_eq!(x.at, Location::new("ch02-exercise.md", 3));
    }

    #[test]
    fn exercise__block_form_binds_to_the_nearest_preceding_step_with_its_detail() {
        let book = BookSource::from_chapters(vec![Fx::exercise_chapter()]);
        let p = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        let steps = &p.repo("failers").unwrap().steps;
        let x = steps[1].exercise.as_ref().unwrap();
        assert_eq!(x.form, ExerciseForm::Block);
        assert_eq!(x.task, "Do it without a literal");
        assert_eq!(x.at, Location::new("ch02-exercise.md", 13));
        assert_eq!(
            x.detail,
            vec![
                "Parse it instead.".to_string(),
                String::new(),
                "- `str::parse` is one way.".to_string(),
            ]
        );
        assert_eq!(x.answer, StepId("last".to_string()));
        assert!(steps[2].exercise.is_none());
        // The block form's fence never reaches a tree.
        assert_eq!(
            steps[2].tree.text("src/lib.rs").unwrap(),
            "fn x() -> u32 { 42 }\n// the end\n"
        );
    }

    #[test]
    fn exercise__key_form_on_a_multi_block_step_renders_after_the_last_block() {
        let book = BookSource::from_chapters(vec![Chapter::new(
            "ch.md",
            concat!(
                "<!-- bower repo=\"failers\" file=\"a.rs\" step=\"two\" exercise=\"Try\" -->\n```rust\nx\n```\n",
                "<!-- bower repo=\"failers\" file=\"b.rs\" step=\"two\" -->\n```rust\ny\n```\n",
                "<!-- bower repo=\"failers\" file=\"c.rs\" step=\"next\" -->\n```rust\nz\n```\n",
            ),
        )]);
        let p = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        let x = p.repo("failers").unwrap().steps[0]
            .exercise
            .as_ref()
            .unwrap();
        assert_eq!(x.loc.line, 1);
        assert_eq!(x.at.line, 5);
    }

    #[test]
    fn exercise__duplicate_is_reported_at_the_second_one() {
        let book = BookSource::from_chapters(vec![Chapter::new(
            "ch.md",
            concat!(
                "<!-- bower repo=\"failers\" file=\"a.rs\" step=\"one\" exercise=\"First\" -->\n```rust\nx\n```\n",
                "<!-- bower repo=\"failers\" exercise=\"Second\" -->\n```markdown\nmore\n```\n",
                "<!-- bower repo=\"failers\" file=\"b.rs\" step=\"two\" -->\n```rust\ny\n```\n",
            ),
        )]);
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert_eq!(errs.len(), 1, "{errs}");
        assert!(
            matches!(&errs.0[0], BowerError::ExerciseDuplicate { loc, step } if loc.line == 5 && step == "one"),
            "{errs}"
        );
    }

    #[test]
    fn exercise__solution_key_names_a_distant_answer() {
        let book = Fx::strict(
            "tests=\"adds\" solution=\"fix\"",
            "test_fail",
            Fx::FIXED,
            "pass",
        );
        let p = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        let steps = &p.repo("failers").unwrap().steps;
        let x = steps[0].exercise.as_ref().unwrap();
        assert_eq!(x.answer, StepId("fix".to_string()));
        assert!(x.named && x.strict());
        assert_eq!(x.tests, vec!["adds".to_string()]);
        assert_eq!(x.reveal, Reveal::Fold);
    }

    #[test]
    fn exercise__default_answer_is_still_the_next_step() {
        let book = Fx::strict("tests=\"adds\"", "test_fail", Fx::FIXED, "pass");
        // `mid` is next; it keeps `fn adds` and is `pass`.
        let p = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        let x = p.repo("failers").unwrap().steps[0]
            .exercise
            .clone()
            .unwrap();
        assert_eq!(x.answer, StepId("mid".to_string()));
        assert!(!x.named && x.strict());
    }

    #[test]
    fn exercise__solves_is_set_on_the_answer() {
        let book = Fx::strict("solution=\"fix\"", "test_fail", Fx::FIXED, "pass");
        let p = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        let steps = &p.repo("failers").unwrap().steps;
        assert_eq!(steps[2].solves, Some(StepId("ex".to_string())));
        assert_eq!(steps[1].solves, None);
        assert_eq!(steps[0].solves, None);
    }

    #[test]
    fn exercise__solution_before_the_exercise_is_refused() {
        let book = Fx::one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" step=\"first\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" file=\"b.rs\" step=\"ex\" exercise=\"Try\" solution=\"first\" -->\n```rust\ny\n```\n",
            "<!-- bower repo=\"failers\" file=\"c.rs\" step=\"after\" -->\n```rust\nz\n```\n",
        ));
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::SolutionNotAfterExercise { exercise, solution, .. } if exercise == "ex" && solution == "first"),
            "{errs}"
        );
    }

    #[test]
    fn exercise__solution_in_another_repo_is_unknown() {
        let book = Fx::one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" step=\"ex\" exercise=\"Try\" solution=\"elsewhere\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" file=\"c.rs\" step=\"after\" -->\n```rust\nz\n```\n",
            "<!-- bower repo=\"other\" file=\"a.rs\" step=\"elsewhere\" -->\n```rust\nz\n```\n",
        ));
        let catalog = RepoCatalog::from_names(&["failers", "other"]);
        let errs = BookPlan::resolve(&book, &catalog).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::SolutionUnknownStep { step, .. } if step == "elsewhere"),
            "{errs}"
        );
    }

    #[test]
    fn exercise__tests_on_a_compile_fail_step_is_refused() {
        let book = Fx::strict("tests=\"adds\"", "compile_fail", Fx::FIXED, "pass");
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::ExerciseTestsNeedTestFail { step, expect: Expect::CompileFail, .. } if step == "ex"),
            "{errs}"
        );
    }

    #[test]
    fn exercise__strict_solution_must_be_pass() {
        let book = Fx::strict("solution=\"fix\"", "test_fail", Fx::FIXED, "test_fail");
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::SolutionNotGreen { solution, expect: Expect::TestFail, .. } if solution == "fix"),
            "{errs}"
        );
    }

    #[test]
    fn exercise__a_plain_exercise_may_still_be_answered_by_a_failing_step() {
        // Today's books: no new key, no new rule.
        let book = Fx::strict("", "test_fail", Fx::FIXED, "pass");
        let mut text = book.chapters[0].text.clone();
        text = text.replace("step=\"mid\"", "step=\"mid\" expect=\"test_fail\"");
        let book = Fx::one(&text);
        assert!(BookPlan::resolve(&book, &Fx::catalog()).is_ok());
    }

    #[test]
    fn exercise__two_exercises_one_solution_is_refused() {
        let book = Fx::one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" step=\"one\" exercise=\"First\" solution=\"fix\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" file=\"b.rs\" step=\"two\" exercise=\"Second\" solution=\"fix\" -->\n```rust\ny\n```\n",
            "<!-- bower repo=\"failers\" file=\"c.rs\" step=\"fix\" -->\n```rust\nz\n```\n",
        ));
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::SolutionShared { solution, first, .. } if solution == "fix" && first == "one"),
            "{errs}"
        );
    }

    #[test]
    fn exercise__named_test_absent_from_the_tree_is_refused() {
        let book = Fx::strict("tests=\"tests::addz\"", "test_fail", Fx::FIXED, "pass");
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::ExerciseTestAbsent { step, test, .. } if step == "ex" && test == "tests::addz"),
            "{errs}"
        );
    }

    #[test]
    fn exercise__solution_that_drops_the_test_is_refused() {
        let book = Fx::strict(
            "tests=\"adds\" solution=\"fix\"",
            "test_fail",
            "fn add() -> u32 { 2 }",
            "pass",
        );
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::SolutionDropsTest { solution, test, .. } if solution == "fix" && test == "adds"),
            "{errs}"
        );
    }

    #[test]
    fn exercise__tests_key_without_exercise_is_refused() {
        let book = Fx::one(
            "<!-- bower repo=\"failers\" file=\"a.rs\" tests=\"adds\" reveal=\"never\" -->\n```rust\nx\n```\n",
        );
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        let keys: Vec<&str> = errs
            .0
            .iter()
            .filter_map(|e| match e {
                BowerError::ExerciseKeyWithoutExercise { key, .. } => Some(key.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(keys, vec!["tests", "reveal"], "{errs}");
    }

    #[test]
    fn lock_text__new_keys_appear_only_when_present() {
        let book = Fx::strict(
            "tests=\"adds\" solution=\"fix\" reveal=\"never\"",
            "test_fail",
            Fx::FIXED,
            "pass",
        );
        let lock = BookPlan::resolve(&book, &Fx::catalog())
            .unwrap()
            .lock_text();
        assert!(
            lock.contains("    exercise form=key answer=fix task=\"Make it add\" tests=adds solution=named reveal=never\n"),
            "{lock}"
        );
        let plain = Fx::strict("", "test_fail", Fx::FIXED, "pass");
        let lock = BookPlan::resolve(&plain, &Fx::catalog())
            .unwrap()
            .lock_text();
        assert!(
            lock.contains("    exercise form=key answer=mid task=\"Make it add\"\n"),
            "{lock}"
        );
    }

    #[test]
    fn exercise__on_the_last_step_has_no_answer() {
        let book = BookSource::from_chapters(vec![Chapter::new(
            "ch.md",
            "<!-- bower repo=\"failers\" file=\"a.rs\" step=\"only\" exercise=\"Try\" -->\n```rust\nx\n```\n",
        )]);
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::ExerciseWithoutAnswer { step, .. } if step == "only"),
            "{errs}"
        );
    }

    #[test]
    fn exercise__block_form_errors_mirror_play_cells() {
        let unbound = BookSource::from_chapters(vec![Chapter::new(
            "ch.md",
            "<!-- bower repo=\"failers\" exercise=\"Try\" -->\n```markdown\nx\n```\n<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
        )]);
        let errs = BookPlan::resolve(&unbound, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(errs.0[0], BowerError::ExerciseUnbound { .. }),
            "{errs}"
        );

        let ghost = BookSource::from_chapters(vec![Chapter::new(
            "ch.md",
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" exercise=\"Try\" step=\"ghost\" -->\n```markdown\nx\n```\n",
        )]);
        let errs = BookPlan::resolve(&ghost, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::ExerciseUnknownStep { step, .. } if step == "ghost"),
            "{errs}"
        );
    }

    #[test]
    fn lock_text__records_the_exercise_and_its_detail() {
        let book = BookSource::from_chapters(vec![Fx::exercise_chapter()]);
        let lock = BookPlan::resolve(&book, &Fx::catalog())
            .unwrap()
            .lock_text();
        assert!(
            lock.contains("    exercise form=key answer=fixed task=\"Make this compile\"\n"),
            "{lock}"
        );
        assert!(
            lock.contains("    exercise form=block answer=last task=\"Do it without a literal\"\n"),
            "{lock}"
        );
        assert!(
            lock.contains("    | Parse it instead.\n    | \n    | - `str::parse` is one way.\n"),
            "{lock}"
        );
    }

    #[test]
    fn plan__output_binds_to_the_nearest_preceding_step() {
        let p = Fx::output_plan();
        let o = &p.repo("failers").unwrap().steps[0].outputs[0];
        assert_eq!(o.capture, Capture::Check);
        assert_eq!(o.loc, Location::new("ch03-outputs.md", 8));
        assert_eq!(o.info, "text");
        // Tidied: the trailing spaces and the trailing blank line are gone.
        assert_eq!(
            o.lines,
            vec![
                "error[E0308]: mismatched types".to_string(),
                "[...]".to_string()
            ]
        );
    }

    #[test]
    fn plan__output_binds_explicitly_by_step() {
        let p = Fx::output_plan();
        let fixed = &p.repo("failers").unwrap().steps[1];
        assert_eq!(fixed.outputs.len(), 1);
        assert_eq!(fixed.outputs[0].loc.line, 20);
        assert!(
            fixed.outputs[0].lines.is_empty(),
            "an empty fence is not recorded yet"
        );
    }

    #[test]
    fn plan__output_never_touches_a_tree() {
        let p = Fx::output_plan();
        let steps = &p.repo("failers").unwrap().steps;
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[0].files, vec!["src/lib.rs".to_string()]);
        assert_eq!(
            steps[0].tree.text("src/lib.rs").unwrap(),
            "fn x() -> u32 { \"42\" }\n"
        );
    }

    #[test]
    fn plan__verify_output_on_compile_fail_never_runs() {
        let book = Fx::one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" expect=\"compile_fail\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" output=\"verify\" -->\n```text\n```\n",
        ));
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(
                &errs.0[0],
                BowerError::OutputNeverRuns { loc, capture: Capture::Verify, expect: Expect::CompileFail, .. }
                    if loc.line == 5
            ),
            "{errs}"
        );
    }

    #[test]
    fn plan__output_on_a_none_step_never_runs() {
        let book = Fx::one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" op=\"none\" step=\"talk\" expect=\"none\" msg=\"m\" -->\n",
            "<!-- bower repo=\"failers\" output=\"check\" -->\n```text\n```\n",
        ));
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(
                &errs.0[0],
                BowerError::OutputNeverRuns { step, capture: Capture::Check, expect: Expect::Skip, .. }
                    if step == "talk"
            ),
            "{errs}"
        );
    }

    #[test]
    fn plan__duplicate_capture_is_reported_at_the_second() {
        let book = Fx::one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" output=\"check\" -->\n```text\n```\n",
            "<!-- bower repo=\"failers\" output=\"check\" -->\n```text\n```\n",
        ));
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert_eq!(errs.len(), 1, "{errs}");
        assert!(
            matches!(&errs.0[0], BowerError::OutputDuplicate { loc, capture: Capture::Check, .. } if loc.line == 8),
            "{errs}"
        );
    }

    #[test]
    fn plan__run_outputs_bind_one_per_command() {
        let book = Fx::one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q --example deal\" -->\n```text\nhand\n```\n",
            "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q --example shuffle\" -->\n```text\n```\n",
        ));
        let p = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        let outs = &p.repo("failers").unwrap().steps[0].outputs;
        assert_eq!(outs.len(), 2);
        assert!(outs.iter().all(|o| o.capture == Capture::Run));
        assert_eq!(outs[0].run.as_deref(), Some("cargo run -q --example deal"));
        assert_eq!(outs[0].lines, vec!["hand".to_string()]);
        assert_eq!(
            outs[1].run.as_deref(),
            Some("cargo run -q --example shuffle")
        );
    }

    #[test]
    fn plan__check_and_verify_outputs_carry_no_command() {
        let p = Fx::output_plan();
        for s in &p.repo("failers").unwrap().steps {
            assert!(s.outputs.iter().all(|o| o.run.is_none()));
        }
    }

    #[test]
    fn plan__the_same_run_command_twice_is_a_duplicate() {
        let book = Fx::one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n", // 1-4
            "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q\" -->\n```text\n```\n", // 5-7
            "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo  run -q\" -->\n```text\n```\n", // 8-10
        ));
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert_eq!(errs.len(), 1, "{errs}");
        assert!(
            matches!(
                &errs.0[0],
                BowerError::OutputDuplicate { loc, capture: Capture::Run, run: Some(r), .. }
                    if loc.line == 8 && r == "cargo run -q"
            ),
            "{errs}"
        );
        assert!(errs.to_string().contains("for `cargo run -q`"), "{errs}");
    }

    #[test]
    fn plan__run_output_on_compile_fail_never_runs() {
        let book = Fx::one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" expect=\"compile_fail\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q\" -->\n```text\n```\n",
        ));
        let errs = BookPlan::resolve(&book, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(
                &errs.0[0],
                BowerError::OutputNeverRuns {
                    capture: Capture::Run,
                    expect: Expect::CompileFail,
                    ..
                }
            ),
            "{errs}"
        );
    }

    #[test]
    fn lock_text__names_a_run_outputs_command() {
        let book = Fx::one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q\" -->\n```text\nhi\n```\n",
        ));
        let lock = BookPlan::resolve(&book, &Fx::catalog())
            .unwrap()
            .lock_text();
        assert!(
            lock.contains("    output run \"cargo run -q\" at=ch.md:5\n    > hi\n"),
            "{lock}"
        );
    }

    #[test]
    fn plan__output_binding_errors_mirror_play_cells() {
        let unbound = Fx::one(concat!(
            "<!-- bower repo=\"failers\" output=\"check\" -->\n```text\n```\n",
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
        ));
        let errs = BookPlan::resolve(&unbound, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(errs.0[0], BowerError::OutputUnbound { .. }),
            "{errs}"
        );

        let ghost = Fx::one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" output=\"check\" step=\"ghost\" -->\n```text\n```\n",
        ));
        let errs = BookPlan::resolve(&ghost, &Fx::catalog()).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::OutputUnknownStep { step, .. } if step == "ghost"),
            "{errs}"
        );
    }

    #[test]
    fn lock_text__records_outputs_line_by_line() {
        let lock = Fx::output_plan().lock_text();
        assert!(
            lock.contains(concat!(
                "    output check at=ch03-outputs.md:8\n",
                "    > error[E0308]: mismatched types\n",
                "    > [...]\n",
            )),
            "{lock}"
        );
        assert!(
            lock.contains("    output check at=ch03-outputs.md:20\n"),
            "{lock}"
        );
    }

    // ---- EPIC-25: the REPL control ----------------------------------------

    /// A step, then a transcript bound to it.
    const REPL: &str = concat!(
        "<!-- bower repo=\"failers\" step=\"s\" file=\"a.rs\" -->\n```rust\nx\n```\n",
        "<!-- bower repo=\"failers\" repl=\"cargo  run -q\" -->\n",
        "```text\n> Ada\nHello, Ada!\n>\nHello, world!\n```\n",
    );

    #[test]
    fn plan__repl_binds_to_nearest_preceding_step() {
        let p = BookPlan::resolve(&Fx::one(REPL), &Fx::catalog()).unwrap();
        let s = &p.repos[0].steps[0];
        assert_eq!(s.repls.len(), 1);
        assert_eq!(s.repls[0].command, "cargo run -q");
        assert_eq!(s.repls[0].loc.line, 5);
        // A transcript writes nothing.
        assert_eq!(s.files, vec!["a.rs".to_string()]);
    }

    #[test]
    fn plan__repl_with_explicit_step_binds_there() {
        let book = Fx::one(concat!(
            "<!-- bower repo=\"failers\" step=\"one\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" step=\"two\" file=\"b.rs\" -->\n```rust\ny\n```\n",
            "<!-- bower repo=\"failers\" repl=\"cargo run -q\" step=\"one\" -->\n```text\n> a\n```\n",
        ));
        let p = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        assert_eq!(p.repos[0].steps[0].repls.len(), 1);
        assert_eq!(p.repos[0].steps[1].repls.len(), 0);
    }

    #[test]
    fn plan__repl_errors() {
        type Case = (&'static str, fn(&BowerError) -> bool);
        let cases: [Case; 5] = [
            (
                concat!(
                    "<!-- bower repo=\"failers\" repl=\"r\" -->\n```text\n> a\n```\n",
                    "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
                ),
                |e| matches!(e, BowerError::ReplUnbound { .. }),
            ),
            (
                concat!(
                    "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
                    "<!-- bower repo=\"failers\" repl=\"r\" step=\"ghost\" -->\n```text\n> a\n```\n",
                ),
                |e| matches!(e, BowerError::ReplUnknownStep { step, .. } if step == "ghost"),
            ),
            (
                "<!-- bower repo=\"failers\" repl=\"r\" file=\"a.rs\" -->\n```text\n> a\n```\n",
                |e| matches!(e, BowerError::ReplConflictingKeys { .. }),
            ),
            (
                concat!(
                    "<!-- bower repo=\"failers\" file=\"a.rs\" expect=\"compile_fail\" -->\n```rust\nx\n```\n",
                    "<!-- bower repo=\"failers\" repl=\"r\" -->\n```text\n> a\n```\n",
                ),
                |e| matches!(e, BowerError::ReplNeverRuns { .. }),
            ),
            (
                concat!(
                    "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
                    "<!-- bower repo=\"failers\" repl=\"r\" -->\n```text\nhello\n> a\n```\n",
                ),
                |e| matches!(e, BowerError::ReplReplyBeforeInput { .. }),
            ),
        ];
        for (text, is) in cases {
            let errs = BookPlan::resolve(&Fx::one(text), &Fx::catalog()).unwrap_err();
            assert!(is(&errs.0[0]), "{errs}");
            assert_eq!(errs.0.len(), 1, "{errs}");
        }
    }

    #[test]
    fn plan__empty_repl_is_legal() {
        let book = Fx::one(concat!(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"failers\" repl=\"r\" -->\n```text\n```\n",
        ));
        let p = BookPlan::resolve(&book, &Fx::catalog()).unwrap();
        assert_eq!(p.repos[0].steps[0].repls[0].exchanges().len(), 0);
    }

    #[test]
    fn repl__exchanges_pair_inputs_with_replies() {
        let p = BookPlan::resolve(&Fx::one(REPL), &Fx::catalog()).unwrap();
        let r = &p.repos[0].steps[0].repls[0];
        assert_eq!(
            r.exchanges(),
            vec![
                Exchange {
                    input: "Ada".to_string(),
                    reply: vec!["Hello, Ada!".to_string()],
                },
                Exchange {
                    input: String::new(),
                    reply: vec!["Hello, world!".to_string()],
                },
            ]
        );
        assert_eq!(r.stdin(), "Ada\n\n");
        assert_eq!(r.expected(), vec!["Hello, Ada!", "Hello, world!"]);
    }

    #[test]
    fn repl__input_needs_the_prompt_and_a_space() {
        let p = BookPlan::resolve(&Fx::one(REPL), &Fx::catalog()).unwrap();
        let r = &p.repos[0].steps[0].repls[0];
        assert_eq!(r.prompt, ReplCell::PROMPT);
        assert_eq!(r.input_of("> Ada"), Some("Ada"));
        assert_eq!(r.input_of(">"), Some(""));
        assert_eq!(r.input_of(">Ada"), None);
        assert_eq!(r.input_of("Ada"), None);
    }

    /// A step, then a transcript whose prompt is the program's own.
    const HAND: &str = concat!(
        "<!-- bower repo=\"failers\" step=\"s\" file=\"a.rs\" -->\n```rust\nx\n```\n",
        "<!-- bower repo=\"failers\" repl=\"r\" prompt=\"hand>\" -->\n",
        "```text\nhand> AS KD\nYour cards: AS KD\n> not an input\nhand>\n```\n",
    );

    #[test]
    fn repl__prompt_key_marks_the_inputs() {
        let p = BookPlan::resolve(&Fx::one(HAND), &Fx::catalog()).unwrap();
        let r = &p.repos[0].steps[0].repls[0];
        assert_eq!(r.prompt, "hand>");
        assert_eq!(r.stdin(), "AS KD\n\n");
        assert_eq!(r.expected(), vec!["Your cards: AS KD", "> not an input"]);
    }

    #[test]
    fn plan__repl_prompt_errors() {
        type Case = (&'static str, fn(&BowerError) -> bool);
        let cases: [Case; 2] = [
            (
                // The default prompt is not an input under another one.
                concat!(
                    "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
                    "<!-- bower repo=\"failers\" repl=\"r\" prompt=\"hand>\" -->\n```text\n> a\n```\n",
                ),
                |e| matches!(e, BowerError::ReplReplyBeforeInput { .. }),
            ),
            (
                // A prompt belongs to a transcript.
                "<!-- bower repo=\"failers\" file=\"a.rs\" prompt=\"hand>\" -->\n```rust\nx\n```\n",
                |e| matches!(e, BowerError::MissingKey { key, .. } if key == "repl"),
            ),
        ];
        for (text, is) in cases {
            let errs = BookPlan::resolve(&Fx::one(text), &Fx::catalog()).unwrap_err();
            assert!(is(&errs.0[0]), "{errs}");
            assert_eq!(errs.0.len(), 1, "{errs}");
        }
    }

    #[test]
    fn plan__repl_does_not_move_the_tree() {
        let without =
            Fx::one("<!-- bower repo=\"failers\" step=\"s\" file=\"a.rs\" -->\n```rust\nx\n```\n");
        let a = BookPlan::resolve(&without, &Fx::catalog()).unwrap();
        let b = BookPlan::resolve(&Fx::one(REPL), &Fx::catalog()).unwrap();
        assert_eq!(a.repos[0].steps[0].tree, b.repos[0].steps[0].tree);
    }

    #[test]
    fn lock_text__records_a_repl_line_by_line() {
        let lock = BookPlan::resolve(&Fx::one(REPL), &Fx::catalog())
            .unwrap()
            .lock_text();
        assert!(
            lock.contains(concat!(
                "    repl \"cargo run -q\" at=ch.md:5\n",
                "    | > Ada\n",
                "    | Hello, Ada!\n",
                "    | >\n",
                "    | Hello, world!\n",
            )),
            "{lock}"
        );
    }
}
