//! Rewriting a chapter for the rendered book (spec § 5.4).
//!
//! Three jobs: remove the `<!-- bower … -->` directives, apply the display
//! markers so a block prints only what it marks, and inject a `#step-<id>`
//! anchor so every commit trailer's `Book-Source` link lands on the right
//! paragraph.
//!
//! The marker grammar is the kernel's (`bower_core::prelude::show_marker`), not
//! a second copy. Fence syntax is `CommonMark`'s and is recognized locally.

use std::collections::{BTreeMap, BTreeSet};

use bower_core::prelude::{
    BlockDisplay, BookPlan, Capture, CapturedOutput, Directive, Exercise, ExerciseForm, Expect,
    Line, LineRange, PlannedStep, Recorded, ReplCell, RepoPlan, Reveal, ShowMark, StepId,
    TreeState,
};
use bower_core::verdict::Which;

use crate::config::{DEFAULT_CHECK, DEFAULT_VERIFY, LinkTemplates};
use crate::publish::Target;
use crate::repl::Repl;

/// An exercise where it renders: its repo, its step, itself, and its answer
/// step.
type ExerciseAt<'a> = (
    String,
    &'a PlannedStep,
    &'a Exercise,
    Option<&'a PlannedStep>,
);

impl Renders {
    /// Rewrite one chapter's markdown, putting each render this holds in place
    /// of its bare fence. Infallible: whatever a render says was checked before.
    #[must_use]
    #[allow(clippy::too_many_lines)] // one scan, one arm per directive kind; split, the cursor would be shared state
    pub fn chapter(
        &self,
        text: &str,
        chapter_path: &str,
        plan: &BookPlan,
        forge: &BTreeMap<String, LinkTemplates>,
        target: Target,
    ) -> String {
        let anchors = Self::anchors_by_line(plan, chapter_path, target);
        let merges = Self::merges_by_line(plan, chapter_path);
        let blocks = Self::blocks_by_line(plan, chapter_path);
        let exercises = Self::exercises_by_line(plan, chapter_path);
        let folds = Self::folds_by_line(plan, chapter_path);
        let hidden = Self::hidden_by_line(plan, chapter_path);
        let outputs = Self::outputs_by_line(plan, chapter_path);
        let mut repls = ReplAt::new(plan, chapter_path, forge, target);
        let lines: Vec<&str> = text.lines().collect();
        let mut out: Vec<String> = Vec::with_capacity(lines.len());
        let mut i = 0;

        while i < lines.len() {
            let line = lines[i];

            // A fence not opened by a directive is ordinary content — including a
            // fence whose body *shows* a directive, which a book about Bower is
            // full of. Copy it through untouched, unless it is a table.
            if Fence::fence_width(line).is_some() {
                i = self.push_bare_fence(&mut out, &lines, i, chapter_path);
                continue;
            }

            if !Directive::is_directive_line(line) {
                out.push((*line).to_string());
                self.push_after(&mut out, chapter_path, i + 1);
                i += 1;
                continue;
            }

            // An anchor for the step this directive opens, so `#step-<id>` in a
            // commit trailer resolves on the rendered page. Steps whose anchor is
            // some other block get none — one step, one anchor.
            // Fixed before `i` moves: every later lookup uses this, not arithmetic
            // on a cursor that has since advanced.
            let directive_line = i + 1;

            if self.push_generated(&mut out, plan, chapter_path, directive_line) {
                i += 1;
                continue;
            }

            Self::push_anchor(&mut out, anchors.get(&directive_line), lines.get(i + 1));
            i += 1; // the directive itself never reaches the page

            // A solution the book never reveals (EPIC-13): its anchor stays, so
            // its `Book-Url` resolves; its code, on every target, does not.
            if hidden.contains(&directive_line) {
                i = Self::skip_directive_fence(&lines, i);
                continue;
            }
            self.push_after(&mut out, chapter_path, directive_line);
            Self::push_merge_line(&mut out, merges.get(&directive_line), forge);

            // A REPL block (EPIC-25) or a block-form exercise replaces its fence.
            let entry = exercises.get(&directive_line);
            let repl = repls.push(&mut out, &lines, i, directive_line);
            if let Some(next) =
                repl.or_else(|| Self::push_block_box(&mut out, entry, forge, target, &lines, i))
            {
                i = next;
                continue;
            }

            // A fence may follow, after blank lines. `op="none"` and `op="delete"`
            // directives have none, and prose simply resumes.
            let mut j = i;
            while j < lines.len() && lines[j].trim().is_empty() {
                j += 1;
            }
            let Some(width) = Fence::fence_width(lines.get(j).copied().unwrap_or_default()) else {
                Self::push_key_box(&mut out, entry, forge, target);
                continue;
            };

            let fold = Self::fold_label(&folds, directive_line, target);
            Self::open_fold(&mut out, fold);
            let info = Fence::fence_info(lines[j]);

            // The header belongs right above the fence: a reader deciding whether
            // a block is worth reading wants the file and step before the code,
            // not after it.
            Self::push_header(
                &mut out,
                blocks.get(&directive_line),
                outputs.get(&directive_line),
                forge,
                j > i,
                WholeFile::popup_for(blocks.get(&directive_line), &info, target),
            );

            for line in lines.iter().take(j).skip(i) {
                out.push((*line).to_string());
            }
            out.push(lines[j].to_string());

            let mut k = j + 1;
            let mut body: Vec<String> = Vec::new();
            while k < lines.len() && Fence::fence_width(lines[k]).is_none_or(|w| w < width) {
                body.push(lines[k].to_string());
                k += 1;
            }
            // A recorded output opens with the commands that printed it.
            let mut body = StepText::output_session(outputs.get(&directive_line), forge, body);
            let block = blocks.get(&directive_line);
            // Region markers show only where the repo says so: by default the
            // page follows the repo's files, which drop them.
            if let Some(repo) = block.and_then(|(repo, _, _)| plan.repo(repo)) {
                body.retain(|l| !repo.strips_line(l));
            }
            // The link spec § 3.4 wants beside an elision: the whole file, not the
            // span. Built here because only `chapter` knows the block's step and
            // its repo's templates.
            let full_file = block.and_then(|(repo, step, display)| {
                let template = forge.get(repo)?.blob.as_deref()?;
                let file = display.file.as_deref()?;
                Some(StepText::full_file_url(template, &step.tag(), file))
            });
            out.extend(Fence::body_lines(
                &info,
                &body,
                block.map(|(_, _, d)| *d),
                target,
                full_file.as_deref(),
            ));
            if k < lines.len() {
                out.push(lines[k].to_string());
            }
            // Below the block, not above it: the reader who has just read the code
            // is the one who wants it in front of them locally.
            // A block written in parts gets one, after its last fence.
            if let Some((repo, step, display)) = block
                && display.part.is_none_or(|(k, n)| k == n)
                && let Some(line) = StepText::checkout_line(step, forge.get(repo))
            {
                out.push(String::new());
                out.push(line);
            }
            Self::close_fold(&mut out, fold);
            Self::push_key_box(&mut out, entry, forge, target);
            i = k + 1;
        }

        let mut rendered = out.join("\n");
        rendered.push('\n');
        rendered
    }

    /// The `#step-<id>` anchor for the step a directive opens, if it opens
    /// one, as [`Renders::anchors_by_line`] wrote it. `next` is the line after
    /// the directive.
    fn push_anchor(out: &mut Vec<String>, anchor: Option<&String>, next: Option<&&str>) {
        if let Some(anchor) = anchor {
            out.push(anchor.clone());
            // Only add a separator if the book has not already left one.
            if !next.is_some_and(|l| l.trim().is_empty()) {
                out.push(String::new());
            }
        }
    }

    /// What [`Renders::insert_after`] adds after `line`, a blank line on each
    /// side: beside a heading or a paragraph it would be read as part of it.
    fn push_after(&self, out: &mut Vec<String>, chapter_path: &str, line: usize) {
        if let Some(text) = self.after.get(&(chapter_path.to_string(), line)) {
            out.extend([String::new(), text.clone(), String::new()]);
        }
    }

    /// A generated block (EPIC-28's `home=`, EPIC-12's `index=`, and every later directive the
    /// renderer fills in): its render takes the place of the directive at
    /// `line`, and nothing after it is the directive's. A home block with no
    /// render shows nothing. Returns whether the directive was one.
    fn push_generated(
        &self,
        out: &mut Vec<String>,
        plan: &BookPlan,
        chapter_path: &str,
        line: usize,
    ) -> bool {
        if let Some(text) = self.get(chapter_path, line) {
            out.push(text.to_string());
            return true;
        }
        plan.homes
            .iter()
            .any(|h| h.loc.chapter == chapter_path && h.loc.line == line)
            || plan
                .indices
                .iter()
                .any(|p| p.loc.chapter == chapter_path && p.loc.line == line)
    }

    /// Copy the fence opening at `lines[i]` through untouched, or put this
    /// chapter's render for it in its place (a table, EPIC-21). Returns the
    /// index just past the fence's closer.
    fn push_bare_fence(
        &self,
        out: &mut Vec<String>,
        lines: &[&str],
        mut i: usize,
        chapter_path: &str,
    ) -> usize {
        let line = lines[i];
        let width = Fence::fence_width(line).unwrap_or(3);
        let render = self.get(chapter_path, i + 1);
        out.push(render.unwrap_or(line).to_string());
        i += 1;
        while i < lines.len() {
            let inner = lines[i];
            if render.is_none() {
                out.push(inner.to_string());
            }
            i += 1;
            if Fence::fence_width(inner).is_some_and(|w| w >= width) {
                break;
            }
        }
        i
    }
}

/// One chapter's REPL blocks (EPIC-25), each replaced whole: a control in
/// HTML, text on paper.
struct ReplAt<'a> {
    chapter: &'a str,
    forge: &'a BTreeMap<String, LinkTemplates>,
    target: Target,
    by_line: BTreeMap<usize, (String, &'a PlannedStep, &'a ReplCell)>,
    /// The control's script loads once per page, with its first control.
    script: bool,
}

impl<'a> ReplAt<'a> {
    fn new(
        plan: &'a BookPlan,
        chapter: &'a str,
        forge: &'a BTreeMap<String, LinkTemplates>,
        target: Target,
    ) -> Self {
        Self {
            chapter,
            forge,
            target,
            by_line: Repl::by_line(plan, chapter),
            script: false,
        }
    }

    /// If the directive on line `directive_line` is a REPL block, put its
    /// control in place of the fence after it (from `lines[i]`) and return
    /// the index just past that fence. `None` for any other directive.
    fn push(
        &mut self,
        out: &mut Vec<String>,
        lines: &[&str],
        i: usize,
        directive_line: usize,
    ) -> Option<usize> {
        let (repo, step, cell) = self.by_line.get(&directive_line)?;
        let mut j = i;
        while j < lines.len() && lines[j].trim().is_empty() {
            j += 1;
        }
        let Some(width) = Fence::fence_width(lines.get(j).copied().unwrap_or_default()) else {
            return Some(i);
        };
        let mut k = j + 1;
        while k < lines.len() && Fence::fence_width(lines[k]).is_none_or(|w| w < width) {
            k += 1;
        }
        out.push(String::new());
        out.extend(Repl::render(
            self.chapter,
            repo,
            step,
            cell,
            self.forge.get(repo.as_str()),
            self.target,
            !self.script,
        ));
        out.push(String::new());
        self.script = true;
        Some(k + 1)
    }
}

/// A fence no directive opens: ordinary content to the kernel, and what
/// [`Renders::chapter`] copies through untouched unless a [`Renders`] replaces it.
///
/// The one answer to "which fences are the book's own": `chapter` walks the
/// same way, so a table (EPIC-21) is found exactly where it is rendered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BareFence {
    /// The opening line, 1-based.
    pub line: usize,
    /// The opener's info string.
    pub info: String,
    /// The lines between the opener and the closer.
    pub body: Vec<String>,
}

impl BareFence {
    /// Every fence in `text` that no directive opens, in order.
    #[must_use]
    pub fn scan(text: &str) -> Vec<Self> {
        let lines: Vec<&str> = text.lines().collect();
        let mut out = Vec::new();
        let mut i = 0;
        while i < lines.len() {
            if let Some(width) = Fence::fence_width(lines[i]) {
                let opener = i;
                i += 1;
                let mut body = Vec::new();
                while i < lines.len() && Fence::fence_width(lines[i]).is_none_or(|w| w < width) {
                    body.push(lines[i].to_string());
                    i += 1;
                }
                out.push(Self {
                    line: opener + 1,
                    info: Fence::fence_info(lines[opener]),
                    body,
                });
                i += 1;
            } else if Directive::is_directive_line(lines[i]) {
                // The directive's fence, if one follows, is the directive's.
                i = Renders::skip_directive_fence(&lines, i + 1);
            } else {
                i += 1;
            }
        }
        out
    }
}

