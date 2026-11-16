//! Home blocks (EPIC-28): where an author placed `<!-- bower home="…" -->`.
//!
//! A home block is a fact about the whole book — its cover, its edition, its
//! contents, what can be heard — that the renderer writes in place of the
//! directive. The kernel only finds them: it never pairs one with a fence,
//! never gives one a step, and never writes one into the lock.

use crate::block::Fence;
use crate::directive::{Directive, HomeKind};
use crate::source::{BookSource, Location};
use crate::{BowerError, Errors};

/// One `home="…"` directive, where it was written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HomeBlock {
    pub loc: Location,
    pub kind: HomeKind,
}

impl HomeBlock {
    /// Every home block in the book, in document order. What is wrong with
    /// one is added to `errors`.
    ///
    /// Fence-aware, like [`crate::block::Block::extract`]: a chapter that
    /// *shows* a home directive inside a code block has not placed one. A
    /// directive that does not parse is left to `extract`, which reports it
    /// once.
    #[must_use]
    pub fn locate(book: &BookSource, errors: &mut Errors) -> Vec<HomeBlock> {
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
                        && let Some(kind) = d.home
                    {
                        if d.only_home() {
                            found.push(HomeBlock { loc, kind });
                        } else {
                            errors.push(BowerError::HomeConflictingKeys { loc });
                        }
                    }
                }
                i += 1;
            }
        }
        found
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod home_tests {
    use super::*;
    use crate::plan::BookPlan;
    use crate::source::{Chapter, RepoCatalog};

    struct Fixture;

    impl Fixture {
        const STEP: &'static str = "<!-- bower repo=\"failers\" file=\"src/rank.rs\" -->\n```rust\npub enum Rank {}\n```\n";

        fn book(chapters: &[(&str, &str)]) -> BookSource {
            BookSource::from_chapters(chapters.iter().map(|(p, t)| Chapter::new(p, t)).collect())
        }

        fn catalog() -> RepoCatalog {
            RepoCatalog::from_names(&["failers"])
        }
    }

    #[test]
    fn locate__finds_each_in_document_order() {
        let book = Fixture::book(&[
            (
                "home.md",
                "# Home\n\n<!-- bower home=\"cover\" -->\n\nProse.\n\n<!-- bower home=\"contents\" -->\n",
            ),
            ("ch01.md", "# One\n\n<!-- bower home=\"media\" -->\n"),
        ]);
        let mut errors = Errors::default();
        let found = HomeBlock::locate(&book, &mut errors);
        assert!(errors.is_empty());
        assert_eq!(
            found,
            vec![
                HomeBlock {
                    loc: Location::new("home.md", 3),
                    kind: HomeKind::Cover
                },
                HomeBlock {
                    loc: Location::new("home.md", 7),
                    kind: HomeKind::Contents
                },
                HomeBlock {
                    loc: Location::new("ch01.md", 3),
                    kind: HomeKind::Media
                },
            ]
        );
    }

    #[test]
    fn locate__a_directive_shown_in_a_fence_is_not_placed() {
        let book = Fixture::book(&[(
            "home.md",
            "````markdown\n<!-- bower home=\"cover\" -->\n````\n",
        )]);
        let mut errors = Errors::default();
        let found = HomeBlock::locate(&book, &mut errors);
        assert_eq!(found, Vec::new());
        assert!(errors.is_empty());
    }

    #[test]
    fn plan__home_with_file_key_is_refused() {
        let book = Fixture::book(&[(
            "home.md",
            "<!-- bower home=\"cover\" file=\"src/x.rs\" -->\n",
        )]);
        let errors = BookPlan::resolve(&book, &Fixture::catalog()).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(matches!(
            errors.0.first(),
            Some(BowerError::HomeConflictingKeys { loc }) if loc.line == 1
        ));
    }

    #[test]
    fn plan__a_bad_home_value_is_reported_once() {
        let book = Fixture::book(&[("home.md", "<!-- bower home=\"blurb\" -->\n")]);
        let errors = BookPlan::resolve(&book, &Fixture::catalog()).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
    }

    #[test]
    fn plan__home_takes_no_fence() {
        // The fence after a home directive is ordinary content: it neither
        // becomes a block nor is refused for lacking a repo.
        let book = Fixture::book(&[(
            "home.md",
            "<!-- bower home=\"contents\" -->\n\n```rust\nfn shown() {}\n```\n",
        )]);
        let planned = BookPlan::resolve(&book, &Fixture::catalog()).unwrap();
        assert_eq!(planned.repos, Vec::new());
        assert_eq!(planned.homes.len(), 1);
    }

    #[test]
    fn plan__home_does_not_change_the_lock() {
        let bare = Fixture::book(&[("ch01.md", Fixture::STEP)]);
        let with_home = Fixture::book(&[
            (
                "home.md",
                "# Home\n\n<!-- bower home=\"cover\" -->\n<!-- bower home=\"editions\" -->\n",
            ),
            ("ch01.md", Fixture::STEP),
        ]);
        let a = BookPlan::resolve(&bare, &Fixture::catalog()).unwrap();
        let b = BookPlan::resolve(&with_home, &Fixture::catalog()).unwrap();
        assert_eq!(a.lock_text(), b.lock_text());
        assert_eq!(a.repos, b.repos);
        assert_eq!(b.homes.len(), 2);
    }

    #[test]
    fn plan__home_ends_an_open_part_group() {
        // A home directive is still a directive: a part continuation after
        // it has no head to join.
        let text = "<!-- bower repo=\"failers\" file=\"src/a.rs\" part=\"one\" -->\n```rust\nfn a() {}\n```\n<!-- bower home=\"cover\" -->\n<!-- bower part=\"two\" -->\n```rust\nfn b() {}\n```\n";
        let errors = BookPlan::resolve(&Fixture::book(&[("ch01.md", text)]), &Fixture::catalog())
            .unwrap_err();
        assert!(
            errors
                .0
                .iter()
                .any(|e| matches!(e, BowerError::PartWithoutHead { .. })),
            "{errors:?}"
        );
    }
}
