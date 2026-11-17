//! Block extraction: walking chapter markdown, pairing each directive with
//! its fenced code block, resolving `include=` against the block library,
//! and validating required keys against the repo catalog.
//!
//! The scanner is fence-aware: a line that *looks* like a directive inside
//! someone else's code block (say, a chapter of the book showing Bower's
//! own syntax) is never parsed as one.

use crate::branch::BranchSummary;
use crate::directive::{Capture, Directive, Expect, Op, Reveal};
use crate::source::{BookSource, Chapter, Location, RepoCatalog, RepoName};
use crate::{BowerError, Errors};

/// The raw fenced block a directive captured: its info string (`rust`,
/// `rust,ignore`, …) and its lines, fence delimiters excluded.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BlockContent {
    pub info: String,
    pub lines: Vec<String>,
}

/// One fence of a block written in parts (EPIC-24): where its directive sits,
/// and which of the joined block's `content.lines` it holds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Part {
    pub name: String,
    pub loc: Location,
    /// This fence's own info string (`rust`, `rust,ignore`, …).
    pub info: String,
    /// Half-open range into the joined block's `content.lines`.
    pub lines: std::ops::Range<usize>,
    /// This fence's own `show=`; a continuation does not inherit its head's.
    pub show: Option<String>,
}

/// One fully-resolved annotated block: directive defaults applied, include
/// resolved, keys validated. This is the unit [`crate::step`] groups into
/// steps.
#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // each flag names an independent, orthogonal block kind
pub struct Block {
    pub loc: Location,
    pub repo: RepoName,
    pub op: Op,
    pub expect: Option<Expect>,
    pub hidden: bool,
    pub file: Option<String>,
    pub paths: Vec<String>,
    pub region: Option<String>,
    pub src: Option<String>,
    pub show: Option<String>,
    pub step: Option<String>,
    pub msg: Option<String>,
    pub after: Option<String>,
    /// Nearest preceding heading text, used to derive commit subjects.
    pub heading: Option<String>,
    pub chapter_stem: String,
    pub content: BlockContent,
    /// Global document order across the whole book, 0-based.
    pub seq_in_book: usize,
    /// `notebook="play"`: a live notebook cell (§ 15). Play blocks never
    /// join steps or touch trees; [`crate::plan`] binds them to steps.
    pub play: bool,
    /// `exercise="…"`: the task text, on either form.
    pub exercise: Option<String>,
    /// The block form: an `exercise` directive with no tree keys, whose fence
    /// is the exercise's detail. Like a play cell it never joins a step or
    /// touches a tree; [`crate::plan`] binds it.
    pub exercise_block: bool,
    /// `tests="…"` on an exercise: the libtest names the reader turns green
    /// (EPIC-13). Empty when none are named.
    pub tests: Vec<String>,
    /// `solution="…"` on an exercise: the step that answers it.
    pub solution: Option<String>,
    /// `reveal="…"` on an exercise. `None` is [`Reveal::Fold`].
    pub reveal: Option<Reveal>,
    /// `output="…"`: the fence records what that command printed at the bound
    /// step. Like a play cell it never joins a step or touches a tree;
    /// [`crate::plan`] binds it (EPIC-11).
    pub output: Option<Capture>,
    /// `run="…"` on an `output="run"` block, whitespace-normalized: one space
    /// between words, none at the ends.
    pub run: Option<String>,
    /// `branch="…"`: the line this block's step sits on (EPIC-09). `None` is
    /// main.
    pub branch: Option<String>,
    /// `from="…"`: the main step a branch forks at.
    pub from: Option<String>,
    /// `merge="…"`: the branch this block's step merges.
    pub merge: Option<String>,
    /// `pr="…"`: a pull request's title — the key form on a tree block, or the
    /// block form when [`Block::pr_block`] is set.
    pub pr: Option<String>,
    /// The block form: a `pr` directive with no tree keys, whose fence is the
    /// description. Like a play cell it never joins a step or touches a tree;
    /// [`crate::plan`] binds it to its branch by name.
    pub pr_block: bool,
    /// Empty for an ordinary block. For a block written in parts (EPIC-24),
    /// one entry per fence in document order; `content.lines` is their
    /// concatenation, and every other field is the head's.
    pub parts: Vec<Part>,
    /// `repl="…"`: the fence is a transcript of a session with the bound
    /// step's program, this command, whitespace-normalized (EPIC-25). Like an
    /// output block it never joins a step or touches a tree; [`crate::plan`]
    /// binds it.
    pub repl: Option<String>,
    /// `prompt="…"` on a `repl` block: what marks its inputs. `None` is the
    /// default, [`crate::plan::ReplCell::PROMPT`].
    pub prompt: Option<String>,
}

impl Block {
    /// The block as each of its fences: the same keys, with that fence's
    /// `loc`, info string, `show`, and lines. An ordinary block yields
    /// itself.
    #[must_use]
    pub fn fences(&self) -> Vec<Block> {
        if self.parts.is_empty() {
            return vec![self.clone()];
        }
        self.parts
            .iter()
            .map(|p| Block {
                loc: p.loc.clone(),
                show: p.show.clone(),
                content: BlockContent {
                    info: p.info.clone(),
                    lines: self.content.lines[p.lines.clone()].to_vec(),
                },
                parts: Vec::new(),
                ..self.clone()
            })
            .collect()
    }

    /// Where the block's last fence sits: its own directive, or for a block
    /// written in parts, the last part's. What follows the block on the page
    /// (an exercise box) belongs after this one.
    #[must_use]
    pub fn end_loc(&self) -> &Location {
        self.parts.last().map_or(&self.loc, |p| &p.loc)
    }
}

impl Block {
    /// Extract every annotated block from the book, in document order.
    /// Bad directives are reported and skipped; the scan always finishes.
    #[must_use]
    pub fn extract(book: &BookSource, catalog: &RepoCatalog) -> (Vec<Block>, Errors) {
        let mut blocks = Vec::new();
        let mut errors = Errors::default();
        let mut seq = 0_usize;

        for chapter in &book.chapters {
            Self::scan_chapter(chapter, book, catalog, &mut blocks, &mut errors, &mut seq);
        }
        (blocks, errors)
    }