/// What [`Renders::chapter`] puts in place of a bare fence or a generated directive,
/// keyed by chapter and the line it opens on: a table (EPIC-21), a home block
/// (EPIC-28); and what it adds after a line it keeps: a recording's control
/// (EPIC-26). Empty for a book with none of them, so such a book renders
/// byte-identically.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Renders {
    replace: BTreeMap<(String, usize), String>,
    after: BTreeMap<(String, usize), String>,
}

impl Renders {
    /// Replace the bare fence opening at `line` of `chapter` with `text` — or,
    /// when `line` holds a directive, that directive (a generated block).
    pub fn insert(&mut self, chapter: &str, line: usize, text: String) {
        self.replace.insert((chapter.to_string(), line), text);
    }

    /// Print `text`, as a block of its own, after the heading at `line` of
    /// `chapter` — or, when `line` holds a step's directive, after the step's
    /// anchor.
    pub fn insert_after(&mut self, chapter: &str, line: usize, text: String) {
        self.after.insert((chapter.to_string(), line), text);
    }

    /// The replacement for the fence or directive at `line` of `chapter`, if
    /// any.
    #[must_use]
    pub fn get(&self, chapter: &str, line: usize) -> Option<&str> {
        self.replace
            .get(&(chapter.to_string(), line))
            .map(String::as_str)
    }

    /// Add every replacement `other` holds; where both have one for a line,
    /// `other`'s wins.
    pub fn extend(&mut self, other: Renders) {
        self.replace.extend(other.replace);
        self.after.extend(other.after);
    }

    /// Nothing to replace, and nothing to add.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.replace.is_empty() && self.after.is_empty()
    }
}

/// The whole file behind a block written in parts (EPIC-24), carried on the
/// page so a reader can see every part in place without leaving the book.
pub struct WholeFile;

impl WholeFile {
    /// The data a book's `theme/whole-file.js` turns into a popup: an empty,
    /// hidden span right after a part fence's header, holding the file as it
    /// stands after the step and the lines this fence shows.
    ///
    /// HTML only, and only for a fence of a part group whose lines resolved:
    /// an epub or a PDF has no script to open it, and an ordinary block is
    /// already the whole of what it writes. A book without the script shows
    /// nothing, because the span is `hidden` and empty.
    ///
    /// Everything rides in attributes, on one line: a raw-HTML element whose
    /// text held the code would let markdown read `*` and `_` in it, and a
    /// blank line in the file would end the HTML and spill the rest onto the
    /// page as prose.
    #[must_use]
    pub fn popup(
        display: &BlockDisplay,
        step: &PlannedStep,
        lang: &str,
        target: Target,
    ) -> Option<String> {
        if target != Target::Html || display.part.is_none() {
            return None;
        }
        let file = display.file.as_deref()?;
        let text = step.tree.text(file)?;
        let lines: Vec<String> = display
            .ranges
            .iter()
            .flatten()
            .map(|r| format!("{}-{}", r.start, r.end))
            .collect();
        if lines.is_empty() {
            return None;
        }
        Some(format!(
            "<span class=\"bower-whole-file\" hidden data-file=\"{}\" data-lang=\"{}\" data-lines=\"{}\" data-code=\"{}\"></span>",
            Self::attr(file),
            Self::attr(lang),
            lines.join(","),
            Self::attr(text),
        ))
    }

    /// [`Self::popup`] for a chapter's block lookup: the fence's language is
    /// the first word of its info string.
    fn popup_for(
        block: Option<&(String, &PlannedStep, &BlockDisplay)>,
        info: &str,
        target: Target,
    ) -> Option<String> {
        let (_, step, display) = block?;
        let lang = info.split([',', ' ']).next().unwrap_or_default();
        Self::popup(display, step, lang, target)
    }

    /// Escape text for a double-quoted HTML attribute, newlines included, so
    /// the whole element stays on one markdown line.
    fn attr(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            match c {
                '&' => out.push_str("&amp;"),
                '"' => out.push_str("&quot;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '\n' => out.push_str("&#10;"),
                '\r' => {}
                _ => out.push(c),
            }
        }
        out
    }
}

impl Renders {
    /// The line above a directive's fence: a code block's header, or a recorded
    /// output's caption. `separated` says whether the book already left a blank
    /// line between the directive and its fence.
    fn push_header(
        out: &mut Vec<String>,
        block: Option<&(String, &PlannedStep, &BlockDisplay)>,
        output: Option<&(String, &PlannedStep, &CapturedOutput)>,
        forge: &BTreeMap<String, LinkTemplates>,
        separated: bool,
        popup: Option<String>,
    ) {
        if let Some((repo, step, display)) = block {
            // A chapter may feed several repos, and each declares its own forge
            // templates. A repo with none gets a header with plain text where
            // the links would be, never someone else's URLs.
            let empty = LinkTemplates::default();
            let repo_links = forge.get(repo).unwrap_or(&empty);
            if let Some(mut line) = StepText::footer(step, display, repo, repo_links) {
                // Same line, so the popup's data sits in the header's paragraph,
                // right after the header it belongs to.
                if let Some(popup) = popup {
                    line.push_str(&popup);
                }
                out.push(line);
                out.push(String::new());
            }
        } else if let Some((repo, _, output)) = output {
            // A recorded output's commands go inside its fence; only the links
            // for its error codes need a caption, because markdown does not
            // render inside a fence.
            if let Some(caption) = StepText::error_caption(output, forge.get(repo)) {
                out.push(caption);
                // The blank lines between directive and fence are copied next; add
                // a separator only when the book left none.
                if !separated {
                    out.push(String::new());
                }
            }
        }
    }

    /// Print a key-form box below whatever the step's last block left on the
    /// page — a fence and its checkout line, or nothing at all for a prose step.
    fn push_key_box(
        out: &mut Vec<String>,
        entry: Option<&ExerciseAt<'_>>,
        forge: &BTreeMap<String, LinkTemplates>,
        target: Target,
    ) {
        if let Some((repo, step, x, answer)) = entry
            && x.form == ExerciseForm::Key
        {
            out.push(String::new());
            out.extend(StepText::exercise_box(
                step,
                x,
                *answer,
                forge.get(repo),
                target,
            ));
            out.push(String::new());
        }
    }

    /// A merge says so where it stands, code or none. A pure merge has no fence,
    /// and so no checkout line of its own either; this gives it one.
    fn push_merge_line(
        out: &mut Vec<String>,
        merge: Option<&(&RepoPlan, &PlannedStep)>,
        forge: &BTreeMap<String, LinkTemplates>,
    ) {
        let Some((repo, step)) = merge else { return };
        let Some(line) = StepText::merge_line(step, repo, forge.get(&repo.repo.0)) else {
            return;
        };
        out.push(line);
        if step.displays.is_empty()
            && let Some(cmd) = StepText::checkout_line(step, forge.get(&repo.repo.0))
        {
            out.push(String::new());
            out.push(cmd);
        }
        out.push(String::new());
    }

    /// A block-form exercise: its fence is the box's detail, not code. Print the
    /// box where the author put the directive and return where scanning resumes,
    /// past the fence that never renders. `None` for every other directive.
    fn push_block_box(
        out: &mut Vec<String>,
        entry: Option<&ExerciseAt<'_>>,
        forge: &BTreeMap<String, LinkTemplates>,
        target: Target,
        lines: &[&str],
        from: usize,
    ) -> Option<usize> {
        let (repo, step, x, answer) = entry?;
        if x.form != ExerciseForm::Block {
            return None;
        }
        out.extend(StepText::exercise_box(
            step,
            x,
            *answer,
            forge.get(repo),
            target,
        ));
        out.push(String::new());
        Some(Self::skip_directive_fence(lines, from))
    }

    /// An answer step's code folds shut in HTML; the reader opens it after
    /// trying. Print has no toggle anywhere, so it prints.
    fn fold_label(
        folds: &BTreeMap<usize, &'static str>,
        directive_line: usize,
        target: Target,
    ) -> Option<&'static str> {
        target
            .has_hidden_lines()
            .then(|| folds.get(&directive_line).copied())
            .flatten()
    }

    /// Open the fold above a block, when this block is an answer's.
    fn open_fold(out: &mut Vec<String>, label: Option<&str>) {
        if let Some(label) = label {
            out.push("<details class=\"step-answer\">".to_string());
            out.push(format!("<summary>{label}</summary>"));
            out.push(String::new());
        }
    }

    /// Close the fold below a block and its checkout line.
    fn close_fold(out: &mut Vec<String>, label: Option<&str>) {
        if label.is_some() {
            out.push(String::new());
            out.push("</details>".to_string());
        }
    }

    /// From just past a directive, the index just past the fence that follows it
    /// (blank lines between allowed). A directive with no fence yields `from`.
    fn skip_directive_fence(lines: &[&str], from: usize) -> usize {
        let mut j = from;
        while j < lines.len() && lines[j].trim().is_empty() {
            j += 1;
        }
        let Some(width) = lines.get(j).and_then(|l| Fence::fence_width(l)) else {
            return from;
        };
        let mut k = j + 1;
        while k < lines.len() && Fence::fence_width(lines[k]).is_none_or(|w| w < width) {
            k += 1;
        }
        (k + 1).min(lines.len())
    }

    /// Line number → the block that directive introduces, with its step and repo.
    ///
    /// Keyed by the *block's* location rather than the step's: a step may hold
    /// several blocks, and each gets its own footer naming its own file.
    fn blocks_by_line<'a>(
        plan: &'a BookPlan,
        chapter_path: &str,
    ) -> BTreeMap<usize, (String, &'a PlannedStep, &'a BlockDisplay)> {
        let mut out = BTreeMap::new();
        for repo in &plan.repos {
            for step in &repo.steps {
                for display in &step.displays {
                    if display.loc.chapter == chapter_path {
                        out.insert(display.loc.line, (repo.repo.0.clone(), step, display));
                    }
                }
            }
        }
        out
    }

    /// Line number → the output block that directive introduces, with its step
    /// and repo.
    fn outputs_by_line<'a>(
        plan: &'a BookPlan,
        chapter_path: &str,
    ) -> BTreeMap<usize, (String, &'a PlannedStep, &'a CapturedOutput)> {
        let mut out = BTreeMap::new();
        for repo in &plan.repos {
            for step in &repo.steps {
                for o in &step.outputs {
                    if o.loc.chapter == chapter_path {
                        out.insert(o.loc.line, (repo.repo.0.clone(), step, o));
                    }
                }
            }
        }
        out
    }

    /// Every merge step anchored in this chapter, by the line of its anchor.
    fn merges_by_line<'a>(
        plan: &'a BookPlan,
        chapter_path: &str,
    ) -> BTreeMap<usize, (&'a RepoPlan, &'a PlannedStep)> {
        let mut out = BTreeMap::new();
        for repo in &plan.repos {
            for step in &repo.steps {
                if step.merges.is_some() && step.anchor.chapter == chapter_path {
                    out.insert(step.anchor.line, (repo, step));
                }
            }
        }
        out
    }

    /// Line number → step id, for every step anchored in this chapter.
    ///
    /// Raw HTML for the site, byte for byte what every `Book-Url` trailer
    /// points at. Elsewhere a pandoc span (EPIC-12): pandoc's Typst writer
    /// drops raw HTML, and Typst refuses a link to a missing label, while a
    /// span becomes an epub `id` and a Typst label alike.
    fn anchors_by_line(
        plan: &BookPlan,
        chapter_path: &str,
        target: Target,
    ) -> BTreeMap<usize, String> {
        let mut out = BTreeMap::new();
        for repo in &plan.repos {
            for step in &repo.steps {
                if step.anchor.chapter == chapter_path {
                    let id = &step.id;
                    out.insert(
                        step.anchor.line,
                        match target {
                            Target::Html => format!("<a id=\"step-{id}\"></a>"),
                            Target::Epub | Target::Pdf => format!("[]{{#step-{id}}}"),
                        },
                    );
                }
            }
        }
        out
    }

    /// Line number → the exercise that renders there, with its repo, its step
    /// and its answer step. Keyed by [`Exercise::at`]: the block form's own
    /// directive, or the key form's last block.
    fn exercises_by_line<'a>(
        plan: &'a BookPlan,
        chapter_path: &str,
    ) -> BTreeMap<usize, ExerciseAt<'a>> {
        let mut out = BTreeMap::new();
        for repo in &plan.repos {
            for step in &repo.steps {
                if let Some(x) = &step.exercise
                    && x.at.chapter == chapter_path
                {
                    let answer = repo.steps.iter().find(|s| s.id == x.answer);
                    out.insert(x.at.line, (repo.repo.0.clone(), step, x, answer));
                }
            }
        }
        out
    }

    /// Every directive line of a step no page shows: the answer to an
    /// exercise with `reveal="never"` (EPIC-13). All its blocks (prose ones
    /// too), outputs and transcripts are consumed; its anchor stays.
    pub(crate) fn hidden_by_line(plan: &BookPlan, chapter_path: &str) -> BTreeSet<usize> {
        let mut out = BTreeSet::new();
        for repo in &plan.repos {
            for step in &repo.steps {
                let Some(x) = step.exercise.as_ref().filter(|x| x.reveal == Reveal::Never) else {
                    continue;
                };
                let Some(answer) = repo.steps.iter().find(|s| s.id == x.answer) else {
                    continue;
                };
                // `block_locs` as well as `displays`: a prose or delete block
                // bound to the answer prints no display, and would otherwise
                // be rendered like any other directive.
                let locs = answer
                    .block_locs
                    .iter()
                    .chain(answer.displays.iter().map(|d| &d.loc))
                    .chain(answer.outputs.iter().map(|o| &o.loc))
                    .chain(answer.repls.iter().map(|r| &r.loc))
                    .chain(std::iter::once(&answer.anchor));
                out.extend(locs.filter(|l| l.chapter == chapter_path).map(|l| l.line));
            }
        }
        out
    }

    /// Line number → the fold's label, for every block of a step that is some
    /// exercise's answer, unless the answer is never revealed.
    fn folds_by_line(plan: &BookPlan, chapter_path: &str) -> BTreeMap<usize, &'static str> {
        let mut out = BTreeMap::new();
        for repo in &plan.repos {
            for step in &repo.steps {
                let Some(x) = step.exercise.as_ref().filter(|x| x.reveal == Reveal::Fold) else {
                    continue;
                };
                let Some(answer) = repo.steps.iter().find(|s| s.id == x.answer) else {
                    continue;
                };
                for display in &answer.displays {
                    if display.loc.chapter == chapter_path {
                        out.insert(display.loc.line, StepText::answer_summary(step.expect));
                    }
                }
            }
        }
        out
    }
}

