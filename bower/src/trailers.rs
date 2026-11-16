//! Commit messages and `STEPS.md` — the links from the repository back to the
//! book that produced it (spec § 5.2).
//!
//! SHAs change whenever an earlier step changes, so the book never links to a
//! SHA and the repository never quotes one. Both directions go through the step
//! id: the book links to a tag, and every commit names the chapter and anchor
//! it came from.

use std::fmt::Write as _;

use bower_core::prelude::{BranchSummary, Line, PlannedStep, PullRequest, RepoPlan};

/// The tool version, stamped into every commit so a repository says what built
/// it without anyone having to guess.
const GENERATOR: &str = concat!("bower v", env!("CARGO_PKG_VERSION"));

/// The text Bower writes into a generated repo: commit messages, their
/// trailers, `STEPS.md` and `PULLS.md`.
pub struct Trailers;

impl Trailers {
    /// The full commit message for one step: subject, blank line, trailers.
    #[must_use]
    pub fn commit_message(
        step: &PlannedStep,
        book_name: &str,
        site: Option<&str>,
        repo_name: &str,
    ) -> String {
        let anchor = format!("step-{}", step.id.0);
        let mut out = format!(
            "{}\n\nBook-Source: {book_name}/{}#{anchor}\n",
            step.msg, step.anchor.chapter
        );
        if let Some(url) = Self::book_url(site, &step.anchor.chapter, &anchor) {
            let _ = writeln!(out, "Book-Url: {url}");
        }
        let _ = writeln!(out, "Bower-Step: {repo_name}/{:03}", step.seq);
        // Only where the history has a shape: a straight line's commits carry no
        // line at all, so their SHAs are what they were before branches existed
        // (EPIC-09 Decision 13).
        match (&step.line, &step.merges) {
            (Line::Branch(b), _) => {
                let _ = writeln!(out, "Bower-Line: {b}");
            }
            (Line::Main, Some(m)) => {
                let _ = writeln!(out, "Bower-Merges: {m}");
            }
            (Line::Main, None) => {}
        }
        let _ = writeln!(out, "Generated-By: {GENERATOR}");
        out
    }

    /// The scaffolding commit's message. It comes from the template directory
    /// rather than any chapter, so it carries no `Book-Source`: a trailer pointing
    /// at a chapter that did not produce it would be a lie.
    #[must_use]
    pub fn scaffolding_message(repo_name: &str) -> String {
        format!(
            "chore: initial commit — scaffolding\n\nBower-Step: {repo_name}/000\nGenerated-By: {GENERATOR}\n"
        )
    }

    /// The line that identifies a repository as generated, and by which book.
    ///
    /// `bower push` reads this back off a remote before it will force-push over it,
    /// so the writer and the reader must be one definition. Change the wording here
    /// and [`Trailers::book_named_in`] follows; change it in only one place and the guard
    /// stops recognizing repositories it wrote itself.
    #[must_use]
    pub fn marker_line(book_name: &str) -> String {
        format!("This repository is generated from the book *{book_name}*. Do not open")
    }

    /// The book named by a `STEPS.md`, if it carries the marker at all.
    ///
    /// The inverse of [`Trailers::marker_line`]. `None` means the text is not something Bower
    /// wrote — which, for `bower push`, means it is not something Bower may
    /// overwrite.
    #[must_use]
    pub fn book_named_in(steps_md: &str) -> Option<&str> {
        let after = steps_md.split("generated from the book *").nth(1)?;
        let name = after.split('*').next()?;
        (!name.is_empty()).then_some(name)
    }

