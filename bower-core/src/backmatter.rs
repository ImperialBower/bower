//! Generated back matter (EPIC-12): where an author placed
//! `<!-- bower index="…" -->`, and what the index there says.
//!
//! Placement is authored; content is derived. The kernel finds each
//! placement and checks it against the catalog, and [`BackMatter::new`] folds
//! a plan into the rows every index draws from. Nothing here reaches a repo,
//! a step, or the lock.

use std::collections::{BTreeMap, BTreeSet};

use crate::block::Fence;
use crate::capture::Recorded;
use crate::directive::{Directive, Expect, IndexKind};
use crate::plan::{BookPlan, PlannedStep, RepoPlan};
use crate::source::{BookSource, Location, RepoCatalog, RepoName};
use crate::step::StepId;
use crate::tree::TreeState;
use crate::{BowerError, Errors};

/// One `index="…"` directive, where it was written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IndexPlacement {
    pub loc: Location,
    pub kind: IndexKind,
    /// `None`: every repo the book feeds, in catalog order.
    pub repo: Option<RepoName>,
}

impl IndexPlacement {
    /// Every placement in the book, in document order. What is wrong with
    /// one is added to `errors`.
    ///
    /// Fence-aware, like [`crate::home::HomeBlock::locate`]: a chapter that
    /// *shows* an index directive inside a code block has not placed one. A
    /// directive that does not parse is left to `Block::extract`, which
    /// reports it once.
    #[must_use]
    pub fn locate(book: &BookSource, errors: &mut Errors) -> Vec<IndexPlacement> {
        let mut found = Vec::new();
        for chapter in &book.chapters {
            let lines: Vec<&str> = chapter.text.lines().collect();
            let mut i = 0;
            while i < lines.len() {
                if let Some(width) = Fence::width(lines[i]) {
                    i = Fence::skip(&lines, i, width);
                    continue;
                }
                if Directive::is_directive_line(lines[i]) {
                    let loc = Location::new(&chapter.path, i + 1);
                    if let Ok(d) = Directive::parse(lines[i], &loc)
                        && let Some(kind) = d.index
                    {
                        if d.only_index() {
                            found.push(IndexPlacement {
                                loc,
                                kind,
                                repo: d.repo.as_deref().map(RepoName::new),
                            });
                        } else {
                            errors.push(BowerError::IndexConflictingKeys { loc });
                        }
                    }
                }
                i += 1;
            }
        }
        found
    }

    /// Check every placement against the catalog and the repos the book
    /// feeds: an unknown repo, a repo with no steps, and the same index
    /// placed twice (reported at the second).
    pub fn check(
        placements: &[IndexPlacement],
        catalog: &RepoCatalog,
        fed: &[RepoPlan],
        errors: &mut Errors,
    ) {
        let mut seen = BTreeSet::new();
        let shared = Self::shared_ids(fed);
        for p in placements {
            if let Some(repo) = &p.repo {
                if !catalog.contains(&repo.0) {
                    errors.push(BowerError::UnknownRepo {
                        loc: p.loc.clone(),
                        repo: repo.0.clone(),
                    });
                    continue;
                }
                if !fed.iter().any(|r| &r.repo == repo) {
                    errors.push(BowerError::IndexOnEmptyRepo {
                        loc: p.loc.clone(),
                        repo: repo.0.clone(),
                    });
                    continue;
                }
            }
            if !seen.insert((p.kind, p.repo.clone())) {
                errors.push(BowerError::IndexDuplicate {
                    loc: p.loc.clone(),
                    kind: p.kind,
                });
            }
            let covers = |name: &String| p.repo.as_ref().is_none_or(|r| &r.0 == name);
            if let Some((step, repos)) = shared.iter().find(|(_, repos)| repos.iter().any(covers)) {
                errors.push(BowerError::IndexSharedStepId {
                    loc: p.loc.clone(),
                    step: step.clone(),
                    repos: repos.clone(),
                });
            }
        }
    }

