//! # bower-core — the Bower domain kernel
//!
//! Bower turns an annotated book source into deterministic, replayable git
//! repositories. This crate is the pure heart of that system: it parses
//! directives out of chapter markdown, groups them into steps, orders the
//! steps into a [`prelude::BookPlan`], and folds every step into a complete
//! [`prelude::TreeState`] — the file tree a replay layer will commit.
//!
//! The kernel's contract, per the Bower design spec:
//!
//! * **No I/O.** Input is text handed in by the caller ([`prelude::BookSource`]);
//!   output is values. No filesystem, no git, no network.
//! * **No serialization in the public API.** Lock-file *text* is produced as
//!   a `String`; no format crate appears in any signature.
//! * **Deterministic.** Given the same [`prelude::BookSource`] and [`prelude::RepoCatalog`],
//!   [`prelude::BookPlan::resolve`] returns an identical [`prelude::BookPlan`], down to every tree byte.
//! * **Exhaustive, located errors.** Every failure is a [`BowerError`]
//!   carrying the chapter and line that caused it. Errors are collected,
//!   not short-circuited — one pass reports everything it can.
//!
//! The replay layer (`bower` CLI), the mdBook preprocessor, and the
//! publishing pipeline are all consumers of this crate, never the other way
//! around.

#![warn(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)]
#![allow(
    clippy::module_name_repetitions, // RepoPlan, RepoName et al. read better qualified
    clippy::missing_panics_doc       // library code has no panic paths; tests unwrap freely
)]

pub mod backmatter;
pub mod block;
pub mod branch;
pub mod capture;
pub mod digest;
pub mod directive;
pub mod display;
pub mod follow;
pub mod home;
pub mod media;
pub mod plan;
pub mod section;
pub mod source;
pub mod step;
pub mod tree;
pub mod verdict;

pub mod prelude {
    //! The curated public front door: `use bower_core::prelude::*;` is the
    //! one import a consumer (or a doc test) needs.

    pub use crate::BowerError;
    pub use crate::backmatter::{
        BackMatter, Evidence, Failure, FileBiography, FileEvent, IndexPlacement, StepRef,
    };
    pub use crate::block::{Block, BlockContent};
    pub use crate::branch::{BranchSummary, Line, PrState, PullRequest};
    #[allow(deprecated)]
    pub use crate::capture::{
        Drift, ELISION, Recorded, Scrub, drift, error_codes, normalize, rewrite, tidy,
    };
    pub use crate::digest::Digest;
    pub use crate::directive::{Capture, Directive, Expect, HomeKind, IndexKind, Op, Reveal};
    pub use crate::display::{BlockDisplay, DisplaySpan, LineRange};
    pub use crate::home::HomeBlock;
    pub use crate::media::{
        Anchor, BoundMark, ChapterMedia, Mark, MediaKind, MediaPlan, MediaSheet, MediaTime,
        Narration, SectionMedia,
    };
    #[allow(deprecated)]
    pub use crate::plan::{
        BookPlan, CapturedOutput, Exchange, Exercise, ExerciseForm, PlannedStep, PlayCell,
        ReplCell, RepoPlan, lock_text, plan,
    };
    pub use crate::section::Section;
    pub use crate::source::{
        BookSource, Chapter, Location, PartError, PartMark, RepoCatalog, RepoName, RepoSpec,
    };
    pub use crate::step::{StepId, Touch, TouchKind};
    #[allow(deprecated)]
    pub use crate::tree::{FileBody, ShowMark, TreeState, show_marker};
}

use crate::directive::{Capture, Expect, IndexKind};
use crate::media::{Anchor, MediaKind, MediaTime};
use crate::source::Location;

