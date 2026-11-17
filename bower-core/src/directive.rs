//! The `<!-- bower … -->` directive: grammar, keys, and parser.
//!
//! A directive is a single-line HTML comment whose first word is `bower`
//! (or the drafting alias `bf`), followed by `key="value"` pairs. HTML
//! comments are invisible in mdBook, pandoc, and GitHub preview alike,
//! which is the whole point.

use crate::source::Location;
use crate::{BowerError, Errors};

/// What a block does to the repo tree. The wire form of [`Op::Prose`] is
/// `none` — a step that exists only to carry a commit message for work the
/// book narrates without printing.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Op {
    #[default]
    Create,
    Replace,
    Region,
    Append,
    Delete,
    Copy,
    Prose,
}

impl Op {
    /// Ops that require a following fenced code block.
    #[must_use]
    pub fn needs_block(self) -> bool {
        matches!(
            self,
            Self::Create | Self::Replace | Self::Region | Self::Append
        )
    }

    /// Ops that require a `file` key (directly or via `paths`).
    #[must_use]
    pub fn needs_file(self) -> bool {
        !matches!(self, Self::Prose)
    }

    /// Every op, for coverage reporting in the testkit.
    #[must_use]
    pub fn all() -> [Op; 7] {
        [
            Self::Create,
            Self::Replace,
            Self::Region,
            Self::Append,
            Self::Delete,
            Self::Copy,
            Self::Prose,
        ]
    }
}

impl std::fmt::Display for Op {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Create => "create",
            Self::Replace => "replace",
            Self::Region => "region",
            Self::Append => "append",
            Self::Delete => "delete",
            Self::Copy => "copy",
            Self::Prose => "none",
        };
        write!(f, "{s}")
    }
}

impl std::str::FromStr for Op {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "create" => Ok(Self::Create),
            "replace" => Ok(Self::Replace),
            "region" => Ok(Self::Region),
            "append" => Ok(Self::Append),
            "delete" => Ok(Self::Delete),
            "copy" => Ok(Self::Copy),
            "none" => Ok(Self::Prose),
            other => Err(other.to_string()),
        }
    }
}

/// What the verifier asserts at this step's tree state. The wire form of
/// [`Expect::Skip`] is `none`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Expect {
    #[default]
    Pass,
    CompileFail,
    TestFail,
    Skip,
}

impl Expect {
    /// Every expectation, for coverage reporting in the testkit.
    #[must_use]
    pub fn all() -> [Expect; 4] {
        [Self::Pass, Self::CompileFail, Self::TestFail, Self::Skip]
    }
}

impl std::fmt::Display for Expect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Pass => "pass",
            Self::CompileFail => "compile_fail",
            Self::TestFail => "test_fail",
            Self::Skip => "none",
        };
        write!(f, "{s}")
    }
}

impl std::str::FromStr for Expect {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "pass" => Ok(Self::Pass),
            "compile_fail" => Ok(Self::CompileFail),
            "test_fail" => Ok(Self::TestFail),
            "none" => Ok(Self::Skip),
            other => Err(other.to_string()),
        }
    }
}

/// Whose output an `output="…"` block records: the repo's `check` command,
/// its `verify` command, as `bower.toml` names them (EPIC-11 Decision 2), or a
/// program the block names itself with `run="…"`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Capture {
    Check,
    Verify,
    /// The command is the block's own `run="…"`, carried beside the capture
    /// rather than inside it so `Capture` stays `Copy`.
    Run,
}

impl Capture {
    /// Every capture, for coverage reporting in the testkit.
    #[must_use]
    pub fn all() -> [Capture; 3] {
        [Self::Check, Self::Verify, Self::Run]
    }

    /// Does the verifier run this capture's command at a step that claims
    /// `expect`? `check` runs unless the step is skipped; `verify` and `run`
    /// run only when the check must pass. A fence the verifier could never
    /// fill is a typo, and `plan` says so (`BowerError::OutputNeverRuns`).
    #[must_use]
    pub fn runs_under(self, expect: Expect) -> bool {
        match self {
            Self::Check => expect != Expect::Skip,
            Self::Verify | Self::Run => matches!(expect, Expect::Pass | Expect::TestFail),
        }
    }
}

