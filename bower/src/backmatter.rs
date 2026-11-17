//! Generated back matter (EPIC-12): what each `index="…"` placement becomes.
//!
//! The rows are the kernel's ([`BackMatter`]); this module only writes them
//! down, per target. Every index goes through the same seam as a home block
//! ([`Renders`]), so html, epub, and pdf say the same thing and differ only
//! in how a link is written.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use bower_core::prelude::{
    BackMatter, BookPlan, BookSource, Failure, FileEvent, IndexKind, IndexPlacement, RepoName,
    StepRef,
};

use crate::config::LinkTemplates;
use crate::home::Home;
use crate::publish::Target;
use crate::render::{Renders, StepText};

/// The three indices, written for one target.
pub struct Indices<'a> {
    bm: BackMatter,
    links: &'a BTreeMap<String, LinkTemplates>,
    target: Target,
}

impl<'a> Indices<'a> {
    /// One render per `index="…"` placement in `plan`, keyed by its
    /// directive's line. The back matter is folded once, whatever the number
    /// of placements.
    #[must_use]
    pub fn renders(
        book: &BookSource,
        plan: &BookPlan,
        links: &'a BTreeMap<String, LinkTemplates>,
        target: Target,
    ) -> Renders {
        let mut out = Renders::default();
        if plan.indices.is_empty() {
            return out;
        }
        let me = Self {
            bm: BackMatter::new(book, plan),
            links,
            target,
        };
        for p in &plan.indices {
            out.insert(&p.loc.chapter, p.loc.line, me.render(p));
        }
        out
    }

    /// What one placement says.
    fn render(&self, p: &IndexPlacement) -> String {
        let at = p.loc.chapter.as_str();
        let repos = self.repos(p.repo.as_ref());
        let sectioned = repos.len() > 1;
        let mut out: Vec<String> = Vec::new();
        for repo in &repos {
            let body = match p.kind {
                IndexKind::Failures => self.failure_index(repo, at),
                IndexKind::Steps => self.step_index(repo, at),
                IndexKind::Files => self.file_index(repo, at, sectioned),
            };
            let Some(body) = body else { continue };
            if !out.is_empty() {
                out.push(String::new());
            }
            if sectioned {
                out.push(format!("### {}", repo.0));
                out.push(String::new());
            }
            out.extend(body);
        }
        if out.is_empty() {
            out.push(
                match p.kind {
                    IndexKind::Failures => "This book declares no failures.",
                    IndexKind::Steps => "This book has no steps.",
                    IndexKind::Files => "This book writes no files.",
                }
                .to_string(),
            );
        }
        out.join("\n")
    }

    /// The repos a placement covers, in catalog order.
    fn repos(&self, only: Option<&RepoName>) -> Vec<RepoName> {
        let mut repos: Vec<RepoName> = Vec::new();
        for s in &self.bm.steps {
            if only.is_none_or(|r| r == &s.repo) && repos.last() != Some(&s.repo) {
                repos.push(s.repo.clone());
            }
        }
        repos
    }

    /// Every step of `repo`, in `seq` order. `None` when it has none.
    fn step_index(&self, repo: &RepoName, at: &str) -> Option<Vec<String>> {
        let rows: Vec<String> = self
            .bm
            .steps
            .iter()
            .filter(|s| &s.repo == repo)
            .map(|s| {
                format!(
                    "| {} | {} | {} | {} |",
                    self.step_cell(s, at),
                    s.expect,
                    Self::cell(&s.chapter_title),
                    Self::cell(&s.msg)
                )
            })
            .collect();
        Self::table("| Step | Expect | Chapter | Subject |", rows)
    }