/// The central kernel error. Every variant carries enough context to point
/// an author at the exact chapter, line, and step that needs fixing —
/// plan-time errors are first-class citizens here, in keeping with the
/// books this tool exists to build.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum BowerError {
    /// A directive comment could not be parsed at all.
    DirectiveParse { loc: Location, reason: String },
    /// A directive used a key the kernel does not know.
    UnknownKey { loc: Location, key: String },
    /// A directive value was not one of the allowed forms.
    BadValue {
        loc: Location,
        key: String,
        value: String,
    },
    /// A directive is missing a key its `op` requires.
    MissingKey { loc: Location, key: String },
    /// A directive names a repo absent from the [`source::RepoCatalog`].
    UnknownRepo { loc: Location, repo: String },
    /// A directive that needs a fenced code block has none following it.
    DirectiveWithoutBlock { loc: Location },
    /// A fenced code block opened but never closed before end of chapter.
    UnclosedFence { loc: Location },
    /// An `include` key referenced a path absent from the block library.
    IncludeMissing { loc: Location, path: String },
    /// An included library entry did not contain exactly one block.
    IncludeMalformed {
        loc: Location,
        path: String,
        reason: String,
    },
    /// An `op="copy"` referenced an asset absent from the book source.
    AssetMissing { loc: Location, src: String },
    /// Two blocks in the same step write the same file in ways that don't
    /// compose (a whole-file write shares the file, or two region ops hit
    /// the same region). Distinct regions and appends may share a file.
    DuplicateFileInStep {
        loc: Location,
        step: String,
        file: String,
    },
    /// Blocks sharing a step id declared different repos.
    ConflictingRepoInStep { loc: Location, step: String },
    /// Blocks sharing a step id declared conflicting `expect` values.
    ConflictingExpectInStep { loc: Location, step: String },
    /// `op="create"` (or `copy`) hit a file that already exists.
    FileAlreadyExists {
        loc: Location,
        step: String,
        file: String,
    },
    /// `replace`/`region`/`append`/`delete` hit a file never created.
    FileNotCreated {
        loc: Location,
        step: String,
        file: String,
    },
    /// `op="region"` named a region whose markers are not in the file.
    RegionMissing {
        loc: Location,
        step: String,
        file: String,
        region: String,
    },
    /// A region's `begin` marker has no matching `end` (or vice versa).
    RegionUnbalanced {
        loc: Location,
        step: String,
        file: String,
        region: String,
    },
    /// A step left one region's markers inside another's. Regions may not
    /// nest: `op="region"` replaces everything between its markers, so an edit
    /// to the outer region rewrites the inner one too — and at a merge, where
    /// distinct regions compose, drops main's edit to it without a conflict.
    RegionNested {
        loc: Location,
        step: String,
        file: String,
        outer: String,
        inner: String,
    },
    /// An `after` key referenced a step id that does not exist in the repo.
    OrphanAfter {
        loc: Location,
        step: String,
        after: String,
    },
    /// `after` constraints formed a cycle; the plan has no valid order.
    OrderingCycle { repo: String, steps: Vec<String> },
    /// A `// bower:show` span was opened but never closed in the block.
    UnclosedShowSpan { loc: Location },
    /// A `// bower:show` span was opened inside another open span.
    NestedShowSpan { loc: Location },
    /// A `// bower:show end` appeared with no open span.
    OrphanShowEnd { loc: Location },
    /// A `show="…"` key named a span the block does not define.
    UnknownShowSpan { loc: Location, name: String },
    /// A `part` continuation with no head before it in the chapter
    /// (EPIC-24).
    PartWithoutHead { loc: Location, name: String },
    /// Two parts of one group share a name.
    DuplicatePart { loc: Location, name: String },
    /// A continuation carried a key other than `part` or `show`, or a head
    /// carried `part` on an op that writes no text, or with `include`.
    PartForeignKey { loc: Location, key: String },
    /// A part's fence language differs from its head's.
    PartLanguageMismatch {
        loc: Location,
        head: String,
        part: String,
    },
    /// A displayed span could not be located in the materialized tree.
    /// This is a kernel invariant violation surfaced as an error rather
    /// than a panic — if you see it, the line-map property test has a gap.
    SpanNotInTree {
        loc: Location,
        step: String,
        file: String,
    },
    /// A `notebook="play"` cell has no preceding step of its repo to
    /// attach to, and names none explicitly.
    PlayCellUnbound { loc: Location },
    /// A `notebook="play"` cell names a step that does not exist.
    PlayCellUnknownStep { loc: Location, step: String },
    /// A `notebook="play"` cell carries tree-affecting keys (`file`, `op`,
    /// `region`, `src`, `paths`) or line keys (`branch`, `from`, `merge`,
    /// `pr`) — a category confusion the kernel refuses: play cells never
    /// touch a repo tree.
    PlayCellConflictingKeys { loc: Location },
    /// A `home="…"` directive carries another key. A home block is whole in
    /// its one key: it takes no fence, step, repo, or tree (EPIC-28).
    HomeConflictingKeys { loc: Location },
    /// An `index="…"` directive carries a key other than `repo`. An index
    /// takes no fence, step, or tree (EPIC-12).
    IndexConflictingKeys { loc: Location },
    /// The same index, for the same repo or for the whole book, placed
    /// twice; reported at the second.
    IndexDuplicate { loc: Location, kind: IndexKind },
    /// `repo=` on an index names a catalog repo the book never feeds, so the
    /// index would be empty by construction.
    IndexOnEmptyRepo { loc: Location, repo: String },
    /// An index covers a repo with a step id another repo also uses. Step
    /// anchors are `step-<id>` with no repo, so a link could land on either
    /// step, and Typst refuses a label that occurs twice (EPIC-12 open
    /// question 2). `repos` are every repo using the id, in catalog order.
    IndexSharedStepId {
        loc: Location,
        step: String,
        repos: Vec<String>,
    },
    /// A block-form exercise has no preceding step of its repo to attach
    /// to, and names none explicitly.
    ExerciseUnbound { loc: Location },
    /// A block-form exercise names a step that does not exist.
    ExerciseUnknownStep { loc: Location, step: String },
    /// A step already carries an exercise; reported at the second one.
    ExerciseDuplicate { loc: Location, step: String },
    /// The exercise's step is the last on its line — on a straight line, the
    /// last of its repo: nothing follows it to be the answer.
    ExerciseWithoutAnswer { loc: Location, step: String },
    /// A play cell also declares `exercise=`. A cell is one thing or the
    /// other.
    ExerciseConflictingKeys { loc: Location },
    /// `tests=`, `solution=` or `reveal=` on a directive with no `exercise=`
    /// (EPIC-13 rule 1).
    ExerciseKeyWithoutExercise { loc: Location, key: String },
    /// An exercise names tests on a step that is not `test_fail`: the named
    /// tests are the ones that fail there (rule 2).
    ExerciseTestsNeedTestFail {
        loc: Location,
        step: String,
        expect: Expect,
    },
    /// A named test is not defined in the exercise step's tree (rule 3).
    ExerciseTestAbsent {
        loc: Location,
        step: String,
        test: String,
    },
    /// A named test is defined at the exercise but not at its solution:
    /// deleting the test is not a solution (rule 3).
    SolutionDropsTest {
        loc: Location,
        solution: String,
        test: String,
    },
    /// `solution=` names no step of the exercise's repo (rule 4).
    SolutionUnknownStep { loc: Location, step: String },
    /// `solution=` names a step at or before the exercise, or off its line
    /// (rule 4).
    SolutionNotAfterExercise {
        loc: Location,
        exercise: String,
        solution: String,
    },
    /// A strict exercise's solution is not `pass` (rule 5).
    SolutionNotGreen {
        loc: Location,
        solution: String,
        expect: Expect,
    },
    /// A step already answers another exercise; reported at the second
    /// (rule 6).
    SolutionShared {
        loc: Location,
        solution: String,
        first: String,
    },
    /// An `output` block has no preceding step of its repo to attach to, and
    /// names none explicitly.
    OutputUnbound { loc: Location },
    /// An `output` block names a step that does not exist.
    OutputUnknownStep { loc: Location, step: String },
    /// An `output` block carries a key that belongs to another kind of block:
    /// a tree key, `notebook`, `exercise`, `expect`, `include`, or a line key.
    OutputConflictingKeys { loc: Location },
    /// A step already has an output block for this capture — for `run`, for
    /// this command; reported at the second one.
    OutputDuplicate {
        loc: Location,
        step: String,
        capture: Capture,
        run: Option<String>,
    },
    /// The bound step never runs this capture's command: `verify` on a
    /// `compile_fail` step, or anything on a `none` step.
    OutputNeverRuns {
        loc: Location,
        step: String,
        capture: Capture,
        expect: Expect,
    },
    /// `output="run"` without a `run="…"` command, or with a blank one.
    RunCommandMissing { loc: Location },
    /// `run="…"` on a block that is not `output="run"`: the command has no
    /// fence to record into.
    RunCommandMisplaced { loc: Location },
    /// A `repl` block has no preceding step of its repo to attach to, and
    /// names none explicitly (EPIC-25).
    ReplUnbound { loc: Location },
    /// A `repl` block names a step that does not exist.
    ReplUnknownStep { loc: Location, step: String },
    /// A `repl` block carries a key of another kind of block: a tree, line,
    /// cell, exercise, output, or claim key, or an `include`.
    ReplConflictingKeys { loc: Location },
    /// A `repl` block is bound to a step whose program the verifier never
    /// runs: `compile_fail`, or `none`.
    ReplNeverRuns {
        loc: Location,
        step: String,
        expect: Expect,
    },
    /// A `repl` transcript has a reply before its first `> ` input line.
    ReplReplyBeforeInput { loc: Location },
    /// A `branch=` or `merge=` value cannot name a branch (EPIC-09).
    InvalidBranchName {
        loc: Location,
        name: String,
        reason: String,
    },
    /// Blocks sharing a step id declared different `branch`, `from`, or
    /// `merge` values.
    ConflictingLineInStep { loc: Location, step: String },
    /// `merge=` names a branch no earlier step of the repo is on.
    MergeUnknownBranch {
        loc: Location,
        step: String,
        branch: String,
    },
    /// A step declares both `branch=` and `merge=`; a merge sits on main.
    MergeOnBranch { loc: Location, step: String },
    /// A step joins, or merges again, a branch a merge step already closed.
    BranchAlreadyMerged {
        loc: Location,
        step: String,
        branch: String,
        merged_at: String,
    },
    /// `from=` names no earlier step of the repo.
    UnknownFrom {
        loc: Location,
        step: String,
        from: String,
    },
    /// `from=` names a step on a branch; a branch forks from main.
    FromNotOnMain {
        loc: Location,
        step: String,
        from: String,
    },
    /// `from=` on a step that is not a branch's first — a later branch step,
    /// or a main or merge step: nothing reads it.
    FromOnLaterStep {
        loc: Location,
        step: String,
        branch: String,
    },
    /// The branch and main both changed `file` since the fork in ways that do
    /// not compose, and the merge step does not write the whole file.
    MergeConflict {
        loc: Location,
        step: String,
        branch: String,
        file: String,
        region: Option<String>,
    },
    /// A `pr=` that is not for a branch: the key form on a main step, or the
    /// block form without `branch=`.
    PrWithoutBranch { loc: Location },
    /// A `pr=` block names a branch no step is on.
    PrUnknownBranch { loc: Location, branch: String },
    /// A branch already has a pull request; reported at the second one.
    PrDuplicate { loc: Location, branch: String },
    /// A media sheet (EPIC-26) line could not be read, or the sheet is for no
    /// chapter of the book. `loc` is in the sheet, here and below.
    MediaParse { loc: Location, reason: String },
    /// An `at=` that is not `m:ss`, `h:mm:ss`, or either with `.mmm`.
    MediaBadTime { loc: Location, value: String },
    /// A mark names a section its chapter does not have. `known` is every
    /// section id the chapter has, in order.
    MediaUnknownSection {
        loc: Location,
        section: String,
        chapter: String,
        known: Vec<String>,
    },
    /// A mark names a step that is not anchored in its chapter.
    MediaUnknownStep {
        loc: Location,
        step: String,
        chapter: String,
    },
    /// The anchor already has a mark of this kind; reported at the second.
    MediaDuplicate {
        loc: Location,
        kind: MediaKind,
        anchor: Anchor,
    },
    /// A mark starts no later than the mark before it in the same file.
    MediaOutOfOrder {
        loc: Location,
        file: String,
        at: MediaTime,
        after: MediaTime,
    },
}