    /// The repository's own table of contents back into the book.
    #[must_use]
    pub fn steps_md(plan: &RepoPlan, book_name: &str, site: Option<&str>) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "# Steps\n");
        let _ = writeln!(out, "{}", Self::marker_line(book_name));
        let _ = writeln!(
            out,
            "pull requests here — change the book instead. Every row below is one\n\
             commit, and every tag is a permanent link to the code at that point.\n"
        );
        let _ = writeln!(out, "| # | Tag | Expect | Subject | Source |");
        let _ = writeln!(out, "|---|---|---|---|---|");

        for step in &plan.steps {
            let anchor = format!("step-{}", step.id.0);
            let source = match Self::book_url(site, &step.anchor.chapter, &anchor) {
                Some(url) => format!("[{}]({url})", step.anchor.chapter),
                None => format!("`{}`", step.anchor.chapter),
            };
            // A branch or a merge says so; a main step's row is unchanged. Then
            // the code side's pointer to the "your turn" points: a reader browsing
            // the repo finds them without opening the book.
            let mut subject = step.msg.clone();
            match (&step.line, &step.merges) {
                (Line::Branch(b), _) => {
                    let _ = write!(subject, " · on {b}");
                }
                (Line::Main, Some(m)) => {
                    let _ = write!(subject, " · merges {m}");
                }
                (Line::Main, None) => {}
            }
            if let Some(x) = &step.exercise {
                let _ = write!(subject, " · exercise: {}", x.task);
            }
            let _ = writeln!(
                out,
                "| {:03} | `{}` | {} | {subject} | {source} |",
                step.seq,
                step.tag(),
                step.expect
            );
        }
        out
    }

    /// The pull requests the book declares, as a file in the repository (EPIC-09
    /// Decision 8): a table, then each description. Deterministic, forge or no
    /// forge. `None` when the book declares none, so such a book gains no file.
    #[must_use]
    pub fn pulls_md(plan: &RepoPlan, book_name: &str) -> Option<String> {
        let prs: Vec<(&BranchSummary, &PullRequest)> = plan
            .branches
            .iter()
            .filter_map(|b| b.pr.as_ref().map(|pr| (b, pr)))
            .collect();
        if prs.is_empty() {
            return None;
        }
        let tag_of = |seq: usize| {
            plan.steps
                .iter()
                .find(|s| s.seq == seq)
                .map_or_else(|| "—".to_string(), |s| format!("`{}`", s.tag()))
        };

        let mut out = String::new();
        let _ = writeln!(out, "# Pull requests\n");
        let _ = writeln!(
            out,
            "Declared by the book *{book_name}*. Each is a branch in this repository,\n\
             and its state is the book's, not a forge's.\n"
        );
        let _ = writeln!(out, "| Branch | State | Title | Head | Merged by |");
        let _ = writeln!(out, "|---|---|---|---|---|");
        for (b, pr) in &prs {
            let merged = b.merged_at.map_or_else(|| "—".to_string(), tag_of);
            let _ = writeln!(
                out,
                "| `{}` | {} | {} | {} | {merged} |",
                b.name,
                pr.state,
                pr.title,
                tag_of(b.head)
            );
        }
        for (b, pr) in &prs {
            let _ = writeln!(out, "\n## {}\n\n`{}` — {}\n", pr.title, b.name, pr.state);
            for line in &pr.body {
                let _ = writeln!(out, "{line}");
            }
        }
        Some(out)
    }

    /// The rendered book's URL for a chapter anchor, when the book declares a site.
    /// Absent site means no link at all, rather than a plausible-looking broken one.
    fn book_url(site: Option<&str>, chapter: &str, anchor: &str) -> Option<String> {
        let site = site?.trim_end_matches('/');
        Some(format!("{site}/{}#{anchor}", Self::html_name(chapter)))
    }

    /// `src/ch03-lints-and-format.md` → `ch03-lints-and-format.html`, matching what
    /// mdBook emits.
    fn html_name(chapter: &str) -> String {
        let name = chapter.strip_prefix("src/").unwrap_or(chapter);
        match name.strip_suffix(".md") {
            Some(stem) => format!("{stem}.html"),
            None => name.to_string(),
        }
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod trailer_tests {
    use super::*;
    use bower_core::prelude::{BookPlan, RepoCatalog};

    struct Fx;

    impl Fx {
        fn sample_plan() -> RepoPlan {
            let f = bower_testkit::fixtures::Fixture::hello_playbook();
            let catalog = RepoCatalog::from_names(&["hello-playbook"]);
            BookPlan::resolve(&f.book, &catalog)
                .unwrap()
                .repos
                .into_iter()
                .next()
                .unwrap()
        }

        fn step_named(plan: &RepoPlan, id: &str) -> PlannedStep {
            plan.steps.iter().find(|s| s.id.0 == id).unwrap().clone()
        }
    }

    #[test]
    fn steps_md__marks_an_exercise_step() {
        use bower_core::prelude::{BookSource, Chapter};
        let book = BookSource::from_chapters(vec![Chapter::new(
            "src/ch01.md",
            concat!(
                "<!-- bower repo=\"r\" step=\"broken\" file=\"a.rs\" expect=\"compile_fail\" msg=\"feat: broken\" exercise=\"Make this compile\" -->\n```rust\nx\n```\n",
                "<!-- bower repo=\"r\" step=\"fixed\" file=\"a.rs\" op=\"replace\" msg=\"fix: fixed\" -->\n```rust\ny\n```\n",
            ),
        )]);
        let p = BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"])).unwrap();
        let md = Trailers::steps_md(p.repo("r").unwrap(), "book", None);
        assert!(
            md.contains(
                "| 001 | `step-001-broken` | compile_fail | feat: broken · exercise: Make this compile |"
            ),
            "{md}"
        );
        assert!(
            md.contains("| 002 | `step-002-fixed` | pass | fix: fixed |"),
            "{md}"
        );
    }

    #[test]
    fn steps_md__marks_branch_and_merge_rows() {
        let f = bower_testkit::fixtures::Fixture::branch_saga();
        let p = BookPlan::resolve(&f.book, &f.catalog).unwrap();
        let md = Trailers::steps_md(p.repo("failers").unwrap(), "book", None);
        assert!(
            md.contains("| 002 | `step-002-lookup-table` | test_fail | ch01: try a lookup table instead · on try/lookup-table |"),
            "{md}"
        );
        assert!(
            md.contains("| 006 | `step-006-merge-from-char` | pass | ch02: merge from-char · merges from-char |"),
            "{md}"
        );
        assert!(
            md.contains("| 003 | `step-003-lib-doc` | pass | ch01: document the crate |"),
            "a main row is unchanged: {md}"
        );
    }

    #[test]
    fn html_name__matches_what_mdbook_emits() {
        assert_eq!(
            Trailers::html_name("src/ch03-lints-and-format.md"),
            "ch03-lints-and-format.html"
        );
    }

    #[test]
    fn trailers__name_the_chapter_and_step() {
        let plan = Fx::sample_plan();
        let step = Fx::step_named(&plan, "test-that-fails");
        let msg = Trailers::commit_message(
            &step,
            "hello-playbook",
            Some("https://example.invalid/book/"),
            "hello-playbook",
        );

        assert!(msg.starts_with("test: greet should ignore stray whitespace (failing)\n\n"));
        assert!(msg.contains(
            "Book-Source: hello-playbook/src/ch04-tests-and-failing-on-purpose.md#step-test-that-fails"
        ));
        assert!(msg.contains(
            "Book-Url: https://example.invalid/book/ch04-tests-and-failing-on-purpose.html#step-test-that-fails"
        ));
        assert!(msg.contains("Bower-Step: hello-playbook/011"));
        assert!(msg.contains("Generated-By: bower v"));
    }

    #[test]
    fn trailers__book_url_is_omitted_without_a_site() {
        let plan = Fx::sample_plan();
        let step = Fx::step_named(&plan, "cargo-init");
        let msg = Trailers::commit_message(&step, "hello-playbook", None, "hello-playbook");
        assert!(!msg.contains("Book-Url"), "{msg}");
        assert!(msg.contains("Book-Source:"), "{msg}");
    }

    #[test]
    fn scaffolding__carries_no_book_source() {
        // Step 0 comes from the template directory, not from any chapter.
        let msg = Trailers::scaffolding_message("hello-playbook");
        assert!(!msg.contains("Book-Source"), "{msg}");
        assert!(msg.contains("Bower-Step: hello-playbook/000"));
    }

    #[test]
    fn marker__round_trips_through_its_own_reader() {
        // The writer and the reader are one definition, and this is what
        // proves it. `bower push` refuses to overwrite a repository whose
        // marker it cannot recognize.
        let line = Trailers::marker_line("hello-playbook");
        assert_eq!(Trailers::book_named_in(&line), Some("hello-playbook"));
    }

    #[test]
    fn marker__is_found_in_a_whole_steps_md() {
        let plan = Fx::sample_plan();
        let md = Trailers::steps_md(&plan, "hello-playbook", None);
        assert_eq!(Trailers::book_named_in(&md), Some("hello-playbook"));
    }

    #[test]
    fn marker__absent_from_ordinary_prose() {
        assert_eq!(
            Trailers::book_named_in("# My Project\n\nA real repository.\n"),
            None
        );
        assert_eq!(Trailers::book_named_in(""), None);
    }

    #[test]
    fn steps_md__lists_every_step_once() {
        let plan = Fx::sample_plan();
        let md = Trailers::steps_md(&plan, "hello-playbook", Some("https://example.invalid"));
        assert_eq!(
            md.matches("| step-").count() + md.matches("| `step-").count(),
            30
        );
        assert!(md.contains("`step-011-test-that-fails`"));
        assert!(md.contains("test_fail"));
    }
}
