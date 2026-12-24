//! What a generated repository says about itself to a reader (EPIC-14).
//!
//! `.bower/steps` is `STEPS.md`'s machine-readable twin: per repo, the
//! commands that judge a step and the hands-on patterns; per step, its tag,
//! claim, line, chapter, book URL, which of its files a reader is *given* and
//! which are *theirs* to write, and its exercise. [`Manifest::text`] writes it
//! and [`Manifest::parse`] reads it back — a `String` in, a value out, no
//! format crate (Decision 2). It has `bower.lock`'s shape: one record per
//! line, `key=value` fields, and `{:?}`-quoted strings.
//!
//! [`HandsOn`] is the given/yours/mixed split (Decision 5). It is computed
//! here, from the plan, and written into the manifest, so the author's
//! `verify --hands-on` and the reader's `next --hands-on` cannot disagree.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};

use crate::branch::Line;
use crate::directive::{Expect, Reveal};
use crate::plan::{PlannedStep, RepoPlan};
use crate::step::{Touch, TouchKind};

/// The only manifest version this kernel reads and writes.
pub const MANIFEST_FORMAT: u32 = 1;

/// Where the manifest sits in the final tree.
pub const MANIFEST_PATH: &str = ".bower/steps";

/// Which of a step's changes a hands-on reader is handed rather than asked to
/// write: paths (`dir/`, an exact path, or `*.ext`) and region names.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HandsOnSpec {
    pub files: Vec<String>,
    pub regions: Vec<String>,
}

impl HandsOnSpec {
    /// Does `pattern` name `path`? A trailing `/` is a directory prefix, a
    /// leading `*` a suffix, anything else the exact path.
    #[must_use]
    pub fn matches(pattern: &str, path: &str) -> bool {
        if pattern.ends_with('/') {
            path.starts_with(pattern)
        } else if let Some(suffix) = pattern.strip_prefix('*') {
            path.ends_with(suffix)
        } else {
            path == pattern
        }
    }

    /// Whether one block's write is handed to the reader.
    #[must_use]
    pub fn gives(&self, touch: &Touch) -> bool {
        self.files.iter().any(|p| Self::matches(p, &touch.file))
            || matches!(&touch.kind, TouchKind::Region(r) if self.regions.contains(r))
    }
}

/// A step's files, split for a hands-on reader. Each list is sorted.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HandsOn {
    /// Every write to it is given: Bower lays it down.
    pub given: Vec<String>,
    /// No write to it is given: the reader writes it.
    pub yours: Vec<String>,
    /// Some writes are given and some are not. Refused for hands-on, by name,
    /// and never half-applied (requirement 6).
    pub mixed: Vec<String>,
}

impl HandsOn {
    /// Classify every file `step` writes (Decision 5).
    #[must_use]
    pub fn classify(step: &PlannedStep, spec: &HandsOnSpec) -> HandsOn {
        let mut per_file: BTreeMap<&str, (bool, bool)> = BTreeMap::new();
        for t in &step.touches {
            let e = per_file.entry(t.file.as_str()).or_insert((false, false));
            if spec.gives(t) {
                e.0 = true;
            } else {
                e.1 = true;
            }
        }
        let mut out = HandsOn::default();
        for (file, (given, held)) in per_file {
            let list = match (given, held) {
                (true, false) => &mut out.given,
                (false, _) => &mut out.yours,
                (true, true) => &mut out.mixed,
            };
            list.push(file.to_string());
        }
        out
    }

    /// `step` as a hands-on reader meets it: its tree is `parent`'s with only
    /// the given files laid over it, and it records nothing (its outputs and
    /// REPL cells belong to the book's tree). `None` when there is nothing
    /// to attempt: a reading step, or a mixed one (requirement 6). The first
    /// step's parent is the empty tree.
    #[must_use]
    pub fn attempt(
        step: &PlannedStep,
        parent: Option<&PlannedStep>,
        spec: &HandsOnSpec,
    ) -> Option<PlannedStep> {
        let split = Self::classify(step, spec);
        if split.is_reading() || !split.mixed.is_empty() {
            return None;
        }
        let empty = BTreeMap::new();
        let prev = parent.map_or(&empty, |p| &p.tree.0);
        let mut attempt = step.clone();
        attempt.tree = crate::tree::TreeState(Self::tree(prev, &step.tree.0, &split.given));
        attempt.outputs.clear();
        attempt.repls.clear();
        Some(attempt)
    }

