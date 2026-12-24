//! State coverage over the fixture corpus: the analog of code coverage,
//! taken over the kernel's input space. The report answers "which
//! (op × expect × mechanism) combinations do our fixtures actually put the
//! kernel into?" — so a coverage gap is a listed fact, not a hunch.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use bower_core::block;
use bower_core::prelude::*;

use crate::fixtures::Fixture;

/// The qualitative mechanisms a block can exercise, orthogonal to its op.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Mechanism {
    /// mdBook `#`-hidden lines present.
    HiddenLines,
    /// `// bower:begin/end` region markers or a region op.
    Regions,
    /// `// bower:show` display markers.
    ShowMarkers,
    /// A `show="…"` span filter on the directive.
    ShowFilter,
    /// Content pulled from the block library via `include=`.
    Include,
    /// A step assembled from more than one block.
    MultiBlockStep,
    /// A book feeding more than one repo.
    MultiRepo,
    /// An `after=` ordering bend.
    AfterConstraint,
    /// A `notebook="play"` cell (§ 15).
    PlayCell,
    /// An `exercise="…"` in either form.
    Exercise,
    /// An `output="…"` block (EPIC-11).
    CapturedOutput,
    /// An `index="…"` back-matter placement (EPIC-12).
    IndexPlacement,
    /// An exercise that names its tests, `tests="…"` (EPIC-13).
    NamedTests,
    /// An exercise that names its solution, `solution="…"` (EPIC-13).
    NamedSolution,
    /// An exercise whose solution is never printed, `reveal="never"`.
    HiddenSolution,
    /// A media sheet beside a chapter (EPIC-26).
    MediaSheet,
}

impl Mechanism {
    #[must_use]
    pub fn all() -> [Mechanism; 16] {
        [
            Self::HiddenLines,
            Self::Regions,
            Self::ShowMarkers,
            Self::ShowFilter,
            Self::Include,
            Self::MultiBlockStep,
            Self::MultiRepo,
            Self::AfterConstraint,
            Self::PlayCell,
            Self::Exercise,
            Self::CapturedOutput,
            Self::IndexPlacement,
            Self::NamedTests,
            Self::NamedSolution,
            Self::HiddenSolution,
            Self::MediaSheet,
        ]
    }
}

impl std::fmt::Display for Mechanism {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::HiddenLines => "hidden-lines",
            Self::Regions => "regions",
            Self::ShowMarkers => "show-markers",
            Self::ShowFilter => "show-filter",
            Self::Include => "include",
            Self::MultiBlockStep => "multi-block-step",
            Self::MultiRepo => "multi-repo",
            Self::AfterConstraint => "after-constraint",
            Self::PlayCell => "play-cell",
            Self::Exercise => "exercise",
            Self::CapturedOutput => "captured-output",
            Self::IndexPlacement => "index-placement",
            Self::NamedTests => "named-tests",
            Self::NamedSolution => "named-solution",
            Self::HiddenSolution => "hidden-solution",
            Self::MediaSheet => "media-sheet",
        };
        write!(f, "{s}")
    }
}

/// What a fixture corpus exercises.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CoverageReport {
    pub ops: BTreeSet<String>,
    pub expects: BTreeSet<String>,
    pub mechanisms: BTreeSet<String>,
    /// The `expect` values that carry an exercise somewhere in the corpus —
    /// the exercise × expect axis of the spec.
    pub exercise_expects: BTreeSet<String>,
    /// The legal `capture × expect` pairs the corpus binds, as `"check×pass"`.
    pub capture_expects: BTreeSet<String>,
    /// The `line × expect` pairs the corpus plans, as `"branch×test_fail"`
    /// (EPIC-09). A merge is its own kind: it is on main, but it is not a
    /// step main wrote.
    pub line_expects: BTreeSet<String>,
}

/// The kinds of line a step can be on, as the coverage axis names them.
pub const LINE_KINDS: [&str; 3] = ["main", "branch", "merge"];