/// A fenced code block's text: its opening line, and the body lines a
/// target prints.
pub struct Fence;

impl Fence {
    /// The lines a block contributes to the page.
    ///
    /// With no display markers the block is returned untouched — the no-tax path
    /// of spec § 3.4, and the case most blocks are in.
    ///
    /// With markers, marked spans print verbatim and the rest is elided. *How* it
    /// is elided depends on the language, because mdBook's hidden-line toggle only
    /// exists for Rust: a `rust` fence gets `# `-prefixed lines the reader can
    /// expand in place, and every other language gets a single comment line saying
    /// how much was left out. Emitting `# ` into a Makefile would not hide
    /// anything; it would corrupt it.
    #[must_use]
    pub fn body_lines(
        info: &str,
        raw: &[String],
        display: Option<&BlockDisplay>,
        target: Target,
        full_file: Option<&str>,
    ) -> Vec<String> {
        if !raw.iter().any(|l| TreeState::show_marker(l).is_some()) {
            return raw.to_vec();
        }

        // Which spans actually render is the kernel's answer, not ours: a `show=`
        // key on the directive narrows a block to named spans
        // (`bower-core`'s `display::BlockDisplay::filter_by_show`). Re-deriving that from the
        // markers alone renders every marked span, so the page would show what the
        // footer does not link.
        let kept: Option<Vec<Option<String>>> =
            display.map(|d| d.spans.iter().map(|s| s.name.clone()).collect());

        // mdBook's hidden-line toggle is a Rust feature of one renderer. In an
        // epub there is no toggle at all, so a `# `-prefixed line would simply
        // vanish with nothing telling the reader it had been there.
        let rustish = target.has_hidden_lines() && info.split([',', ' ']).next() == Some("rust");
        let comment = Self::comment_token(info);

        let mut out = Vec::with_capacity(raw.len());
        let mut showing = false;
        let mut elided = 0_usize;

        let flush = |out: &mut Vec<String>, elided: &mut usize| {
            if *elided > 0 && !rustish {
                let plural = if *elided == 1 { "line" } else { "lines" };
                let link = full_file.map_or_else(String::new, |u| format!(" — full file: {u}"));
                out.push(format!("{comment} ... {elided} {plural} elided{link}"));
            }
            *elided = 0;
        };

        for line in raw {
            match TreeState::show_marker(line) {
                Some(ShowMark::Begin(name)) => {
                    flush(&mut out, &mut elided);
                    // A span the kernel dropped is elided like any unmarked code.
                    showing = kept.as_ref().is_none_or(|k| k.contains(&name));
                }
                Some(ShowMark::End) => {
                    showing = false;
                }
                None => {
                    if showing {
                        flush(&mut out, &mut elided);
                        out.push(line.clone());
                    } else if rustish {
                        out.push(Self::hide(line));
                    } else {
                        elided += 1;
                    }
                }
            }
        }
        flush(&mut out, &mut elided);
        out
    }

    /// mdBook's hidden-line form: `# ` before the content, indentation preserved.
    fn hide(line: &str) -> String {
        if line.trim().is_empty() {
            return "#".to_string();
        }
        let indent = line.len() - line.trim_start().len();
        format!("{}# {}", &line[..indent], &line[indent..])
    }

    /// The line-comment token for a fence's language. `#` is the default because
    /// it covers the shell, Make, YAML, and TOML blocks these books are full of.
    fn comment_token(info: &str) -> &'static str {
        match info.split([',', ' ']).next().unwrap_or_default() {
            "rust" | "c" | "cpp" | "go" | "java" | "js" | "ts" | "json5" => "//",
            "sql" | "lua" | "haskell" => "--",
            _ => "#",
        }
    }

    /// A fence opener's backtick count, if this line opens or closes one.
    fn fence_width(line: &str) -> Option<usize> {
        let ticks = line.trim_start().chars().take_while(|c| *c == '`').count();
        (ticks >= 3).then_some(ticks)
    }

    /// A fence opener's info string (`rust`, `makefile`, `yaml`, …).
    fn fence_info(line: &str) -> String {
        line.trim_start().trim_start_matches('`').trim().to_string()
    }
}

/// The words Bower writes around a step: footers, captions, the merge line,
/// the exercise box, and the links in them.
pub struct StepText;

impl StepText {
    /// The whole file at a step, for the comment that replaces an elided span.
    ///
    /// The `blob` template addresses a *line range*; a reader following an elision
    /// wants the file. Dropping the template's fragment is what turns one into the
    /// other, and is why this is a function rather than another `subst` call.
    fn full_file_url(template: &str, tag: &str, file: &str) -> String {
        let url = template.replace("{tag}", tag).replace("{path}", file);
        url.split('#').next().unwrap_or(&url).to_string()
    }

    /// The source-link header for one block, printed above its fence.
    ///
    /// Returns `None` when nothing in the block resolved to a line range — a
    /// `delete`, a prose step, or a block that is entirely elided. A header that
    /// names no code is furniture.
    #[must_use]
    pub fn footer(
        step: &PlannedStep,
        display: &BlockDisplay,
        repo: &str,
        links: &LinkTemplates,
    ) -> Option<String> {
        let ranges: Vec<&LineRange> = display.ranges.iter().flatten().collect();
        let first = ranges.first()?;
        let tag = step.tag();

        let file_label = format!("💾 `{}`", first.file);
        let mut parts = vec![match links.blob.as_deref() {
            Some(template) => {
                let url = Self::full_file_url(template, &tag, &first.file);
                format!("[{file_label}]({url} \"View full file\")")
            }
            None => file_label,
        }];

        // One link per shown span, because a block may show two slices of a file
        // and a reader following the link deserves the one they just read.
        for range in &ranges {
            let label = format!("L{}–L{}", range.start, range.end);
            parts.push(
                match Self::subst(links.blob.as_deref(), &tag, Some(range)) {
                    Some(url) => format!("[{label}]({url} \"View source\")"),
                    None => label,
                },
            );
        }

        // A continuation of a block written in parts (EPIC-24) names only its
        // file, its own range, and its place: the head above it already gave the
        // step, the diff, and the browse link.
        // Short only once an earlier fence of the group printed the full header:
        // a head that maps no line (region scaffolding alone) prints none.
        let lead_printed = |k: usize| {
            step.displays
                .iter()
                .position(|d| d.loc == display.loc)
                .is_some_and(|i| {
                    step.displays[i.saturating_sub(k - 1)..i]
                        .iter()
                        .any(|d| d.ranges.iter().flatten().next().is_some())
                })
        };
        if let Some((k, n)) = display.part
            && k > 1
            && lead_printed(k)
        {
            parts.push(format!("part {k} of {n}"));
            return Some(format!(
                "<span class=\"step-meta\"><sub>{}</sub></span>",
                parts.join(" · ")
            ));
        }

        parts.push(format!("step {:03} of {repo}", step.seq));

        // Only a branch step says where it is: a main step's footer is what it was
        // before branches existed (EPIC-09 Decision 13).
        if let Line::Branch(name) = &step.line {
            parts.push(format!("on {}", Self::branch_link(name, links)));
        }

        if let Some(url) = Self::subst(links.commit.as_deref(), &tag, None) {
            parts.push(format!("[diff]({url} \"View diff\")"));
        }
        if let Some(url) = Self::subst(links.tree.as_deref(), &tag, None) {
            parts.push(format!("[browse]({url} \"Browse repo\")"));
        }

        Some(format!(
            "<span class=\"step-meta\"><sub>{}</sub></span>",
            parts.join(" · ")
        ))
    }

    /// The command that puts a local clone at this step, printed below the block.
    ///
    /// Returns `None` when the repo declares no `checkout` template, which is what
    /// a repo with no `github` remote gets: a reader cannot check out a repository
    /// that was never pushed, and a command that fails is worse than no command.
    ///
    /// The `$>` prompt sits *outside* the code span so that copying the span yields
    /// a command that runs, not one that starts with a prompt.
    ///
    /// The `step-checkout` class is the whole of the tool's opinion about looks: a
    /// book's own theme decides the rest, exactly as `step-meta` already works.
    #[must_use]
    pub fn checkout_line(step: &PlannedStep, links: Option<&LinkTemplates>) -> Option<String> {
        let cmd = Self::subst(links?.checkout.as_deref(), &step.tag(), None)?;
        Some(format!("<span class=\"step-checkout\">$> `{cmd}`</span>"))
    }

    pub(crate) fn escape_link_text(name: &str) -> String {
        let mut out = String::with_capacity(name.len());
        for c in name.chars() {
            if matches!(c, '\\' | '[' | ']') {
                out.push('\\');
            }
            out.push(c);
        }
        out
    }

    fn encode_url_unsafe(name: &str) -> String {
        let mut out = String::with_capacity(name.len());
        for c in name.chars() {
            match c {
                '(' => out.push_str("%28"),
                ')' => out.push_str("%29"),
                '"' => out.push_str("%22"),
                '<' => out.push_str("%3C"),
                '>' => out.push_str("%3E"),
                '`' => out.push_str("%60"),
                '#' => out.push_str("%23"),
                '?' => out.push_str("%3F"),
                '%' => out.push_str("%25"),
                _ => out.push(c),
            }
        }
        out
    }

    /// A branch's name, linked to the branch when the repo has a `branch`
    /// template, and plain code text when it has none.
    fn branch_link(name: &str, links: &LinkTemplates) -> String {
        match links.branch.as_deref() {
            Some(t) => format!(
                "[{}]({} \"Browse branch\")",
                Self::escape_link_text(name),
                t.replace("{branch}", &Self::encode_url_unsafe(name))
            ),
            None => format!("`{name}`"),
        }
    }