impl BowerError {
    /// The chapter/line this error points at, when it has one.
    #[must_use]
    pub fn location(&self) -> Option<&Location> {
        match self {
            Self::DirectiveParse { loc, .. }
            | Self::UnknownKey { loc, .. }
            | Self::BadValue { loc, .. }
            | Self::MissingKey { loc, .. }
            | Self::UnknownRepo { loc, .. }
            | Self::DirectiveWithoutBlock { loc }
            | Self::UnclosedFence { loc }
            | Self::IncludeMissing { loc, .. }
            | Self::IncludeMalformed { loc, .. }
            | Self::AssetMissing { loc, .. }
            | Self::DuplicateFileInStep { loc, .. }
            | Self::ConflictingRepoInStep { loc, .. }
            | Self::ConflictingExpectInStep { loc, .. }
            | Self::FileAlreadyExists { loc, .. }
            | Self::FileNotCreated { loc, .. }
            | Self::RegionMissing { loc, .. }
            | Self::RegionUnbalanced { loc, .. }
            | Self::RegionNested { loc, .. }
            | Self::OrphanAfter { loc, .. }
            | Self::UnclosedShowSpan { loc }
            | Self::NestedShowSpan { loc }
            | Self::OrphanShowEnd { loc }
            | Self::UnknownShowSpan { loc, .. }
            | Self::PartWithoutHead { loc, .. }
            | Self::DuplicatePart { loc, .. }
            | Self::PartForeignKey { loc, .. }
            | Self::PartLanguageMismatch { loc, .. }
            | Self::SpanNotInTree { loc, .. }
            | Self::PlayCellUnbound { loc }
            | Self::PlayCellUnknownStep { loc, .. }
            | Self::PlayCellConflictingKeys { loc }
            | Self::HomeConflictingKeys { loc }
            | Self::IndexConflictingKeys { loc }
            | Self::IndexDuplicate { loc, .. }
            | Self::IndexOnEmptyRepo { loc, .. }
            | Self::IndexSharedStepId { loc, .. }
            | Self::ExerciseUnbound { loc }
            | Self::ExerciseUnknownStep { loc, .. }
            | Self::ExerciseDuplicate { loc, .. }
            | Self::ExerciseWithoutAnswer { loc, .. }
            | Self::ExerciseConflictingKeys { loc }
            | Self::ExerciseKeyWithoutExercise { loc, .. }
            | Self::ExerciseTestsNeedTestFail { loc, .. }
            | Self::ExerciseTestAbsent { loc, .. }
            | Self::SolutionDropsTest { loc, .. }
            | Self::SolutionUnknownStep { loc, .. }
            | Self::SolutionNotAfterExercise { loc, .. }
            | Self::SolutionNotGreen { loc, .. }
            | Self::SolutionShared { loc, .. }
            | Self::OutputUnbound { loc }
            | Self::OutputUnknownStep { loc, .. }
            | Self::OutputConflictingKeys { loc }
            | Self::OutputDuplicate { loc, .. }
            | Self::OutputNeverRuns { loc, .. }
            | Self::RunCommandMissing { loc }
            | Self::RunCommandMisplaced { loc }
            | Self::ReplUnbound { loc }
            | Self::ReplUnknownStep { loc, .. }
            | Self::ReplConflictingKeys { loc }
            | Self::ReplNeverRuns { loc, .. }
            | Self::ReplReplyBeforeInput { loc }
            | Self::InvalidBranchName { loc, .. }
            | Self::ConflictingLineInStep { loc, .. }
            | Self::MergeUnknownBranch { loc, .. }
            | Self::MergeOnBranch { loc, .. }
            | Self::BranchAlreadyMerged { loc, .. }
            | Self::UnknownFrom { loc, .. }
            | Self::FromNotOnMain { loc, .. }
            | Self::FromOnLaterStep { loc, .. }
            | Self::MergeConflict { loc, .. }
            | Self::PrWithoutBranch { loc }
            | Self::PrUnknownBranch { loc, .. }
            | Self::PrDuplicate { loc, .. }
            | Self::MediaParse { loc, .. }
            | Self::MediaBadTime { loc, .. }
            | Self::MediaUnknownSection { loc, .. }
            | Self::MediaUnknownStep { loc, .. }
            | Self::MediaDuplicate { loc, .. }
            | Self::MediaOutOfOrder { loc, .. } => Some(loc),
            Self::OrderingCycle { .. } => None,
        }
    }
}

