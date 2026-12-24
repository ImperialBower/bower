//! The kernel's invariants, proven over arbitrary valid books:
//!
//! 1. **Determinism** — equal inputs, equal plans, byte for byte.
//! 2. **Generated validity** — every book the generator can produce plans
//!    cleanly (the generator walks only the legal state space).
//! 3. **Line-map exactness** — for every displayed span with a range, the
//!    lines at that range in the materialized tree are exactly the span's
//!    text. This is the property that makes line-anchored source links
//!    trustworthy.
//! 4. **Lock stability** — lock text is a pure function of the plan.
//! 5. **Normalization is idempotent** and blind to colour and line endings.
//! 6. **Recording round-trips** — a rewritten fence plans back to exactly the
//!    lines written, and nothing outside the fence moves.
//! 7. **Branching is a fold** — a merge with nothing new on main since the
//!    fork has exactly the branch head's tree.
//! 8. **Parents come first** — every parent of a step is an earlier step.
//! 9. **A branch head is its line's last step.**
//! 10. **The plan is blind to parts** — two books that differ only in their
//!     part marks plan, and lock, identically (EPIC-17).
//! 11. **A fence cut into parts is the same write** — a book whose `create`
//!     fences are cut into part groups plans to the same trees and, line
//!     numbers aside, the same lock; and its line map stays exact (EPIC-24).
//! 12. **A biography replays to the tree** — walking a step's first-parent
//!     line, a path's last event says it is alive exactly when the step's
//!     tree holds it (EPIC-12).
//! 13. **Every back-matter pointer is in bounds** (EPIC-12).
//! 14. **An exercise's answer comes after it** — on its own history, so
//!     `seq` is larger too (EPIC-13).
//! 15. **`solves` inverts `answer`** — every step that solves names an
//!     exercise answered by it, and every answer solves something.
//! 16. **A strict exercise's answer is `pass`.**
//! 17. **The manifest round-trips** — `.bower/steps` parses back to the value
//!     it was written from, for every generated book and any site (EPIC-14).
//! 18. **Hands-on classification partitions a step's files** — given, yours
//!     and mixed are disjoint and cover exactly the files it touches; give
//!     everything and nothing is yours, give nothing and nothing is given.
//! 19. **The hands-on tree is bounded by its two steps** — laying every file a
//!     step touches over its first parent gives the step's tree, and laying
//!     none gives the parent's (EPIC-14 Decision 5).
//! 20. **A valid media sheet always binds, and the plan never sees it**
//!     (EPIC-26 Decision 4).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use bower_testkit::prelude::*;
use proptest::prelude::*;