    fn scan_chapter(
        chapter: &Chapter,
        book: &BookSource,
        catalog: &RepoCatalog,
        blocks: &mut Vec<Block>,
        errors: &mut Errors,
        seq: &mut usize,
    ) {
        let lines: Vec<&str> = chapter.text.lines().collect();
        let mut heading: Option<String> = None;
        let mut group: Option<PartGroup> = None;
        let mut i = 0_usize;

        while i < lines.len() {
            let line = lines[i];

            if let Some(width) = Fence::width(line) {
                // A fence not owned by a directive: skip its body entirely.
                i = Fence::skip(&lines, i, width);
                continue;
            }

            if let Some(h) = Self::heading_text(line) {
                heading = Some(h);
                i += 1;
                continue;
            }

            if Directive::is_directive_line(line) {
                let loc = Location::new(&chapter.path, i + 1);
                match Directive::parse(line, &loc) {
                    Err(errs) => {
                        // Still a directive, so it ends the open group; what
                        // follows is judged against nothing until it is fixed.
                        errors.extend(errs);
                        PartGroup::close(&mut group, blocks, errors);
                        group = Some(PartGroup::absorbing());
                    }
                    Ok(directive) if directive.home.is_some() || directive.index.is_some() => {
                        // A home block (EPIC-28) or an index placement
                        // (EPIC-12) takes no fence and is never a block;
                        // `HomeBlock::locate` and `IndexPlacement::locate`
                        // find them. It still ends the open group.
                        PartGroup::close(&mut group, blocks, errors);
                    }
                    Ok(directive) if PartGroup::is_continuation(&directive) => {
                        let (content, next) = Self::capture_block(&lines, i + 1, &loc, errors);
                        PartGroup::continue_open(&mut group, &directive, content, &loc, errors);
                        i = next;
                        continue;
                    }
                    Ok(directive) => {
                        PartGroup::close(&mut group, blocks, errors);
                        let part = directive.part.clone();
                        if part.is_some() && directive.include.is_some() {
                            errors.push(BowerError::PartForeignKey {
                                loc: loc.clone(),
                                key: "part".to_string(),
                            });
                        }
                        let (content, next) = Self::capture_block(&lines, i + 1, &loc, errors);
                        let resolved = if part.is_some() && directive.include.is_some() {
                            None
                        } else {
                            Self::resolve(
                                directive,
                                content,
                                &loc,
                                chapter,
                                book,
                                catalog,
                                heading.clone(),
                                *seq,
                                errors,
                            )
                        };
                        match (part, resolved) {
                            (None, Some(block)) => {
                                blocks.push(block);
                                *seq += 1;
                            }
                            (None, None) => {}
                            (Some(name), resolved) => {
                                group = Some(PartGroup::open(name, resolved, errors));
                                if group.as_ref().is_some_and(|g| g.head.is_some()) {
                                    *seq += 1;
                                }
                            }
                        }
                        i = next;
                        continue;
                    }
                }
            }
            i += 1;
        }
        // A group never crosses chapters.
        PartGroup::close(&mut group, blocks, errors);
    }
}

/// An open run of part fences (EPIC-24): the head, if it resolved, and the
/// continuations after it so far. Closing it folds them into the one block
/// they write, so steps, trees, and the lock never learn the word.
pub(crate) struct PartGroup {
    /// `None` when the head was refused: its continuations are then absorbed
    /// quietly, because the head's own error is the one to fix.
    head: Option<Block>,
    head_name: String,
    rest: Vec<(Part, Vec<String>)>,
}

impl PartGroup {
    /// A continuation carries `part` and names no repo: everything else it
    /// inherits from its head. (A head is a tree block, and every tree block
    /// names its repo, directly or through `include`.)
    fn is_continuation(d: &Directive) -> bool {
        d.part.is_some() && d.repo.is_none() && d.include.is_none()
    }

    /// The keys on a continuation other than `part` and `show`, in directive
    /// key-table order.
    fn foreign_keys(d: &Directive) -> Vec<&'static str> {
        [
            ("file", d.file.is_some()),
            ("op", d.op.is_some()),
            ("step", d.step.is_some()),
            ("msg", d.msg.is_some()),
            ("expect", d.expect.is_some()),
            ("region", d.region.is_some()),
            ("src", d.src.is_some()),
            ("hidden", d.hidden.is_some()),
            ("after", d.after.is_some()),
            ("notebook", d.notebook.is_some()),
            ("paths", !d.paths.is_empty()),
            ("exercise", d.exercise.is_some()),
            ("tests", !d.tests.is_empty()),
            ("solution", d.solution.is_some()),
            ("reveal", d.reveal.is_some()),
            ("output", d.output.is_some()),
            ("run", d.run.is_some()),
            ("branch", d.branch.is_some()),
            ("from", d.from.is_some()),
            ("merge", d.merge.is_some()),
            ("pr", d.pr.is_some()),
            ("repl", d.repl.is_some()),
            ("prompt", d.prompt.is_some()),
        ]
        .into_iter()
        .filter_map(|(key, set)| set.then_some(key))
        .collect()
    }

    /// The language a fence is written in: the info string's first token, so
    /// `rust` and `rust,ignore` agree.
    fn language(info: &str) -> &str {
        info.split([',', ' ']).next().unwrap_or_default().trim()
    }

    /// Open a group on a head. A head whose op writes no text cannot be
    /// split, and is refused here; `resolved` is `None` when the head was
    /// already refused for another reason.
    fn open(name: String, resolved: Option<Block>, errors: &mut Errors) -> Self {
        let head = resolved.filter(|b| {
            let writes_text = b.op.needs_block();
            if !writes_text {
                errors.push(BowerError::PartForeignKey {
                    loc: b.loc.clone(),
                    key: "part".to_string(),
                });
            }
            writes_text
        });
        Self {
            head,
            head_name: name,
            rest: Vec::new(),
        }
    }

    /// A group with no head: it takes the continuations after a directive
    /// that was already refused, and reports nothing more about them.
    fn absorbing() -> Self {
        Self {
            head: None,
            head_name: String::new(),
            rest: Vec::new(),
        }
    }

    /// Add a continuation's fence to the open group, or report why it cannot
    /// join one.
    fn continue_open(
        group: &mut Option<Self>,
        d: &Directive,
        content: Option<BlockContent>,
        loc: &Location,
        errors: &mut Errors,
    ) {
        let name = d.part.clone().unwrap_or_default();
        let Some(open) = group else {
            errors.push(BowerError::PartWithoutHead {
                loc: loc.clone(),
                name,
            });
            return;
        };
        let before = errors.len();
        for key in Self::foreign_keys(d) {
            errors.push(BowerError::PartForeignKey {
                loc: loc.clone(),
                key: key.to_string(),
            });
        }
        let Some(content) = content else {
            errors.push(BowerError::DirectiveWithoutBlock { loc: loc.clone() });
            return;
        };
        if errors.len() > before || open.head.is_none() {
            return;
        }
        open.rest.push((
            Part {
                name,
                loc: loc.clone(),
                info: content.info,
                lines: 0..0, // set by `join`, which knows where each part lands
                show: d.show.clone(),
            },
            content.lines,
        ));
    }

    /// Fold the open group, if any, into its block and push it.
    fn close(group: &mut Option<Self>, blocks: &mut Vec<Block>, errors: &mut Errors) {
        let Some(Self {
            head: Some(mut head),
            head_name,
            rest,
        }) = group.take()
        else {
            return;
        };
        if rest.is_empty() {
            // A single part is an ordinary block that happens to be named.
            blocks.push(head);
            return;
        }
        let n = head.content.lines.len();
        head.parts.push(Part {
            name: head_name,
            loc: head.loc.clone(),
            info: head.content.info.clone(),
            lines: 0..n,
            show: head.show.clone(),
        });
        blocks.push(Self::join(head, rest, errors));
    }

    /// Join `head` (already holding its own [`Part`]) and `rest` into one
    /// block. A continuation refused for a duplicate name or a language
    /// mismatch is reported and left out.
    pub(crate) fn join(
        mut head: Block,
        rest: Vec<(Part, Vec<String>)>,
        errors: &mut Errors,
    ) -> Block {
        let language = Self::language(&head.content.info).to_string();
        for (mut part, lines) in rest {
            if head.parts.iter().any(|p| p.name == part.name) {
                errors.push(BowerError::DuplicatePart {
                    loc: part.loc,
                    name: part.name,
                });
                continue;
            }
            let theirs = Self::language(&part.info);
            if theirs != language {
                errors.push(BowerError::PartLanguageMismatch {
                    loc: part.loc.clone(),
                    head: language.clone(),
                    part: theirs.to_string(),
                });
                continue;
            }
            let start = head.content.lines.len();
            head.content.lines.extend(lines);
            part.lines = start..head.content.lines.len();
            head.parts.push(part);
        }
        head
    }
}