    /// The line every merge step renders at its anchor (EPIC-09 Decision 18): the
    /// step, the branch it merges, and what that branch did since its fork. A pure
    /// `op="none"` merge has no code block, so no footer; without this line it
    /// would not appear on the page at all.
    ///
    /// The compare runs from main's head before the merge to the branch's head,
    /// with three dots, so it shows the branch's own work. It is left out without a
    /// template, and when main had no step of its own to compare from.
    #[must_use]
    pub fn merge_line(
        step: &PlannedStep,
        repo: &RepoPlan,
        links: Option<&LinkTemplates>,
    ) -> Option<String> {
        let merged = step.merges.as_deref()?;
        let empty = LinkTemplates::default();
        let links = links.unwrap_or(&empty);
        let tag_of = |seq: usize| {
            repo.steps
                .iter()
                .find(|s| s.seq == seq)
                .map(PlannedStep::tag)
        };

        let mut parts = vec![
            format!("step {:03} of {}", step.seq, repo.repo),
            format!("merges {}", Self::branch_link(merged, links)),
        ];
        if let (Some(template), [from, to]) = (links.compare.as_deref(), step.parents.as_slice())
            && let (Some(from), Some(to)) = (tag_of(*from), tag_of(*to))
        {
            let url = template.replace("{from}", &from).replace("{to}", &to);
            parts.push(format!("[compare]({url} \"Compare\")"));
        }
        Some(format!(
            "<span class=\"step-meta\"><sub>{}</sub></span>",
            parts.join(" · ")
        ))
    }

    /// The commands a reader types to see a recorded output for themselves: the
    /// checkout that puts a clone at this step, then the command that printed it.
    ///
    /// The checkout is left out when the repo declares no `checkout` template, as
    /// [`StepText::checkout_line`] leaves it out: a repo nobody can clone gets no command
    /// that would fail.
    #[must_use]
    pub fn output_commands(
        step: &PlannedStep,
        output: &CapturedOutput,
        links: Option<&LinkTemplates>,
    ) -> Vec<String> {
        let command = match output.capture {
            Capture::Check => links
                .and_then(|l| l.check.as_deref())
                .unwrap_or(DEFAULT_CHECK),
            Capture::Verify => links
                .and_then(|l| l.verify.as_deref())
                .unwrap_or(DEFAULT_VERIFY),
            // `plan` refuses an `output="run"` block without its command.
            Capture::Run => output.run.as_deref().unwrap_or_default(),
        };
        links
            .and_then(|l| Self::subst(l.checkout.as_deref(), &step.tag(), None))
            .into_iter()
            .chain(std::iter::once(command.to_string()))
            .collect()
    }

    /// The fence body of a recorded output as the page shows it: the commands,
    /// each after a `$>` prompt, then what they printed — a terminal session the
    /// reader can repeat. Only the page gains the commands; the chapter's fence
    /// and the recorded output stay exactly as `bower` compares them. A fence
    /// that is not a recorded output (`output` is `None`) comes back as it was.
    #[must_use]
    pub fn output_session(
        output: Option<&(String, &PlannedStep, &CapturedOutput)>,
        forge: &BTreeMap<String, LinkTemplates>,
        body: Vec<String>,
    ) -> Vec<String> {
        let Some((repo, step, output)) = output else {
            return body;
        };
        Self::output_commands(step, output, forge.get(repo))
            .into_iter()
            .map(|cmd| format!("$> {cmd}"))
            .chain(body)
            .collect()
    }

    /// The line above a recorded output that names rustc error codes: one link
    /// per code when the repo has an `error_code` template, plain text when it
    /// has none. `None` when the output names no code — its commands already sit
    /// inside the fence, where a link could not be followed.
    ///
    /// One string for every target, as `step-meta` is: the class is the tool's
    /// whole opinion about looks.
    #[must_use]
    pub fn error_caption(output: &CapturedOutput, links: Option<&LinkTemplates>) -> Option<String> {
        let codes: Vec<String> = Recorded::error_codes(&output.lines)
            .into_iter()
            .map(|code| match links.and_then(|l| l.error_code.as_deref()) {
                Some(template) => format!("[{code}]({})", template.replace("{code}", &code)),
                None => code,
            })
            .collect();
        (!codes.is_empty()).then(|| {
            format!(
                "<span class=\"step-output\">Explain: {}</span>",
                codes.join(" · ")
            )
        })
    }

    /// The caption above a REPL transcript (EPIC-25), which has no fence to carry
    /// its commands: the same commands as [`StepText::output_commands`], split by a markdown
    /// hard break (`\` at line end) so they stay one paragraph in every target.
    #[must_use]
    pub fn output_caption(
        step: &PlannedStep,
        output: &CapturedOutput,
        links: Option<&LinkTemplates>,
    ) -> String {
        let prompts: Vec<String> = Self::output_commands(step, output, links)
            .into_iter()
            .map(|cmd| format!("$> `{cmd}`"))
            .collect();
        format!(
            "<span class=\"step-output\">{}</span>",
            prompts.join("\\\n")
        )
    }

    /// The "your turn" box for a step's exercise (spec § 6.1), as markdown lines.
    ///
    /// One text for every target; only the wrapping differs. HTML gets a `<div>`
    /// with a class the book's theme styles — the tool's whole opinion about
    /// looks, as with `step-meta`. Epub and PDF have no stylesheet of ours, so
    /// they get a blockquote, which every renderer draws as an aside.
    ///
    /// The commands need a remote: a repo nobody can clone gets the task, the
    /// detail, and the closing line, and no command that would fail.
    #[must_use]
    pub fn exercise_box(
        step: &PlannedStep,
        exercise: &Exercise,
        answer: Option<&PlannedStep>,
        links: Option<&LinkTemplates>,
        target: Target,
    ) -> Vec<String> {
        let mut body: Vec<String> = vec![format!("**Your turn: {}**", exercise.task)];
        if !exercise.detail.is_empty() {
            body.push(String::new());
            body.extend(exercise.detail.iter().cloned());
        }
        if !exercise.tests.is_empty() {
            let names: Vec<String> = exercise.tests.iter().map(|t| format!("`{t}`")).collect();
            body.push(String::new());
            body.push(format!("The tests to turn green: {}.", names.join(", ")));
        }
        let hidden = exercise.reveal == Reveal::Never;

        if let Some(l) = links
            && let Some(clone) = l.clone.as_deref()
            && let Some(checkout) = Self::subst(l.checkout.as_deref(), &step.tag(), None)
        {
            body.push(String::new());
            body.push(match l.fork.as_deref() {
                Some(url) => format!("Fork [the repository]({url}), then:"),
                None => "Clone the repository, then:".to_string(),
            });
            body.push(String::new());
            body.push("```console".to_string());
            body.push(format!("{clone}   # or your fork"));
            body.push(checkout);
            if let Some(cmd) = Self::reader_command(step.expect, l) {
                body.push(cmd.to_string());
            }
            if hidden && let Some(a) = answer {
                body.push(format!(
                    "git diff {} {}   # one solution",
                    step.tag(),
                    a.tag()
                ));
            }
            body.push("```".to_string());
        }

        body.push(String::new());
        body.push(match answer {
            Some(a) if hidden => Self::hidden_line(a, links),
            Some(a) if exercise.named && a.seq != step.seq + 1 => {
                Self::distant_line(step.expect, a, target)
            }
            _ => Self::closing_line(step.expect, &exercise.answer, target),
        });
        Self::wrap_box(body, target)
    }

    /// The last line for a solution the book never prints: its tag, and a
    /// link to browse it where the repo has a `tree` template.
    fn hidden_line(answer: &PlannedStep, links: Option<&LinkTemplates>) -> String {
        let tag = answer.tag();
        match Self::subst(links.and_then(|l| l.tree.as_deref()), &tag, None) {
            Some(url) => format!("One solution is tagged `{tag}` · [browse]({url})"),
            None => format!("One solution is tagged `{tag}`."),
        }
    }

    /// The last line when the answer is not the next step (EPIC-13 Decision
    /// 11): it is named by its number, and linked where there is an anchor.
    fn distant_line(expect: Expect, answer: &PlannedStep, target: Target) -> String {
        let (lower, upper) = match target {
            Target::Html => (
                format!("[step {:03}](#step-{})", answer.seq, answer.id),
                format!("[Step {:03}](#step-{})", answer.seq, answer.id),
            ),
            Target::Epub | Target::Pdf => (
                format!("step {:03}", answer.seq),
                format!("Step {:03}", answer.seq),
            ),
        };
        match expect {
            Expect::CompileFail | Expect::TestFail => {
                format!("Green means you did it. The answer is {lower}.")
            }
            Expect::Pass | Expect::Skip => format!("Keep it green. {upper} shows one way."),
        }
    }

    /// Which of the repo's two commands a reader runs after this step: `check`
    /// after a `compile_fail`, `verify` after anything with tests to run, nothing
    /// after a step the verifier skips.
    /// The choice is the kernel's ([`Which::for_reader`]), so the box names
    /// the command `bower-follow check` runs (EPIC-14 Decision 4).
    fn reader_command(expect: Expect, links: &LinkTemplates) -> Option<&str> {
        match Which::for_reader(expect)? {
            Which::Check => links.check.as_deref(),
            Which::Verify => links.verify.as_deref(),
        }
    }

    /// The last line: what green means, and where the next step is. A broken
    /// step has an answer; a green one has one way among many. Only HTML has an
    /// anchor to link.
    fn closing_line(expect: Expect, answer: &StepId, target: Target) -> String {
        let (lower, upper) = match target {
            Target::Html => (
                format!("[the next step](#step-{answer})"),
                format!("[The next step](#step-{answer})"),
            ),
            Target::Epub | Target::Pdf => {
                ("the next step".to_string(), "The next step".to_string())
            }
        };
        match expect {
            Expect::CompileFail | Expect::TestFail => {
                format!("Green means you did it. The answer is {lower}.")
            }
            Expect::Pass => format!("Keep it green. {upper} shows one way."),
            Expect::Skip => format!("{upper} shows one way."),
        }
    }

    /// HTML: a `<div>` the theme styles, blank-line separated so the markdown
    /// inside still renders (`CommonMark` ends an HTML block at a blank line).
    /// Everything else: a blockquote.
    fn wrap_box(body: Vec<String>, target: Target) -> Vec<String> {
        match target {
            Target::Html => {
                let mut out = vec!["<div class=\"step-exercise\">".to_string(), String::new()];
                out.extend(body);
                out.push(String::new());
                out.push("</div>".to_string());
                out
            }
            Target::Epub | Target::Pdf => body
                .into_iter()
                .map(|l| {
                    if l.is_empty() {
                        ">".to_string()
                    } else {
                        format!("> {l}")
                    }
                })
                .collect(),
        }
    }

    /// The toggle's label over an answer step's blocks: a broken step has an
    /// answer, a green one has one way.
    fn answer_summary(expect: Expect) -> &'static str {
        match expect {
            Expect::CompileFail | Expect::TestFail => "Show the answer",
            Expect::Pass | Expect::Skip => "Show one way",
        }
    }

    /// Fill `{tag}`, `{path}`, `{start}`, `{end}` in a template.
    ///
    /// Literal replacement, not a template engine: four placeholders do not justify
    /// a dependency, and a template that can compute is one that can fail at render
    /// time. An absent template yields no link at all rather than a plausible
    /// broken one — the rule `Book-Url` already follows.
    pub(crate) fn subst(
        template: Option<&str>,
        tag: &str,
        range: Option<&LineRange>,
    ) -> Option<String> {
        let mut url = template?.replace("{tag}", tag);
        if let Some(r) = range {
            url = url
                .replace("{path}", &r.file)
                .replace("{start}", &r.start.to_string())
                .replace("{end}", &r.end.to_string());
        }
        Some(url)
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]
mod render_tests {
    use super::*;
    use bower_core::prelude::{BookPlan, BookSource, Chapter, RepoCatalog};

    struct Fx;

    impl Fx {
        fn no_links() -> BTreeMap<String, LinkTemplates> {
            BTreeMap::new()
        }

        fn github_links() -> BTreeMap<String, LinkTemplates> {
            let mut m = BTreeMap::new();
            m.insert(
                "r".to_string(),
                LinkTemplates {
                    blob: Some("https://x.invalid/blob/{tag}/{path}#L{start}-L{end}".to_string()),
                    tree: Some("https://x.invalid/tree/{tag}".to_string()),
                    commit: Some("https://x.invalid/commit/{tag}".to_string()),
                    checkout: Some("git checkout {tag}".to_string()),
                    ..LinkTemplates::default()
                },
            );
            m
        }

        fn lines(text: &str) -> Vec<String> {
            text.lines().map(str::to_string).collect()
        }

        fn tiny_plan(text: &str) -> BookPlan {
            let book = BookSource::from_chapters(vec![Chapter::new("src/ch01.md", text)]);
            BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"])).unwrap()
        }

        fn regions_plan(keep: bool) -> BookPlan {
            let mut p = Self::tiny_plan(REGIONS_CH);
            p.repos[0].show_region_markers = keep;
            p
        }