    /// Every declared failure of `repo`, with what its recorded output shows
    /// (EPIC-11); then, when any shows a rustc error code, the same failures
    /// by code. `None` when the repo declares no failure.
    fn failure_index(&self, repo: &RepoName, at: &str) -> Option<Vec<String>> {
        let mine: Vec<&Failure> = self
            .bm
            .failures
            .iter()
            .filter(|f| &self.bm.steps[f.step].repo == repo)
            .collect();
        let rows: Vec<String> = mine
            .iter()
            .map(|f| {
                let s = &self.bm.steps[f.step];
                let mut what = Self::cell(&s.msg);
                if s.exercise {
                    what.push_str(" · exercise");
                }
                let shows: Vec<String> = f
                    .evidence
                    .codes
                    .iter()
                    .map(|c| self.code(&s.repo, c))
                    .chain(f.evidence.lints.iter().map(|l| self.lint(&s.repo, l)))
                    .chain(f.evidence.tests.iter().map(|t| format!("test `{t}`")))
                    .collect();
                format!(
                    "| {} | {} | {} | {what} | {} |",
                    self.step_cell(s, at),
                    s.expect,
                    Self::cell(&s.chapter_title),
                    shows.join(" · ")
                )
            })
            .collect();
        let mut out = Self::table("| Step | Expect | Chapter | What fails | Shows |", rows)?;
        let mut by_code: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        let mut by_lint: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        let mut uncoded = Vec::new();
        for f in &mine {
            if f.evidence.codes.is_empty() && f.evidence.lints.is_empty() {
                uncoded.push(f.step);
            }
            for c in &f.evidence.codes {
                by_code.entry(c).or_default().push(f.step);
            }
            for l in &f.evidence.lints {
                by_lint.entry(l).or_default().push(f.step);
            }
        }
        if by_code.is_empty() && by_lint.is_empty() {
            return Some(out);
        }
        let steps = |idx: &[usize]| {
            idx.iter()
                .map(|i| self.step_link(&self.bm.steps[*i], at))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut rows: Vec<String> = by_code
            .iter()
            .map(|(code, idx)| format!("| {} | {} |", self.code(repo, code), steps(idx)))
            .chain(
                by_lint
                    .iter()
                    .map(|(lint, idx)| format!("| {} | {} |", self.lint(repo, lint), steps(idx))),
            )
            .collect();
        if !uncoded.is_empty() {
            rows.push(format!("| No error code or lint | {} |", steps(&uncoded)));
        }
        out.push(String::new());
        out.push("**By error code or lint**".to_string());
        out.push(String::new());
        out.extend(Self::table("| Code | Steps |", rows)?);
        Some(out)
    }

    /// A denied lint as code text: a `clippy::` lint linked through the
    /// repo's `lint` template, a rustc lint plain (its page depends on its
    /// default level, which the output does not say).
    fn lint(&self, repo: &RepoName, lint: &str) -> String {
        let template = self.links.get(&repo.0).and_then(|l| l.lint.as_deref());
        match (lint.strip_prefix("clippy::"), template) {
            (Some(name), Some(template)) => {
                format!("[`{lint}`]({})", template.replace("{lint}", name))
            }
            _ => format!("`{lint}`"),
        }
    }

    /// A rustc error code, linked through the repo's `error_code` template
    /// (EPIC-11), or plain when it declares none.
    fn code(&self, repo: &RepoName, code: &str) -> String {
        match self
            .links
            .get(&repo.0)
            .and_then(|l| l.error_code.as_deref())
        {
            Some(template) => format!("[{code}]({})", template.replace("{code}", code)),
            None => code.to_string(),
        }
    }

    /// One `###` per path `repo` ever held, each event a row. `None` when
    /// the repo writes no file. Under a per-repo section (`sectioned`) a path
    /// is a `####`.
    fn file_index(&self, repo: &RepoName, at: &str, sectioned: bool) -> Option<Vec<String>> {
        let heading = if sectioned { "####" } else { "###" };
        let mut out = Vec::new();
        for bio in self.bm.files.iter().filter(|b| &b.repo == repo) {
            if !out.is_empty() {
                out.push(String::new());
            }
            out.push(format!("{heading} `{}`", bio.path));
            out.push(String::new());
            out.push("| | Step | Chapter | Subject |".to_string());
            out.push("|---|---|---|---|".to_string());
            for (event, i) in &bio.events {
                let s = &self.bm.steps[*i];
                let word = match event {
                    FileEvent::Created => "created",
                    FileEvent::Changed => "changed",
                    FileEvent::Deleted => "deleted",
                };
                out.push(format!(
                    "| {word} | {} | {} | {} |",
                    self.step_cell(s, at),
                    Self::cell(&s.chapter_title),
                    Self::cell(&s.msg)
                ));
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// The step's tag, linked to its anchor in the book; and, when its repo
    /// declares a `tree` template, to the repository at that tag. A repo
    /// without one gets no guessed URL.
    fn step_cell(&self, s: &StepRef, at: &str) -> String {
        let mut cell = self.step_link(s, at);
        let tree = self.links.get(&s.repo.0).and_then(|l| l.tree.as_deref());
        if let Some(url) = StepText::subst(tree, &s.tag, None) {
            let _ = write!(cell, " · [code]({url})");
        }
        cell
    }

    /// The step's tag, linked to its anchor in the book, and in the PDF its
    /// page.
    fn step_link(&self, s: &StepRef, at: &str) -> String {
        let anchor = format!("step-{}", s.id);
        let href = match self.target {
            Target::Html => format!("{}#{anchor}", Home::link(at, &s.anchor.chapter)),
            Target::Epub | Target::Pdf => format!("#{anchor}"),
        };
        let mut cell = format!("[`{}`]({href})", s.tag);
        // Print is the one place a reader follows a reference by hand, so
        // the PDF says which page: raw Typst, which pandoc passes through.
        if self.target == Target::Pdf {
            let _ = write!(
                cell,
                " · p. `#context counter(page).at(<{anchor}>).first()`{{=typst}}"
            );
        }
        cell
    }

    /// A header and its rows, or `None` for no rows.
    fn table(header: &str, rows: Vec<String>) -> Option<Vec<String>> {
        if rows.is_empty() {
            return None;
        }
        let columns = header.matches('|').count() - 1;
        let mut out = vec![header.to_string(), format!("|{}", "---|".repeat(columns))];
        out.extend(rows);
        Some(out)
    }

    /// Text that must stay inside one table cell.
    fn cell(text: &str) -> String {
        text.replace('|', "\\|")
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod tests {
    use std::collections::BTreeMap;

    use bower_core::prelude::{BookPlan, BookSource, Chapter, RepoCatalog};

    use super::*;
    use crate::config::LinkTemplates;
    use crate::publish::Target;

    struct Fx;

    impl Fx {
        const CH01: &'static str = "\
# Tests, and failing on purpose

<!-- bower repo=\"failers\" step=\"init\" file=\"src/lib.rs\" -->
```rust
pub fn a() {}
```

<!-- bower repo=\"failers\" step=\"wont-compile\" file=\"src/scratch.rs\" expect=\"compile_fail\" msg=\"feat: scratch | broken\" -->
```rust
let n: u32 = \"42\";
```

<!-- bower repo=\"failers\" output=\"check\" -->
```text
error[E0308]: mismatched types
error: could not compile `failers`
```

<!-- bower repo=\"failers\" step=\"fixed\" file=\"src/scratch.rs\" op=\"replace\" -->
```rust
let n: u32 = 42;
```

<!-- bower repo=\"failers\" step=\"red\" file=\"tests/t.rs\" expect=\"test_fail\" exercise=\"Make it pass\" -->
```rust
#[test] fn t() { panic!() }
```

<!-- bower repo=\"failers\" output=\"verify\" -->
```text
test tests::t ... FAILED
```

<!-- bower repo=\"failers\" step=\"green\" file=\"tests/t.rs\" op=\"replace\" -->
```rust
#[test] fn t() {}
```

<!-- bower repo=\"failers\" step=\"drop\" op=\"delete\" file=\"src/scratch.rs\" -->

<!-- bower repo=\"failers\" step=\"linted\" file=\"src/l.rs\" expect=\"compile_fail\" -->
```rust
fn l() { None::<u8>.unwrap(); let x = 1; }
```

<!-- bower repo=\"failers\" output=\"check\" -->
```text
error: used `unwrap()` on an `Option` value
  = note: `-D clippy::unwrap-used` implied by `-D warnings`
error: unused variable: `x`
  = note: `#[deny(unused_variables)]` on by default
```
";

        const BACK: &'static str = "\
# Back matter

## Failures

<!-- bower index=\"failures\" -->

## Steps

<!-- bower index=\"steps\" -->

## Files

<!-- bower index=\"files\" -->
";

        fn book(back: &str) -> BookSource {
            BookSource::from_chapters(vec![
                Chapter::new("src/ch01-tests.md", Self::CH01),
                Chapter::new("src/appendix/back.md", back),
            ])
        }

        fn plan(book: &BookSource) -> BookPlan {
            BookPlan::resolve(book, &RepoCatalog::from_names(&["failers"])).unwrap()
        }

        fn links(tree: bool) -> BTreeMap<String, LinkTemplates> {
            let mut m = BTreeMap::new();
            m.insert(
                "failers".to_string(),
                LinkTemplates {
                    tree: tree.then(|| "https://x.invalid/tree/{tag}".to_string()),
                    error_code: tree.then(|| "https://x.invalid/errors/{code}.html".to_string()),
                    lint: tree.then(|| "https://x.invalid/lints#{lint}".to_string()),
                    ..LinkTemplates::default()
                },
            );
            m
        }

        /// The back chapter, rendered for `target`.
        fn rendered(back: &str, target: Target, tree: bool) -> String {
            let book = Self::book(back);
            let plan = Self::plan(&book);
            let links = Self::links(tree);
            let renders = Indices::renders(&book, &plan, &links, target);
            renders.chapter(back, "src/appendix/back.md", &plan, &links, target)
        }

        /// The section of `text` under `## heading`, up to the next one.
        fn section<'t>(text: &'t str, heading: &str) -> &'t str {
            let start = text.find(&format!("## {heading}\n")).unwrap();
            let rest = &text[start + heading.len() + 4..];
            &rest[..rest.find("\n## ").unwrap_or(rest.len())]
        }
    }

    #[test]
    fn render__index_placement_becomes_the_index() {
        let out = Fx::rendered(Fx::BACK, Target::Html, false);
        assert!(!out.contains("bower index="), "{out}");
        assert!(
            out.contains("| Step | Expect | Chapter | What fails | Shows |"),
            "{out}"
        );
        assert!(
            out.contains("| Step | Expect | Chapter | Subject |"),
            "{out}"
        );
        assert!(out.contains("### `src/scratch.rs`"), "{out}");
    }

    #[test]
    fn render__failure_index_lists_exactly_the_failures() {
        let out = Fx::rendered(Fx::BACK, Target::Html, false);
        let failures = Fx::section(&out, "Failures");
        let rows: Vec<&str> = failures.lines().filter(|l| l.starts_with("| [")).collect();
        assert_eq!(rows.len(), 3, "{failures}");
        assert!(rows[2].contains("step-007-linted"), "{failures}");
        assert!(rows[0].contains("step-002-wont-compile"), "{failures}");
        assert!(rows[0].contains("| compile_fail |"), "{failures}");
        assert!(rows[1].contains("step-004-red"), "{failures}");
        assert!(
            rows[1].contains("exercise"),
            "an exercise is flagged: {failures}"
        );
    }

    #[test]
    fn render__a_pipe_in_a_subject_does_not_split_its_cell() {
        let out = Fx::rendered(Fx::BACK, Target::Html, false);
        assert!(out.contains("feat: scratch \\| broken"), "{out}");
    }

    #[test]
    fn render__step_index_lists_every_step_once() {
        let out = Fx::rendered(Fx::BACK, Target::Html, false);
        let steps = Fx::section(&out, "Steps");
        let rows: Vec<&str> = steps.lines().filter(|l| l.starts_with("| [")).collect();
        assert_eq!(rows.len(), 7, "{steps}");
        assert!(rows[5].contains("step-006-drop"), "{steps}");
    }

    #[test]
    fn render__html_links_are_relative_md_with_the_step_anchor() {
        let out = Fx::rendered(Fx::BACK, Target::Html, false);
        assert!(
            out.contains("[`step-002-wont-compile`](../ch01-tests.md#step-wont-compile)"),
            "{out}"
        );
    }

    #[test]
    fn render__epub_and_pdf_link_by_fragment() {
        for target in [Target::Epub, Target::Pdf] {
            let out = Fx::rendered(Fx::BACK, target, false);
            assert!(
                out.contains("[`step-002-wont-compile`](#step-wont-compile)"),
                "{target:?}: {out}"
            );
        }
    }

    #[test]
    fn render__failure_rows_show_their_codes_and_tests() {
        let out = Fx::rendered(Fx::BACK, Target::Html, false);
        let failures = Fx::section(&out, "Failures");
        let rows: Vec<&str> = failures.lines().filter(|l| l.starts_with("| [")).collect();
        assert!(rows[0].ends_with("| E0308 |"), "{failures}");
        assert!(rows[1].ends_with("| test `tests::t` |"), "{failures}");
    }

    #[test]
    fn render__by_error_code_links_the_error_index_and_lists_the_uncoded() {
        let out = Fx::rendered(Fx::BACK, Target::Html, true);
        let failures = Fx::section(&out, "Failures");
        let by = &failures[failures.find("**By error code or lint**").unwrap()..];
        assert!(by.contains("| Code | Steps |"), "{by}");
        assert!(
            by.contains("| [E0308](https://x.invalid/errors/E0308.html) | [`step-002-wont-compile`](../ch01-tests.md#step-wont-compile)"),
            "{by}"
        );
        assert!(
            by.contains("| No error code or lint | [`step-004-red`]"),
            "{by}"
        );
        // A by-code cell names steps, nothing else: the code links are in
        // the table above, and a list of steps and links reads ambiguously.
        assert!(!by.contains("[code]("), "{by}");
    }

    #[test]
    fn render__failure_rows_show_their_denied_lints() {
        let out = Fx::rendered(Fx::BACK, Target::Html, false);
        let failures = Fx::section(&out, "Failures");
        let row = failures
            .lines()
            .find(|l| l.contains("`step-007-linted`"))
            .unwrap();
        assert!(
            row.ends_with("| `clippy::unwrap_used` · `unused_variables` |"),
            "{row}"
        );
    }

    #[test]
    fn render__a_clippy_lint_links_through_the_lint_template_and_rustc_lints_stay_plain() {
        let out = Fx::rendered(Fx::BACK, Target::Html, true);
        let failures = Fx::section(&out, "Failures");
        let by = &failures[failures.find("**By error code or lint**").unwrap()..];
        assert!(
            by.contains("| [`clippy::unwrap_used`](https://x.invalid/lints#unwrap_used) | [`step-007-linted`]"),
            "{by}"
        );
        assert!(
            by.contains("| `unused_variables` | [`step-007-linted`]"),
            "{by}"
        );
        // A lint is a key beside the codes, so the linted step is not uncoded.
        let uncoded = by
            .lines()
            .find(|l| l.starts_with("| No error code or lint |"))
            .unwrap();
        assert!(!uncoded.contains("linted"), "{uncoded}");
    }

    #[test]
    fn render__a_code_without_an_error_template_is_plain() {
        let out = Fx::rendered(Fx::BACK, Target::Html, false);
        assert!(out.contains("| E0308 | [`step-002-wont-compile`]"), "{out}");
    }

    #[test]
    fn render__pdf_rows_carry_a_page_number() {
        let out = Fx::rendered(Fx::BACK, Target::Pdf, false);
        assert!(
            out.contains("p. `#context counter(page).at(<step-wont-compile>).first()`{=typst}"),
            "{out}"
        );
        for target in [Target::Html, Target::Epub] {
            let out = Fx::rendered(Fx::BACK, target, false);
            assert!(!out.contains("{=typst}"), "{target:?}: {out}");
        }
    }

    #[test]
    fn render__a_repo_with_a_tree_template_links_the_tag() {
        let out = Fx::rendered(Fx::BACK, Target::Html, true);
        assert!(
            out.contains("[code](https://x.invalid/tree/step-002-wont-compile)"),
            "{out}"
        );
    }

    #[test]
    fn render__a_repo_without_a_tree_template_gets_no_tag_link() {
        let out = Fx::rendered(Fx::BACK, Target::Html, false);
        assert!(!out.contains("[code]("), "{out}");
        assert!(!out.contains("https://"), "{out}");
    }

    #[test]
    fn render__file_index_reads_created_changed_deleted() {
        let out = Fx::rendered(Fx::BACK, Target::Html, false);
        let files = Fx::section(&out, "Files");
        let scratch = &files[files.find("### `src/scratch.rs`").unwrap()..];
        let scratch = &scratch[..scratch[1..].find("### ").map_or(scratch.len(), |i| i + 1)];
        let events: Vec<&str> = scratch
            .lines()
            .filter(|l| {
                l.starts_with("| created")
                    || l.starts_with("| changed")
                    || l.starts_with("| deleted")
            })
            .collect();
        assert_eq!(events.len(), 3, "{scratch}");
        assert!(
            events[0].starts_with("| created |") && events[0].contains("step-002-wont-compile")
        );
        assert!(events[1].starts_with("| changed |") && events[1].contains("step-003-fixed"));
        assert!(events[2].starts_with("| deleted |") && events[2].contains("step-006-drop"));
    }

    #[test]
    fn render__empty_failure_index_says_so() {
        let book = BookSource::from_chapters(vec![
            Chapter::new(
                "src/ch01.md",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            ),
            Chapter::new("src/back.md", "<!-- bower index=\"failures\" -->\n"),
        ]);
        let plan = Fx::plan(&book);
        let links = Fx::links(false);
        let renders = Indices::renders(&book, &plan, &links, Target::Html);
        let out = renders.chapter(
            "<!-- bower index=\"failures\" -->\n",
            "src/back.md",
            &plan,
            &links,
            Target::Html,
        );
        assert_eq!(out.trim(), "This book declares no failures.");
    }

    #[test]
    fn render__a_multi_repo_index_has_a_section_per_repo() {
        let book = BookSource::from_chapters(vec![
            Chapter::new(
                "src/ch01.md",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"winners\" file=\"b.rs\" -->\n```rust\ny\n```\n",
            ),
            Chapter::new(
                "src/back.md",
                "<!-- bower index=\"steps\" -->\n<!-- bower index=\"steps\" repo=\"winners\" -->\n",
            ),
        ]);
        let plan =
            BookPlan::resolve(&book, &RepoCatalog::from_names(&["failers", "winners"])).unwrap();
        let links = BTreeMap::new();
        let renders = Indices::renders(&book, &plan, &links, Target::Html);
        let whole = renders.get("src/back.md", 1).unwrap();
        assert!(
            whole.contains("### failers") && whole.contains("### winners"),
            "{whole}"
        );
        let narrowed = renders.get("src/back.md", 2).unwrap();
        assert!(!narrowed.contains("### "), "{narrowed}");
        assert!(
            narrowed.contains("step-001-b")
                || narrowed.contains("b.rs")
                || narrowed.contains("step-001"),
            "{narrowed}"
        );
        assert!(!narrowed.contains("failers"), "{narrowed}");
    }
}