/// Fenced code blocks, as `CommonMark` reads them: the one scanner
/// every pass over chapter text shares.
pub(crate) struct Fence;

impl Fence {
    /// If the line opens a fence, return its backtick count.
    pub(crate) fn width(line: &str) -> Option<usize> {
        let t = line.trim_start();
        let count = t.chars().take_while(|&c| c == '`').count();
        (count >= 3).then_some(count)
    }

    /// Where the fence after `from` opens and closes, blank lines between allowed:
    /// `Some((opener, closer))`, with `closer == None` when it never closes, or
    /// `None` when no fence follows. The one scanner behind `capture_block` and
    /// `capture::Recorded::rewrite`.
    pub(crate) fn span(lines: &[&str], from: usize) -> Option<(usize, Option<usize>)> {
        let mut j = from;
        while j < lines.len() && lines[j].trim().is_empty() {
            j += 1;
        }
        let width = Self::width(lines.get(j)?)?;
        let close =
            (j + 1..lines.len()).find(|&k| Self::width(lines[k]).is_some_and(|w| w >= width));
        Some((j, close))
    }

    /// Given the index of an opening fence, return the index just past its
    /// closing fence (`CommonMark`: closer must be at least as wide).
    pub(crate) fn skip(lines: &[&str], open: usize, width: usize) -> usize {
        let mut j = open + 1;
        while j < lines.len() {
            if Self::width(lines[j]).is_some_and(|w| w >= width) {
                return j + 1;
            }
            j += 1;
        }
        lines.len()
    }
}

/// How a chapter's lines become blocks: the scanner's helpers.
impl Block {
    fn heading_text(line: &str) -> Option<String> {
        let t = line.trim_start();
        let hashes = t.chars().take_while(|&c| c == '#').count();
        if hashes == 0 || hashes > 6 {
            return None;
        }
        let rest = &t[hashes..];
        rest.strip_prefix(' ').map(|r| r.trim().to_string())
    }

    /// Capture the fenced block following a directive, skipping blank lines
    /// between directive and fence. Returns the content (None if there is no
    /// fence) and the index to resume scanning at.
    fn capture_block(
        lines: &[&str],
        from: usize,
        loc: &Location,
        errors: &mut Errors,
    ) -> (Option<BlockContent>, usize) {
        let Some((open, close)) = Fence::span(lines, from) else {
            return (None, from);
        };
        let info = lines[open]
            .trim_start()
            .trim_start_matches('`')
            .trim()
            .to_string();
        let Some(k) = close else {
            errors.push(BowerError::UnclosedFence { loc: loc.clone() });
            return (None, lines.len());
        };
        (
            Some(BlockContent {
                info,
                lines: lines[open + 1..k].iter().map(ToString::to_string).collect(),
            }),
            k + 1,
        )
    }

    /// Does the directive say anything about a repo tree? Play cells and
    /// block-form exercises must not; every other directive must.
    fn carries_tree_keys(d: &Directive) -> bool {
        d.op.is_some()
            || d.file.is_some()
            || d.region.is_some()
            || d.src.is_some()
            || !d.paths.is_empty()
    }

    /// Does the directive say anything about a line of history? Output blocks and
    /// play cells belong to a step, and that step's line is already decided.
    fn carries_line_keys(d: &Directive) -> bool {
        d.branch.is_some() || d.from.is_some() || d.merge.is_some() || d.pr.is_some()
    }

    /// A tree block's op decides which other keys it needs: a file (or paths),
    /// a region for `region`, a source for `copy`, and a fence for the ops that
    /// write text.
    fn require_op_keys(
        directive: &Directive,
        op: Op,
        has_content: bool,
        loc: &Location,
        errors: &mut Errors,
    ) {
        if op.needs_file() && directive.file.is_none() && directive.paths.is_empty() {
            errors.push(BowerError::MissingKey {
                loc: loc.clone(),
                key: "file".to_string(),
            });
        }
        if op == Op::Region && directive.region.is_none() {
            errors.push(BowerError::MissingKey {
                loc: loc.clone(),
                key: "region".to_string(),
            });
        }
        if op == Op::Copy && directive.src.is_none() {
            errors.push(BowerError::MissingKey {
                loc: loc.clone(),
                key: "src".to_string(),
            });
        }
        if op.needs_block() && !has_content {
            errors.push(BowerError::DirectiveWithoutBlock { loc: loc.clone() });
        }
    }