impl CoverageReport {
    /// Measure a corpus. Fixtures that fail to plan still contribute the
    /// blocks that extracted cleanly — broken fixtures are part of the
    /// state space too.
    #[must_use]
    pub fn measure(corpus: &[Fixture]) -> Self {
        let mut report = Self::default();
        for fixture in corpus {
            report.absorb(fixture);
        }
        report
    }

    fn absorb(&mut self, fixture: &Fixture) {
        let (blocks, _errors) = block::Block::extract(&fixture.book, &fixture.catalog);

        let mut repos: BTreeSet<&str> = BTreeSet::new();
        let mut step_ids: Vec<&str> = Vec::new();
        for b in &blocks {
            if b.exercise.is_some() {
                self.mechanisms.insert(Mechanism::Exercise.to_string());
                if !b.tests.is_empty() {
                    self.mechanisms.insert(Mechanism::NamedTests.to_string());
                }
                if b.solution.is_some() {
                    self.mechanisms.insert(Mechanism::NamedSolution.to_string());
                }
                if b.reveal == Some(Reveal::Never) {
                    self.mechanisms
                        .insert(Mechanism::HiddenSolution.to_string());
                }
            }
            if b.output.is_some() {
                self.mechanisms
                    .insert(Mechanism::CapturedOutput.to_string());
            }
            if b.play || b.exercise_block || b.pr_block || b.output.is_some() {
                if b.play {
                    self.mechanisms.insert(Mechanism::PlayCell.to_string());
                }
                repos.insert(&b.repo.0);
                continue;
            }
            self.ops.insert(b.op.to_string());
            self.expects
                .insert(b.expect.unwrap_or_default().to_string());
            repos.insert(&b.repo.0);
            if let Some(s) = &b.step {
                step_ids.push(s);
            }
            if b.after.is_some() {
                self.mechanisms
                    .insert(Mechanism::AfterConstraint.to_string());
            }
            if b.show.is_some() {
                self.mechanisms.insert(Mechanism::ShowFilter.to_string());
            }
            if b.region.is_some() {
                self.mechanisms.insert(Mechanism::Regions.to_string());
            }
            for line in &b.content.lines {
                let t = line.trim_start();
                if t == "#" || t.starts_with("# ") {
                    self.mechanisms.insert(Mechanism::HiddenLines.to_string());
                }
                if t.contains("bower:show") || t.contains("bf:show") {
                    self.mechanisms.insert(Mechanism::ShowMarkers.to_string());
                }
                if t.contains("bower:begin") || t.contains("bf:begin") {
                    self.mechanisms.insert(Mechanism::Regions.to_string());
                }
            }
        }
        if repos.len() > 1 {
            self.mechanisms.insert(Mechanism::MultiRepo.to_string());
        }
        for id in &step_ids {
            if step_ids.iter().filter(|s| s == &id).count() > 1 {
                self.mechanisms
                    .insert(Mechanism::MultiBlockStep.to_string());
            }
        }
        // A placement never becomes a block: look for it the way the kernel
        // does.
        if !IndexPlacement::locate(&fixture.book, &mut bower_core::Errors::default()).is_empty() {
            self.mechanisms
                .insert(Mechanism::IndexPlacement.to_string());
        }
        if !fixture.book.library.is_empty() {
            self.mechanisms.insert(Mechanism::Include.to_string());
        }
        if !fixture.book.media.is_empty() {
            self.mechanisms.insert(Mechanism::MediaSheet.to_string());
        }
        // Which `expect` an exercise sits on is a plan-time fact: the block
        // form learns its step only when bound.
        if let Ok(p) = BookPlan::resolve(&fixture.book, &fixture.catalog) {
            for s in p.repos.iter().flat_map(|r| r.steps.iter()) {
                if s.exercise.is_some() {
                    self.exercise_expects.insert(s.expect.to_string());
                }
                for o in &s.outputs {
                    self.capture_expects
                        .insert(format!("{}×{}", o.capture, s.expect));
                }
                self.line_expects
                    .insert(format!("{}×{}", Self::line_kind(s), s.expect));
            }
        }
    }