    /// Whether there is anything for a hands-on reader to write.
    #[must_use]
    pub fn is_reading(&self) -> bool {
        self.yours.is_empty() && self.mixed.is_empty()
    }

    /// The hands-on tree: `prev` with only the `given` files of `next` laid
    /// over it. A given file `next` no longer has is removed. Generic over the
    /// file body so the kernel's [`crate::tree::TreeState`] and a reader's git
    /// blobs use one definition.
    #[must_use]
    pub fn tree<V: Clone>(
        prev: &BTreeMap<String, V>,
        next: &BTreeMap<String, V>,
        given: &[String],
    ) -> BTreeMap<String, V> {
        let mut out = prev.clone();
        for path in given {
            match next.get(path) {
                Some(body) => {
                    out.insert(path.clone(), body.clone());
                }
                None => {
                    out.remove(path);
                }
            }
        }
        out
    }
}

/// The sentence that marks a repository as generated, and by which book.
///
/// `STEPS.md` carries it. `bower push` reads it off a remote before it will
/// force-push over one, and `bower-follow start` reads it before it will
/// follow one, so the writer and both readers share this one definition.
pub struct Marker;

impl Marker {
    /// The marker sentence's first line, naming `book_name`.
    #[must_use]
    pub fn line(book_name: &str) -> String {
        format!("This repository is generated from the book *{book_name}*. Do not open")
    }

    /// The book named by a `STEPS.md`, if it carries the marker at all. The
    /// inverse of [`Marker::line`]: `None` means Bower did not write the text.
    #[must_use]
    pub fn book_in(steps_md: &str) -> Option<&str> {
        let after = steps_md.split("generated from the book *").nth(1)?;
        let name = after.split('*').next()?;
        (!name.is_empty()).then_some(name)
    }
}

/// The repo-wide lines of the manifest. Every string comes from the caller:
/// the kernel never sees `bower.toml`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepoHeader {
    pub book: String,
    pub repo: String,
    pub site: Option<String>,
    pub check: String,
    pub verify: String,
    pub given: HandsOnSpec,
    /// Whether the repo opens on an untagged scaffolding commit (step `000`).
    pub scaffolding: bool,
}

/// A strict or plain exercise, as the reader's tool needs it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManifestExercise {
    pub task: String,
    /// The step that carries the answer: `solution=`, else the next step.
    pub answer: String,
    /// The named tests, when the exercise is strict (EPIC-13).
    pub tests: Vec<String>,
    pub reveal: Reveal,
}

/// One step's record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManifestStep {
    pub seq: usize,
    pub id: String,
    pub tag: String,
    pub expect: Expect,
    pub line: Line,
    pub msg: String,
    pub chapter: String,
    pub anchor: String,
    pub url: Option<String>,
    pub hands_on: HandsOn,
    pub exercise: Option<ManifestExercise>,
}

/// `.bower/steps`, parsed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Manifest {
    pub header: RepoHeader,
    pub steps: Vec<ManifestStep>,
}

/// A manifest that could not be read, and the line that says why.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManifestError {
    /// 1-based; `0` when the file ended early.
    pub line: usize,
    pub reason: String,
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{MANIFEST_PATH}:{}: {}", self.line, self.reason)
    }
}

impl std::error::Error for ManifestError {}