    /// Merge include defaults, validate keys against the catalog and the op's
    /// requirements, and produce a [`Block`] — or report why not.
    #[allow(clippy::too_many_arguments)] // internal seam; the tuple would be worse
    #[allow(clippy::too_many_lines)] // one block kind per arm; splitting would need a `_` arm
    fn resolve(
        mut directive: Directive,
        mut content: Option<BlockContent>,
        loc: &Location,
        chapter: &Chapter,
        book: &BookSource,
        catalog: &RepoCatalog,
        heading: Option<String>,
        seq_in_book: usize,
        errors: &mut Errors,
    ) -> Option<Block> {
        // Read before the include is resolved: the overlay clears it.
        let included = directive.include.is_some();
        if let Some(path) = directive.include.clone() {
            match Self::resolve_include(&path, loc, book, errors) {
                Some((defaults, lib_content)) => {
                    directive = directive.overlaid_on(&defaults);
                    if content.is_none() {
                        content = Some(lib_content);
                    }
                }
                None => return None,
            }
        }

        let before = errors.len();

        let repo = match &directive.repo {
            Some(r) if catalog.contains(r) => RepoName::new(r),
            Some(r) => {
                errors.push(BowerError::UnknownRepo {
                    loc: loc.clone(),
                    repo: r.clone(),
                });
                RepoName::new(r)
            }
            None => {
                errors.push(BowerError::MissingKey {
                    loc: loc.clone(),
                    key: "repo".to_string(),
                });
                RepoName::new("")
            }
        };

        let play = directive.notebook.is_some();
        let tree_keys = Self::carries_tree_keys(&directive);
        let output = directive.output;
        let transcript = directive.repl.is_some();
        let pr_block =
            directive.pr.is_some() && !tree_keys && !play && output.is_none() && !transcript;
        let exercise_block = directive.exercise.is_some()
            && !tree_keys
            && !play
            && output.is_none()
            && !pr_block
            && !transcript;
        let op = directive.op.unwrap_or_default();

        // Checked where the name is written, so the error points at the typo and
        // not at whichever step first trips over it (Decision 6).
        for name in [&directive.branch, &directive.merge].into_iter().flatten() {
            if let Some(reason) = BranchSummary::branch_name_problem(name) {
                errors.push(BowerError::InvalidBranchName {
                    loc: loc.clone(),
                    name: name.clone(),
                    reason: reason.to_string(),
                });
            }
        }

        // `run=` is the command an `output="run"` fence records, and nothing else.
        if output == Some(Capture::Run) {
            if directive.run.as_deref().is_none_or(|r| r.trim().is_empty()) {
                errors.push(BowerError::RunCommandMissing { loc: loc.clone() });
            }
        } else if directive.run.is_some() && !transcript {
            errors.push(BowerError::RunCommandMisplaced { loc: loc.clone() });
        }

        // The exercise keys qualify an exercise; without one they qualify
        // nothing (EPIC-13 rule 1).
        if directive.exercise.is_none() {
            for (key, set) in [
                ("tests", !directive.tests.is_empty()),
                ("solution", directive.solution.is_some()),
                ("reveal", directive.reveal.is_some()),
            ] {
                if set {
                    errors.push(BowerError::ExerciseKeyWithoutExercise {
                        loc: loc.clone(),
                        key: key.to_string(),
                    });
                }
            }
        }

        // A prompt marks a transcript's inputs; without one it marks nothing.
        if directive.prompt.is_some() && !transcript {
            errors.push(BowerError::MissingKey {
                loc: loc.clone(),
                key: "repl".to_string(),
            });
        }

        if transcript {
            // A transcript of the bound step's program. Like an output block it
            // names its step and nothing else.
            if tree_keys
                || play
                || output.is_some()
                || directive.run.is_some()
                || directive.exercise.is_some()
                || directive.expect.is_some()
                || included
                || Self::carries_line_keys(&directive)
            {
                errors.push(BowerError::ReplConflictingKeys { loc: loc.clone() });
            }
            if content.is_none() {
                errors.push(BowerError::DirectiveWithoutBlock { loc: loc.clone() });
            }
        } else if output.is_some() {
            // An output block quotes what a command printed at a step. It names
            // its step and nothing else: not a tree, a cell, an exercise, or a
            // claim — and not an include, because `--record` writes into the
            // chapter and a library entry is not one.
            if tree_keys
                || play
                || directive.exercise.is_some()
                || directive.expect.is_some()
                || included
                || Self::carries_line_keys(&directive)
            {
                errors.push(BowerError::OutputConflictingKeys { loc: loc.clone() });
            }
            if content.is_none() {
                errors.push(BowerError::DirectiveWithoutBlock { loc: loc.clone() });
            }
        } else if play {
            // A play cell is a notebook concern: it needs its code block and
            // must not carry anything that would touch a repo tree — nor be an
            // exercise, which is a different kind of aside.
            if tree_keys || Self::carries_line_keys(&directive) {
                errors.push(BowerError::PlayCellConflictingKeys { loc: loc.clone() });
            }
            if directive.exercise.is_some() {
                errors.push(BowerError::ExerciseConflictingKeys { loc: loc.clone() });
            }
            if content.is_none() {
                errors.push(BowerError::DirectiveWithoutBlock { loc: loc.clone() });
            }
        } else if pr_block {
            // The fence is the pull request's description.
            if content.is_none() {
                errors.push(BowerError::DirectiveWithoutBlock { loc: loc.clone() });
            }
        } else if exercise_block {
            // The fence *is* the exercise's detail. Without one there is nothing
            // the key form would not have said shorter.
            if content.is_none() {
                errors.push(BowerError::DirectiveWithoutBlock { loc: loc.clone() });
            }
        } else {
            Self::require_op_keys(&directive, op, content.is_some(), loc, errors);
        }

        if errors.len() > before {
            return None;
        }

        Some(Block {
            loc: loc.clone(),
            repo,
            // Neither a play cell, a block-form exercise, a pull-request block,
            // nor an output applies to a tree; Prose is the inert op.
            op: if play || exercise_block || pr_block || output.is_some() || transcript {
                Op::Prose
            } else {
                op
            },
            expect: directive.expect,
            hidden: directive.hidden.unwrap_or(true),
            file: directive.file,
            paths: directive.paths,
            region: directive.region,
            src: directive.src,
            show: directive.show,
            step: directive.step,
            msg: directive.msg,
            after: directive.after,
            heading,
            chapter_stem: chapter.stem().to_string(),
            content: content.unwrap_or_default(),
            seq_in_book,
            play,
            exercise: directive.exercise,
            exercise_block,
            tests: directive.tests,
            solution: directive.solution,
            reveal: directive.reveal,
            output,
            run: directive
                .run
                .map(|r| r.split_whitespace().collect::<Vec<_>>().join(" ")),
            branch: directive.branch,
            from: directive.from,
            merge: directive.merge,
            pr: directive.pr,
            pr_block,
            parts: Vec::new(),
            repl: directive
                .repl
                .map(|r| r.split_whitespace().collect::<Vec<_>>().join(" ")),
            prompt: directive.prompt,
        })
    }