proptest! {
    #[test]
    fn manifest_round_trips(
        (book, catalog) in Generators::arb_book(),
        site in proptest::option::of("[a-z:/.]{1,20}"),
        check in "[ -~]{1,12}",
    ) {
        use bower_core::follow::{HandsOnSpec, Manifest, RepoHeader};
        let p = BookPlan::resolve(&book, &catalog).unwrap();
        for repo in &p.repos {
            let header = RepoHeader {
                book: "b \"q\" | p".to_string(),
                repo: repo.repo.0.clone(),
                site: site.clone(),
                check: check.clone(),
                verify: "cargo test".to_string(),
                given: HandsOnSpec {
                    files: vec!["tests/".to_string(), "*.toml".to_string()],
                    regions: vec!["tests".to_string()],
                },
                scaffolding: true,
            };
            let m = Manifest::of(repo, &header);
            let back = Manifest::parse(&m.text());
            prop_assert_eq!(back.as_ref(), Ok(&m), "{}", m.text());
        }
    }

    #[test]
    fn hands_on_classification_partitions_a_steps_files(
        (book, catalog) in Generators::arb_book(),
    ) {
        use bower_core::follow::{HandsOn, HandsOnSpec};
        let p = BookPlan::resolve(&book, &catalog).unwrap();
        let everything = HandsOnSpec { files: vec!["*".to_string()], regions: Vec::new() };
        for step in p.repos.iter().flat_map(|r| &r.steps) {
            let touched: std::collections::BTreeSet<&str> =
                step.touches.iter().map(|t| t.file.as_str()).collect();
            let some = HandsOn::classify(step, &HandsOnSpec {
                files: vec!["tests/".to_string()],
                regions: vec!["tests".to_string()],
            });
            let mut all: Vec<&str> = some.given.iter()
                .chain(&some.yours).chain(&some.mixed).map(String::as_str).collect();
            let n = all.len();
            all.sort_unstable();
            all.dedup();
            prop_assert_eq!(n, all.len(), "the three lists overlap");
            prop_assert_eq!(all.into_iter().collect::<std::collections::BTreeSet<_>>(), touched.clone());

            let given_all = HandsOn::classify(step, &everything);
            prop_assert!(given_all.yours.is_empty() && given_all.mixed.is_empty());
            prop_assert!(given_all.is_reading());
            let none = HandsOn::classify(step, &HandsOnSpec::default());
            prop_assert!(none.given.is_empty() && none.mixed.is_empty());
        }
    }

    #[test]
    fn hands_on_tree_is_bounded_by_its_two_steps(
        (book, catalog) in Generators::arb_book(),
    ) {
        use bower_core::follow::HandsOn;
        let p = BookPlan::resolve(&book, &catalog).unwrap();
        for repo in &p.repos {
            for step in repo.steps.iter().filter(|s| s.merges.is_none()) {
                let Some(parent) = step.parents.first()
                    .and_then(|seq| repo.steps.iter().find(|s| s.seq == *seq))
                else { continue };
                let touched: Vec<String> = step.touches.iter().map(|t| t.file.clone()).collect();
                prop_assert_eq!(
                    &HandsOn::tree(&parent.tree.0, &step.tree.0, &touched), &step.tree.0,
                    "{}: every touched file given is the step's tree", step.id.0
                );
                prop_assert_eq!(&HandsOn::tree(&parent.tree.0, &step.tree.0, &[]), &parent.tree.0);
            }
        }
    }

    #[test]
    fn generated_books_plan_cleanly((book, catalog) in Generators::arb_book()) {
        let result = BookPlan::resolve(&book, &catalog);
        prop_assert!(result.is_ok(), "generated book failed:\n{}", result.unwrap_err());
    }

    #[test]
    fn plan_is_deterministic((book, catalog) in Generators::arb_book()) {
        let a = BookPlan::resolve(&book, &catalog).unwrap();
        let b = BookPlan::resolve(&book, &catalog).unwrap();
        prop_assert_eq!(a, b);
    }

    #[test]
    fn line_map_is_exact((book, catalog) in Generators::arb_book()) {
        let p = BookPlan::resolve(&book, &catalog).unwrap();
        for repo in &p.repos {
            for step in &repo.steps {
                for display in &step.displays {
                    for (span, range) in display.spans.iter().zip(&display.ranges) {
                        let Some(range) = range else { continue };
                        let text = step.tree.text(&range.file).unwrap();
                        let lines: Vec<&str> = text.lines().collect();
                        let window: Vec<&str> =
                            lines[range.start - 1..range.end].to_vec();
                        let keep = catalog.spec(&repo.repo).keep_region_markers;
                        let expected = span.mapped_lines(keep);
                        prop_assert_eq!(window, expected);
                    }
                }
            }
        }
    }

    #[test]
    fn lock_text_is_deterministic((book, catalog) in Generators::arb_book()) {
        let a = BookPlan::resolve(&book, &catalog).unwrap().lock_text();
        let b = BookPlan::resolve(&book, &catalog).unwrap().lock_text();
        prop_assert_eq!(a, b);
    }

    #[test]
    fn a_fence_cut_into_parts_is_the_same_write((uncut, cut, catalog) in PartSplit::arb()) {
        let a = BookPlan::resolve(&uncut, &catalog).unwrap();
        let b = BookPlan::resolve(&cut, &catalog);
        prop_assert!(b.is_ok(), "cut book failed:\n{}", b.unwrap_err());
        let b = b.unwrap();
        prop_assert_eq!(
            PartSplit::unlined(&a.lock_text()),
            PartSplit::unlined(&b.lock_text())
        );
        for (ra, rb) in a.repos.iter().zip(&b.repos) {
            prop_assert_eq!(ra.steps.len(), rb.steps.len());
            for (sa, sb) in ra.steps.iter().zip(&rb.steps) {
                prop_assert_eq!(&sa.tree, &sb.tree);
            }
            for step in &rb.steps {
                for display in &step.displays {
                    for (span, range) in display.spans.iter().zip(&display.ranges) {
                        let Some(range) = range else { continue };
                        let text = step.tree.text(&range.file).unwrap();
                        let lines: Vec<&str> = text.lines().collect();
                        let keep = catalog.spec(&rb.repo).keep_region_markers;
                        prop_assert_eq!(
                            lines[range.start - 1..range.end].to_vec(),
                            span.mapped_lines(keep)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn plan_ignores_parts(
        (book, catalog, parts) in Generators::arb_book().prop_flat_map(|(book, catalog)| {
            let parts = Generators::arb_parts(&book);
            (Just(book), Just(catalog), parts)
        })
    ) {
        let with = book.clone().with_parts(parts).unwrap();
        let a = BookPlan::resolve(&book, &catalog).unwrap();
        let b = BookPlan::resolve(&with, &catalog).unwrap();
        prop_assert_eq!(a.lock_text(), b.lock_text());
        prop_assert_eq!(a, b);
    }

    #[test]
    fn normalize_is_idempotent(raw in Generators::arb_raw_output()) {
        let once = Recorded::normalize(&raw, &Scrub::default());
        let twice = Recorded::normalize(&once.join("\n"), &Scrub::default());
        prop_assert_eq!(once, twice);
    }

    #[test]
    fn normalize_ignores_ansi_and_crlf(lines in Generators::arb_plain_lines()) {
        let plain = lines.join("\n");
        let dressed = lines
            .iter()
            .map(|l| format!("\x1b[1m{l}\x1b[0m"))
            .collect::<Vec<_>>()
            .join("\r\n");
        prop_assert_eq!(
            Recorded::normalize(&dressed, &Scrub::default()),
            Recorded::normalize(&plain, &Scrub::default())
        );
    }

    #[test]
    fn rewrite_round_trips_through_plan(raw in Generators::arb_raw_output()) {
        let live = Recorded::normalize(&raw, &Scrub::default());
        // Line 8 is the output directive.
        let chapter = concat!(
            "# Out\n\n",
            "<!-- bower repo=\"gen\" file=\"a.rs\" -->\n```rust\nx\n```\n\n",
            "<!-- bower repo=\"gen\" output=\"check\" -->\n```text\n```\n\n",
            "The end.\n",
        );
        let text = Recorded::rewrite(chapter, 8, &live);
        let book = BookSource::from_chapters(vec![Chapter::new("out.md", &text)]);
        let p = BookPlan::resolve(&book, &RepoCatalog::from_names(&["gen"])).unwrap();
        prop_assert_eq!(&p.repos[0].steps[0].outputs[0].lines, &live);
    }

    #[test]
    fn rewrite_touches_nothing_outside_the_fence(
        live in Generators::arb_plain_lines(),
        before in Generators::arb_words(),
        after in Generators::arb_words(),
    ) {
        let head: String = before.iter().map(|l| format!("{l}\n")).collect::<String>()
            + "<!-- bower repo=\"gen\" output=\"check\" -->\n";
        let tail: String = "\n".to_string()
            + &after.iter().map(|l| format!("{l}\n")).collect::<String>();
        let text = format!("{head}```text\nold\n```{tail}");
        let out = Recorded::rewrite(&text, before.len() + 1, &live);
        prop_assert!(out.starts_with(&head), "{out}");
        prop_assert!(out.ends_with(&tail), "{out}");
    }

    #[test]
    fn generated_branch_books_plan_cleanly((book, catalog) in Generators::arb_branch_book()) {
        let result = BookPlan::resolve(&book, &catalog);
        prop_assert!(result.is_ok(), "generated book failed:\n{}", result.unwrap_err());
    }

    #[test]
    fn a_merge_with_nothing_new_on_main_is_the_branch_head((book, catalog) in Generators::arb_branch_book()) {
        let p = BookPlan::resolve(&book, &catalog).unwrap();
        let repo = &p.repos[0];
        let side = &repo.branches[0];
        if let Some(at) = side.merged_at {
            let main_moved = repo.steps.iter().any(|s| {
                s.line == Line::Main && s.merges.is_none() && s.seq > side.forked_from && s.seq < at
            });
            if !main_moved {
                prop_assert_eq!(&repo.steps[at - 1].tree, &repo.steps[side.head - 1].tree);
            }
        }
    }

    #[test]
    fn every_parent_comes_before_its_child((book, catalog) in Generators::arb_branch_book()) {
        let p = BookPlan::resolve(&book, &catalog).unwrap();
        for s in &p.repos[0].steps {
            prop_assert!(!s.parents.is_empty());
            for parent in &s.parents {
                prop_assert!(*parent < s.seq, "step {} has parent {}", s.seq, parent);
            }
        }
    }

    #[test]
    fn a_branch_head_is_the_last_step_on_its_line((book, catalog) in Generators::arb_branch_book()) {
        let p = BookPlan::resolve(&book, &catalog).unwrap();
        let repo = &p.repos[0];
        for b in &repo.branches {
            let last = repo
                .steps
                .iter()
                .filter(|s| s.line == Line::Branch(b.name.clone()))
                .map(|s| s.seq)
                .max();
            prop_assert_eq!(Some(b.head), last);
        }
    }
}

/// Replays file biographies (EPIC-12) along a step's own history.
struct Replay;

impl Replay {
    /// Every `(path, alive, in_tree)` for every step of every repo, where
    /// `alive` is what the biography says and `in_tree` what the plan says.
    fn presence(plan: &BookPlan, bm: &BackMatter) -> Vec<(String, usize, String, bool, bool)> {
        let mut out = Vec::new();
        for repo in &plan.repos {
            for step in &repo.steps {
                let chain = Self::first_parent_chain(repo, step.seq);
                for bio in bm.files.iter().filter(|b| b.repo == repo.repo) {
                    let alive = bio
                        .events
                        .iter()
                        .rfind(|(_, i)| chain.contains(&bm.steps[*i].seq))
                        .is_some_and(|(e, _)| *e != FileEvent::Deleted);
                    let in_tree = step.tree.get(&bio.path).is_some();
                    out.push((
                        repo.repo.0.clone(),
                        step.seq,
                        bio.path.clone(),
                        alive,
                        in_tree,
                    ));
                }
                for path in step.tree.paths() {
                    let known = bm
                        .files
                        .iter()
                        .any(|b| b.repo == repo.repo && b.path == path);
                    out.push((repo.repo.0.clone(), step.seq, path.to_string(), known, true));
                }
            }
        }
        out
    }

    /// `seq`, its first parent, that one's first parent, … down to the
    /// first step.
    fn first_parent_chain(repo: &RepoPlan, mut seq: usize) -> Vec<usize> {
        let mut chain = Vec::new();
        while let Some(step) = repo.steps.iter().find(|s| s.seq == seq) {
            chain.push(seq);
            match step.parents.first() {
                Some(&p) if p > 0 => seq = p,
                _ => break,
            }
        }
        chain
    }

    fn pointers_in_bounds(bm: &BackMatter) -> bool {
        let n = bm.steps.len();
        bm.failures.iter().all(|f| f.step < n)
            && bm.files.iter().flat_map(|b| &b.events).all(|(_, i)| *i < n)
    }
}

proptest! {
    #[test]
    fn biography_replays_to_tree_presence((book, catalog) in Generators::arb_book()) {
        let plan = BookPlan::resolve(&book, &catalog).unwrap();
        let bm = BackMatter::new(&book, &plan);
        for (repo, seq, path, alive, in_tree) in Replay::presence(&plan, &bm) {
            prop_assert_eq!(alive, in_tree, "{} step {} {}", repo, seq, path);
        }
    }

    #[test]
    fn biography_replays_to_tree_presence_on_branches((book, catalog) in Generators::arb_branch_book()) {
        let plan = BookPlan::resolve(&book, &catalog).unwrap();
        let bm = BackMatter::new(&book, &plan);
        for (repo, seq, path, alive, in_tree) in Replay::presence(&plan, &bm) {
            prop_assert_eq!(alive, in_tree, "{} step {} {}", repo, seq, path);
        }
    }

    #[test]
    fn every_step_pointer_is_in_bounds((book, catalog) in Generators::arb_book()) {
        let plan = BookPlan::resolve(&book, &catalog).unwrap();
        prop_assert!(Replay::pointers_in_bounds(&BackMatter::new(&book, &plan)));
    }
}

#[test]
fn back_matter_replays_on_the_fixture_corpus() {
    for f in fixtures::Fixture::valid() {
        let plan = BookPlan::resolve(&f.book, &f.catalog).unwrap();
        let bm = BackMatter::new(&f.book, &plan);
        assert!(Replay::pointers_in_bounds(&bm), "{}", f.name);
        for (repo, seq, path, alive, in_tree) in Replay::presence(&plan, &bm) {
            assert_eq!(alive, in_tree, "{}: {repo} step {seq} {path}", f.name);
        }
    }
}

#[test]
fn line_map_is_exact_on_the_fixture_corpus() {
    for f in fixtures::Fixture::valid() {
        let p = BookPlan::resolve(&f.book, &f.catalog).unwrap();
        for repo in &p.repos {
            for step in &repo.steps {
                for display in &step.displays {
                    for (span, range) in display.spans.iter().zip(&display.ranges) {
                        let Some(range) = range else { continue };
                        let text = step.tree.text(&range.file).unwrap();
                        let lines: Vec<&str> = text.lines().collect();
                        let window = &lines[range.start - 1..range.end];
                        let keep = f.catalog.spec(&repo.repo).keep_region_markers;
                        let expected = span.mapped_lines(keep);
                        assert_eq!(window, expected, "fixture `{}` step `{}`", f.name, step.id);
                    }
                }
            }
        }
    }
}

/// The EPIC-13 laws (14–16) over one plan.
struct ExerciseLaws;

impl ExerciseLaws {
    fn check(plan: &BookPlan) -> Result<(), String> {
        for repo in &plan.repos {
            let by_id = |id: &StepId| repo.steps.iter().find(|s| &s.id == id);
            for s in &repo.steps {
                if let Some(x) = &s.exercise {
                    let ans = by_id(&x.answer).ok_or(format!("{}: answer missing", s.id))?;
                    if ans.seq <= s.seq {
                        return Err(format!("{}: answer {} comes first", s.id, ans.id));
                    }
                    if ans.solves.is_none() {
                        return Err(format!("{}: answer {} solves nothing", s.id, ans.id));
                    }
                    if x.strict() && ans.expect != Expect::Pass {
                        return Err(format!(
                            "{}: strict answer {} is {}",
                            s.id, ans.id, ans.expect
                        ));
                    }
                }
                if let Some(ex) = &s.solves {
                    let owner = by_id(ex).and_then(|e| e.exercise.as_ref());
                    if owner.map(|x| &x.answer) != Some(&s.id) {
                        return Err(format!("{}: solves {ex}, which it does not answer", s.id));
                    }
                }
            }
        }
        Ok(())
    }

    /// `book` with `exercise="Try"` on each directive line `mask` picks.
    fn sprinkle(book: &BookSource, mask: &[bool]) -> BookSource {
        let mut n = 0;
        let chapters = book
            .chapters
            .iter()
            .map(|c| {
                let text: String = c
                    .text
                    .lines()
                    .map(|line| {
                        let pick = line.starts_with("<!-- bower ") && line.contains("file=");
                        let out = if pick && mask.get(n).copied().unwrap_or(false) {
                            line.replacen(" -->", " exercise=\"Try\" -->", 1)
                        } else {
                            line.to_string()
                        };
                        n += usize::from(pick);
                        out + "\n"
                    })
                    .collect();
                Chapter::new(&c.path, &text)
            })
            .collect();
        BookSource {
            chapters,
            ..book.clone()
        }
    }
}

proptest! {
    #[test]
    fn exercise_laws_hold_on_generated_books(
        (book, catalog) in Generators::arb_branch_book(),
        mask in prop::collection::vec(any::<bool>(), 24),
    ) {
        let book = ExerciseLaws::sprinkle(&book, &mask);
        match BookPlan::resolve(&book, &catalog) {
            Ok(plan) => prop_assert_eq!(ExerciseLaws::check(&plan), Ok(())),
            Err(errs) => {
                // Only the two plain-exercise refusals a random sprinkle can hit.
                prop_assert!(
                    errs.0.iter().all(|e| matches!(
                        e,
                        BowerError::ExerciseDuplicate { .. } | BowerError::ExerciseWithoutAnswer { .. }
                    )),
                    "{}", errs
                );
            }
        }
    }
}

#[test]
fn exercise_laws_hold_on_the_fixture_corpus() {
    for f in fixtures::Fixture::valid() {
        let plan = BookPlan::resolve(&f.book, &f.catalog).unwrap();
        assert_eq!(ExerciseLaws::check(&plan), Ok(()), "{}", f.name);
    }
}

proptest! {
    /// EPIC-26: a valid sheet always binds, reads back as written, and moves
    /// nothing the planner makes.
    #[test]
    fn a_valid_sheet_binds_and_the_plan_never_sees_it(
        (book, catalog) in Generators::arb_narrated_book(),
    ) {
        let mut silent = book.clone();
        silent.media.clear();
        let plan = BookPlan::resolve(&book, &catalog).unwrap();
        let without = BookPlan::resolve(&silent, &catalog).unwrap();
        prop_assert_eq!(&plan, &without);
        prop_assert_eq!(plan.lock_text(), without.lock_text());

        let media = MediaPlan::resolve(&book, &plan).unwrap();
        for c in &media.chapters {
            let text = &book.media[&c.sheet];
            let mut sheet = MediaSheet::parse(&c.sheet, text).unwrap();
            prop_assert_eq!(&sheet.text(), text);
            prop_assert_eq!(sheet.marks().count(), c.marks.len());
            // Signing every mark leaves none stale and none unstamped.
            for m in &c.marks {
                sheet.stamp(m.loc.line, &m.current);
            }
            let mut signed = book.clone();
            signed.media.insert(c.sheet.clone(), sheet.text());
            let again = MediaPlan::resolve(&signed, &plan).unwrap();
            prop_assert!(again.marks().all(|m| m.narration() == Narration::Narrated));
        }
    }
}