    /// Ops the corpus never exercises.
    #[must_use]
    pub fn missing_ops(&self) -> Vec<String> {
        Op::all()
            .iter()
            .map(ToString::to_string)
            .filter(|o| !self.ops.contains(o))
            .collect()
    }

    /// Expectations the corpus never exercises.
    #[must_use]
    pub fn missing_expects(&self) -> Vec<String> {
        Expect::all()
            .iter()
            .map(ToString::to_string)
            .filter(|e| !self.expects.contains(e))
            .collect()
    }

    /// Mechanisms the corpus never exercises.
    #[must_use]
    pub fn missing_mechanisms(&self) -> Vec<String> {
        Mechanism::all()
            .iter()
            .map(ToString::to_string)
            .filter(|m| !self.mechanisms.contains(m))
            .collect()
    }

    /// Expectations no exercise in the corpus sits on.
    #[must_use]
    pub fn missing_exercise_expects(&self) -> Vec<String> {
        Expect::all()
            .iter()
            .map(ToString::to_string)
            .filter(|e| !self.exercise_expects.contains(e))
            .collect()
    }

    /// Legal `capture × expect` pairs — those the verifier runs
    /// (`Capture::runs_under`) — that no output in the corpus sits on.
    #[must_use]
    pub fn missing_capture_expects(&self) -> Vec<String> {
        Capture::all()
            .into_iter()
            .flat_map(|c| {
                Expect::all()
                    .into_iter()
                    .filter(move |e| c.runs_under(*e))
                    .map(move |e| format!("{c}×{e}"))
            })
            .filter(|pair| !self.capture_expects.contains(pair))
            .collect()
    }

    /// `line × expect` pairs no step in the corpus sits on.
    #[must_use]
    pub fn missing_line_expects(&self) -> Vec<String> {
        LINE_KINDS
            .iter()
            .flat_map(|l| Expect::all().into_iter().map(move |e| format!("{l}×{e}")))
            .filter(|pair| !self.line_expects.contains(pair))
            .collect()
    }

    /// Full coverage means every op, expect, and mechanism appears at
    /// least once across the corpus, and an exercise sits on every expect.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.missing_ops().is_empty()
            && self.missing_expects().is_empty()
            && self.missing_mechanisms().is_empty()
            && self.missing_exercise_expects().is_empty()
            && self.missing_capture_expects().is_empty()
            && self.missing_line_expects().is_empty()
    }
}

impl std::fmt::Display for CoverageReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let line = |title: &str, hit: &BTreeSet<String>, missing: &[String]| {
            let mut s = String::new();
            let _ = write!(s, "{title}: {} hit", hit.len());
            if missing.is_empty() {
                let _ = write!(s, " (complete)");
            } else {
                let _ = write!(s, " (missing: {})", missing.join(", "));
            }
            s
        };
        writeln!(f, "{}", line("ops", &self.ops, &self.missing_ops()))?;
        writeln!(
            f,
            "{}",
            line("expects", &self.expects, &self.missing_expects())
        )?;
        writeln!(
            f,
            "{}",
            line("mechanisms", &self.mechanisms, &self.missing_mechanisms())
        )?;
        writeln!(
            f,
            "{}",
            line(
                "exercise × expect",
                &self.exercise_expects,
                &self.missing_exercise_expects()
            )
        )?;
        writeln!(
            f,
            "{}",
            line(
                "capture × expect",
                &self.capture_expects,
                &self.missing_capture_expects()
            )
        )?;
        writeln!(
            f,
            "{}",
            line(
                "line × expect",
                &self.line_expects,
                &self.missing_line_expects()
            )
        )
    }
}

impl CoverageReport {
    fn line_kind(s: &PlannedStep) -> &'static str {
        match (&s.line, &s.merges) {
            (_, Some(_)) => "merge",
            (Line::Branch(_), None) => "branch",
            (Line::Main, None) => "main",
        }
    }
}