        fn exercise_links() -> BTreeMap<String, LinkTemplates> {
            let mut m = Self::github_links();
            let l = m.get_mut("r").unwrap();
            l.fork = Some("https://x.invalid/fork".to_string());
            l.clone = Some("git clone https://x.invalid/r.git".to_string());
            l.check = Some("cargo check".to_string());
            l.verify = Some("cargo test".to_string());
            m
        }

        fn render_strict(target: Target, links: &BTreeMap<String, LinkTemplates>) -> String {
            Renders::default().chapter(
                STRICT_CH,
                "src/ch01.md",
                &Self::tiny_plan(STRICT_CH),
                links,
                target,
            )
        }

        fn render_exercise(target: Target, links: &BTreeMap<String, LinkTemplates>) -> String {
            Renders::default().chapter(
                EXERCISE_CH,
                "src/ch01.md",
                &Self::tiny_plan(EXERCISE_CH),
                links,
                target,
            )
        }

        fn output_links() -> BTreeMap<String, LinkTemplates> {
            let mut m = Self::github_links();
            let l = m.get_mut("r").unwrap();
            l.check = Some("cargo check".to_string());
            l.error_code = Some("https://doc.rust-lang.org/error_codes/{code}.html".to_string());
            m
        }

        fn render_output(target: Target, links: &BTreeMap<String, LinkTemplates>) -> String {
            Renders::default().chapter(
                OUTPUT_CH,
                "src/ch01.md",
                &Self::tiny_plan(OUTPUT_CH),
                links,
                target,
            )
        }

        fn render_repl(target: Target) -> String {
            Renders::default().chapter(
                REPL_CH,
                "src/ch01.md",
                &Self::tiny_plan(REPL_CH),
                &Self::github_links(),
                target,
            )
        }

        fn branch_links() -> BTreeMap<String, LinkTemplates> {
            let mut m = Self::github_links();
            let r = m.get_mut("r").unwrap();
            r.compare = Some("https://x.invalid/compare/{from}...{to}".to_string());
            r.branch = Some("https://x.invalid/tree/{branch}".to_string());
            m
        }

        fn branch_ch(branch: &str) -> String {
            format!(
                "# Branches\n\n\
                 <!-- bower repo=\"r\" step=\"base\" file=\"src/lib.rs\" -->\n\
                 ```rust\npub fn base() {{}}\n```\n\n\
                 <!-- bower repo=\"r\" step=\"side\" branch=\"{branch}\" file=\"src/side.rs\" -->\n\
                 ```rust\npub fn side() {{}}\n```\n\n\
                 <!-- bower repo=\"r\" step=\"join\" merge=\"{branch}\" op=\"none\" msg=\"merge\" -->\n\n\
                 After the merge.\n"
            )
        }
    }

    #[test]
    fn render__unmarked_block_is_untouched() {
        let body = Fx::lines("fn main() {}\nlet x = 1;");
        assert_eq!(
            Fence::body_lines("rust", &body, None, Target::Html, None),
            body
        );
    }

    #[test]
    fn render__marked_rust_block_hides_the_rest() {
        let body = Fx::lines(
            "mod tests {\n    // bower:show\n    fn new() {}\n    // bower:show end\n    fn old() {}\n}",
        );
        assert_eq!(
            Fence::body_lines("rust", &body, None, Target::Html, None),
            vec![
                "# mod tests {",
                "    fn new() {}",
                "    # fn old() {}",
                "# }",
            ]
        );
    }

    #[test]
    fn render__marked_yaml_block_elides_with_a_comment() {
        // `# ` is not a hidden-line marker outside Rust, so eliding by
        // prefixing would corrupt the file rather than hide it.
        let body =
            Fx::lines("jobs:\n  # bower:show\n  - run: make ayce\n  # bower:show end\n  extra: 1");
        assert_eq!(
            Fence::body_lines("yaml", &body, None, Target::Html, None),
            vec![
                "# ... 1 line elided",
                "  - run: make ayce",
                "# ... 1 line elided"
            ]
        );
    }

    #[test]
    fn hide__preserves_indentation_and_blanks() {
        assert_eq!(Fence::hide("    x"), "    # x");
        assert_eq!(Fence::hide(""), "#");
    }

    #[test]
    fn output_caption__shows_a_run_outputs_own_command() {
        let text = concat!(
            "<!-- bower repo=\"r\" step=\"first\" file=\"src/lib.rs\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"r\" output=\"run\" run=\"cargo run -q --example card_gemini\" -->\n```text\nhi\n```\n",
        );
        let p = Fx::tiny_plan(text);
        let step = &p.repo("r").unwrap().steps[0];
        let caption = StepText::output_caption(step, &step.outputs[0], None);
        assert_eq!(
            caption,
            "<span class=\"step-output\">$> `cargo run -q --example card_gemini`</span>"
        );
    }

    #[test]
    fn render__run_output_fence_opens_with_its_commands() {
        let text = concat!(
            "<!-- bower repo=\"r\" step=\"first\" file=\"src/lib.rs\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"r\" output=\"run\" run=\"cargo run -q --example pkenv -- AS\" -->\n```text\nYour cards: AS\n```\n",
        );
        let out = Renders::default().chapter(
            text,
            "src/ch01.md",
            &Fx::tiny_plan(text),
            &Fx::github_links(),
            Target::Html,
        );
        assert!(
            out.contains(concat!(
                "```text\n",
                "$> git checkout step-001-first\n",
                "$> cargo run -q --example pkenv -- AS\n",
                "Your cards: AS\n",
                "```\n",
            )),
            "{out}"
        );
        assert!(
            !out.contains("step-output"),
            "no error codes, no caption: {out}"
        );
    }

    #[test]
    fn output_caption__leads_with_the_checkout_when_the_repo_has_one() {
        let text = concat!(
            "<!-- bower repo=\"r\" step=\"first\" file=\"src/lib.rs\" -->\n```rust\nx\n```\n",
            "<!-- bower repo=\"r\" output=\"run\" run=\"cargo run -q --example pkenv -- AS\" -->\n```text\nhi\n```\n",
        );
        let p = Fx::tiny_plan(text);
        let step = &p.repo("r").unwrap().steps[0];
        let links = Fx::github_links();
        let caption = StepText::output_caption(step, &step.outputs[0], links.get("r"));
        assert_eq!(
            caption,
            concat!(
                "<span class=\"step-output\">$> `git checkout step-001-first`\\\n",
                "$> `cargo run -q --example pkenv -- AS`</span>",
            )
        );
    }

    const CH: &str = concat!(
        "# One\n\n",
        "<!-- bower repo=\"r\" step=\"first\" file=\"src/lib.rs\" -->\n\n",
        "```rust\n",
        "// bower:show\n",
        "pub fn shown() {}\n",
        "// bower:show end\n",
        "fn hidden() {}\n",
        "```\n\n",
        "Prose after.\n",
    );

    const TABLE_CH: &str = "# A\n\nProse.\n```bowery\nmode: play\n```\nafter\n";

    #[test]
    fn render__a_bare_fence_with_a_render_is_replaced() {
        let mut renders = Renders::default();
        renders.insert("src/ch01.md", 4, "<table/>".to_string());
        let plan = Fx::tiny_plan(TABLE_CH);
        let out = renders.chapter(
            TABLE_CH,
            "src/ch01.md",
            &plan,
            &Fx::no_links(),
            Target::Html,
        );
        assert_eq!(out, "# A\n\nProse.\n<table/>\nafter\n");
    }

    const HOME_CH: &str = "# Home\n\n<!-- bower home=\"cover\" -->\n\nProse.\n\n<!-- bower home=\"media\" -->\n\n```rust\nfn shown() {}\n```\n";

    #[test]
    fn render__a_directive_with_a_render_is_replaced_by_it() {
        // The generated-block seam (EPIC-28, backlog S5): a render keyed by a
        // directive's line takes the directive's place, and consumes nothing
        // after it.
        let mut renders = Renders::default();
        renders.insert("src/ch01.md", 3, "<div>cover</div>".to_string());
        let plan = Fx::tiny_plan(HOME_CH);
        let out = renders.chapter(HOME_CH, "src/ch01.md", &plan, &Fx::no_links(), Target::Html);
        assert_eq!(
            out,
            "# Home\n\n<div>cover</div>\n\nProse.\n\n\n```rust\nfn shown() {}\n```\n"
        );
    }

    #[test]
    fn render__a_home_directive_without_a_render_leaves_the_fence_after_it_alone() {
        // No render is an empty block: the directive goes, and the fence after
        // it is ordinary content, not a block the directive owns.
        let plan = Fx::tiny_plan(HOME_CH);
        let out = Renders::default().chapter(
            HOME_CH,
            "src/ch01.md",
            &plan,
            &Fx::no_links(),
            Target::Html,
        );
        assert_eq!(out, "# Home\n\n\nProse.\n\n\n```rust\nfn shown() {}\n```\n");
    }

    #[test]
    fn render__a_render_for_another_chapter_changes_nothing() {
        let mut renders = Renders::default();
        renders.insert("src/ch02.md", 4, "<table/>".to_string());
        let plan = Fx::tiny_plan(TABLE_CH);
        let out = renders.chapter(
            TABLE_CH,
            "src/ch01.md",
            &plan,
            &Fx::no_links(),
            Target::Html,
        );
        assert_eq!(out, TABLE_CH);
    }

    #[test]
    fn render__bowery_without_feature_is_byte_identical() {
        // EPIC-21 2c: without `tables` there are no renders, and a ```bowery
        // fence is the code block it always was.
        let plan = Fx::tiny_plan(TABLE_CH);
        for target in [Target::Html, Target::Epub, Target::Pdf] {
            let out =
                Renders::default().chapter(TABLE_CH, "src/ch01.md", &plan, &Fx::no_links(), target);
            assert_eq!(out, TABLE_CH, "{target}");
        }
    }

    #[test]
    fn render__directive_comments_do_not_survive() {
        let out = Renders::default().chapter(
            CH,
            "src/ch01.md",
            &Fx::tiny_plan(CH),
            &Fx::no_links(),
            Target::Html,
        );
        assert!(!out.contains("<!-- bower"), "{out}");
    }

    #[test]
    fn render__anchor_precedes_the_block() {
        let out = Renders::default().chapter(
            CH,
            "src/ch01.md",
            &Fx::tiny_plan(CH),
            &Fx::no_links(),
            Target::Html,
        );
        let anchor = out
            .find("<a id=\"step-first\"></a>")
            .expect("anchor missing");
        let fence = out.find("```rust").expect("fence missing");
        assert!(anchor < fence, "{out}");
    }

    #[test]
    fn render__html_anchor_is_unchanged() {
        let out = Renders::default().chapter(
            CH,
            "src/ch01.md",
            &Fx::tiny_plan(CH),
            &Fx::no_links(),
            Target::Html,
        );
        assert!(out.contains("<a id=\"step-first\"></a>\n"), "{out}");
        assert!(!out.contains("{#step-"), "{out}");
    }

    #[test]
    fn render__anchors_are_pandoc_spans_outside_html() {
        // pandoc's Typst writer drops raw HTML, and Typst refuses a link to a
        // label that is not there; a span becomes an epub `id` and a label.
        for target in [Target::Epub, Target::Pdf] {
            let out = Renders::default().chapter(
                CH,
                "src/ch01.md",
                &Fx::tiny_plan(CH),
                &Fx::no_links(),
                target,
            );
            assert!(out.contains("[]{#step-first}\n"), "{target:?}: {out}");
            assert!(!out.contains("<a id="), "{target:?}: {out}");
        }
    }

    #[test]
    fn render__applies_display_markers_and_keeps_prose() {
        let out = Renders::default().chapter(
            CH,
            "src/ch01.md",
            &Fx::tiny_plan(CH),
            &Fx::no_links(),
            Target::Html,
        );
        assert!(out.contains("pub fn shown() {}"), "{out}");
        assert!(out.contains("# fn hidden() {}"), "{out}");
        assert!(!out.contains("bower:show"), "{out}");
        assert!(out.contains("Prose after."), "{out}");
    }

    const SHOW_KEY_CH: &str = concat!(
        "# One\n\n",
        "<!-- bower repo=\"r\" step=\"first\" file=\"src/lib.rs\" show=\"second\" -->\n\n",
        "```rust\n",
        "// bower:show begin first\n",
        "pub fn one() {}\n",
        "// bower:show end\n",
        "// bower:show begin second\n",
        "pub fn two() {}\n",
        "// bower:show end\n",
        "```\n",
    );