impl std::fmt::Display for Capture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // `pad`, not `write!`: the verify report aligns captures in a column.
        f.pad(match self {
            Self::Check => "check",
            Self::Verify => "verify",
            Self::Run => "run",
        })
    }
}

impl std::str::FromStr for Capture {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "check" => Ok(Self::Check),
            "verify" => Ok(Self::Verify),
            "run" => Ok(Self::Run),
            other => Err(other.to_string()),
        }
    }
}

/// `home="…"` — a fact about the whole book that the renderer puts where the
/// author placed the directive, on the book's front page (EPIC-28). It plans
/// to nothing: no step, no tree, no lock line.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum HomeKind {
    /// The composed cover, the title, the authors, the description.
    Cover,
    /// The current edition, its downloads, and its repository.
    Editions,
    /// Parts and chapters, each with its step count.
    Contents,
    /// What can be listened to (EPIC-26). Empty without media.
    Media,
}

impl HomeKind {
    /// Every kind, in the order the EPIC lists them.
    #[must_use]
    pub fn all() -> [HomeKind; 4] {
        [Self::Cover, Self::Editions, Self::Contents, Self::Media]
    }
}

impl std::fmt::Display for HomeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(match self {
            Self::Cover => "cover",
            Self::Editions => "editions",
            Self::Contents => "contents",
            Self::Media => "media",
        })
    }
}

impl std::str::FromStr for HomeKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "cover" => Ok(Self::Cover),
            "editions" => Ok(Self::Editions),
            "contents" => Ok(Self::Contents),
            "media" => Ok(Self::Media),
            other => Err(other.to_string()),
        }
    }
}

/// `index="…"` — generated back matter the renderer puts where the author
/// placed the directive (EPIC-12). Plans to nothing: no step, no tree, no
/// lock line. A play index waits for a target that renders play cells.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum IndexKind {
    /// Every `compile_fail` and `test_fail` step.
    Failures,
    /// Every step, per repo, in `seq` order.
    Steps,
    /// Every path the book wrote, and the steps that created, changed, and
    /// deleted it.
    Files,
}

impl IndexKind {
    /// Every kind, in the order the EPIC lists them.
    #[must_use]
    pub fn all() -> [IndexKind; 3] {
        [Self::Failures, Self::Steps, Self::Files]
    }
}

impl std::fmt::Display for IndexKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(match self {
            Self::Failures => "failures",
            Self::Steps => "steps",
            Self::Files => "files",
        })
    }
}

impl std::str::FromStr for IndexKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "failures" => Ok(Self::Failures),
            "steps" => Ok(Self::Steps),
            "files" => Ok(Self::Files),
            other => Err(other.to_string()),
        }
    }
}

/// `reveal="…"` on an exercise (EPIC-13): whether its solution step's text
/// appears in the book.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Reveal {
    /// Today's behaviour: in HTML the solution folds behind a toggle; print
    /// targets show it in full.
    #[default]
    Fold,
    /// The solution is tagged and verified, but appears on no page.
    Never,
}

impl std::fmt::Display for Reveal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Fold => "fold",
            Self::Never => "never",
        })
    }
}

impl std::str::FromStr for Reveal {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "fold" => Ok(Self::Fold),
            "never" => Ok(Self::Never),
            other => Err(other.to_string()),
        }
    }
}