impl std::fmt::Display for BowerError {
    // One arm per variant; splitting it would need a `_` arm and lose the
    // exhaustiveness check that forces every new error to carry a message.
    #[allow(clippy::too_many_lines)]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DirectiveParse { loc, reason } => {
                write!(f, "{loc}: cannot parse directive: {reason}")
            }
            Self::UnknownKey { loc, key } => write!(f, "{loc}: unknown directive key `{key}`"),
            Self::BadValue { loc, key, value } => {
                write!(f, "{loc}: bad value `{value}` for key `{key}`")
            }
            Self::MissingKey { loc, key } => write!(f, "{loc}: directive missing key `{key}`"),
            Self::UnknownRepo { loc, repo } => {
                write!(f, "{loc}: repo `{repo}` is not declared in the catalog")
            }
            Self::DirectiveWithoutBlock { loc } => {
                write!(f, "{loc}: directive is not followed by a fenced code block")
            }
            Self::UnclosedFence { loc } => write!(f, "{loc}: fenced code block never closes"),
            Self::IncludeMissing { loc, path } => {
                write!(f, "{loc}: include `{path}` is not in the block library")
            }
            Self::IncludeMalformed { loc, path, reason } => {
                write!(f, "{loc}: include `{path}` is malformed: {reason}")
            }
            Self::AssetMissing { loc, src } => {
                write!(f, "{loc}: asset `{src}` is not in the book source")
            }
            Self::DuplicateFileInStep { loc, step, file } => {
                write!(f, "{loc}: step `{step}` has conflicting writes to `{file}`")
            }
            Self::ConflictingRepoInStep { loc, step } => {
                write!(f, "{loc}: blocks in step `{step}` disagree about the repo")
            }
            Self::ConflictingExpectInStep { loc, step } => {
                write!(
                    f,
                    "{loc}: blocks in step `{step}` declare conflicting `expect` values"
                )
            }
            Self::FileAlreadyExists { loc, step, file } => {
                write!(
                    f,
                    "{loc}: step `{step}` creates `{file}`, which already exists"
                )
            }
            Self::FileNotCreated { loc, step, file } => {
                write!(
                    f,
                    "{loc}: step `{step}` modifies `{file}`, which was never created"
                )
            }
            Self::RegionMissing {
                loc,
                step,
                file,
                region,
            } => write!(
                f,
                "{loc}: step `{step}` targets region `{region}` in `{file}`, but its markers are not there"
            ),
            Self::RegionUnbalanced {
                loc,
                step,
                file,
                region,
            } => write!(
                f,
                "{loc}: step `{step}`: region `{region}` in `{file}` has unbalanced begin/end markers"
            ),
            Self::RegionNested {
                loc,
                step,
                file,
                outer,
                inner,
            } => write!(
                f,
                "{loc}: step `{step}` leaves region `{inner}` inside region `{outer}` in `{file}`; regions may not nest"
            ),
            Self::OrphanAfter { loc, step, after } => write!(
                f,
                "{loc}: step `{step}` says after=\"{after}\", but no such step exists"
            ),
            Self::OrderingCycle { repo, steps } => write!(
                f,
                "repo `{repo}`: after-constraints form a cycle through steps [{}]",
                steps.join(", ")
            ),
            Self::UnclosedShowSpan { loc } => {
                write!(f, "{loc}: `bower:show` span opened but never closed")
            }
            Self::NestedShowSpan { loc } => {
                write!(f, "{loc}: `bower:show` span opened inside an open span")
            }
            Self::OrphanShowEnd { loc } => {
                write!(f, "{loc}: `bower:show end` with no open span")
            }
            Self::UnknownShowSpan { loc, name } => {
                write!(
                    f,
                    "{loc}: show=\"{name}\" names a span this block does not define"
                )
            }
            Self::PartWithoutHead { loc, name } => write!(
                f,
                "{loc}: part=\"{name}\" continues no block; a continuation follows a head (a tree block with `part`) in the same chapter, with no other directive between"
            ),
            Self::DuplicatePart { loc, name } => {
                write!(f, "{loc}: part=\"{name}\" is already a part of this block")
            }
            Self::PartForeignKey { loc, key } if key == "part" => write!(
                f,
                "{loc}: `part` splits a fence written in this chapter by op create, replace, append, or region; this directive is not one"
            ),
            Self::PartForeignKey { loc, key } => write!(
                f,
                "{loc}: a part continuation takes only `part` and `show`, not `{key}`; it inherits the rest from its head"
            ),
            Self::PartLanguageMismatch { loc, head, part } => write!(
                f,
                "{loc}: part fence is `{part}` but its head is `{head}`; one file is written in one language"
            ),
            Self::SpanNotInTree { loc, step, file } => write!(
                f,
                "{loc}: internal: displayed span from step `{step}` not found in materialized `{file}`"
            ),
            Self::PlayCellUnbound { loc } => {
                write!(f, "{loc}: play cell has no preceding step to attach to")
            }
            Self::PlayCellUnknownStep { loc, step } => {
                write!(
                    f,
                    "{loc}: play cell names step `{step}`, which does not exist"
                )
            }
            Self::PlayCellConflictingKeys { loc } => write!(
                f,
                "{loc}: play cell carries tree-affecting keys; a notebook cell never touches the repo"
            ),
            Self::HomeConflictingKeys { loc } => write!(
                f,
                "{loc}: home block carries another key; `home` takes no fence, repo, step, or tree"
            ),
            Self::IndexConflictingKeys { loc } => write!(
                f,
                "{loc}: index carries another key; `index` takes only `repo`, and no fence, step, or tree"
            ),
            Self::IndexDuplicate { loc, kind } => {
                write!(
                    f,
                    "{loc}: the `{kind}` index is already placed for this repo"
                )
            }
            Self::IndexOnEmptyRepo { loc, repo } => write!(
                f,
                "{loc}: index names repo `{repo}`, which no chapter feeds; the index would be empty"
            ),
            Self::IndexSharedStepId { loc, step, repos } => write!(
                f,
                "{loc}: index covers step `{step}`, an id {} all use; its anchor could land on any of them, so rename all but one",
                repos.join(" and ")
            ),
            Self::ExerciseUnbound { loc } => {
                write!(f, "{loc}: exercise has no preceding step to attach to")
            }
            Self::ExerciseUnknownStep { loc, step } => {
                write!(
                    f,
                    "{loc}: exercise names step `{step}`, which does not exist"
                )
            }
            Self::ExerciseDuplicate { loc, step } => {
                write!(f, "{loc}: step `{step}` already carries an exercise")
            }
            Self::ExerciseWithoutAnswer { loc, step } => write!(
                f,
                "{loc}: step `{step}` is the last on its line; no next step can be the answer"
            ),
            Self::ExerciseConflictingKeys { loc } => {
                write!(f, "{loc}: a play cell cannot also be an exercise")
            }
            Self::ExerciseKeyWithoutExercise { loc, key } => {
                write!(f, "{loc}: `{key}=` qualifies an exercise; add `exercise=`")
            }
            Self::ExerciseTestsNeedTestFail { loc, step, expect } => write!(
                f,
                "{loc}: exercise names tests, but step `{step}` is `{expect}`; named tests need `expect=\"test_fail\"`"
            ),
            Self::ExerciseTestAbsent { loc, step, test } => write!(
                f,
                "{loc}: test `{test}` is not defined at step `{step}` (no `fn {}` in a .rs file)",
                test.rsplit("::").next().unwrap_or(test)
            ),
            Self::SolutionDropsTest {
                loc,
                solution,
                test,
            } => write!(
                f,
                "{loc}: solution `{solution}` no longer defines test `{test}`; deleting the test is not a solution"
            ),
            Self::SolutionUnknownStep { loc, step } => write!(
                f,
                "{loc}: solution names step `{step}`, which does not exist in this repo"
            ),
            Self::SolutionNotAfterExercise {
                loc,
                exercise,
                solution,
            } => write!(
                f,
                "{loc}: solution `{solution}` does not come after exercise step `{exercise}` on its line"
            ),
            Self::SolutionNotGreen {
                loc,
                solution,
                expect,
            } => write!(
                f,
                "{loc}: solution `{solution}` is `{expect}`; a solution must be `pass`"
            ),
            Self::SolutionShared {
                loc,
                solution,
                first,
            } => write!(
                f,
                "{loc}: step `{solution}` already answers the exercise on `{first}`"
            ),
            Self::OutputUnbound { loc } => {
                write!(f, "{loc}: output block has no preceding step to attach to")
            }
            Self::OutputUnknownStep { loc, step } => write!(
                f,
                "{loc}: output block names step `{step}`, which does not exist"
            ),
            Self::OutputConflictingKeys { loc } => write!(
                f,
                "{loc}: output block carries keys of another kind of block; it names only its repo, step, and capture"
            ),
            Self::OutputDuplicate {
                loc,
                step,
                capture,
                run: Some(command),
            } => write!(
                f,
                "{loc}: step `{step}` already has an output=\"{capture}\" block for `{command}`"
            ),
            Self::OutputDuplicate {
                loc,
                step,
                capture,
                run: None,
            } => write!(
                f,
                "{loc}: step `{step}` already has an output=\"{capture}\" block"
            ),
            Self::OutputNeverRuns {
                loc,
                step,
                capture,
                expect,
            } => write!(
                f,
                "{loc}: step `{step}` declares expect=\"{expect}\", so its `{capture}` command never runs"
            ),
            Self::RunCommandMissing { loc } => write!(
                f,
                "{loc}: output=\"run\" needs run=\"<command>\": the program whose output the fence records"
            ),
            Self::RunCommandMisplaced { loc } => write!(
                f,
                "{loc}: run=\"…\" belongs only on an output=\"run\" block"
            ),
            Self::ReplUnbound { loc } => {
                write!(f, "{loc}: repl block has no preceding step to attach to")
            }
            Self::ReplUnknownStep { loc, step } => write!(
                f,
                "{loc}: repl block names step `{step}`, which does not exist"
            ),
            Self::ReplConflictingKeys { loc } => write!(
                f,
                "{loc}: repl block carries keys of another kind of block; it names only its repo, step, and command"
            ),
            Self::ReplNeverRuns { loc, step, expect } => write!(
                f,
                "{loc}: repl block is bound to step `{step}`, which claims `{expect}`, so its program never runs; bind it to a step that compiles"
            ),
            Self::ReplReplyBeforeInput { loc } => write!(
                f,
                "{loc}: repl transcript has a reply before its first `> ` input line"
            ),
            Self::InvalidBranchName { loc, name, reason } => {
                write!(f, "{loc}: `{name}` cannot name a branch: {reason}")
            }
            Self::ConflictingLineInStep { loc, step } => write!(
                f,
                "{loc}: blocks in step `{step}` disagree about its line: `branch`, `from`, or `merge`"
            ),
            Self::MergeUnknownBranch { loc, step, branch } => write!(
                f,
                "{loc}: step `{step}` merges `{branch}`, but no earlier step is on that branch; if the branch comes later in the book, give this step after=\"<the branch's last step>\""
            ),
            Self::MergeOnBranch { loc, step } => write!(
                f,
                "{loc}: step `{step}` declares both branch= and merge=; a merge sits on main"
            ),
            Self::BranchAlreadyMerged {
                loc,
                step,
                branch,
                merged_at,
            } => write!(
                f,
                "{loc}: step `{step}`: branch `{branch}` was already merged at step `{merged_at}`"
            ),
            Self::UnknownFrom { loc, step, from } => write!(
                f,
                "{loc}: step `{step}` says from=\"{from}\", but no earlier step has that id"
            ),
            Self::FromNotOnMain { loc, step, from } => write!(
                f,
                "{loc}: step `{step}` says from=\"{from}\", which is on a branch; a branch forks from a main step"
            ),
            Self::FromOnLaterStep { loc, step, branch } => write!(
                f,
                "{loc}: step `{step}` says from=, but only a branch's first step forks; this step is on `{branch}`"
            ),
            Self::MergeConflict {
                loc,
                step,
                branch,
                file,
                region,
            } => {
                let what = region.as_ref().map_or_else(
                    || format!("`{file}`"),
                    |r| format!("region `{r}` of `{file}`"),
                );
                write!(
                    f,
                    "{loc}: step `{step}` merges `{branch}`, but both sides changed {what} since the fork; write the whole file on the merge step to resolve it"
                )
            }
            Self::PrWithoutBranch { loc } => write!(
                f,
                "{loc}: pr= declares a pull request, but not for a branch; put it on a branch step, or give the block branch=\"…\""
            ),
            Self::PrUnknownBranch { loc, branch } => {
                write!(
                    f,
                    "{loc}: pr= is for branch `{branch}`, which no step is on"
                )
            }
            Self::PrDuplicate { loc, branch } => {
                write!(f, "{loc}: branch `{branch}` already has a pull request")
            }
            Self::MediaParse { loc, reason } => write!(f, "{loc}: {reason}"),
            Self::MediaBadTime { loc, value } => write!(
                f,
                "{loc}: `{value}` is not a time; write `m:ss` or `h:mm:ss`, with `.mmm` if needed"
            ),
            Self::MediaUnknownSection {
                loc,
                section,
                chapter,
                known,
            } => write!(
                f,
                "{loc}: `{chapter}` has no section `{section}`; its sections are: {}",
                known.join(", ")
            ),
            Self::MediaUnknownStep { loc, step, chapter } => {
                write!(f, "{loc}: `{chapter}` has no step `{step}`")
            }
            Self::MediaDuplicate { loc, kind, anchor } => {
                write!(f, "{loc}: `{anchor}` already has a mark for {kind}")
            }
            Self::MediaOutOfOrder {
                loc,
                file,
                at,
                after,
            } => write!(
                f,
                "{loc}: `{file}` at {at} does not come after the mark before it, at {after}"
            ),
        }
    }
}