    #[test]
    fn target__html_keeps_the_rust_toggle() {
        let body =
            Fx::lines("mod tests {\n    // bower:show\n    fn new() {}\n    // bower:show end\n}");
        let out = Fence::body_lines("rust", &body, None, Target::Html, None);
        assert!(
            out.iter()
                .any(|l| l.trim_start().starts_with("# mod tests")),
            "html must keep mdBook's hidden lines: {out:?}"
        );
        assert!(!out.iter().any(|l| l.contains("elided")), "{out:?}");
    }

    #[test]
    fn target__epub_elides_rust_too() {
        // An epub has no toggle anywhere, so hidden lines would simply vanish
        // with nothing telling the reader they existed.
        let body =
            Fx::lines("mod tests {\n    // bower:show\n    fn new() {}\n    // bower:show end\n}");
        let out = Fence::body_lines("rust", &body, None, Target::Epub, None);
        assert!(
            out.iter().any(|l| l.contains("1 line elided")),
            "epub must say what it left out: {out:?}"
        );
        assert!(
            !out.iter()
                .any(|l| l.trim_start().starts_with("# mod tests")),
            "an epub hidden line is just a comment nobody can expand: {out:?}"
        );
    }

    #[test]
    fn elision__names_the_full_file_when_a_template_exists() {
        // Spec § 3.4 asks for the link; there was no target that needed one.
        let body = Fx::lines("a\n// bower:show\nb\n// bower:show end");
        let out = Fence::body_lines(
            "rust",
            &body,
            None,
            Target::Epub,
            Some("https://x.invalid/blob/step-001-a/src/lib.rs"),
        );
        assert!(
            out.iter()
                .any(|l| l.contains("full file: https://x.invalid/blob/step-001-a/src/lib.rs")),
            "{out:?}"
        );
    }

    #[test]
    fn elision__is_ascii_so_every_font_can_render_it() {
        // The elision lands inside a code block, where the font is a monospace
        // one the renderer picked. `⋯` (U+22EF) is absent from Latin Modern
        // Mono, so xelatex dropped it silently and the PDF read
        // `# 9 lines elided` with no ellipsis at all. ASCII is what a code
        // comment should be anyway.
        let body = Fx::lines("a\n// bower:show\nb\n// bower:show end");
        let out = Fence::body_lines("rust", &body, None, Target::Epub, None);
        let elision = out.iter().find(|l| l.contains("elided")).unwrap();
        assert!(
            elision.is_ascii(),
            "a glyph a mono font may lack: {elision:?}"
        );
    }

    #[test]
    fn elision__omits_the_link_without_one() {
        // The rule `Book-Url` and `footer` already follow: no link beats a
        // plausible broken one.
        let body = Fx::lines("a\n// bower:show\nb\n// bower:show end");
        let out = Fence::body_lines("rust", &body, None, Target::Epub, None);
        assert!(out.iter().any(|l| l.contains("elided")), "{out:?}");
        assert!(!out.iter().any(|l| l.contains("full file")), "{out:?}");
    }

    #[test]
    fn render__honours_the_show_key() {
        // The kernel filters spans by `show=` (`display::BlockDisplay::filter_by_show`).
        // Walking the raw markers instead renders every marked span, so the
        // page shows two and the footer links one.
        let plan = Fx::tiny_plan(SHOW_KEY_CH);
        let out = Renders::default().chapter(
            SHOW_KEY_CH,
            "src/ch01.md",
            &plan,
            &Fx::no_links(),
            Target::Html,
        );
        assert!(
            out.contains("pub fn two() {}"),
            "the named span must show: {out}"
        );
        assert!(
            out.contains("# pub fn one() {}"),
            "the span `show=` did not name must be hidden: {out}"
        );
    }

    #[test]
    fn render__a_directive_shown_inside_a_fence_survives() {
        // A book about Bower quotes directives. Stripping one out of an
        // example fence would erase the very thing the page is teaching.
        let text = concat!(
            "# Showing a directive\n\n",
            "````markdown\n",
            "<!-- bower repo=\"r\" file=\"src/lib.rs\" -->\n",
            "````\n",
        );
        let out = Renders::default().chapter(
            text,
            "src/ch01.md",
            &Fx::tiny_plan(CH),
            &Fx::no_links(),
            Target::Html,
        );
        assert!(out.contains("<!-- bower repo="), "{out}");
    }

    #[test]
    fn render__a_chapter_with_no_directives_is_unchanged() {
        let text = "# Plain\n\nJust prose.\n";
        assert_eq!(
            Renders::default().chapter(
                text,
                "src/ch01.md",
                &Fx::tiny_plan(CH),
                &Fx::no_links(),
                Target::Html
            ),
            text
        );
    }

    #[test]
    fn footer__names_the_file_and_line_range() {
        let out = Renders::default().chapter(
            CH,
            "src/ch01.md",
            &Fx::tiny_plan(CH),
            &Fx::github_links(),
            Target::Html,
        );
        assert!(
            out.contains(
                "<span class=\"step-meta\"><sub>[💾 `src/lib.rs`](https://x.invalid/blob/step-001-first/src/lib.rs \"View full file\")"
            ),
            "{out}"
        );
        assert!(out.contains("step 001 of r"), "{out}");
        assert!(
            out.contains(
                "[L1–L1](https://x.invalid/blob/step-001-first/src/lib.rs#L1-L1 \"View source\")"
            ),
            "{out}"
        );
        assert!(
            out.contains("[diff](https://x.invalid/commit/step-001-first \"View diff\")"),
            "{out}"
        );
        assert!(
            out.contains("[browse](https://x.invalid/tree/step-001-first \"Browse repo\")"),
            "{out}"
        );
    }

    /// `src/lib.rs` written as three fences (EPIC-24).
    const PARTS_CH: &str = concat!(
        "# Parts\n\n",
        "<!-- bower repo=\"r\" step=\"first\" file=\"src/lib.rs\" part=\"one\" -->\n",
        "```rust\nfn a() {\n}\n```\n\n",
        "Between one and two.\n\n",
        "<!-- bower part=\"two\" -->\n",
        "```rust\nfn b() {\n```\n\n",
        "Between two and three.\n\n",
        "<!-- bower part=\"three\" -->\n",
        "```rust\n}\n```\n",
    );

    #[test]
    fn render__each_part_fence_gets_its_own_range() {
        let out = Renders::default().chapter(
            PARTS_CH,
            "src/ch01.md",
            &Fx::tiny_plan(PARTS_CH),
            &Fx::no_links(),
            Target::Html,
        );
        let headers: Vec<&str> = out.lines().filter(|l| l.contains("step-meta")).collect();
        assert_eq!(headers.len(), 3, "{out}");
        assert!(headers[0].contains("L1–L2"), "{out}");
        assert!(headers[1].contains("L3–L3"), "{out}");
        assert!(headers[2].contains("L4–L4"), "{out}");
        assert!(out.contains("Between one and two."), "{out}");
        assert!(!out.contains("bower part"), "{out}");
    }

    #[test]
    fn whole_file__each_part_header_carries_the_file_and_its_own_lines() {
        let out = Renders::default().chapter(
            PARTS_CH,
            "src/ch01.md",
            &Fx::tiny_plan(PARTS_CH),
            &Fx::no_links(),
            Target::Html,
        );
        let headers: Vec<&str> = out.lines().filter(|l| l.contains("step-meta")).collect();
        let code = "data-code=\"fn a() {&#10;}&#10;fn b() {&#10;}&#10;\"";
        for (header, lines) in headers.iter().zip(["1-2", "3-3", "4-4"]) {
            assert!(
                header.contains(&format!("data-lines=\"{lines}\"")),
                "{header}"
            );
            assert!(header.contains(code), "{header}");
            assert!(header.contains("data-lang=\"rust\""), "{header}");
            assert!(header.contains("data-file=\"src/lib.rs\""), "{header}");
        }
        assert_eq!(headers.len(), 3, "{out}");
    }

    /// A file whose regions are empty when it is created.
    const REGIONS_CH: &str = concat!(
        "<!-- bower repo=\"r\" step=\"first\" file=\"Cargo.toml\" -->\n",
        "```toml\n[dependencies]\n# bower:begin deps\n# bower:end deps\n\n[lints]\n```\n",
    );

    #[test]
    fn render__region_markers_are_dropped_unless_the_repo_shows_them() {
        let out = Renders::default().chapter(
            REGIONS_CH,
            "src/ch01.md",
            &Fx::regions_plan(false),
            &Fx::no_links(),
            Target::Html,
        );
        assert!(!out.contains("bower:begin"), "{out}");
        assert!(!out.contains("bower:end"), "{out}");
        assert!(out.contains("[dependencies]\n\n[lints]"), "{out}");
    }

    #[test]
    fn render__region_markers_stay_when_the_repo_shows_them() {
        let out = Renders::default().chapter(
            REGIONS_CH,
            "src/ch01.md",
            &Fx::regions_plan(true),
            &Fx::no_links(),
            Target::Html,
        );
        assert!(
            out.contains("# bower:begin deps\n# bower:end deps"),
            "{out}"
        );
    }

    #[test]
    fn render__a_bare_fence_keeps_its_region_markers() {
        // A fence with no directive is prose about bower, not a block.
        let ch = "```toml\n# bower:begin deps\n# bower:end deps\n```\n";
        let out = Renders::default().chapter(
            ch,
            "src/ch01.md",
            &Fx::regions_plan(false),
            &Fx::no_links(),
            Target::Html,
        );
        assert!(out.contains("# bower:begin deps"), "{out}");
    }

    #[test]
    fn whole_file__absent_from_an_ordinary_block() {
        let ch =
            "<!-- bower repo=\"r\" step=\"first\" file=\"a.rs\" -->\n```rust\nfn a() {}\n```\n";
        let out = Renders::default().chapter(
            ch,
            "src/ch01.md",
            &Fx::tiny_plan(ch),
            &Fx::no_links(),
            Target::Html,
        );
        assert!(out.contains("step-meta"), "{out}");
        assert!(!out.contains("bower-whole-file"), "{out}");
    }

    #[test]
    fn whole_file__absent_outside_html() {
        let out = Renders::default().chapter(
            PARTS_CH,
            "src/ch01.md",
            &Fx::tiny_plan(PARTS_CH),
            &Fx::no_links(),
            Target::Epub,
        );
        assert!(!out.contains("bower-whole-file"), "{out}");
    }

    #[test]
    fn whole_file__attr_keeps_the_element_on_one_line() {
        assert_eq!(
            WholeFile::attr("a \"b\" <c> & d\r\n\ne"),
            "a &quot;b&quot; &lt;c&gt; &amp; d&#10;&#10;e"
        );
    }

    #[test]
    fn footer__continuation_names_file_range_and_place() {
        let out = Renders::default().chapter(
            PARTS_CH,
            "src/ch01.md",
            &Fx::tiny_plan(PARTS_CH),
            &Fx::github_links(),
            Target::Html,
        );
        // The header alone, without the whole-file popup data after it.
        let headers: Vec<&str> = out
            .lines()
            .filter(|l| l.contains("step-meta"))
            .filter_map(|l| l.split("<span class=\"bower-whole-file\"").next())
            .collect();
        assert_eq!(
            headers[1],
            "<span class=\"step-meta\"><sub>[💾 `src/lib.rs`](https://x.invalid/blob/step-001-first/src/lib.rs \"View full file\") · [L3–L3](https://x.invalid/blob/step-001-first/src/lib.rs#L3-L3 \"View source\") · part 2 of 3</sub></span>"
        );
        assert!(headers[2].ends_with("· part 3 of 3</sub></span>"), "{out}");
    }

    #[test]
    fn footer__head_of_a_part_group_is_unchanged() {
        let out = Renders::default().chapter(
            PARTS_CH,
            "src/ch01.md",
            &Fx::tiny_plan(PARTS_CH),
            &Fx::github_links(),
            Target::Html,
        );
        let head = out.lines().find(|l| l.contains("step-meta")).unwrap();
        assert!(head.contains("step 001 of r"), "{head}");
        assert!(head.contains("[diff]("), "{head}");
        assert!(head.contains("[browse]("), "{head}");
        assert!(!head.contains("part 1"), "{head}");
    }