/// One parsed directive, keys as written. Nothing is defaulted or validated
/// against the catalog yet — that happens in [`crate::block`] where the
/// directive meets its code block and the repo catalog.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Directive {
    pub repo: Option<String>,
    pub file: Option<String>,
    pub op: Option<Op>,
    pub step: Option<String>,
    pub msg: Option<String>,
    pub expect: Option<Expect>,
    pub region: Option<String>,
    pub src: Option<String>,
    pub hidden: Option<bool>,
    pub show: Option<String>,
    pub include: Option<String>,
    pub after: Option<String>,
    /// `notebook="play"` — a live notebook cell, not repo content (§ 15).
    pub notebook: Option<String>,
    /// `paths="a,b"` — multi-file `op="delete"`.
    pub paths: Vec<String>,
    /// `exercise="…"` — a "your turn" task on this step (the key form), or,
    /// with no tree keys at all, a block-form exercise whose fence is the
    /// detail. See `docs/superpowers/specs/2026-09-06-exercises-design.md`.
    pub exercise: Option<String>,
    /// `tests="a,b"` — on an exercise, the libtest names the reader turns
    /// green (EPIC-13). Comma-split, like `paths`.
    pub tests: Vec<String>,
    /// `solution="step-id"` — on an exercise, the step that answers it when
    /// it is not the next one (EPIC-13).
    pub solution: Option<String>,
    /// `reveal="fold"|"never"` — on an exercise, whether its solution's text
    /// is printed (EPIC-13).
    pub reveal: Option<Reveal>,
    /// `output="check"|"verify"` — the fence holds what that command printed
    /// at the bound step, normalized. Never repo content (EPIC-11).
    pub output: Option<Capture>,
    /// `run="…"` — the program an `output="run"` fence records, as typed at a
    /// shell prompt. Split on whitespace when run; no shell.
    pub run: Option<String>,
    /// `branch="name"` — this step's commit sits on that branch, not on main
    /// (EPIC-09).
    pub branch: Option<String>,
    /// `from="step-id"` — fork a branch at that main step instead of the one
    /// before the branch's first step.
    pub from: Option<String>,
    /// `merge="name"` — this main step merges that branch; blocks on it are
    /// the resolution, applied after the branch's changes.
    pub merge: Option<String>,
    /// `pr="Title"` — declare a pull request for a branch: the key form on a
    /// branch step, or, with no tree keys, the block form whose fence is the
    /// description.
    pub pr: Option<String>,
    /// `part="name"` — this fence is one piece of a block written as several
    /// fences (EPIC-24). On a tree block it opens a part group; alone (with
    /// at most `show`) it continues the open one.
    pub part: Option<String>,
    /// `repl="…"` — the fence is a transcript of a session with the bound
    /// step's own program: this command, its inputs fed on stdin (EPIC-25).
    /// Never repo content.
    pub repl: Option<String>,
    /// `prompt="hand>"` — on a `repl` block, what marks a transcript line as
    /// input, and what the page's control shows. Defaults to `>`. Trailing
    /// whitespace is dropped: the space after the prompt is the separator.
    pub prompt: Option<String>,
    /// `home="cover"|"editions"|"contents"|"media"` — a generated block on
    /// the book's home page (EPIC-28). Takes no fence and no other key.
    pub home: Option<HomeKind>,
    /// `index="failures"|"steps"|"files"` — generated back matter (EPIC-12).
    /// Takes no fence; `repo` may narrow it, and nothing else may ride along.
    pub index: Option<IndexKind>,
}

impl Directive {
    /// Does this directive carry `home` and nothing else? A home block is
    /// whole in its one key; any other key is a different kind of block
    /// written on the same line.
    #[must_use]
    pub fn only_home(&self) -> bool {
        self.home.is_some()
            && *self
                == Self {
                    home: self.home,
                    ..Self::default()
                }
    }

    /// Does this directive carry `index`, at most `repo` beside it, and
    /// nothing else? Any other key is a different kind of block written on
    /// the same line.
    #[must_use]
    pub fn only_index(&self) -> bool {
        self.index.is_some()
            && *self
                == Self {
                    index: self.index,
                    repo: self.repo.clone(),
                    ..Self::default()
                }
    }

    /// Is this trimmed line a directive comment? (Cheap pre-check.)
    #[must_use]
    pub fn is_directive_line(line: &str) -> bool {
        let t = line.trim();
        if !t.starts_with("<!--") || !t.ends_with("-->") {
            return false;
        }
        let inner = t.trim_start_matches("<!--").trim_end_matches("-->").trim();
        let word = inner.split_whitespace().next().unwrap_or("");
        word == "bower" || word == "bf"
    }