impl Manifest {
    /// The manifest for `plan`, written from the plan's own values: tags are
    /// never re-derived, and the exercise comes from the same [`crate::plan::Exercise`]
    /// EPIC-13's trailers do.
    #[must_use]
    pub fn of(plan: &RepoPlan, header: &RepoHeader) -> Manifest {
        let steps = plan
            .steps
            .iter()
            .map(|s| {
                let anchor = format!("step-{}", s.id.0);
                ManifestStep {
                    seq: s.seq,
                    id: s.id.0.clone(),
                    tag: s.tag(),
                    expect: s.expect,
                    line: s.line.clone(),
                    msg: s.msg.clone(),
                    chapter: s.anchor.chapter.clone(),
                    url: Self::book_url(header.site.as_deref(), &s.anchor.chapter, &anchor),
                    anchor,
                    hands_on: HandsOn::classify(s, &header.given),
                    exercise: s.exercise.as_ref().map(|x| ManifestExercise {
                        task: x.task.clone(),
                        answer: x.answer.0.clone(),
                        tests: x.tests.clone(),
                        reveal: x.reveal,
                    }),
                }
            })
            .collect();
        Manifest {
            header: header.clone(),
            steps,
        }
    }

    /// The rendered book's URL for a chapter anchor, when the book declares a
    /// site. No site means no link, rather than a plausible broken one. The
    /// `Book-Url` trailer, `STEPS.md` and the manifest all use this one rule.
    #[must_use]
    pub fn book_url(site: Option<&str>, chapter: &str, anchor: &str) -> Option<String> {
        let site = site?.trim_end_matches('/');
        Some(format!("{site}/{}#{anchor}", Self::html_name(chapter)))
    }

    /// `src/ch03-lints-and-format.md` → `ch03-lints-and-format.html`, matching
    /// what mdBook emits.
    #[must_use]
    pub fn html_name(chapter: &str) -> String {
        let name = chapter.strip_prefix("src/").unwrap_or(chapter);
        match name.strip_suffix(".md") {
            Some(stem) => format!("{stem}.html"),
            None => name.to_string(),
        }
    }

    /// The step by id.
    #[must_use]
    pub fn step(&self, id: &str) -> Option<&ManifestStep> {
        self.steps.iter().find(|s| s.id == id)
    }