    #[test]
    fn footer__first_part_with_a_range_gets_the_full_header() {
        // A head holding only region scaffolding maps to nothing once the
        // markers are stripped; the step, diff and browse links must not
        // vanish with it.
        let text = concat!(
            "<!-- bower repo=\"r\" step=\"first\" file=\"src/lib.rs\" part=\"one\" -->\n",
            "```rust\n// bower:begin x\n// bower:end x\n```\n\n",
            "<!-- bower part=\"two\" -->\n",
            "```rust\nfn a() {}\n```\n",
        );
        let out = Renders::default().chapter(
            text,
            "src/ch01.md",
            &Fx::tiny_plan(text),
            &Fx::github_links(),
            Target::Html,
        );
        let headers: Vec<&str> = out.lines().filter(|l| l.contains("step-meta")).collect();
        assert_eq!(headers.len(), 1, "{out}");
        assert!(headers[0].contains("step 001 of r"), "{out}");
        assert!(headers[0].contains("[diff]("), "{out}");
    }

    #[test]
    fn checkout__follows_only_the_last_part() {
        // One block, one checkout line: after the reader has seen all of it.
        let out = Renders::default().chapter(
            PARTS_CH,
            "src/ch01.md",
            &Fx::tiny_plan(PARTS_CH),
            &Fx::github_links(),
            Target::Html,
        );
        assert_eq!(out.matches("git checkout").count(), 1, "{out}");
        let checkout = out.find("git checkout").unwrap();
        let last_part = out.find("Between two and three.").unwrap();
        assert!(checkout > last_part, "{out}");
    }

    #[test]
    fn footer__omits_links_without_templates() {
        // A plausible-looking broken link is worse than plain text.
        let out = Renders::default().chapter(
            CH,
            "src/ch01.md",
            &Fx::tiny_plan(CH),
            &Fx::no_links(),
            Target::Html,
        );
        assert!(
            out.contains("<span class=\"step-meta\"><sub>💾 `src/lib.rs`"),
            "{out}"
        );
        assert!(out.contains("L1–L1"), "{out}");
        assert!(!out.contains("]("), "no links may be invented: {out}");
        assert!(!out.contains("diff"), "{out}");
    }

    #[test]
    fn footer__comes_before_the_opening_fence() {
        let out = Renders::default().chapter(
            CH,
            "src/ch01.md",
            &Fx::tiny_plan(CH),
            &Fx::github_links(),
            Target::Html,
        );
        let fence_start = out.find("```").expect("opening fence");
        let header = out.find("<sub>").expect("header");
        assert!(
            header < fence_start,
            "a header inside the fence is code: {out}"
        );
    }

    #[test]
    fn checkout__comes_after_the_closing_fence() {
        // A reader who has just read the code is the one who wants it locally.
        let out = Renders::default().chapter(
            CH,
            "src/ch01.md",
            &Fx::tiny_plan(CH),
            &Fx::github_links(),
            Target::Html,
        );
        let cmd = out
            .find("$> `git checkout step-001-first`")
            .unwrap_or_else(|| panic!("no checkout line: {out}"));
        let closing_fence = out.rfind("```").expect("closing fence");
        assert!(
            cmd > closing_fence,
            "the command must follow the block: {out}"
        );
    }

    #[test]
    fn checkout__carries_a_class_a_book_can_style() {
        // The tool names the line; the book's theme decides how it looks.
        let out = Renders::default().chapter(
            CH,
            "src/ch01.md",
            &Fx::tiny_plan(CH),
            &Fx::github_links(),
            Target::Html,
        );
        assert!(
            out.contains("<span class=\"step-checkout\">$> `git checkout step-001-first`</span>"),
            "{out}"
        );
    }

    #[test]
    fn checkout__prompt_sits_outside_the_command() {
        // `$>` inside the span would be copied along with the command.
        let out = Renders::default().chapter(
            CH,
            "src/ch01.md",
            &Fx::tiny_plan(CH),
            &Fx::github_links(),
            Target::Html,
        );
        assert!(
            !out.contains("`$>"),
            "the prompt must not be copyable: {out}"
        );
    }

    #[test]
    fn checkout__omitted_without_a_template() {
        // A book with no remote has no repository a reader can check out.
        let out = Renders::default().chapter(
            CH,
            "src/ch01.md",
            &Fx::tiny_plan(CH),
            &Fx::no_links(),
            Target::Html,
        );
        assert!(!out.contains("git checkout"), "{out}");
    }

    const PROSE_CH: &str = concat!(
        "# One\n\n",
        "<!-- bower repo=\"r\" step=\"note\" op=\"none\" -->\n\n",
        "Just narrative, no code.\n",
    );

    #[test]
    fn footer__absent_when_a_block_has_no_range() {
        // A prose step names no file. A footer here would be furniture.
        let plan = {
            let book = bower_core::prelude::BookSource::from_chapters(vec![Chapter::new(
                "src/ch01.md",
                PROSE_CH,
            )]);
            BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"])).unwrap()
        };
        let out = Renders::default().chapter(
            PROSE_CH,
            "src/ch01.md",
            &plan,
            &Fx::github_links(),
            Target::Html,
        );
        assert!(!out.contains("<sub>"), "{out}");
        assert!(out.contains("<a id=\"step-note\"></a>"), "{out}");
        assert!(out.contains("Just narrative"), "{out}");
        // No fence, so no code to check out either.
        assert!(!out.contains("git checkout"), "{out}");
    }

    const EXERCISE_CH: &str = concat!(
        "# One\n\n",
        "<!-- bower repo=\"r\" step=\"broken\" file=\"src/lib.rs\" expect=\"compile_fail\" exercise=\"Make this compile\" -->\n\n",
        "```rust\n",
        "fn x() -> u32 { \"42\" }\n",
        "```\n\n",
        "Between.\n\n",
        "<!-- bower repo=\"r\" step=\"fixed\" file=\"src/lib.rs\" op=\"replace\" -->\n\n",
        "```rust\n",
        "fn x() -> u32 { 42 }\n",
        "```\n\n",
        "<!-- bower repo=\"r\" exercise=\"Do it without a literal\" -->\n",
        "```markdown\n",
        "Parse it instead.\n",
        "```\n\n",
        "<!-- bower repo=\"r\" step=\"last\" file=\"src/lib.rs\" op=\"append\" -->\n\n",
        "```rust\n",
        "// fin\n",
        "```\n",
    );

    #[test]
    fn exercise__key_form_box_follows_the_checkout_line() {
        let out = Fx::render_exercise(Target::Html, &Fx::exercise_links());
        let checkout = out
            .find("$> `git checkout step-001-broken`")
            .expect("checkout");
        let bx = out.find("**Your turn: Make this compile**").expect("box");
        let between = out.find("Between.").expect("prose");
        assert!(checkout < bx && bx < between, "{out}");
    }

    #[test]
    fn exercise__box_names_fork_clone_checkout_and_the_check_command() {
        let out = Fx::render_exercise(Target::Html, &Fx::exercise_links());
        assert!(
            out.contains("Fork [the repository](https://x.invalid/fork), then:"),
            "{out}"
        );
        assert!(
            out.contains(
                "```console\ngit clone https://x.invalid/r.git   # or your fork\ngit checkout step-001-broken\ncargo check\n```"
            ),
            "{out}"
        );
        assert!(
            out.contains("Green means you did it. The answer is [the next step](#step-fixed)."),
            "{out}"
        );
    }

    #[test]
    fn exercise__block_form_replaces_its_fence_and_says_one_way() {
        let out = Fx::render_exercise(Target::Html, &Fx::exercise_links());
        assert!(
            !out.contains("```markdown"),
            "the detail fence must not render as code: {out}"
        );
        assert!(
            out.contains("**Your turn: Do it without a literal**\n\nParse it instead.\n"),
            "{out}"
        );
        // A green step: `verify`, and one way rather than the answer.
        assert!(
            out.contains("git checkout step-002-fixed\ncargo test\n```"),
            "{out}"
        );
        assert!(
            out.contains("Keep it green. [The next step](#step-last) shows one way."),
            "{out}"
        );
    }

    #[test]
    fn exercise__html_folds_the_answer_step_and_not_the_question() {
        let out = Fx::render_exercise(Target::Html, &Fx::exercise_links());
        assert_eq!(
            out.matches("<details class=\"step-answer\">").count(),
            2,
            "fixed and last are both answers: {out}"
        );
        assert_eq!(out.matches("</details>").count(), 2, "{out}");
        assert!(out.contains("<summary>Show the answer</summary>"), "{out}");
        assert!(out.contains("<summary>Show one way</summary>"), "{out}");
        let fold = out.find("<details").unwrap();
        let broken = out.find("fn x() -> u32 { \"42\" }").unwrap();
        let fixed = out.find("fn x() -> u32 { 42 }").unwrap();
        assert!(broken < fold && fold < fixed, "{out}");
        // The fold closes after the block's checkout line, before the box.
        let close = out.find("</details>").unwrap();
        let fixed_checkout = out.find("$> `git checkout step-002-fixed`").unwrap();
        let second_box = out.find("**Your turn: Do it without a literal**").unwrap();
        assert!(fixed_checkout < close && close < second_box, "{out}");
    }

    #[test]
    fn exercise__epub_is_a_blockquote_with_no_toggle_or_anchor_link() {
        let out = Fx::render_exercise(Target::Epub, &Fx::exercise_links());
        assert!(!out.contains("<details"), "{out}");
        assert!(!out.contains("<div class=\"step-exercise\">"), "{out}");
        assert!(out.contains("> **Your turn: Make this compile**"), "{out}");
        assert!(
            out.contains("> Green means you did it. The answer is the next step."),
            "{out}"
        );
        // The anchor is there (as a span); a link to it is not.
        assert!(!out.contains("](#step-fixed)"), "{out}");
    }

    #[test]
    fn exercise__without_a_remote_keeps_the_task_and_drops_the_commands() {
        let out = Fx::render_exercise(Target::Html, &Fx::no_links());
        assert!(out.contains("**Your turn: Make this compile**"), "{out}");
        assert!(!out.contains("Fork"), "{out}");
        assert!(!out.contains("git clone"), "{out}");
        assert!(!out.contains("cargo check"), "{out}");
        assert!(out.contains("Green means you did it."), "{out}");
    }

    #[test]
    fn exercise__html_box_is_a_div_the_theme_styles() {
        let out = Fx::render_exercise(Target::Html, &Fx::exercise_links());
        assert!(
            out.contains("<div class=\"step-exercise\">\n\n**Your turn"),
            "{out}"
        );
        assert!(out.contains("\n\n</div>"), "{out}");
    }

    const PROSE_EXERCISE_CH: &str = concat!(
        "# One\n\n",
        "<!-- bower repo=\"r\" step=\"note\" op=\"none\" expect=\"none\" exercise=\"Try the refactor\" -->\n\n",
        "Just narrative.\n\n",
        "<!-- bower repo=\"r\" step=\"code\" file=\"src/lib.rs\" -->\n\n",
        "```rust\nfn y() {}\n```\n",
    );

    #[test]
    fn exercise__on_a_prose_step_renders_with_no_command_line() {
        let out = Renders::default().chapter(
            PROSE_EXERCISE_CH,
            "src/ch01.md",
            &Fx::tiny_plan(PROSE_EXERCISE_CH),
            &Fx::exercise_links(),
            Target::Html,
        );
        let bx = out.find("**Your turn: Try the refactor**").expect("box");
        let prose = out.find("Just narrative.").unwrap();
        assert!(bx < prose, "{out}");
        assert!(
            out.contains("git checkout step-001-note\n```"),
            "no command after the checkout on a skipped step: {out}"
        );
        assert!(
            out.contains("[The next step](#step-code) shows one way."),
            "{out}"
        );
    }

    const OUTPUT_CH: &str = concat!(
        "# One\n\n",
        "<!-- bower repo=\"r\" step=\"broken\" file=\"src/lib.rs\" expect=\"compile_fail\" -->\n\n",
        "```rust\n",
        "fn x() -> u32 { \"42\" }\n",
        "```\n\n",
        "<!-- bower repo=\"r\" output=\"check\" -->\n\n",
        "```text\n",
        "error[E0308]: mismatched types\n",
        "[...]\n",
        "```\n\n",
        "After.\n",
    );

    /// A step, two REPL transcripts, and prose after (EPIC-25).
    const REPL_CH: &str = concat!(
        "<!-- bower repo=\"r\" step=\"s\" file=\"a.rs\" -->\n",
        "```rust\nx\n```\n\n",
        "<!-- bower repo=\"r\" repl=\"cargo run -q --example repl\" -->\n\n",
        "```text\n> Ada\nHello, Ada!\n```\n\n",
        "<!-- bower repo=\"r\" repl=\"cargo run -q --example repl\" -->\n",
        "```text\n```\n\n",
        "After.\n",
    );