    /// Every step id more than one repo uses, with those repos in catalog
    /// order. Sorted by id, so the first reported is the same every time.
    fn shared_ids(fed: &[RepoPlan]) -> BTreeMap<String, Vec<String>> {
        let mut by_id: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for repo in fed {
            let ids: BTreeSet<&str> = repo.steps.iter().map(|s| s.id.0.as_str()).collect();
            for id in ids {
                by_id
                    .entry(id.to_string())
                    .or_default()
                    .push(repo.repo.0.clone());
            }
        }
        by_id.retain(|_, repos| repos.len() > 1);
        by_id
    }
}

/// One step, as every index names it. Built once; pointed at, never copied.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StepRef {
    pub repo: RepoName,
    pub seq: usize,
    pub id: StepId,
    /// [`PlannedStep::tag`]: the only tag format.
    pub tag: String,
    pub msg: String,
    pub expect: Expect,
    pub anchor: Location,
    /// [`crate::source::Chapter::title`] of the anchor's chapter.
    pub chapter_title: String,
    /// The step carries a "your turn" exercise.
    pub exercise: bool,
}

/// What a step did to one path, as `git log -- <path>` would show it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FileEvent {
    Created,
    Changed,
    Deleted,
}

/// One path in one repo, and the events in its life.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileBiography {
    pub repo: RepoName,
    pub path: String,
    /// Each event and the index of its step in [`BackMatter::steps`], in seq
    /// order.
    pub events: Vec<(FileEvent, usize)>,
}

/// What the book's recorded output (EPIC-11) says a failure was. Read only
/// from captured output, never guessed from the tree: an index that guesses
/// is an index that lies.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Evidence {
    /// rustc error codes, `E0308`: [`Recorded::failure_codes`].
    pub codes: Vec<String>,
    /// Lints at `deny` or `forbid`, `clippy::unwrap_used`:
    /// [`Recorded::failure_lints`].
    pub lints: Vec<String>,
    /// Failing tests, `tests::greets`: [`Recorded::failing_tests`].
    pub tests: Vec<String>,
    /// The first `error…` line: [`Recorded::headline`].
    pub headline: Option<String>,
}

/// One declared failure: a spine entry whose `expect` is `compile_fail` or
/// `test_fail`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Failure {
    /// Index into [`BackMatter::steps`].
    pub step: usize,
    /// Empty when the book records no output for the step.
    pub evidence: Evidence,
}

/// Everything the three indices draw from: a pure fold over a plan.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BackMatter {
    /// The spine: repos in catalog order, then seq.
    pub steps: Vec<StepRef>,
    /// Spine order.
    pub failures: Vec<Failure>,
    /// Repo in catalog order, then path.
    pub files: Vec<FileBiography>,
}

impl BackMatter {
    /// Fold `plan` into the spine, the failures, and every file's biography.
    /// `book` supplies chapter titles. Same book, same back matter.
    #[must_use]
    pub fn new(book: &BookSource, plan: &BookPlan) -> Self {
        let titles: BTreeMap<&str, String> = book
            .chapters
            .iter()
            .map(|c| (c.path.as_str(), c.title()))
            .collect();
        let mut out = Self::default();
        for repo in &plan.repos {
            let base = out.steps.len();
            for s in &repo.steps {
                out.steps.push(StepRef {
                    repo: repo.repo.clone(),
                    seq: s.seq,
                    id: s.id.clone(),
                    tag: s.tag(),
                    msg: s.msg.clone(),
                    expect: s.expect,
                    anchor: s.anchor.clone(),
                    chapter_title: titles
                        .get(s.anchor.chapter.as_str())
                        .cloned()
                        .unwrap_or_else(|| s.anchor.chapter.clone()),
                    exercise: s.exercise.is_some(),
                });
            }
            out.files.extend(Self::biographies(repo, base));
        }
        let planned: Vec<&PlannedStep> = plan.repos.iter().flat_map(|r| &r.steps).collect();
        out.failures = out
            .steps
            .iter()
            .enumerate()
            .filter(|(_, s)| matches!(s.expect, Expect::CompileFail | Expect::TestFail))
            .map(|(step, _)| Failure {
                step,
                evidence: Self::evidence(planned[step]),
            })
            .collect();
        out
    }