    /// A library entry is a mini-document: an optional directive (defaults)
    /// followed by exactly one fenced block.
    fn resolve_include(
        path: &str,
        loc: &Location,
        book: &BookSource,
        errors: &mut Errors,
    ) -> Option<(Directive, BlockContent)> {
        let Some(text) = book.library.get(path) else {
            errors.push(BowerError::IncludeMissing {
                loc: loc.clone(),
                path: path.to_string(),
            });
            return None;
        };
        let lines: Vec<&str> = text.lines().collect();
        let mut defaults = Directive::default();
        let mut i = 0_usize;
        while i < lines.len() {
            let line = lines[i];
            if Directive::is_directive_line(line) {
                match Directive::parse(line, loc) {
                    Ok(d) => defaults = d,
                    Err(errs) => {
                        errors.extend(errs);
                        return None;
                    }
                }
                i += 1;
                continue;
            }
            if Fence::width(line).is_some() {
                let mut scratch = Errors::default();
                let (content, _next) = Self::capture_block(&lines, i, loc, &mut scratch);
                errors.extend(scratch);
                if let Some(c) = content {
                    return Some((defaults, c));
                }
                errors.push(BowerError::IncludeMalformed {
                    loc: loc.clone(),
                    path: path.to_string(),
                    reason: "fence never closes".to_string(),
                });
                return None;
            }
            i += 1;
        }
        errors.push(BowerError::IncludeMalformed {
            loc: loc.clone(),
            path: path.to_string(),
            reason: "no fenced code block found".to_string(),
        });
        None
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod block_tests {
    use super::*;

    struct Fixture;

    impl Fixture {
        fn catalog() -> RepoCatalog {
            RepoCatalog::from_names(&["failers"])
        }

        fn book(text: &str) -> BookSource {
            BookSource::from_chapters(vec![Chapter::new("ch01.md", text)])
        }
    }

    #[test]
    fn extract__pairs_directive_with_block_and_heading() {
        let src = Fixture::book(
            "# Ranks\n\n<!-- bower repo=\"failers\" file=\"src/rank.rs\" -->\n```rust\npub enum Rank {}\n```\n",
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        assert_eq!(blocks.len(), 1);
        let b = &blocks[0];
        assert_eq!(b.heading.as_deref(), Some("Ranks"));
        assert_eq!(b.op, Op::Create);
        assert_eq!(b.content.lines, vec!["pub enum Rank {}".to_string()]);
        assert_eq!(b.loc.line, 3);
    }

    #[test]
    fn extract__directive_inside_foreign_fence_is_ignored() {
        let src = Fixture::book("```markdown\n<!-- bower repo=\"failers\" file=\"x\" -->\n```\n");
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        assert!(blocks.is_empty(), "{blocks:?}");
    }

    #[test]
    fn extract__unknown_repo_reported_block_skipped() {
        let src = Fixture::book("<!-- bower repo=\"typo\" file=\"x\" -->\n```rust\n```\n");
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(blocks.is_empty(), "{blocks:?}");
        assert!(matches!(errors.0[0], BowerError::UnknownRepo { .. }));
    }

    #[test]
    fn extract__op_needing_block_without_one_errors() {
        let src = Fixture::book("<!-- bower repo=\"failers\" file=\"x\" -->\nno fence here\n");
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(blocks.is_empty(), "{blocks:?}");
        assert!(matches!(
            errors.0[0],
            BowerError::DirectiveWithoutBlock { .. }
        ));
    }

    #[test]
    fn extract__prose_op_needs_no_block_or_file() {
        let src = Fixture::book(
            "<!-- bower repo=\"failers\" op=\"none\" msg=\"narrated refactor\" -->\n",
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        assert_eq!(blocks[0].op, Op::Prose);
    }

    #[test]
    fn extract__exercise_key_rides_on_a_tree_block() {
        let src = Fixture::book(
            "<!-- bower repo=\"failers\" file=\"a.rs\" expect=\"compile_fail\" exercise=\"Make this compile\" -->\n```rust\nx\n```\n",
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        let b = &blocks[0];
        assert_eq!(b.exercise.as_deref(), Some("Make this compile"));
        assert!(!b.exercise_block);
        assert_eq!(b.op, Op::Create);
    }

    #[test]
    fn extract__exercise_without_tree_keys_is_the_block_form() {
        let src = Fixture::book(
            "<!-- bower repo=\"failers\" exercise=\"Try a lookup table\" -->\n```markdown\n- one idea\n```\n",
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        let b = &blocks[0];
        assert!(b.exercise_block);
        assert_eq!(b.exercise.as_deref(), Some("Try a lookup table"));
        assert_eq!(b.op, Op::Prose);
        assert_eq!(b.content.lines, vec!["- one idea".to_string()]);
    }

    #[test]
    fn extract__block_form_needs_its_fence() {
        let src =
            Fixture::book("<!-- bower repo=\"failers\" exercise=\"Try it\" -->\nprose instead\n");
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(blocks.is_empty(), "{blocks:?}");
        assert!(matches!(
            errors.0[0],
            BowerError::DirectiveWithoutBlock { .. }
        ));
    }

    #[test]
    fn extract__a_play_cell_cannot_also_be_an_exercise() {
        let src = Fixture::book(
            "<!-- bower repo=\"failers\" notebook=\"play\" exercise=\"Try it\" -->\n```python\nx\n```\n",
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(blocks.is_empty(), "{blocks:?}");
        assert!(matches!(
            errors.0[0],
            BowerError::ExerciseConflictingKeys { .. }
        ));
    }

    #[test]
    fn extract__include_pulls_content_and_defaults() {
        let mut src = Fixture::book("<!-- bower include=\"blocks/rank.md\" msg=\"override\" -->\n");
        src.library.insert(
            "blocks/rank.md".to_string(),
            "<!-- bower repo=\"failers\" file=\"src/rank.rs\" msg=\"default\" -->\n```rust\npub enum Rank {}\n```\n"
                .to_string(),
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        let b = &blocks[0];
        assert_eq!(b.file.as_deref(), Some("src/rank.rs"));
        assert_eq!(b.msg.as_deref(), Some("override"));
        assert_eq!(b.content.lines, vec!["pub enum Rank {}".to_string()]);
    }

    #[test]
    fn extract__include_missing_is_an_error() {
        let src = Fixture::book("<!-- bower include=\"blocks/nope.md\" -->\n");
        let (_, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(matches!(errors.0[0], BowerError::IncludeMissing { .. }));
    }

    #[test]
    fn extract__wide_fence_can_hold_narrow_fences() {
        let src = Fixture::book(
            "<!-- bower repo=\"failers\" file=\"README.md\" -->\n````markdown\n```rust\ninner\n```\n````\n",
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        assert_eq!(blocks[0].content.lines.len(), 3);
    }

    #[test]
    fn extract__unclosed_fence_reported() {
        let src =
            Fixture::book("<!-- bower repo=\"failers\" file=\"x\" -->\n```rust\nnever closes\n");
        let (_, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(matches!(errors.0[0], BowerError::UnclosedFence { .. }));
    }

    #[test]
    fn extract__output_block_is_inert() {
        let src = Fixture::book(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" output=\"check\" -->\n```text\nerror: e\n```\n",
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        let b = &blocks[1];
        assert_eq!(b.output, Some(Capture::Check));
        assert_eq!(b.op, Op::Prose);
        assert_eq!(b.content.lines, vec!["error: e".to_string()]);
    }

    #[test]
    fn extract__output_needs_its_fence() {
        let src =
            Fixture::book("<!-- bower repo=\"failers\" output=\"check\" -->\nprose instead\n");
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(blocks.is_empty(), "{blocks:?}");
        assert!(
            matches!(errors.0[0], BowerError::DirectiveWithoutBlock { .. }),
            "{errors}"
        );
    }

    #[test]
    fn extract__output_with_tree_keys_is_refused() {
        for keys in [
            "file=\"a.rs\"",
            "op=\"none\"",
            "expect=\"pass\"",
            "notebook=\"play\"",
            "exercise=\"Try\"",
        ] {
            let src = Fixture::book(&format!(
                "<!-- bower repo=\"failers\" output=\"check\" {keys} -->\n```text\nx\n```\n"
            ));
            let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
            assert!(blocks.is_empty(), "{keys}");
            assert!(
                errors
                    .0
                    .iter()
                    .any(|e| matches!(e, BowerError::OutputConflictingKeys { .. })),
                "{keys}: {errors}"
            );
        }
    }

    #[test]
    fn extract__output_with_include_is_refused() {
        // `--record` writes into the chapter, and a library entry is not one.
        let mut src = Fixture::book("<!-- bower include=\"blocks/out.md\" output=\"check\" -->\n");
        src.library.insert(
            "blocks/out.md".to_string(),
            "<!-- bower repo=\"failers\" -->\n```text\nx\n```\n".to_string(),
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(blocks.is_empty(), "{blocks:?}");
        assert!(
            matches!(errors.0[0], BowerError::OutputConflictingKeys { .. }),
            "{errors}"
        );
    }

    #[test]
    fn extract__run_output_keeps_its_command() {
        let src = Fixture::book(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q --example deal\" -->\n```text\nhi\n```\n",
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        let b = &blocks[1];
        assert_eq!(b.output, Some(Capture::Run));
        assert_eq!(b.run.as_deref(), Some("cargo run -q --example deal"));
        assert_eq!(b.op, Op::Prose);
    }

    #[test]
    fn extract__run_command_is_whitespace_normalized() {
        // `run()` splits on whitespace anyway; one spelling means duplicates
        // compare equal and the caption shows what a reader would type.
        let src = Fixture::book(
            "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" output=\"run\" run=\"  cargo   run  -q \" -->\n```text\n```\n",
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        assert_eq!(blocks[1].run.as_deref(), Some("cargo run -q"));
    }

    #[test]
    fn extract__run_output_without_a_command_is_refused() {
        for keys in ["", "run=\"\"", "run=\"   \""] {
            let src = Fixture::book(&format!(
                "<!-- bower repo=\"failers\" output=\"run\" {keys} -->\n```text\nx\n```\n"
            ));
            let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
            assert!(blocks.is_empty(), "{keys}");
            assert!(
                errors
                    .0
                    .iter()
                    .any(|e| matches!(e, BowerError::RunCommandMissing { .. })),
                "{keys}: {errors}"
            );
        }
    }

    #[test]
    fn extract__run_key_anywhere_else_is_refused() {
        for directive in [
            "<!-- bower repo=\"failers\" file=\"a.rs\" run=\"x\" -->",
            "<!-- bower repo=\"failers\" output=\"check\" run=\"x\" -->",
            "<!-- bower repo=\"failers\" exercise=\"Try\" run=\"x\" -->",
        ] {
            let src = Fixture::book(&format!("{directive}\n```text\nx\n```\n"));
            let (_, errors) = Block::extract(&src, &Fixture::catalog());
            assert!(
                errors
                    .0
                    .iter()
                    .any(|e| matches!(e, BowerError::RunCommandMisplaced { .. })),
                "{directive}: {errors}"
            );
        }
    }

    #[test]
    fn extract__line_keys_ride_on_a_tree_block() {
        let src = Fixture::book(
            "<!-- bower repo=\"failers\" file=\"a.rs\" branch=\"try/x\" pr=\"Try x\" -->\n```rust\nx\n```\n",
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        let b = &blocks[0];
        assert_eq!(b.branch.as_deref(), Some("try/x"));
        assert_eq!(b.pr.as_deref(), Some("Try x"));
        assert!(!b.pr_block);
        assert_eq!(b.op, Op::Create);
    }

    #[test]
    fn extract__pr_without_tree_keys_is_the_block_form() {
        let src = Fixture::book(
            "<!-- bower repo=\"failers\" branch=\"try/x\" pr=\"Try x\" -->\n```markdown\nWhy we tried.\n```\n",
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        let b = &blocks[0];
        assert!(b.pr_block);
        assert_eq!(b.op, Op::Prose);
        assert_eq!(b.content.lines, vec!["Why we tried.".to_string()]);
    }

    #[test]
    fn extract__pr_block_form_needs_its_fence() {
        let src = Fixture::book(
            "<!-- bower repo=\"failers\" branch=\"try/x\" pr=\"Try x\" -->\nprose instead\n",
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(blocks.is_empty(), "{blocks:?}");
        assert!(
            matches!(errors.0[0], BowerError::DirectiveWithoutBlock { .. }),
            "{errors}"
        );
    }

    #[test]
    fn extract__a_bad_branch_name_is_refused_where_it_is_written() {
        for key in ["branch", "merge"] {
            let src = Fixture::book(&format!(
                "<!-- bower repo=\"failers\" file=\"a.rs\" {key}=\"main\" -->\n```rust\nx\n```\n"
            ));
            let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
            assert!(blocks.is_empty(), "{key}");
            assert!(
                matches!(&errors.0[0], BowerError::InvalidBranchName { name, loc, .. } if name == "main" && loc.line == 1),
                "{key}: {errors}"
            );
        }
    }

    // ---- EPIC-24: one file written as several fences --------------------

    const THREE_PARTS: &str = "# Env\n\n<!-- bower repo=\"failers\" step=\"env\" file=\"examples/pkenv.rs\" part=\"use\" -->\n```rust\nuse std::env;\n```\n\nThen the function opens.\n\n<!-- bower part=\"open\" -->\n```rust,ignore\nfn main() {\n    let _ = env::args();\n```\n\nAnd closes.\n\n<!-- bower part=\"close\" -->\n```rust\n}\n```\n";

    /// Helpers for the part-group tests.
    struct Parts;

    impl Parts {
        fn errors_of(text: &str) -> Errors {
            Block::extract(&Fixture::book(text), &Fixture::catalog()).1
        }
    }

    #[test]
    fn extract__part_group_joins_into_one_block() {
        let (blocks, errors) = Block::extract(&Fixture::book(THREE_PARTS), &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        assert_eq!(blocks.len(), 1, "{blocks:?}");
        let b = &blocks[0];
        assert_eq!(b.loc.line, 3);
        assert_eq!(b.content.info, "rust");
        assert_eq!(
            b.content.lines,
            vec![
                "use std::env;",
                "fn main() {",
                "    let _ = env::args();",
                "}"
            ]
        );
        let names: Vec<&str> = b.parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["use", "open", "close"]);
        let lines: Vec<_> = b.parts.iter().map(|p| p.lines.clone()).collect();
        assert_eq!(lines, [0..1, 1..3, 3..4]);
        let at: Vec<usize> = b.parts.iter().map(|p| p.loc.line).collect();
        assert_eq!(at, [3, 10, 18]);
        assert_eq!(b.parts[1].info, "rust,ignore");
    }

    #[test]
    fn extract__continuation_inherits_head_keys() {
        let (blocks, errors) = Block::extract(&Fixture::book(THREE_PARTS), &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        let fences = blocks[0].fences();
        assert_eq!(fences.len(), 3);
        for f in &fences {
            assert_eq!(f.file.as_deref(), Some("examples/pkenv.rs"));
            assert_eq!(f.step.as_deref(), Some("env"));
            assert_eq!(f.op, Op::Create);
        }
        assert_eq!(fences[1].loc.line, 10);
        assert_eq!(fences[1].content.info, "rust,ignore");
        assert_eq!(
            fences[1].content.lines,
            vec!["fn main() {", "    let _ = env::args();"]
        );
        assert_eq!(blocks[0].end_loc().line, 18);
    }

    #[test]
    fn extract__a_single_part_is_an_ordinary_block() {
        let src = "<!-- bower repo=\"failers\" file=\"a.rs\" part=\"only\" -->\n```rust\nx\n```\n";
        let (blocks, errors) = Block::extract(&Fixture::book(src), &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        assert_eq!(blocks[0].content.lines, vec!["x"]);
        assert_eq!(blocks[0].fences().len(), 1);
    }

    #[test]
    fn extract__seq_advances_once_per_group() {
        let src = format!(
            "{THREE_PARTS}\n<!-- bower repo=\"failers\" file=\"b.rs\" -->\n```rust\ny\n```\n"
        );
        let (blocks, errors) = Block::extract(&Fixture::book(&src), &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        let seqs: Vec<usize> = blocks.iter().map(|b| b.seq_in_book).collect();
        assert_eq!(seqs, [0, 1]);
    }

    #[test]
    fn extract__group_ends_at_the_next_directive() {
        let src = "<!-- bower repo=\"failers\" file=\"a.rs\" part=\"one\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" file=\"b.rs\" -->\n```rust\ny\n```\n<!-- bower part=\"two\" -->\n```rust\nz\n```\n";
        let errors = Parts::errors_of(src);
        assert!(
            matches!(&errors.0[..], [BowerError::PartWithoutHead { loc, name }] if loc.line == 9 && name == "two"),
            "{errors}"
        );
    }

    #[test]
    fn extract__continuation_without_head_is_refused() {
        let errors = Parts::errors_of("<!-- bower part=\"two\" -->\n```rust\nz\n```\n");
        assert!(
            matches!(&errors.0[..], [BowerError::PartWithoutHead { loc, .. }] if loc.line == 1),
            "{errors}"
        );
    }

    #[test]
    fn extract__duplicate_part_name_is_refused() {
        let src = "<!-- bower repo=\"failers\" file=\"a.rs\" part=\"one\" -->\n```rust\nx\n```\n<!-- bower part=\"one\" -->\n```rust\ny\n```\n";
        let errors = Parts::errors_of(src);
        assert!(
            matches!(&errors.0[..], [BowerError::DuplicatePart { loc, name }] if loc.line == 5 && name == "one"),
            "{errors}"
        );
    }

    #[test]
    fn extract__continuation_with_tree_key_is_refused() {
        let src = "<!-- bower repo=\"failers\" file=\"a.rs\" part=\"one\" -->\n```rust\nx\n```\n<!-- bower part=\"two\" file=\"b.rs\" -->\n```rust\ny\n```\n";
        let errors = Parts::errors_of(src);
        assert!(
            matches!(&errors.0[..], [BowerError::PartForeignKey { loc, key }] if loc.line == 5 && key == "file"),
            "{errors}"
        );
    }

    #[test]
    fn extract__part_on_delete_is_refused() {
        for directive in [
            "<!-- bower repo=\"failers\" file=\"a.rs\" op=\"delete\" part=\"one\" -->",
            "<!-- bower repo=\"failers\" op=\"none\" part=\"one\" -->",
            "<!-- bower repo=\"failers\" output=\"check\" part=\"one\" -->\n```text\nx\n```",
            "<!-- bower repo=\"failers\" notebook=\"play\" part=\"one\" -->\n```python\nx\n```",
        ] {
            let src = format!(
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n{directive}\n"
            );
            let errors = Parts::errors_of(&src);
            assert!(
                matches!(&errors.0[..], [BowerError::PartForeignKey { loc, key }] if loc.line == 5 && key == "part"),
                "{directive}: {errors}"
            );
        }
    }

    #[test]
    fn extract__part_on_a_non_text_op_says_so() {
        let errors = Parts::errors_of(
            "<!-- bower repo=\"failers\" file=\"a.rs\" op=\"delete\" part=\"one\" -->\n",
        );
        let text = errors.to_string();
        assert!(
            text.contains("op create, replace, append, or region"),
            "{text}"
        );
        assert!(!text.contains("include"), "{text}");
    }

    #[test]
    fn extract__a_malformed_directive_closes_the_group() {
        // A broken directive is still a directive: the continuation after it
        // must not be judged against the head before it.
        let src = "<!-- bower repo=\"failers\" file=\"a.rs\" part=\"one\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" file=\"Cargo.toml\" part=\"deps\" fiel=\"x\" -->\n```toml\na = 1\n```\n<!-- bower part=\"one\" -->\n```toml\nb = 2\n```\n";
        let errors = Parts::errors_of(src);
        assert!(
            matches!(&errors.0[..], [BowerError::UnknownKey { key, .. }] if key == "fiel"),
            "{errors}"
        );
    }

    #[test]
    fn extract__part_with_include_is_refused() {
        let mut src = Fixture::book("<!-- bower include=\"blocks/rank.md\" part=\"one\" -->\n");
        src.library.insert(
            "blocks/rank.md".to_string(),
            "<!-- bower repo=\"failers\" file=\"src/rank.rs\" -->\n```rust\nx\n```\n".to_string(),
        );
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert!(blocks.is_empty(), "{blocks:?}");
        assert!(
            matches!(&errors.0[..], [BowerError::PartForeignKey { key, .. }] if key == "part"),
            "{errors}"
        );
    }

    #[test]
    fn extract__part_language_mismatch_is_refused() {
        let src = "<!-- bower repo=\"failers\" file=\"a.rs\" part=\"one\" -->\n```rust\nx\n```\n<!-- bower part=\"two\" -->\n```toml\ny\n```\n";
        let errors = Parts::errors_of(src);
        assert!(
            matches!(&errors.0[..], [BowerError::PartLanguageMismatch { loc, head, part }] if loc.line == 5 && head == "rust" && part == "toml"),
            "{errors}"
        );
    }

    #[test]
    fn extract__parts_do_not_cross_chapters() {
        let src = BookSource::from_chapters(vec![
            Chapter::new(
                "ch01.md",
                "<!-- bower repo=\"failers\" file=\"a.rs\" part=\"one\" -->\n```rust\nx\n```\n",
            ),
            Chapter::new("ch02.md", "<!-- bower part=\"two\" -->\n```rust\ny\n```\n"),
        ]);
        let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
        assert_eq!(blocks.len(), 1);
        assert!(
            matches!(&errors.0[..], [BowerError::PartWithoutHead { loc, .. }] if loc.chapter == "ch02.md"),
            "{errors}"
        );
    }

    #[test]
    fn extract__continuation_needs_its_fence() {
        let src = "<!-- bower repo=\"failers\" file=\"a.rs\" part=\"one\" -->\n```rust\nx\n```\n<!-- bower part=\"two\" -->\nprose\n";
        let errors = Parts::errors_of(src);
        assert!(
            matches!(&errors.0[..], [BowerError::DirectiveWithoutBlock { loc }] if loc.line == 5),
            "{errors}"
        );
    }

    #[test]
    fn extract__continuations_of_a_refused_head_add_no_noise() {
        // The head's own error is the one to fix; its parts are not orphans.
        let src = "<!-- bower repo=\"typo\" file=\"a.rs\" part=\"one\" -->\n```rust\nx\n```\n<!-- bower part=\"two\" -->\n```rust\ny\n```\n";
        let errors = Parts::errors_of(src);
        assert!(
            matches!(&errors.0[..], [BowerError::UnknownRepo { .. }]),
            "{errors}"
        );
    }

    #[test]
    fn extract__continuation_show_is_its_own() {
        let src = "<!-- bower repo=\"failers\" file=\"a.rs\" part=\"one\" show=\"a\" -->\n```rust\n// bower:show begin a\nx\n// bower:show end\n```\n<!-- bower part=\"two\" -->\n```rust\ny\n```\n";
        let (blocks, errors) = Block::extract(&Fixture::book(src), &Fixture::catalog());
        assert!(errors.is_empty(), "{errors}");
        let fences = blocks[0].fences();
        assert_eq!(fences[0].show.as_deref(), Some("a"));
        assert_eq!(fences[1].show, None);
    }

    #[test]
    fn extract__output_and_play_blocks_refuse_line_keys() {
        // They belong to a step, and the step's line is already decided.
        for (kind, extra) in [
            ("output=\"check\"", "branch=\"b\""),
            ("output=\"check\"", "pr=\"T\""),
            ("notebook=\"play\"", "merge=\"b\""),
        ] {
            let src = Fixture::book(&format!(
                "<!-- bower repo=\"failers\" {kind} {extra} -->\n```text\nx\n```\n"
            ));
            let (blocks, errors) = Block::extract(&src, &Fixture::catalog());
            assert!(blocks.is_empty(), "{kind} {extra}");
            assert!(
                errors.0.iter().any(|e| matches!(
                    e,
                    BowerError::OutputConflictingKeys { .. }
                        | BowerError::PlayCellConflictingKeys { .. }
                )),
                "{kind} {extra}: {errors}"
            );
        }
    }
}