    /// Parse one directive line. `loc` is where the line sits in the book.
    ///
    /// # Errors
    ///
    /// Collects [`BowerError::DirectiveParse`], [`BowerError::UnknownKey`],
    /// and [`BowerError::BadValue`] — everything wrong with the line at once.
    pub fn parse(line: &str, loc: &Location) -> Result<Self, Errors> {
        let mut errors = Errors::default();
        let t = line.trim();
        let inner = t.trim_start_matches("<!--").trim_end_matches("-->").trim();
        let rest = inner
            .strip_prefix("bower")
            .or_else(|| inner.strip_prefix("bf"))
            .unwrap_or(inner)
            .trim();

        let pairs: Vec<(String, String)> = KeyValues::new(rest, loc, &mut errors).collect();
        let mut d = Self::default();
        for (key, value) in pairs {
            match key.as_str() {
                "repo" => d.repo = Some(value),
                "file" => d.file = Some(value),
                "op" => d.op = Self::typed(&key, &value, loc, &mut errors),
                "step" => d.step = Some(value),
                "msg" => d.msg = Some(value),
                "expect" => d.expect = Self::typed(&key, &value, loc, &mut errors),
                "region" => d.region = Some(value),
                "src" => d.src = Some(value),
                "hidden" => match value.as_str() {
                    "true" => d.hidden = Some(true),
                    "false" => d.hidden = Some(false),
                    other => errors.push(BowerError::BadValue {
                        loc: loc.clone(),
                        key: "hidden".to_string(),
                        value: other.to_string(),
                    }),
                },
                "show" => d.show = Some(value),
                "include" => d.include = Some(value),
                "after" => d.after = Some(value),
                "exercise" => d.exercise = Some(value),
                "tests" => d.tests = Self::list(&value),
                "solution" => d.solution = Some(value),
                "reveal" => d.reveal = Self::typed(&key, &value, loc, &mut errors),
                "branch" => d.branch = Some(value),
                "from" => d.from = Some(value),
                "merge" => d.merge = Some(value),
                "pr" => d.pr = Some(value),
                // A name or a command: blank is a typo, not a value.
                "part" | "repl" | "prompt" if value.trim().is_empty() => {
                    errors.push(BowerError::BadValue {
                        loc: loc.clone(),
                        key,
                        value,
                    });
                }
                "part" => d.part = Some(value),
                "repl" => d.repl = Some(value),
                "prompt" => d.prompt = Some(value.trim_end().to_string()),
                "run" => d.run = Some(value),
                "home" => d.home = Self::typed(&key, &value, loc, &mut errors),
                "index" => d.index = Self::typed(&key, &value, loc, &mut errors),
                "output" => d.output = Self::typed(&key, &value, loc, &mut errors),
                "notebook" => {
                    if value == "play" {
                        d.notebook = Some(value);
                    } else {
                        errors.push(BowerError::BadValue {
                            loc: loc.clone(),
                            key: "notebook".to_string(),
                            value,
                        });
                    }
                }
                "paths" => d.paths = Self::list(&value),
                unknown => errors.push(BowerError::UnknownKey {
                    loc: loc.clone(),
                    key: unknown.to_string(),
                }),
            }
        }

        if errors.is_empty() {
            Ok(d)
        } else {
            Err(errors)
        }
    }

    /// A comma-separated value: trimmed, empty entries dropped.
    fn list(value: &str) -> Vec<String> {
        value
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect()
    }

    /// A key whose value names one of a closed set: parsed, or reported as
    /// [`BowerError::BadValue`] and left unset.
    fn typed<T: std::str::FromStr<Err = String>>(
        key: &str,
        value: &str,
        loc: &Location,
        errors: &mut Errors,
    ) -> Option<T> {
        value
            .parse::<T>()
            .map_err(|value| {
                errors.push(BowerError::BadValue {
                    loc: loc.clone(),
                    key: key.to_string(),
                    value,
                });
            })
            .ok()
    }