impl std::error::Error for BowerError {}

/// The collected, ordered errors from a planning pass. Bower reports
/// everything it can find in one run rather than stopping at the first
/// problem — an author fixing a chapter should not need ten rebuilds to
/// see ten mistakes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Errors(pub Vec<BowerError>);

impl Errors {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn push(&mut self, e: BowerError) {
        self.0.push(e);
    }

    pub fn extend(&mut self, other: Errors) {
        self.0.extend(other.0);
    }
}

impl std::fmt::Display for Errors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for e in &self.0 {
            writeln!(f, "{e}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Errors {}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod lib_tests {
    use super::*;
    use crate::source::Location;

    struct Fx;

    impl Fx {
        fn loc() -> Location {
            Location {
                chapter: "ch01.md".to_string(),
                line: 7,
            }
        }
    }

    #[test]
    fn display__carries_location() {
        let e = BowerError::UnknownRepo {
            loc: Fx::loc(),
            repo: "nope".to_string(),
        };
        assert_eq!(
            e.to_string(),
            "ch01.md:7: repo `nope` is not declared in the catalog"
        );
    }

    #[test]
    fn location__cycle_has_none() {
        let e = BowerError::OrderingCycle {
            repo: "failers".to_string(),
            steps: vec![],
        };
        assert!(e.location().is_none());
    }
}