    /// Every failure, spine index, under each error code it shows. A failure
    /// with several codes is under each.
    #[must_use]
    pub fn by_code(&self) -> BTreeMap<String, Vec<usize>> {
        let mut out: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for f in &self.failures {
            for code in &f.evidence.codes {
                out.entry(code.clone()).or_default().push(f.step);
            }
        }
        out
    }

    /// Every failure, spine index, under each denied lint it shows (EPIC-12
    /// open question 5): a lint is a key beside an error code.
    #[must_use]
    pub fn by_lint(&self) -> BTreeMap<String, Vec<usize>> {
        let mut out: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for f in &self.failures {
            for lint in &f.evidence.lints {
                out.entry(lint.clone()).or_default().push(f.step);
            }
        }
        out
    }

    /// Every failure that shows neither an error code nor a lint — a test
    /// failure, a manifest error, one never recorded. Listed, never dropped.
    #[must_use]
    pub fn uncoded(&self) -> Vec<usize> {
        self.failures
            .iter()
            .filter(|f| f.evidence.codes.is_empty() && f.evidence.lints.is_empty())
            .map(|f| f.step)
            .collect()
    }

    /// Every failure, spine index, under each test it says failed.
    #[must_use]
    pub fn by_test(&self) -> BTreeMap<String, Vec<usize>> {
        let mut out: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for f in &self.failures {
            for test in &f.evidence.tests {
                out.entry(test.clone()).or_default().push(f.step);
            }
        }
        out
    }

    /// What every output recorded at `step` says, together.
    fn evidence(step: &PlannedStep) -> Evidence {
        let lines: Vec<String> = step.outputs.iter().flat_map(|o| o.lines.clone()).collect();
        Evidence {
            codes: Recorded::failure_codes(&lines),
            lints: Recorded::failure_lints(&lines),
            tests: Recorded::failing_tests(&lines),
            headline: Recorded::headline(&lines),
        }
    }