    #[test]
    fn render__repl_fence_becomes_a_control_in_html() {
        let out = Fx::render_repl(Target::Html);
        assert!(
            out.contains(concat!(
                "<div class=\"bower-repl\" data-module=\"repl/r/001/session.js\" data-prompt=\"&gt;\">\n",
                "<pre class=\"bower-repl-log\">&gt; Ada\nHello, Ada!</pre>\n",
                "</div>\n",
                "<script type=\"module\" src=\"repl/repl.js\"></script>\n",
            )),
            "{out}"
        );
        assert_eq!(out.matches("<script").count(), 1, "{out}");
        assert_eq!(out.matches("class=\"bower-repl\"").count(), 2, "{out}");
        assert!(!out.contains("```text"), "{out}");
        assert!(!out.contains("<!-- bower"), "{out}");
        assert!(out.contains("After."), "{out}");
    }

    #[test]
    fn render__repl_fence_is_text_on_paper() {
        let out = Fx::render_repl(Target::Epub);
        assert!(out.contains("```text\n> Ada\nHello, Ada!\n```\n"), "{out}");
        assert!(!out.contains("bower-repl"), "{out}");
        assert!(out.contains("After."), "{out}");
    }

    #[test]
    fn render__output_block_keeps_its_fence_and_gains_a_caption() {
        let out = Fx::render_output(Target::Html, &Fx::output_links());
        assert!(
            out.contains(concat!(
                "<span class=\"step-output\">Explain: ",
                "[E0308](https://doc.rust-lang.org/error_codes/E0308.html)</span>\n\n",
                "```text\n",
                "$> git checkout step-001-broken\n",
                "$> cargo check\n",
                "error[E0308]: mismatched types\n[...]\n```\n",
            )),
            "{out}"
        );
        assert!(!out.contains("<!-- bower"), "{out}");
        assert!(out.contains("After."), "{out}");
    }

    #[test]
    fn render__error_code_links_through_the_template() {
        let mut links = Fx::output_links();
        links.get_mut("r").unwrap().error_code = Some("https://codes.invalid/{code}".to_string());
        let out = Fx::render_output(Target::Html, &links);
        assert!(
            out.contains("[E0308](https://codes.invalid/E0308)"),
            "{out}"
        );
    }

    #[test]
    fn render__no_template_no_link() {
        // No repo links at all: the verifier's default command, and the code
        // as plain text.
        let out = Fx::render_output(Target::Html, &Fx::no_links());
        assert!(
            out.contains(
                "<span class=\"step-output\">Explain: E0308</span>\n\n```text\n$> cargo check\nerror"
            ),
            "{out}"
        );
        assert!(!out.contains("](http"), "{out}");
    }

    const BRANCH_CH: &str = concat!(
        "# Branches\n\n",
        "<!-- bower repo=\"r\" step=\"base\" file=\"src/lib.rs\" -->\n",
        "```rust\npub fn base() {}\n```\n\n",
        "<!-- bower repo=\"r\" step=\"side\" branch=\"try/side\" file=\"src/side.rs\" -->\n",
        "```rust\npub fn side() {}\n```\n\n",
        "<!-- bower repo=\"r\" step=\"join\" merge=\"try/side\" op=\"none\" msg=\"merge try/side\" -->\n\n",
        "After the merge.\n",
    );

    #[test]
    fn footer__names_the_branch_of_a_branch_step() {
        let out = Renders::default().chapter(
            BRANCH_CH,
            "src/ch01.md",
            &Fx::tiny_plan(BRANCH_CH),
            &Fx::branch_links(),
            Target::Html,
        );
        assert!(
            out.contains(
                "step 002 of r · on [try/side](https://x.invalid/tree/try/side \"Browse branch\")"
            ),
            "{out}"
        );
        assert!(
            out.contains("step 001 of r · [diff]"),
            "a main step's footer is unchanged: {out}"
        );
    }

    #[test]
    fn render__a_pure_merge_renders_its_line() {
        let out = Renders::default().chapter(
            BRANCH_CH,
            "src/ch01.md",
            &Fx::tiny_plan(BRANCH_CH),
            &Fx::branch_links(),
            Target::Html,
        );
        assert!(
            out.contains(concat!(
                "<span class=\"step-meta\"><sub>step 003 of r · merges ",
                "[try/side](https://x.invalid/tree/try/side \"Browse branch\") · ",
                "[compare](https://x.invalid/compare/step-001-base...step-002-side \"Compare\")",
                "</sub></span>"
            )),
            "{out}"
        );
        assert!(out.contains("$> `git checkout step-003-join`"), "{out}");
        let anchor = out.find("<a id=\"step-join\"></a>").unwrap();
        let line = out.find("merges [try/side]").unwrap();
        assert!(anchor < line, "{out}");
        assert!(out.contains("After the merge."), "{out}");
    }

    #[test]
    fn branch_link__escapes_a_closing_paren_in_the_url() {
        let ch = Fx::branch_ch("try/fix)");
        let out = Renders::default().chapter(
            &ch,
            "src/ch01.md",
            &Fx::tiny_plan(&ch),
            &Fx::branch_links(),
            Target::Html,
        );
        assert!(
            out.contains("on [try/fix)](https://x.invalid/tree/try/fix%29 \"Browse branch\")"),
            "{out}"
        );
        assert!(
            out.contains("merges [try/fix)](https://x.invalid/tree/try/fix%29 \"Browse branch\")"),
            "{out}"
        );
    }

    #[test]
    fn branch_link__escapes_a_hash_in_the_url() {
        let ch = Fx::branch_ch("try/read#1");
        let out = Renders::default().chapter(
            &ch,
            "src/ch01.md",
            &Fx::tiny_plan(&ch),
            &Fx::branch_links(),
            Target::Html,
        );
        assert!(
            out.contains("on [try/read#1](https://x.invalid/tree/try/read%231 \"Browse branch\")"),
            "{out}"
        );
    }

    #[test]
    fn branch_link__escapes_a_closing_bracket_in_the_link_text() {
        let ch = Fx::branch_ch("try/br]ck");
        let out = Renders::default().chapter(
            &ch,
            "src/ch01.md",
            &Fx::tiny_plan(&ch),
            &Fx::branch_links(),
            Target::Html,
        );
        assert!(
            out.contains("on [try/br\\]ck](https://x.invalid/tree/try/br]ck \"Browse branch\")"),
            "{out}"
        );
    }

    #[test]
    fn merge_line__is_plain_text_without_templates() {
        let out = Renders::default().chapter(
            BRANCH_CH,
            "src/ch01.md",
            &Fx::tiny_plan(BRANCH_CH),
            &Fx::no_links(),
            Target::Html,
        );
        assert!(
            out.contains("<sub>step 003 of r · merges `try/side`</sub>"),
            "{out}"
        );
        assert!(!out.contains("compare"), "{out}");
    }

    #[test]
    fn render__epub_caption_matches_html() {
        let caption = |out: &str| {
            out.lines()
                .find(|l| l.contains("step-output"))
                .map(str::to_string)
        };
        let html = caption(&Fx::render_output(Target::Html, &Fx::output_links()));
        assert!(html.is_some());
        assert_eq!(
            html,
            caption(&Fx::render_output(Target::Epub, &Fx::output_links()))
        );
        assert_eq!(
            html,
            caption(&Fx::render_output(Target::Pdf, &Fx::output_links()))
        );
    }

    /// Two strict exercises (EPIC-13): `wrong` names its test and is answered
    /// two steps on; `halve` hides its solution, `halve-done`.
    const STRICT_CH: &str = concat!(
        "<!-- bower repo=\"r\" step=\"wrong\" file=\"src/lib.rs\" expect=\"test_fail\" exercise=\"Make double right\" tests=\"doubles_two\" solution=\"right\" -->\n",
        "```rust\npub fn double(x: u32) -> u32 { x + 1 }\n#[test]\nfn doubles_two() { assert_eq!(double(2), 4); }\n```\n\n",
        "<!-- bower repo=\"r\" step=\"aside\" file=\"NOTES.md\" -->\n",
        "```text\nan aside\n```\n\n",
        "<!-- bower repo=\"r\" step=\"right\" file=\"src/lib.rs\" op=\"replace\" -->\n",
        "```rust\npub fn double(x: u32) -> u32 { x * 2 }\n#[test]\nfn doubles_two() { assert_eq!(double(2), 4); }\n```\n\n",
        "<!-- bower repo=\"r\" step=\"halve\" file=\"tests/half.rs\" expect=\"test_fail\" exercise=\"Write halve\" tests=\"halves_four\" solution=\"halve-done\" reveal=\"never\" -->\n",
        "```rust\n#[test]\nfn halves_four() { assert_eq!(r::halve(4), 2); }\n```\n\n",
        "<!-- bower repo=\"r\" step=\"halve-done\" file=\"src/lib.rs\" op=\"append\" -->\n",
        "```rust\npub fn halve(x: u32) -> u32 { SECRET_HALVE }\n```\n\n",
        "After the hidden step.\n",
    );

    #[test]
    fn render__names_the_tests_to_turn_green() {
        let out = Fx::render_strict(Target::Html, &Fx::exercise_links());
        assert!(
            out.contains("The tests to turn green: `doubles_two`."),
            "{out}"
        );
        assert!(
            out.contains("The tests to turn green: `halves_four`."),
            "{out}"
        );
    }

    #[test]
    fn render__a_distant_solution_is_named_not_called_next() {
        let html = Fx::render_strict(Target::Html, &Fx::exercise_links());
        assert!(
            html.contains("Green means you did it. The answer is [step 003](#step-right)."),
            "{html}"
        );
        let epub = Fx::render_strict(Target::Epub, &Fx::exercise_links());
        assert!(
            epub.contains("> Green means you did it. The answer is step 003."),
            "{epub}"
        );
        assert!(!html.contains("the next step") && !epub.contains("the next step"));
    }

    #[test]
    fn render__hidden_solution_leaves_no_prose_block_on_any_target() {
        // An `op="none"` block joins the hidden step by its id, but prints no
        // display: the hidden set was built from displays, so its fence leaked.
        let ch = STRICT_CH.replace(
            "After the hidden step.\n",
            concat!(
                "<!-- bower repo=\"r\" step=\"halve-done\" op=\"none\" -->\n",
                "```text\nSECRET_PROSE\n```\n\n",
                "After the hidden step.\n",
            ),
        );
        let plan = Fx::tiny_plan(&ch);
        for target in [Target::Html, Target::Epub, Target::Pdf] {
            let out = Renders::default().chapter(
                &ch,
                "src/ch01.md",
                &plan,
                &Fx::exercise_links(),
                target,
            );
            assert!(!out.contains("SECRET_PROSE"), "{target:?}: {out}");
            assert!(out.contains("After the hidden step."), "{target:?}: {out}");
        }
    }

    #[test]
    fn render__hidden_solution_leaves_no_code_on_any_target() {
        for target in [Target::Html, Target::Epub, Target::Pdf] {
            let out = Fx::render_strict(target, &Fx::exercise_links());
            assert!(!out.contains("SECRET_HALVE"), "{target:?}: {out}");
            assert!(
                !out.contains("git checkout step-005-halve-done"),
                "{target:?}: {out}"
            );
            assert!(out.contains("After the hidden step."), "{target:?}: {out}");
        }
        // The revealed solution still folds; the hidden one has no fold to open.
        let html = Fx::render_strict(Target::Html, &Fx::exercise_links());
        assert_eq!(
            html.matches("<details class=\"step-answer\">").count(),
            1,
            "{html}"
        );
    }

    #[test]
    fn render__hidden_solution_keeps_its_anchor() {
        let html = Fx::render_strict(Target::Html, &Fx::exercise_links());
        assert!(html.contains("id=\"step-halve-done\""), "{html}");
        let pdf = Fx::render_strict(Target::Pdf, &Fx::exercise_links());
        assert!(pdf.contains("#step-halve-done"), "{pdf}");
    }

    #[test]
    fn render__hidden_solution_box_prints_tag_browse_and_diff() {
        let html = Fx::render_strict(Target::Html, &Fx::exercise_links());
        assert!(
            html.contains("git diff step-004-halve step-005-halve-done   # one solution"),
            "{html}"
        );
        assert!(
        html.contains(
            "One solution is tagged `step-005-halve-done` · [browse](https://x.invalid/tree/step-005-halve-done)"
        ),
        "{html}"
    );
        let bare = Fx::render_strict(Target::Html, &Fx::no_links());
        assert!(
            bare.contains("One solution is tagged `step-005-halve-done`."),
            "{bare}"
        );
        assert!(!bare.contains("git diff"), "{bare}");
    }
}