    /// Overlay `self` on `defaults`: any key set here wins; unset keys fall
    /// through. Used when a chapter directive includes a library block that
    /// carries its own defaults.
    #[must_use]
    pub fn overlaid_on(&self, defaults: &Self) -> Self {
        Self {
            repo: self.repo.clone().or_else(|| defaults.repo.clone()),
            file: self.file.clone().or_else(|| defaults.file.clone()),
            op: self.op.or(defaults.op),
            step: self.step.clone().or_else(|| defaults.step.clone()),
            msg: self.msg.clone().or_else(|| defaults.msg.clone()),
            expect: self.expect.or(defaults.expect),
            region: self.region.clone().or_else(|| defaults.region.clone()),
            src: self.src.clone().or_else(|| defaults.src.clone()),
            hidden: self.hidden.or(defaults.hidden),
            show: self.show.clone().or_else(|| defaults.show.clone()),
            include: None, // an include never chains to another include
            after: self.after.clone().or_else(|| defaults.after.clone()),
            notebook: self.notebook.clone().or_else(|| defaults.notebook.clone()),
            exercise: self.exercise.clone().or_else(|| defaults.exercise.clone()),
            tests: if self.tests.is_empty() {
                defaults.tests.clone()
            } else {
                self.tests.clone()
            },
            solution: self.solution.clone().or_else(|| defaults.solution.clone()),
            reveal: self.reveal.or(defaults.reveal),
            output: self.output.or(defaults.output),
            run: self.run.clone().or_else(|| defaults.run.clone()),
            branch: self.branch.clone().or_else(|| defaults.branch.clone()),
            from: self.from.clone().or_else(|| defaults.from.clone()),
            merge: self.merge.clone().or_else(|| defaults.merge.clone()),
            pr: self.pr.clone().or_else(|| defaults.pr.clone()),
            // A library entry is one fence; it never names a part of one.
            part: self.part.clone(),
            repl: self.repl.clone().or_else(|| defaults.repl.clone()),
            prompt: self.prompt.clone().or_else(|| defaults.prompt.clone()),
            // A library entry is a fence; a home block has none to share.
            home: self.home,
            // Nor an index.
            index: self.index,
            paths: if self.paths.is_empty() {
                defaults.paths.clone()
            } else {
                self.paths.clone()
            },
        }
    }
}

/// Iterator over `key="value"` pairs, reporting malformed text as errors on
/// the shared collector rather than stopping the scan.
struct KeyValues<'a> {
    rest: &'a str,
    loc: &'a Location,
    errors: &'a mut Errors,
}

impl<'a> KeyValues<'a> {
    fn new(rest: &'a str, loc: &'a Location, errors: &'a mut Errors) -> Self {
        Self { rest, loc, errors }
    }
}