    /// The tree a step's commit is diffed against: its first parent's —
    /// main's head for a merge, its own line's previous step on a branch —
    /// or the empty tree before the first step. Scaffolding (seq 0) is not
    /// what the book wrote, so it counts as empty.
    fn parent_tree<'p>(repo: &'p RepoPlan, step: &PlannedStep) -> Option<&'p TreeState> {
        let parent = *step.parents.first()?;
        repo.steps.iter().find(|s| s.seq == parent).map(|s| &s.tree)
    }

    /// Every path's events in one repo, by tree diff. `base` is the spine
    /// index of the repo's first step.
    fn biographies(repo: &RepoPlan, base: usize) -> Vec<FileBiography> {
        let empty = TreeState::default();
        let mut by_path: BTreeMap<&str, Vec<(FileEvent, usize)>> = BTreeMap::new();
        for (i, step) in repo.steps.iter().enumerate() {
            let before = Self::parent_tree(repo, step).unwrap_or(&empty);
            let after = &step.tree;
            let paths: BTreeSet<&str> = before.paths().chain(after.paths()).collect();
            for path in paths {
                let event = match (before.get(path), after.get(path)) {
                    (None, Some(_)) => FileEvent::Created,
                    (Some(_), None) => FileEvent::Deleted,
                    (Some(a), Some(b)) if a != b => FileEvent::Changed,
                    _ => continue,
                };
                by_path.entry(path).or_default().push((event, base + i));
            }
        }
        by_path
            .into_iter()
            .map(|(path, events)| FileBiography {
                repo: repo.repo.clone(),
                path: path.to_string(),
                events,
            })
            .collect()
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod placement_tests {
    use super::*;
    use crate::BowerError;
    use crate::directive::IndexKind;
    use crate::plan::BookPlan;
    use crate::source::{BookSource, Chapter, Location, RepoCatalog, RepoName};

    struct Fixture;

    impl Fixture {
        const STEP: &'static str = "<!-- bower repo=\"failers\" file=\"src/rank.rs\" -->\n```rust\npub enum Rank {}\n```\n";

        fn book(chapters: &[(&str, &str)]) -> BookSource {
            BookSource::from_chapters(chapters.iter().map(|(p, t)| Chapter::new(p, t)).collect())
        }

        fn catalog() -> RepoCatalog {
            RepoCatalog::from_names(&["failers", "spare"])
        }

        /// `init` in both repos: one `#step-init` anchor for two steps.
        const SHARED: &'static str = "<!-- bower repo=\"failers\" step=\"init\" file=\"a.rs\" -->\n```rust\na\n```\n<!-- bower repo=\"spare\" step=\"init\" file=\"b.rs\" -->\n```rust\nb\n```\n";

        fn errors(chapters: &[(&str, &str)]) -> Vec<BowerError> {
            BookPlan::resolve(&Self::book(chapters), &Self::catalog())
                .unwrap_err()
                .0
        }
    }

    #[test]
    fn plan__records_each_placement_in_document_order() {
        let planned = BookPlan::resolve(
            &Fixture::book(&[
                ("ch01.md", Fixture::STEP),
                (
                    "back.md",
                    "# Back matter\n\n<!-- bower index=\"failures\" -->\n\n<!-- bower index=\"files\" repo=\"failers\" -->\n",
                ),
            ]),
            &Fixture::catalog(),
        )
        .unwrap();
        assert_eq!(
            planned.indices,
            vec![
                IndexPlacement {
                    loc: Location::new("back.md", 3),
                    kind: IndexKind::Failures,
                    repo: None,
                },
                IndexPlacement {
                    loc: Location::new("back.md", 5),
                    kind: IndexKind::Files,
                    repo: Some(RepoName::new("failers")),
                },
            ]
        );
    }

    #[test]
    fn plan__index_never_joins_a_step() {
        let bare = BookPlan::resolve(
            &Fixture::book(&[("ch01.md", Fixture::STEP)]),
            &Fixture::catalog(),
        )
        .unwrap();
        let placed = BookPlan::resolve(
            &Fixture::book(&[(
                "ch01.md",
                &format!(
                    "{}\n<!-- bower index=\"steps\" -->\n\n```text\nshown, not a block\n```\n",
                    Fixture::STEP
                ),
            )]),
            &Fixture::catalog(),
        )
        .unwrap();
        assert_eq!(bare.repos, placed.repos);
        assert_eq!(placed.indices.len(), 1);
    }

    #[test]
    fn lock_text__is_unchanged_by_a_placement() {
        let bare = BookPlan::resolve(
            &Fixture::book(&[("ch01.md", Fixture::STEP)]),
            &Fixture::catalog(),
        )
        .unwrap();
        let placed = BookPlan::resolve(
            &Fixture::book(&[
                ("ch01.md", Fixture::STEP),
                ("back.md", "<!-- bower index=\"steps\" -->\n"),
            ]),
            &Fixture::catalog(),
        )
        .unwrap();
        assert_eq!(bare.lock_text(), placed.lock_text());
    }

    #[test]
    fn plan__a_placement_shown_in_a_fence_is_not_placed() {
        let planned = BookPlan::resolve(
            &Fixture::book(&[(
                "ch01.md",
                &format!(
                    "{}\n````markdown\n<!-- bower index=\"steps\" -->\n````\n",
                    Fixture::STEP
                ),
            )]),
            &Fixture::catalog(),
        )
        .unwrap();
        assert_eq!(planned.indices, Vec::new());
    }

    #[test]
    fn plan__index_with_tree_keys_is_refused() {
        let errors = Fixture::errors(&[
            ("ch01.md", Fixture::STEP),
            (
                "back.md",
                "<!-- bower index=\"steps\" file=\"src/x.rs\" -->\n",
            ),
        ]);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(matches!(
            errors.first(),
            Some(BowerError::IndexConflictingKeys { loc }) if loc.line == 1
        ));
    }

    #[test]
    fn plan__index_placed_twice_is_refused_at_the_second() {
        let errors = Fixture::errors(&[
            ("ch01.md", Fixture::STEP),
            (
                "back.md",
                "<!-- bower index=\"steps\" -->\n\n<!-- bower index=\"steps\" -->\n",
            ),
        ]);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(matches!(
            errors.first(),
            Some(BowerError::IndexDuplicate { loc, kind: IndexKind::Steps }) if loc.line == 3
        ));
    }

    #[test]
    fn plan__the_same_kind_for_two_repos_is_not_a_duplicate() {
        let book = Fixture::book(&[
            ("ch01.md", Fixture::STEP),
            (
                "ch02.md",
                "<!-- bower repo=\"spare\" file=\"a.txt\" -->\n```text\na\n```\n",
            ),
            (
                "back.md",
                "<!-- bower index=\"steps\" repo=\"failers\" -->\n<!-- bower index=\"steps\" repo=\"spare\" -->\n",
            ),
        ]);
        let planned = BookPlan::resolve(&book, &Fixture::catalog()).unwrap();
        assert_eq!(planned.indices.len(), 2);
    }

    #[test]
    fn plan__index_on_a_repo_the_book_never_feeds_is_refused() {
        let errors = Fixture::errors(&[
            ("ch01.md", Fixture::STEP),
            ("back.md", "<!-- bower index=\"files\" repo=\"spare\" -->\n"),
        ]);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(matches!(
            errors.first(),
            Some(BowerError::IndexOnEmptyRepo { loc, repo }) if loc.line == 1 && repo == "spare"
        ));
    }

    #[test]
    fn plan__index_over_a_step_id_two_repos_share_is_refused() {
        // Anchors are `step-<id>` with no repo, so a link to `init` could land
        // on either step, and Typst refuses a label that occurs twice.
        let errors = Fixture::errors(&[
            ("ch01.md", Fixture::SHARED),
            ("back.md", "<!-- bower index=\"steps\" -->\n"),
        ]);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(matches!(
            errors.first(),
            Some(BowerError::IndexSharedStepId { loc, step, repos })
                if loc.line == 1 && step == "init" && repos == &["failers".to_string(), "spare".to_string()]
        ));
    }

    #[test]
    fn plan__a_narrowed_index_over_a_shared_step_id_is_refused_too() {
        let errors = Fixture::errors(&[
            ("ch01.md", Fixture::SHARED),
            ("back.md", "<!-- bower index=\"files\" repo=\"spare\" -->\n"),
        ]);
        assert!(
            matches!(errors.first(), Some(BowerError::IndexSharedStepId { .. })),
            "{errors:?}"
        );
    }

    #[test]
    fn plan__a_shared_step_id_without_an_index_still_plans() {
        // Nothing links a step anchor until an index does.
        assert!(
            BookPlan::resolve(
                &Fixture::book(&[("ch01.md", Fixture::SHARED)]),
                &Fixture::catalog()
            )
            .is_ok()
        );
    }

    #[test]
    fn plan__index_on_an_unknown_repo_is_refused() {
        let errors = Fixture::errors(&[
            ("ch01.md", Fixture::STEP),
            ("back.md", "<!-- bower index=\"files\" repo=\"nope\" -->\n"),
        ]);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(matches!(
            errors.first(),
            Some(BowerError::UnknownRepo { repo, .. }) if repo == "nope"
        ));
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod fold_tests {
    use super::*;
    use crate::directive::Expect;
    use crate::plan::BookPlan;
    use crate::source::{BookSource, Chapter, RepoCatalog};

    struct Fixture;

    impl Fixture {
        /// One file created, changed, deleted, and re-created; a touch that
        /// writes the bytes already there; a prose step; a `compile_fail`, a
        /// `test_fail`, and an `expect="none"`.
        const CH01: &'static str = "\
# Scratch, and failing

<!-- bower repo=\"main\" step=\"init\" file=\"src/lib.rs\" -->
```rust
pub fn a() {}
```

<!-- bower repo=\"main\" step=\"scratch\" file=\"src/scratch.rs\" expect=\"compile_fail\" -->
```rust
let n: u32 = \"42\";
```

<!-- bower repo=\"main\" step=\"fixed\" file=\"src/scratch.rs\" op=\"replace\" -->
```rust
let n: u32 = 42;
```

<!-- bower repo=\"main\" step=\"same\" file=\"src/scratch.rs\" op=\"replace\" -->
```rust
let n: u32 = 42;
```

<!-- bower repo=\"main\" op=\"none\" step=\"talk\" expect=\"none\" msg=\"just prose\" -->
";

        const CH02: &'static str = "\
<!-- bower repo=\"main\" step=\"red\" file=\"tests/t.rs\" expect=\"test_fail\" -->
```rust
#[test] fn t() { panic!() }
```

<!-- bower repo=\"main\" step=\"drop\" op=\"delete\" file=\"src/scratch.rs\" -->

<!-- bower repo=\"main\" step=\"again\" file=\"src/scratch.rs\" -->
```rust
// back
```

<!-- bower repo=\"aside\" step=\"other\" file=\"notes.txt\" -->
```text
n
```
";

        fn book() -> BookSource {
            BookSource::from_chapters(vec![
                Chapter::new("ch01.md", Self::CH01),
                Chapter::new("ch02.md", Self::CH02),
            ])
        }

        fn catalog() -> RepoCatalog {
            // "aside" sorts first: catalog order, not document order.
            RepoCatalog::from_names(&["aside", "main"])
        }

        fn back_matter() -> BackMatter {
            let book = Self::book();
            let plan = BookPlan::resolve(&book, &Self::catalog()).unwrap();
            BackMatter::new(&book, &plan)
        }

        fn ids(bm: &BackMatter, idx: impl IntoIterator<Item = usize>) -> Vec<String> {
            idx.into_iter().map(|i| bm.steps[i].id.0.clone()).collect()
        }

        fn biography<'b>(bm: &'b BackMatter, repo: &str, path: &str) -> &'b FileBiography {
            bm.files
                .iter()
                .find(|f| f.repo.0 == repo && f.path == path)
                .unwrap()
        }

        fn events(bm: &BackMatter, repo: &str, path: &str) -> Vec<(FileEvent, String)> {
            Self::biography(bm, repo, path)
                .events
                .iter()
                .map(|(e, i)| (*e, bm.steps[*i].id.0.clone()))
                .collect()
        }
    }

    #[test]
    fn backmatter__spine_lists_every_step_once_in_seq_order() {
        let bm = Fixture::back_matter();
        let spine: Vec<(String, usize, String)> = bm
            .steps
            .iter()
            .map(|s| (s.repo.0.clone(), s.seq, s.id.0.clone()))
            .collect();
        let main = [
            "init", "scratch", "fixed", "same", "talk", "red", "drop", "again",
        ];
        let mut want = vec![("aside".to_string(), 1, "other".to_string())];
        want.extend(
            main.iter()
                .enumerate()
                .map(|(i, id)| ("main".to_string(), i + 1, id.to_string())),
        );
        assert_eq!(spine, want);
    }

    #[test]
    fn backmatter__repos_are_in_catalog_order() {
        let bm = Fixture::back_matter();
        assert_eq!(bm.steps[0].repo.0, "aside");
        assert_eq!(bm.files[0].repo.0, "aside");
    }

    #[test]
    fn backmatter__a_step_ref_names_its_tag_chapter_and_anchor() {
        let bm = Fixture::back_matter();
        let scratch = bm.steps.iter().find(|s| s.id.0 == "scratch").unwrap();
        assert_eq!(scratch.tag, "step-002-scratch");
        assert_eq!(scratch.expect, Expect::CompileFail);
        assert_eq!(scratch.anchor.chapter, "ch01.md");
        assert_eq!(scratch.chapter_title, "Scratch, and failing");
        let red = bm.steps.iter().find(|s| s.id.0 == "red").unwrap();
        // ch02 has no heading: the path stands in.
        assert_eq!(red.chapter_title, "ch02.md");
    }

    #[test]
    fn backmatter__failures_are_exactly_compile_fail_and_test_fail() {
        let bm = Fixture::back_matter();
        assert_eq!(
            Fixture::ids(&bm, bm.failures.iter().map(|f| f.step)),
            ["scratch", "red"]
        );
    }

    #[test]
    fn backmatter__expect_none_is_not_a_failure() {
        let bm = Fixture::back_matter();
        let talk = bm.steps.iter().position(|s| s.id.0 == "talk").unwrap();
        assert_eq!(bm.steps[talk].expect, Expect::Skip);
        assert!(bm.failures.iter().all(|f| f.step != talk));
    }

    #[test]
    fn backmatter__scratch_rs_is_created_changed_deleted() {
        let bm = Fixture::back_matter();
        let events = Fixture::events(&bm, "main", "src/scratch.rs");
        assert_eq!(
            events[..3],
            [
                (FileEvent::Created, "scratch".to_string()),
                (FileEvent::Changed, "fixed".to_string()),
                (FileEvent::Deleted, "drop".to_string()),
            ]
        );
    }

    #[test]
    fn backmatter__a_touch_that_changes_no_bytes_is_not_a_change() {
        let bm = Fixture::back_matter();
        let events = Fixture::events(&bm, "main", "src/scratch.rs");
        assert!(events.iter().all(|(_, id)| id != "same"), "{events:?}");
    }

    #[test]
    fn backmatter__a_prose_step_has_no_file_events() {
        let bm = Fixture::back_matter();
        let talk = bm.steps.iter().position(|s| s.id.0 == "talk").unwrap();
        assert!(
            bm.files
                .iter()
                .flat_map(|f| &f.events)
                .all(|(_, i)| *i != talk)
        );
    }

    #[test]
    fn backmatter__a_recreated_file_is_created_twice() {
        let bm = Fixture::back_matter();
        let events = Fixture::events(&bm, "main", "src/scratch.rs");
        assert_eq!(events.len(), 4, "{events:?}");
        assert_eq!(events[3], (FileEvent::Created, "again".to_string()));
    }

    #[test]
    fn backmatter__files_are_by_repo_then_path() {
        let bm = Fixture::back_matter();
        let keys: Vec<(&str, &str)> = bm
            .files
            .iter()
            .map(|f| (f.repo.0.as_str(), f.path.as_str()))
            .collect();
        assert_eq!(
            keys,
            [
                ("aside", "notes.txt"),
                ("main", "src/lib.rs"),
                ("main", "src/scratch.rs"),
                ("main", "tests/t.rs"),
            ]
        );
    }

    #[test]
    fn backmatter__a_branch_step_diffs_against_its_own_line() {
        // `try` forks from `init` and writes b.rs; main's `more` then writes
        // c.rs. Diffed against `seq - 1`, `more` would appear to delete b.rs.
        let text = "\
<!-- bower repo=\"main\" step=\"init\" file=\"a.rs\" -->
```rust
a
```

<!-- bower repo=\"main\" step=\"try\" file=\"b.rs\" branch=\"try/b\" -->
```rust
b
```

<!-- bower repo=\"main\" step=\"more\" file=\"c.rs\" -->
```rust
c
```
";
        let book = BookSource::from_chapters(vec![Chapter::new("ch.md", text)]);
        let plan = BookPlan::resolve(&book, &RepoCatalog::from_names(&["main"])).unwrap();
        let bm = BackMatter::new(&book, &plan);
        let b = Fixture::events(&bm, "main", "b.rs");
        assert_eq!(b, [(FileEvent::Created, "try".to_string())]);
        let c = Fixture::events(&bm, "main", "c.rs");
        assert_eq!(c, [(FileEvent::Created, "more".to_string())]);
    }

    #[test]
    fn backmatter__is_deterministic() {
        assert_eq!(Fixture::back_matter(), Fixture::back_matter());
    }

    #[test]
    fn backmatter__an_empty_plan_is_empty() {
        let book = BookSource::from_chapters(vec![Chapter::new("ch.md", "# Prose only\n")]);
        let plan = BookPlan::resolve(&book, &RepoCatalog::from_names(&["main"])).unwrap();
        assert_eq!(BackMatter::new(&book, &plan), BackMatter::default());
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod evidence_tests {
    use super::*;
    use crate::plan::BookPlan;
    use crate::source::{BookSource, Chapter, RepoCatalog};

    struct Fixture;

    impl Fixture {
        const CH: &'static str = "\
<!-- bower repo=\"r\" step=\"base\" file=\"a.rs\" -->
```rust
a
```

<!-- bower repo=\"r\" step=\"mismatch\" file=\"b.rs\" expect=\"compile_fail\" -->
```rust
b
```

<!-- bower repo=\"r\" output=\"check\" -->
```text
warning[E0599]: unused
error[E0308]: mismatched types
error: could not compile `r`
```

<!-- bower repo=\"r\" step=\"red\" file=\"c.rs\" expect=\"test_fail\" -->
```rust
c
```

<!-- bower repo=\"r\" output=\"verify\" -->
```text
[...]
thread 'tests::greets' panicked at src/lib.rs:20:9:
[...]
```

<!-- bower repo=\"r\" step=\"manifest\" file=\"Cargo.toml\" expect=\"compile_fail\" -->
```toml
[package
```

<!-- bower repo=\"r\" step=\"unrecorded\" file=\"d.rs\" expect=\"compile_fail\" -->
```rust
d
```

<!-- bower repo=\"r\" step=\"linted\" file=\"e.rs\" expect=\"compile_fail\" -->
```rust
e
```

<!-- bower repo=\"r\" output=\"check\" -->
```text
error: used `unwrap()` on an `Option` value
  = note: `-D clippy::unwrap-used` implied by `-D warnings`
```
";

        fn back_matter() -> BackMatter {
            let book = BookSource::from_chapters(vec![Chapter::new("ch.md", Self::CH)]);
            let plan = BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"])).unwrap();
            BackMatter::new(&book, &plan)
        }

        fn id(bm: &BackMatter, step: usize) -> &str {
            &bm.steps[step].id.0
        }
    }

    #[test]
    fn backmatter__evidence_reads_codes_tests_and_headline() {
        let bm = Fixture::back_matter();
        let mismatch = &bm.failures[0];
        assert_eq!(Fixture::id(&bm, mismatch.step), "mismatch");
        assert_eq!(mismatch.evidence.codes, ["E0308"]);
        assert_eq!(
            mismatch.evidence.headline.as_deref(),
            Some("error[E0308]: mismatched types")
        );
        let red = &bm.failures[1];
        assert_eq!(red.evidence.tests, ["tests::greets"]);
        assert_eq!(red.evidence.codes, Vec::<String>::new());
    }

    #[test]
    fn backmatter__a_failure_with_no_recording_has_no_evidence() {
        let bm = Fixture::back_matter();
        let unrecorded = bm
            .failures
            .iter()
            .find(|f| Fixture::id(&bm, f.step) == "unrecorded")
            .unwrap();
        assert_eq!(unrecorded.evidence, Evidence::default());
    }

    #[test]
    fn backmatter__by_code_keys_each_failure_under_its_codes() {
        let bm = Fixture::back_matter();
        let by_code = bm.by_code();
        assert_eq!(by_code.keys().collect::<Vec<_>>(), ["E0308"]);
        let ids: Vec<&str> = by_code["E0308"]
            .iter()
            .map(|i| Fixture::id(&bm, *i))
            .collect();
        assert_eq!(ids, ["mismatch"]);
    }

    #[test]
    fn backmatter__uncoded_failures_are_listed_not_dropped() {
        let bm = Fixture::back_matter();
        let ids: Vec<&str> = bm.uncoded().iter().map(|i| Fixture::id(&bm, *i)).collect();
        assert_eq!(ids, ["red", "manifest", "unrecorded"]);
    }

    #[test]
    fn backmatter__evidence_reads_denied_lints() {
        let bm = Fixture::back_matter();
        let linted = bm
            .failures
            .iter()
            .find(|f| Fixture::id(&bm, f.step) == "linted")
            .unwrap();
        assert_eq!(linted.evidence.lints, ["clippy::unwrap_used"]);
        assert_eq!(linted.evidence.codes, Vec::<String>::new());
    }

    #[test]
    fn backmatter__by_lint_keys_each_failure_under_its_lints() {
        let bm = Fixture::back_matter();
        let by_lint = bm.by_lint();
        let ids: Vec<&str> = by_lint["clippy::unwrap_used"]
            .iter()
            .map(|i| Fixture::id(&bm, *i))
            .collect();
        assert_eq!(ids, ["linted"]);
    }

    #[test]
    fn backmatter__by_test_keys_each_failure_under_its_tests() {
        let bm = Fixture::back_matter();
        let by_test = bm.by_test();
        let ids: Vec<&str> = by_test["tests::greets"]
            .iter()
            .map(|i| Fixture::id(&bm, *i))
            .collect();
        assert_eq!(ids, ["red"]);
        assert_eq!(by_test.len(), 1);
    }
}