    /// The step a tag, id, or zero-padded seq names — what a reader types.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&ManifestStep> {
        self.steps.iter().find(|s| {
            s.id == name || s.tag == name || name.parse::<usize>().is_ok_and(|n| n == s.seq)
        })
    }

    /// The step after `id` on its own line (Decision 11): `seq` is global
    /// across lines, so the next step is the next one *on the same line*. A
    /// branch head has none.
    #[must_use]
    pub fn next_after(&self, id: &str) -> Option<&ManifestStep> {
        let at = self.steps.iter().position(|s| s.id == id)?;
        let line = &self.steps[at].line;
        self.steps[at + 1..].iter().find(|s| &s.line == line)
    }

    /// The step before `id` on its own line, if any.
    #[must_use]
    pub fn prev_before(&self, id: &str) -> Option<&ManifestStep> {
        let at = self.steps.iter().position(|s| s.id == id)?;
        let line = &self.steps[at].line;
        self.steps[..at].iter().rev().find(|s| &s.line == line)
    }

    /// The file's text.
    #[must_use]
    pub fn text(&self) -> String {
        let h = &self.header;
        let mut out = String::new();
        let _ = writeln!(
            out,
            "# {MANIFEST_PATH} — generated by bower; read by bower-follow. Do not edit."
        );
        let _ = writeln!(out, "format {MANIFEST_FORMAT}");
        let _ = writeln!(out, "book {:?}", h.book);
        let _ = writeln!(out, "repo {:?}", h.repo);
        if let Some(site) = &h.site {
            let _ = writeln!(out, "site {site:?}");
        }
        let _ = writeln!(out, "check {:?}", h.check);
        let _ = writeln!(out, "verify {:?}", h.verify);
        for f in &h.given.files {
            let _ = writeln!(out, "given-file {f:?}");
        }
        for r in &h.given.regions {
            let _ = writeln!(out, "given-region {r:?}");
        }
        let _ = writeln!(out);
        if h.scaffolding {
            let _ = writeln!(out, "000 scaffolding");
        }
        for s in &self.steps {
            let _ = write!(
                out,
                "{:03} {} tag={} expect={} line={} chapter={} anchor={}",
                s.seq,
                Self::token(&s.id),
                Self::token(&s.tag),
                s.expect,
                Self::token(&s.line.to_string()),
                Self::token(&s.chapter),
                Self::token(&s.anchor),
            );
            if let Some(url) = &s.url {
                let _ = write!(out, " url={}", Self::token(url));
            }
            for (key, files) in [
                ("given", &s.hands_on.given),
                ("yours", &s.hands_on.yours),
                ("mixed", &s.hands_on.mixed),
            ] {
                for f in files {
                    let _ = write!(out, " {key}={}", Self::token(f));
                }
            }
            let _ = writeln!(out, " msg={:?}", s.msg);
            if let Some(x) = &s.exercise {
                let _ = write!(
                    out,
                    "    exercise answer={} reveal={}",
                    Self::token(&x.answer),
                    x.reveal
                );
                for t in &x.tests {
                    let _ = write!(out, " test={}", Self::token(t));
                }
                let _ = writeln!(out, " task={:?}", x.task);
            }
        }
        out
    }

    /// Parse a manifest. Refuses any `format` but [`MANIFEST_FORMAT`].
    ///
    /// # Errors
    ///
    /// [`ManifestError`] naming the first line that cannot be read, a
    /// missing header line, or an unknown format version.
    pub fn parse(text: &str) -> Result<Manifest, ManifestError> {
        let err = |line: usize, reason: String| ManifestError { line, reason };
        let mut format = None;
        let mut fields: BTreeMap<&str, String> = BTreeMap::new();
        let mut given = HandsOnSpec::default();
        let mut scaffolding = false;
        let mut steps: Vec<ManifestStep> = Vec::new();

        for (i, raw) in text.lines().enumerate() {
            let n = i + 1;
            let line = raw.trim_end();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix("    exercise ") {
                let Some(step) = steps.last_mut() else {
                    return Err(err(n, "an exercise line before any step".into()));
                };
                step.exercise = Some(Self::parse_exercise(rest).map_err(|r| err(n, r))?);
                continue;
            }
            let (head, rest) = line.split_once(' ').unwrap_or((line, ""));
            // `{:03}` pads to three digits; a 1000th step writes four.
            if head.len() >= 3 && head.bytes().all(|b| b.is_ascii_digit()) {
                if format.is_none() {
                    return Err(err(n, "a step before the `format` line".into()));
                }
                if head == "000" {
                    scaffolding = true;
                    continue;
                }
                let seq = head
                    .parse()
                    .map_err(|_| err(n, format!("bad seq `{head}`")))?;
                steps.push(Self::parse_step(seq, rest).map_err(|r| err(n, r))?);
                continue;
            }
            match head {
                "format" => {
                    let v: u32 = rest
                        .parse()
                        .map_err(|_| err(n, format!("bad format `{rest}`")))?;
                    if v != MANIFEST_FORMAT {
                        return Err(err(
                            n,
                            format!(
                                "format {v} is not one this version reads (it reads {MANIFEST_FORMAT}); upgrade bower-follow"
                            ),
                        ));
                    }
                    format = Some(v);
                }
                "book" | "repo" | "site" | "check" | "verify" | "given-file" | "given-region" => {
                    if format.is_none() {
                        return Err(err(n, format!("`{head}` before the `format` line")));
                    }
                    let (v, tail) = Self::unquote(rest).map_err(|r| err(n, r))?;
                    if !tail.trim().is_empty() {
                        return Err(err(n, format!("trailing text after `{head}`")));
                    }
                    match head {
                        "given-file" => given.files.push(v),
                        "given-region" => given.regions.push(v),
                        _ => {
                            fields.insert(head, v);
                        }
                    }
                }
                other => return Err(err(n, format!("unknown record `{other}`"))),
            }
        }

        if format.is_none() {
            return Err(err(0, "no `format` line: not a bower manifest".into()));
        }
        let mut take = |key: &str| {
            fields
                .remove(key)
                .ok_or_else(|| err(0, format!("no `{key}` line")))
        };
        let header = RepoHeader {
            book: take("book")?,
            repo: take("repo")?,
            check: take("check")?,
            verify: take("verify")?,
            site: fields.remove("site"),
            given,
            scaffolding,
        };
        Ok(Manifest { header, steps })
    }

    fn parse_step(seq: usize, rest: &str) -> Result<ManifestStep, String> {
        let (id, mut rest) = Self::value(rest)?;
        let mut step = ManifestStep {
            seq,
            id,
            tag: String::new(),
            expect: Expect::Pass,
            line: Line::Main,
            msg: String::new(),
            chapter: String::new(),
            anchor: String::new(),
            url: None,
            hands_on: HandsOn::default(),
            exercise: None,
        };
        let mut seen_expect = false;
        while !rest.trim_start().is_empty() {
            let (key, value, tail) = Self::field(rest)?;
            rest = tail;
            match key {
                "tag" => step.tag = value,
                "expect" => {
                    step.expect = value.parse().map_err(|v| format!("bad expect `{v}`"))?;
                    seen_expect = true;
                }
                "line" => {
                    step.line = if value == "main" {
                        Line::Main
                    } else {
                        Line::Branch(value)
                    };
                }
                "chapter" => step.chapter = value,
                "anchor" => step.anchor = value,
                "url" => step.url = Some(value),
                "given" => step.hands_on.given.push(value),
                "yours" => step.hands_on.yours.push(value),
                "mixed" => step.hands_on.mixed.push(value),
                "msg" => step.msg = value,
                other => return Err(format!("unknown step key `{other}`")),
            }
        }
        if step.tag.is_empty() || !seen_expect {
            return Err(format!("step `{}` needs a tag and an expect", step.id));
        }
        Ok(step)
    }

    fn parse_exercise(mut rest: &str) -> Result<ManifestExercise, String> {
        let mut x = ManifestExercise {
            task: String::new(),
            answer: String::new(),
            tests: Vec::new(),
            reveal: Reveal::Fold,
        };
        while !rest.trim_start().is_empty() {
            let (key, value, tail) = Self::field(rest)?;
            rest = tail;
            match key {
                "answer" => x.answer = value,
                "reveal" => x.reveal = value.parse().map_err(|v| format!("bad reveal `{v}`"))?,
                "test" => x.tests.push(value),
                "task" => x.task = value,
                other => return Err(format!("unknown exercise key `{other}`")),
            }
        }
        if x.answer.is_empty() {
            return Err("an exercise needs an answer".into());
        }
        Ok(x)
    }

    /// One `key=value` field; returns the rest of the line after it.
    pub(crate) fn field(s: &str) -> Result<(&str, String, &str), String> {
        let s = s.trim_start();
        let (key, after) = s
            .split_once('=')
            .ok_or_else(|| format!("expected `key=value`, found `{s}`"))?;
        if key.contains(char::is_whitespace) {
            return Err(format!("expected `key=value`, found `{s}`"));
        }
        let (value, tail) = Self::value(after)?;
        Ok((key, value, tail))
    }

    /// A bare token, or a `{:?}`-quoted string.
    pub(crate) fn value(s: &str) -> Result<(String, &str), String> {
        let s = s.trim_start();
        if s.starts_with('"') {
            Self::unquote(s)
        } else {
            let end = s.find(char::is_whitespace).unwrap_or(s.len());
            if end == 0 {
                return Err("a value is missing".into());
            }
            Ok((s[..end].to_string(), &s[end..]))
        }
    }

    /// A value as written: bare when it is plainly one token, quoted otherwise.
    pub(crate) fn token(s: &str) -> String {
        let bare = !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "._/-:+@#%,~".contains(c))
            && !s.starts_with('"');
        if bare {
            s.to_string()
        } else {
            format!("{s:?}")
        }
    }

    /// Read one `{:?}`-quoted string from the front of `s`: the inverse of
    /// `str`'s `Debug` (`\"`, `\\`, `\n`, `\r`, `\t`, `\0`, `\'`, `\u{…}`).
    fn unquote(s: &str) -> Result<(String, &str), String> {
        let s = s.trim_start();
        let mut chars = s.char_indices();
        if chars.next().map(|(_, c)| c) != Some('"') {
            return Err(format!("expected a quoted string, found `{s}`"));
        }
        let mut out = String::new();
        while let Some((i, c)) = chars.next() {
            match c {
                '"' => return Ok((out, &s[i + 1..])),
                '\\' => {
                    let Some((_, e)) = chars.next() else { break };
                    match e {
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        '0' => out.push('\0'),
                        '\\' | '"' | '\'' => out.push(e),
                        'u' => {
                            if chars.next().map(|(_, c)| c) != Some('{') {
                                return Err("bad `\\u` escape".into());
                            }
                            let mut hex = String::new();
                            loop {
                                match chars.next() {
                                    Some((_, '}')) => break,
                                    Some((_, h)) if h.is_ascii_hexdigit() => hex.push(h),
                                    _ => return Err("bad `\\u` escape".into()),
                                }
                            }
                            let ch = u32::from_str_radix(&hex, 16)
                                .ok()
                                .and_then(char::from_u32)
                                .ok_or("bad `\\u` escape")?;
                            out.push(ch);
                        }
                        other => return Err(format!("unknown escape `\\{other}`")),
                    }
                }
                c => out.push(c),
            }
        }
        Err("an unclosed quoted string".into())
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod follow_tests {
    use super::*;
    use crate::prelude::{BookPlan, BookSource, Chapter, RepoCatalog};

    struct Fx;

    impl Fx {
        /// ch04 of the sample book in miniature: a test region, then the
        /// implementation region of the same file, then a test appended.
        fn plan() -> RepoPlan {
            let text = concat!(
                "<!-- bower repo=\"r\" file=\"Cargo.toml\" step=\"init\" -->\n",
                "```toml\n[package]\nname = \"r\"\n```\n",
                "<!-- bower repo=\"r\" file=\"src/lib.rs\" step=\"init\" -->\n",
                "```rust\n// bower:begin greet\n// bower:end greet\n// bower:begin tests\n// bower:end tests\n```\n",
                "<!-- bower repo=\"r\" file=\"src/lib.rs\" op=\"region\" region=\"tests\" step=\"test-that-fails\" expect=\"test_fail\" exercise=\"Make the test pass\" tests=\"greets\" -->\n",
                "```rust\n#[test]\nfn greets() {}\n```\n",
                "<!-- bower repo=\"r\" file=\"src/lib.rs\" op=\"region\" region=\"greet\" step=\"test-that-passes\" -->\n",
                "```rust\npub fn greet() {}\n```\n",
                "<!-- bower repo=\"r\" file=\"src/lib.rs\" op=\"region\" region=\"greet\" step=\"both\" msg=\"feat: greet | and test it\" -->\n",
                "```rust\npub fn greet() { }\n```\n",
                "<!-- bower repo=\"r\" file=\"src/lib.rs\" op=\"region\" region=\"tests\" step=\"both\" -->\n",
                "```rust\n#[test]\nfn greets() { }\n```\n",
            );
            let book = BookSource::from_chapters(vec![Chapter::new("src/ch04.md", text)]);
            BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"]))
                .unwrap()
                .repos
                .remove(0)
        }

        /// The `bower` CLI's default given set (`DEFAULT_GIVEN`).
        fn spec() -> HandsOnSpec {
            HandsOnSpec {
                files: ["Cargo.toml", "Cargo.lock", "tests/", "benches/"]
                    .map(String::from)
                    .to_vec(),
                regions: vec!["tests".to_string()],
            }
        }

        fn header() -> RepoHeader {
            RepoHeader {
                book: "hello".into(),
                repo: "r".into(),
                site: Some("https://example.test/hello/".into()),
                check: "cargo check".into(),
                verify: "cargo test".into(),
                given: Fx::spec(),
                scaffolding: true,
            }
        }
    }

    #[test]
    fn classify__region_tests_is_given_and_region_greet_is_yours() {
        let plan = Fx::plan();
        let spec = Fx::spec();
        let fails = HandsOn::classify(&plan.steps[1], &spec);
        assert_eq!(fails.given, vec!["src/lib.rs"]);
        assert!(fails.yours.is_empty() && fails.mixed.is_empty());
        let passes = HandsOn::classify(&plan.steps[2], &spec);
        assert_eq!(passes.yours, vec!["src/lib.rs"]);
        // init: Cargo.toml is given by path; lib.rs is a whole-file write.
        let init = HandsOn::classify(&plan.steps[0], &spec);
        assert_eq!(init.given, vec!["Cargo.toml"]);
        assert_eq!(init.yours, vec!["src/lib.rs"]);
    }

    #[test]
    fn attempt__is_the_parents_tree_plus_the_given_files() {
        let plan = Fx::plan();
        let spec = Fx::spec();
        // test-that-passes: everything is the reader's, so its tree is the
        // exercise's, untouched.
        let passes = HandsOn::attempt(&plan.steps[2], Some(&plan.steps[1]), &spec).unwrap();
        assert_eq!(passes.tree, plan.steps[1].tree);
        assert!(passes.outputs.is_empty() && passes.repls.is_empty());
        // init: Cargo.toml is laid down over nothing; lib.rs is the reader's.
        let init = HandsOn::attempt(&plan.steps[0], None, &spec).unwrap();
        assert_eq!(
            init.tree.0.keys().collect::<Vec<_>>(),
            [&"Cargo.toml".to_string()]
        );
        // Reading (all given) and mixed steps have nothing to attempt.
        assert!(HandsOn::attempt(&plan.steps[1], Some(&plan.steps[0]), &spec).is_none());
        assert!(HandsOn::attempt(&plan.steps[3], Some(&plan.steps[2]), &spec).is_none());
    }

    #[test]
    fn classify__two_regions_of_one_file_split_is_mixed() {
        let plan = Fx::plan();
        let both = HandsOn::classify(&plan.steps[3], &Fx::spec());
        assert_eq!(both.mixed, vec!["src/lib.rs"]);
        assert!(!both.is_reading());
    }

    #[test]
    fn hands_on_tree__all_given_is_next_and_none_given_is_prev() {
        let prev: BTreeMap<String, u8> = [("a".into(), 1), ("b".into(), 1)].into();
        let next: BTreeMap<String, u8> = [("a".into(), 2), ("c".into(), 2)].into();
        let changed: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
        assert_eq!(HandsOn::tree(&prev, &next, &changed), next);
        assert_eq!(HandsOn::tree(&prev, &next, &[]), prev);
        let only_c = HandsOn::tree(&prev, &next, &["c".to_string()]);
        assert_eq!(
            only_c,
            [("a".into(), 1), ("b".into(), 1), ("c".into(), 2)].into()
        );
    }

    #[test]
    fn spec__patterns_are_prefix_suffix_or_exact() {
        assert!(HandsOnSpec::matches("tests/", "tests/it.rs"));
        assert!(!HandsOnSpec::matches("tests/", "src/tests.rs"));
        assert!(HandsOnSpec::matches("*.toml", "rust-toolchain.toml"));
        assert!(HandsOnSpec::matches("Cargo.toml", "Cargo.toml"));
        assert!(!HandsOnSpec::matches("Cargo.toml", "sub/Cargo.toml"));
    }

    #[test]
    fn manifest__round_trips() {
        let m = Manifest::of(&Fx::plan(), &Fx::header());
        let text = m.text();
        assert_eq!(Manifest::parse(&text).unwrap(), m, "{text}");
    }

    #[test]
    fn manifest__a_four_digit_step_number_parses() {
        let text = Manifest::of(&Fx::plan(), &Fx::header()).text();
        let line = text.lines().find(|l| l.starts_with("001 ")).unwrap();
        let big = text.replace(line, &line.replacen("001 ", "1000 ", 1));
        let m = Manifest::parse(&big).unwrap();
        assert_eq!(m.steps[0].seq, 1000, "{big}");
    }

    #[test]
    fn manifest__pipe_in_a_subject_survives() {
        let m = Manifest::of(&Fx::plan(), &Fx::header());
        let s = m.step("both").unwrap();
        assert_eq!(s.msg, "feat: greet | and test it");
        let back = Manifest::parse(&m.text()).unwrap();
        assert_eq!(back.step("both"), Some(s));
    }

    #[test]
    fn manifest__carries_the_exercise_and_its_answer() {
        let m = Manifest::of(&Fx::plan(), &Fx::header());
        let x = m.step("test-that-fails").unwrap().exercise.clone().unwrap();
        assert_eq!(x.answer, "test-that-passes");
        assert_eq!(x.tests, vec!["greets"]);
        assert_eq!(x.task, "Make the test pass");
        let text = m.text();
        assert!(
            text.contains("    exercise answer=test-that-passes reveal=fold test=greets task=\"Make the test pass\""),
            "{text}"
        );
    }

    #[test]
    fn html_name__matches_what_mdbook_emits() {
        assert_eq!(
            Manifest::html_name("src/ch03-lints-and-format.md"),
            "ch03-lints-and-format.html"
        );
    }

    #[test]
    fn manifest__urls_follow_the_book_url_rule() {
        let m = Manifest::of(&Fx::plan(), &Fx::header());
        assert_eq!(
            m.steps[1].url.as_deref(),
            Some("https://example.test/hello/ch04.html#step-test-that-fails")
        );
        let mut h = Fx::header();
        h.site = None;
        assert!(
            Manifest::of(&Fx::plan(), &h)
                .steps
                .iter()
                .all(|s| s.url.is_none())
        );
    }

    #[test]
    fn marker__line_and_book_in_are_inverses() {
        let md = format!("# Steps\n\n{}\npull requests here.\n", Marker::line("hp"));
        assert_eq!(Marker::book_in(&md), Some("hp"));
        assert_eq!(Marker::book_in("# A real project\n"), None);
        assert_eq!(Marker::book_in("generated from the book **"), None);
    }

    #[test]
    fn manifest__unknown_format_version_is_refused() {
        let e = Manifest::parse("format 2\nbook \"b\"\n").unwrap_err();
        assert_eq!(e.line, 1);
        assert!(e.reason.contains("upgrade bower-follow"), "{e}");
        let e = Manifest::parse("# nothing\n").unwrap_err();
        assert!(e.reason.contains("not a bower manifest"), "{e}");
    }

    #[test]
    fn manifest__a_bad_line_is_located() {
        let text = Manifest::of(&Fx::plan(), &Fx::header()).text();
        let broken = text.replacen("expect=test_fail", "expect=sometimes", 1);
        let e = Manifest::parse(&broken).unwrap_err();
        let at = broken
            .lines()
            .position(|l| l.contains("sometimes"))
            .unwrap()
            + 1;
        assert_eq!(e.line, at, "{e}");
    }

    #[test]
    fn manifest__next_walks_one_line() {
        let m = Manifest::of(&Fx::plan(), &Fx::header());
        assert_eq!(m.next_after("init").unwrap().id, "test-that-fails");
        assert_eq!(m.prev_before("test-that-fails").unwrap().id, "init");
        assert!(m.next_after("both").is_none());
        assert_eq!(m.find("002").unwrap().id, "test-that-fails");
        assert_eq!(
            m.find("step-002-test-that-fails").unwrap().id,
            "test-that-fails"
        );
    }

    #[test]
    fn quoting__every_debug_escape_reads_back() {
        for s in [
            "plain",
            "a \"q\"",
            "tab\there",
            "nl\nx",
            "back\\slash",
            "nul\0",
            "bell\u{7}",
            "é ü 🦀",
            "",
        ] {
            let quoted = format!("{s:?}");
            let (back, rest) = Manifest::unquote(&quoted).unwrap();
            assert_eq!(back, s);
            assert_eq!(rest, "");
        }
    }
}