impl Iterator for KeyValues<'_> {
    type Item = (String, String);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            self.rest = self.rest.trim_start();
            if self.rest.is_empty() {
                return None;
            }
            let Some(eq) = self.rest.find('=') else {
                self.errors.push(BowerError::DirectiveParse {
                    loc: self.loc.clone(),
                    reason: format!("expected key=\"value\", found `{}`", self.rest),
                });
                self.rest = "";
                return None;
            };
            let key = self.rest[..eq].trim().to_string();
            let after_eq = self.rest[eq + 1..].trim_start();
            let Some(stripped) = after_eq.strip_prefix('"') else {
                self.errors.push(BowerError::DirectiveParse {
                    loc: self.loc.clone(),
                    reason: format!("value for `{key}` must be double-quoted"),
                });
                self.rest = "";
                return None;
            };
            let Some(close) = stripped.find('"') else {
                self.errors.push(BowerError::DirectiveParse {
                    loc: self.loc.clone(),
                    reason: format!("unterminated value for `{key}`"),
                });
                self.rest = "";
                return None;
            };
            let value = stripped[..close].to_string();
            self.rest = &stripped[close + 1..];
            if key.is_empty() {
                self.errors.push(BowerError::DirectiveParse {
                    loc: self.loc.clone(),
                    reason: "empty key before `=`".to_string(),
                });
                continue;
            }
            return Some((key, value));
        }
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod directive_tests {
    use super::*;
    use rstest::rstest;

    struct Fx;

    impl Fx {
        fn loc() -> Location {
            Location::new("ch01.md", 1)
        }
    }

    #[rstest]
    #[case("<!-- bower repo=\"failers\" -->", true)]
    #[case("<!-- bf repo=\"failers\" -->", true)]
    #[case("  <!-- bower -->  ", true)]
    #[case("<!-- note to self -->", false)]
    #[case("plain prose", false)]
    fn is_directive_line__recognizes(#[case] line: &str, #[case] expected: bool) {
        assert_eq!(Directive::is_directive_line(line), expected);
    }

    #[test]
    fn parse__full_key_set() {
        let d = Directive::parse(
            "<!-- bower repo=\"failers\" file=\"src/rank.rs\" op=\"region\" region=\"from_char\" step=\"rank\" msg=\"m\" expect=\"compile_fail\" hidden=\"false\" show=\"a\" after=\"init\" -->",
            &Fx::loc(),
        )
        .unwrap();
        assert_eq!(d.repo.as_deref(), Some("failers"));
        assert_eq!(d.file.as_deref(), Some("src/rank.rs"));
        assert_eq!(d.op, Some(Op::Region));
        assert_eq!(d.region.as_deref(), Some("from_char"));
        assert_eq!(d.expect, Some(Expect::CompileFail));
        assert_eq!(d.hidden, Some(false));
        assert_eq!(d.after.as_deref(), Some("init"));
    }

    #[test]
    fn parse__part_key_is_read() {
        let d = Directive::parse("<!-- bower part=\"x\" -->", &Fx::loc()).unwrap();
        assert_eq!(d.part.as_deref(), Some("x"));
    }

    #[test]
    fn parse__repl_key_is_read() {
        let d = Directive::parse(
            "<!-- bower repo=\"r\" repl=\"cargo run -q --example repl\" -->",
            &Fx::loc(),
        )
        .unwrap();
        assert_eq!(d.repl.as_deref(), Some("cargo run -q --example repl"));
    }

    #[test]
    fn parse__prompt_key_is_read_without_trailing_space() {
        let d =
            Directive::parse("<!-- bower repl=\"r\" prompt=\"hand> \" -->", &Fx::loc()).unwrap();
        assert_eq!(d.prompt.as_deref(), Some("hand>"));
    }

    #[test]
    fn parse__blank_prompt_is_a_bad_value() {
        let errs = Directive::parse("<!-- bower prompt=\" \" -->", &Fx::loc()).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::BadValue { key, .. } if key == "prompt"),
            "{errs}"
        );
    }

    #[test]
    fn parse__blank_repl_is_a_bad_value() {
        let errs = Directive::parse("<!-- bower repl=\" \" -->", &Fx::loc()).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::BadValue { key, .. } if key == "repl"),
            "{errs}"
        );
    }

    #[test]
    fn parse__empty_part_is_a_bad_value() {
        let errs = Directive::parse("<!-- bower part=\"\" -->", &Fx::loc()).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::BadValue { key, .. } if key == "part"),
            "{errs}"
        );
    }

    #[test]
    fn parse__exercise_keys_tests_solution_reveal() {
        let d = Directive::parse(
            "<!-- bower exercise=\"Fix\" tests=\"a, tests::b,\" solution=\"fixed\" reveal=\"never\" -->",
            &Fx::loc(),
        )
        .unwrap();
        assert_eq!(d.tests, vec!["a".to_string(), "tests::b".to_string()]);
        assert_eq!(d.solution.as_deref(), Some("fixed"));
        assert_eq!(d.reveal, Some(Reveal::Never));
    }

    #[test]
    fn parse__reveal_outside_fold_or_never_is_a_bad_value() {
        let errs = Directive::parse("<!-- bower reveal=\"end\" -->", &Fx::loc()).unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::BadValue { key, value, .. } if key == "reveal" && value == "end"),
            "{errs:?}"
        );
    }

    #[test]
    fn parse__exercise_is_a_plain_string_key() {
        let d = Directive::parse(
            "<!-- bower repo=\"failers\" exercise=\"Make this compile\" -->",
            &Fx::loc(),
        )
        .unwrap();
        assert_eq!(d.exercise.as_deref(), Some("Make this compile"));
    }

    #[test]
    fn parse__output_accepts_check_and_verify() {
        for (value, want) in [("check", Capture::Check), ("verify", Capture::Verify)] {
            let line = format!("<!-- bower repo=\"failers\" output=\"{value}\" -->");
            assert_eq!(
                Directive::parse(&line, &Fx::loc()).unwrap().output,
                Some(want)
            );
        }
    }

    #[test]
    fn parse__output_rejects_any_other_value() {
        // The idea's bare `<!-- bower output -->` does not parse at all, and
        // a stream name is not a capture: captures name commands.
        let errs = Directive::parse("<!-- bower repo=\"r\" output=\"stderr\" -->", &Fx::loc())
            .unwrap_err();
        assert!(
            matches!(&errs.0[0], BowerError::BadValue { key, value, .. } if key == "output" && value == "stderr"),
            "{errs}"
        );
    }

    #[test]
    fn parse__output_accepts_run() {
        let line =
            "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q --example deal\" -->";
        let d = Directive::parse(line, &Fx::loc()).unwrap();
        assert_eq!(d.output, Some(Capture::Run));
        assert_eq!(d.run.as_deref(), Some("cargo run -q --example deal"));
    }

    #[test]
    fn runs_under__run_runs_where_verify_runs() {
        assert!(Capture::Run.runs_under(Expect::Pass));
        assert!(Capture::Run.runs_under(Expect::TestFail));
        assert!(!Capture::Run.runs_under(Expect::CompileFail));
        assert!(!Capture::Run.runs_under(Expect::Skip));
    }

    #[test]
    fn capture__runs_under_follows_the_matrix() {
        // `check` runs unless the step is skipped; `verify` only where the
        // check must pass (bower/src/verify.rs).
        assert!(Capture::Check.runs_under(Expect::Pass));
        assert!(Capture::Check.runs_under(Expect::CompileFail));
        assert!(Capture::Check.runs_under(Expect::TestFail));
        assert!(!Capture::Check.runs_under(Expect::Skip));
        assert!(Capture::Verify.runs_under(Expect::Pass));
        assert!(!Capture::Verify.runs_under(Expect::CompileFail));
        assert!(Capture::Verify.runs_under(Expect::TestFail));
        assert!(!Capture::Verify.runs_under(Expect::Skip));
    }

    #[test]
    fn parse__paths_splits_on_commas() {
        let d = Directive::parse(
            "<!-- bower repo=\"r\" op=\"delete\" paths=\"a.rs, b.rs\" -->",
            &Fx::loc(),
        )
        .unwrap();
        assert_eq!(d.paths, vec!["a.rs".to_string(), "b.rs".to_string()]);
    }

    #[test]
    fn parse__unknown_key_and_bad_op_both_reported() {
        let errs = Directive::parse(
            "<!-- bower repo=\"r\" flavor=\"salt\" op=\"explode\" -->",
            &Fx::loc(),
        )
        .unwrap_err();
        assert_eq!(errs.len(), 2);
    }

    #[test]
    fn parse__home_key_is_read() {
        for kind in HomeKind::all() {
            let d =
                Directive::parse(&format!("<!-- bower home=\"{kind}\" -->"), &Fx::loc()).unwrap();
            assert_eq!(d.home, Some(kind));
        }
    }

    #[test]
    fn parse__home_with_an_unknown_value_is_refused() {
        let errs = Directive::parse("<!-- bower home=\"blurb\" -->", &Fx::loc()).unwrap_err();
        assert!(matches!(
            errs.0.first(),
            Some(BowerError::BadValue { key, value, .. }) if key == "home" && value == "blurb"
        ));
    }

    #[test]
    fn only_home__is_false_beside_any_other_key() {
        let alone = Directive::parse("<!-- bower home=\"cover\" -->", &Fx::loc()).unwrap();
        assert!(alone.only_home());
        let paired =
            Directive::parse("<!-- bower home=\"cover\" repo=\"r\" -->", &Fx::loc()).unwrap();
        assert!(!paired.only_home());
        assert!(!Directive::default().only_home());
    }

    #[test]
    fn parse__unterminated_value_is_an_error() {
        let errs = Directive::parse("<!-- bower repo=\"r -->", &Fx::loc()).unwrap_err();
        assert_eq!(errs.len(), 1);
    }

    #[test]
    fn directive__index_key_parses_three_kinds() {
        for kind in IndexKind::all() {
            let d =
                Directive::parse(&format!("<!-- bower index=\"{kind}\" -->"), &Fx::loc()).unwrap();
            assert_eq!(d.index, Some(kind));
        }
        assert_eq!(
            IndexKind::all().map(|k| k.to_string()),
            ["failures", "steps", "files"]
        );
    }

    #[test]
    fn directive__index_play_is_a_bad_value() {
        let errs = Directive::parse("<!-- bower index=\"play\" -->", &Fx::loc()).unwrap_err();
        assert!(matches!(
            errs.0.first(),
            Some(BowerError::BadValue { key, value, .. }) if key == "index" && value == "play"
        ));
    }

    #[test]
    fn only_index__allows_repo_and_nothing_else() {
        let p = |s: &str| Directive::parse(s, &Fx::loc()).unwrap();
        assert!(p("<!-- bower index=\"steps\" -->").only_index());
        assert!(p("<!-- bower index=\"steps\" repo=\"r\" -->").only_index());
        assert!(!p("<!-- bower index=\"steps\" file=\"a.rs\" -->").only_index());
        assert!(!p("<!-- bower index=\"steps\" home=\"cover\" -->").only_index());
        assert!(!Directive::default().only_index());
    }

    #[test]
    fn op__display_from_str_round_trips() {
        for op in Op::all() {
            assert_eq!(op.to_string().parse::<Op>().unwrap(), op);
        }
        for e in Expect::all() {
            assert_eq!(e.to_string().parse::<Expect>().unwrap(), e);
        }
        for c in Capture::all() {
            assert_eq!(c.to_string().parse::<Capture>().unwrap(), c);
        }
        for h in HomeKind::all() {
            assert_eq!(h.to_string().parse::<HomeKind>().unwrap(), h);
        }
    }

    #[test]
    fn overlaid_on__self_wins_defaults_fill() {
        let lib = Directive {
            repo: Some("failers".into()),
            file: Some("a.rs".into()),
            ..Directive::default()
        };
        let chapter = Directive {
            file: Some("b.rs".into()),
            ..Directive::default()
        };
        let merged = chapter.overlaid_on(&lib);
        assert_eq!(merged.repo.as_deref(), Some("failers"));
        assert_eq!(merged.file.as_deref(), Some("b.rs"));
    }

    #[test]
    fn parse__line_keys_are_plain_strings() {
        let d = Directive::parse(
            "<!-- bower repo=\"failers\" branch=\"try/lookup-table\" from=\"rank-enum\" merge=\"from-char\" pr=\"Try it\" -->",
            &Fx::loc(),
        )
        .unwrap();
        assert_eq!(d.branch.as_deref(), Some("try/lookup-table"));
        assert_eq!(d.from.as_deref(), Some("rank-enum"));
        assert_eq!(d.merge.as_deref(), Some("from-char"));
        assert_eq!(d.pr.as_deref(), Some("Try it"));
    }

    #[test]
    fn overlaid_on__carries_the_line_keys() {
        let lib = Directive {
            branch: Some("b".into()),
            pr: Some("T".into()),
            ..Directive::default()
        };
        let chapter = Directive {
            merge: Some("m".into()),
            ..Directive::default()
        };
        let merged = chapter.overlaid_on(&lib);
        assert_eq!(merged.branch.as_deref(), Some("b"));
        assert_eq!(merged.merge.as_deref(), Some("m"));
        assert_eq!(merged.pr.as_deref(), Some("T"));
        assert_eq!(merged.from, None);
    }
}
