//! The fixture corpus: every fixture is a complete, named book source with
//! its catalog. `Fixture::valid()` fixtures must plan cleanly; `Fixture::broken()` fixtures
//! must each produce their named error. A test that needs "a book shaped
//! like X" takes it from here instead of inventing one inline.

use bower_core::prelude::*;

/// A named book + catalog pair the corpus hands to tests.
#[derive(Clone, Debug)]
pub struct Fixture {
    pub name: &'static str,
    pub book: BookSource,
    pub catalog: RepoCatalog,
}

impl Fixture {
    fn new(name: &'static str, book: BookSource, catalog: RepoCatalog) -> Self {
        Self {
            name,
            book,
            catalog,
        }
    }
}

/// Every tag `hello-playbook` produces, in order. Public so the kernel's tests
/// and the CLI's replay tests assert against one list rather than two that can
/// drift apart.
pub const HELLO_PLAYBOOK_TAGS: &[&str] = &[
    "step-001-cargo-init",
    "step-002-hello-runs",
    "step-003-makefile",
    "step-004-make-help",
    "step-005-rustfmt",
    "step-006-toolchain",
    "step-007-lints",
    "step-008-gate-fmt-clippy",
    "step-009-greet-lib",
    "step-010-greet-test",
    "step-011-test-that-fails",
    "step-012-test-that-passes",
    "step-013-wont-compile",
    "step-014-scratch-fixed",
    "step-015-deny-toml",
    "step-016-security-scan",
    "step-017-gate-test-audit",
    "step-018-tool-versions",
    "step-019-ci-workflow",
    "step-020-drop-scratch",
    "step-021-shout",
    "step-022-greet-many",
    "step-023-greet-many-test",
    "step-024-changelog",
    "step-025-merge-greet-many",
    "step-026-session",
    "step-027-repl-example",
    "step-028-repl-wasm",
    "step-029-long-names",
    "step-030-long-names-reply",
    "step-031-yell",
    "step-032-yell-done",
];

/// Every path the book's main line leaves behind. The generated repository
/// adds `STEPS.md` and `PULLS.md` on top of these; the kernel never sees
/// either.
pub const HELLO_PLAYBOOK_FINAL_PATHS: &[&str] = &[
    ".github/workflows/ci.yml",
    ".tool-versions",
    "CHANGELOG.md",
    "Cargo.toml",
    "Makefile",
    "bin/security-scan",
    "deny.toml",
    "examples/repl.rs",
    "rust-toolchain.toml",
    "rustfmt.toml",
    "src/lib.rs",
    "src/main.rs",
    "src/session.rs",
    "tests/yell.rs",
];

/// The branch saga (EPIC-09): the spike's six steps as a chapter. One branch
/// fails and is left standing; one is broken, fixed, and merged; main moves on
/// a different file in between. Public so tests can derive variants from the
/// text instead of restating it.
pub const BRANCH_SAGA: &str = concat!(
    "# The rank saga, with branches\n\n",
    "<!-- bower repo=\"failers\" step=\"rank-enum\" file=\"src/rank.rs\" msg=\"ch01: the Rank enum\" -->\n",
    "```rust\n#[derive(Clone, Copy, Debug, Eq, PartialEq)]\npub enum Rank { Ace, King, Queen, Blank }\n```\n",
    "<!-- bower repo=\"failers\" step=\"rank-enum\" file=\"src/lib.rs\" -->\n",
    "```rust\npub mod rank;\n```\n\n",
    "## A branch that fails, and stays\n\n",
    "<!-- bower repo=\"failers\" step=\"lookup-table\" branch=\"try/lookup-table\" file=\"src/rank.rs\" op=\"append\" expect=\"test_fail\" msg=\"ch01: try a lookup table instead\" -->\n",
    "```rust\npub const RANKS: [Rank; 3] = [Rank::Ace, Rank::King, Rank::Queen];\n#[test] fn lookup_covers_every_char() { assert_eq!(RANKS.len(), 4); }\n```\n",
    "<!-- bower repo=\"failers\" branch=\"try/lookup-table\" pr=\"Try a lookup table for ranks\" -->\n",
    "```markdown\nFaster? Maybe. Correct? The test says no.\n```\n\n",
    "## Meanwhile, on main\n\n",
    "<!-- bower repo=\"failers\" step=\"lib-doc\" file=\"src/lib.rs\" op=\"replace\" msg=\"ch01: document the crate\" -->\n",
    "```rust\n//! A deck of cards, built the failing way.\npub mod rank;\n```\n\n",
    "## The pull request\n\n",
    "<!-- bower repo=\"failers\" step=\"from-char-broken\" branch=\"from-char\" file=\"src/rank.rs\" op=\"append\" expect=\"compile_fail\" msg=\"ch02: From<char>, non-exhaustive\" -->\n",
    "```rust\nimpl From<char> for Rank {\n    fn from(c: char) -> Self {\n        match c { 'A' => Rank::Ace, 'K' => Rank::King, 'Q' => Rank::Queen }\n    }\n}\n```\n",
    "<!-- bower repo=\"failers\" branch=\"from-char\" pr=\"Rank::from(char)\" -->\n",
    "```markdown\nEvery char needs an answer.\n\nCloses the gap the reviewer found.\n```\n\n",
    "<!-- bower repo=\"failers\" step=\"from-char-fixed\" branch=\"from-char\" file=\"src/rank.rs\" op=\"replace\" msg=\"ch02: From<char>, every arm answered\" -->\n",
    "```rust\n#[derive(Clone, Copy, Debug, Eq, PartialEq)]\npub enum Rank { Ace, King, Queen, Blank }\nimpl From<char> for Rank {\n    fn from(c: char) -> Self {\n        match c { 'A' => Rank::Ace, 'K' => Rank::King, 'Q' => Rank::Queen, _ => Rank::Blank }\n    }\n}\n```\n\n",
    "<!-- bower repo=\"failers\" step=\"merge-from-char\" merge=\"from-char\" op=\"none\" msg=\"ch02: merge from-char\" -->\n",
);

/// Books that write one file as several fences (EPIC-24).
pub struct PartFixtures;

impl PartFixtures {
    /// A part group on every op that can take one: a three-part `create`
    /// with prose between and a display span inside a part, then a two-part
    /// `region` and a two-part `append`, each ending on a lone `}` that only
    /// in-order anchoring places right.
    #[must_use]
    pub fn part_groups() -> Fixture {
        Fixture::new(
            "part_groups",
            BookSource::from_chapters(vec![Fixture::chapter(
                "ch05-parts.md",
                concat!(
                    "# Parts

",
                    "<!-- bower repo=\"failers\" step=\"parts\" file=\"src/env.rs\" part=\"use\" -->\n",
                    "```rust\nuse std::env;\n// bower:begin body\n// bower:end body\n```\n\n",
                    "The function opens.\n\n",
                    "<!-- bower part=\"open\" -->\n",
                    "```rust,ignore\n// bower:show\npub fn args() -> usize {\n// bower:show end\n    env::args().count()\n```\n\n",
                    "And closes.\n\n",
                    "<!-- bower part=\"close\" -->\n",
                    "```rust\n}\n```\n\n",
                    "<!-- bower repo=\"failers\" step=\"body\" file=\"src/env.rs\" op=\"region\" region=\"body\" part=\"a\" -->\n",
                    "```rust\npub fn one() {\n```\n\n",
                    "<!-- bower part=\"b\" -->\n",
                    "```rust\n}\n```\n\n",
                    "<!-- bower repo=\"failers\" step=\"tail\" file=\"src/env.rs\" op=\"append\" part=\"x\" -->\n",
                    "```rust\npub fn two() {\n```\n\n",
                    "<!-- bower part=\"y\" -->\n",
                    "```rust\n}\n```\n",
                ),
            )]),
            Fixture::failers(),
        )
    }

    /// One broken book per part refusal.
    fn broken() -> Vec<(&'static str, Fixture)> {
        vec![
            Fixture::single(
                "PartWithoutHead",
                "<!-- bower part=\"two\" -->\n```rust\nx\n```\n",
            ),
            Fixture::single(
                "DuplicatePart",
                "<!-- bower repo=\"failers\" file=\"a.rs\" part=\"one\" -->\n```rust\nx\n```\n<!-- bower part=\"one\" -->\n```rust\ny\n```\n",
            ),
            Fixture::single(
                "PartForeignKey",
                "<!-- bower repo=\"failers\" file=\"a.rs\" part=\"one\" -->\n```rust\nx\n```\n<!-- bower part=\"two\" step=\"s\" -->\n```rust\ny\n```\n",
            ),
            Fixture::single(
                "PartLanguageMismatch",
                "<!-- bower repo=\"failers\" file=\"a.rs\" part=\"one\" -->\n```rust\nx\n```\n<!-- bower part=\"two\" -->\n```toml\ny\n```\n",
            ),
        ]
    }
}

/// Media sheets (EPIC-26): one chapter, and what a sheet can say about it.
pub struct MediaFixtures;

impl MediaFixtures {
    const CHAPTER: &'static str = concat!(
        "# Ranks\n\nA rank is a card's height.\n\n",
        "## The enum\n\n",
        "<!-- bower repo=\"failers\" step=\"rank\" file=\"src/rank.rs\" -->\n",
        "```rust\npub enum Rank { Ace }\n```\n\n",
        "## Again\n\nOnce more.\n\n",
        "## Again\n\nAnd a last time.\n",
    );

    fn sheet(name: &'static str, text: &str) -> Fixture {
        let mut book =
            BookSource::from_chapters(vec![Fixture::chapter("src/ranks.md", Self::CHAPTER)]);
        book.media
            .insert("media/ranks.media".to_string(), text.to_string());
        Fixture::new(name, book, Fixture::failers())
    }

    /// Every shape a sheet can take at once: two files in one chapter, a
    /// section numbered by mdBook, a video on a step with its still and its
    /// captions, an audio and a video on one section, a stamp that no longer
    /// holds, and a section nobody has read.
    #[must_use]
    pub fn narrated() -> Fixture {
        Self::sheet(
            "narrated",
            concat!(
                "# read on a Tuesday\n",
                "format 1\n\n",
                "audio ranks      file=\"ranks.m4a\" at=0:00\n",
                "audio the-enum   file=\"ranks.m4a\" at=0:41.500 text=0000000000000000\n",
                "video the-enum   file=\"enum.mp4\" at=0:00\n",
                "video step:rank  file=\"enum.mp4\" at=1:10 poster=\"enum.jpg\" captions=\"enum.vtt\"\n",
                "audio again-1    file=\"again.m4a\" at=0:00\n",
            ),
        )
    }

    /// Broken sheets, one per error. Their books plan; only
    /// [`MediaPlan::resolve`] refuses them.
    #[must_use]
    pub fn broken() -> Vec<(&'static str, Fixture)> {
        [
            ("MediaParse", "format 1\naudio ranks at=0:00\n"),
            (
                "MediaBadTime",
                "format 1\naudio ranks file=\"a.m4a\" at=1:75\n",
            ),
            (
                "MediaUnknownSection",
                "format 1\naudio rank file=\"a.m4a\" at=0:00\n",
            ),
            (
                "MediaUnknownStep",
                "format 1\nvideo step:ranks file=\"a.mp4\" at=0:00\n",
            ),
            (
                "MediaDuplicate",
                "format 1\naudio ranks file=\"a.m4a\" at=0:00\naudio ranks file=\"b.m4a\" at=0:00\n",
            ),
            (
                "MediaOutOfOrder",
                "format 1\naudio ranks file=\"a.m4a\" at=0:30\naudio again file=\"a.m4a\" at=0:10\n",
            ),
        ]
        .into_iter()
        .map(|(name, text)| (name, Self::sheet(name, text)))
        .collect()
    }
}

/// Books with a REPL transcript (EPIC-25).
pub struct ReplFixtures;

impl ReplFixtures {
    /// Every refusal a `repl` block can raise, one book each.
    #[must_use]
    pub fn broken() -> Vec<(&'static str, Fixture)> {
        vec![
            Fixture::single(
                "ReplUnbound",
                "<!-- bower repo=\"failers\" repl=\"cargo run -q\" -->\n```text\n> a\n```\n<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            ),
            Fixture::single(
                "ReplUnknownStep",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" repl=\"cargo run -q\" step=\"ghost\" -->\n```text\n> a\n```\n",
            ),
            Fixture::single(
                "ReplConflictingKeys",
                "<!-- bower repo=\"failers\" repl=\"cargo run -q\" file=\"a.rs\" -->\n```text\n> a\n```\n",
            ),
            Fixture::single(
                "ReplNeverRuns",
                "<!-- bower repo=\"failers\" file=\"a.rs\" expect=\"compile_fail\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" repl=\"cargo run -q\" -->\n```text\n> a\n```\n",
            ),
            Fixture::single(
                "ReplReplyBeforeInput",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" repl=\"cargo run -q\" -->\n```text\nhello\n```\n",
            ),
        ]
    }
}

impl Fixture {
    fn failers() -> RepoCatalog {
        RepoCatalog::from_names(&["failers"])
    }

    fn chapter(path: &str, text: &str) -> Chapter {
        Chapter::new(path, text)
    }

    fn hello_playbook_catalog() -> RepoCatalog {
        RepoCatalog::from_names(&["hello-playbook"])
    }

    /// The sample book: a dev-playbook-shaped Rust hello world, taught in eight
    /// chapters — the seventh on branches, the eighth a REPL — that build the repository they
    /// describe, plus two appendices — one crediting the cover artwork, one
    /// holding the figures gallery (EPIC-18) — and a footnotes page, which carry
    /// no directives at all: the fixture's prose-only chapters.
    ///
    /// The chapters live on disk under `books/hello-playbook/src/` and are pulled
    /// in with `include_str!`, which resolves at compile time — the kernel still
    /// sees nothing but text, and the testkit does no runtime I/O.
    #[must_use]
    pub fn hello_playbook() -> Fixture {
        Fixture::new(
            "hello-playbook",
            BookSource::from_chapters(vec![
                Self::chapter(
                    "src/home.md",
                    include_str!("../../books/hello-playbook/src/home.md"),
                ),
                Self::chapter(
                    "src/ch01-a-repo-that-builds.md",
                    include_str!("../../books/hello-playbook/src/ch01-a-repo-that-builds.md"),
                ),
                Self::chapter(
                    "src/ch02-the-gate.md",
                    include_str!("../../books/hello-playbook/src/ch02-the-gate.md"),
                ),
                Self::chapter(
                    "src/ch03-lints-and-format.md",
                    include_str!("../../books/hello-playbook/src/ch03-lints-and-format.md"),
                ),
                Self::chapter(
                    "src/ch04-tests-and-failing-on-purpose.md",
                    include_str!(
                        "../../books/hello-playbook/src/ch04-tests-and-failing-on-purpose.md"
                    ),
                ),
                Self::chapter(
                    "src/ch05-supply-chain.md",
                    include_str!("../../books/hello-playbook/src/ch05-supply-chain.md"),
                ),
                Self::chapter(
                    "src/ch06-ci.md",
                    include_str!("../../books/hello-playbook/src/ch06-ci.md"),
                ),
                Self::chapter(
                    "src/ch07-try-it-on-a-branch.md",
                    include_str!("../../books/hello-playbook/src/ch07-try-it-on-a-branch.md"),
                ),
                Self::chapter(
                    "src/ch08-talk-to-it.md",
                    include_str!("../../books/hello-playbook/src/ch08-talk-to-it.md"),
                ),
                Self::chapter(
                    "src/ch09-when-it-breaks.md",
                    include_str!("../../books/hello-playbook/src/ch09-when-it-breaks.md"),
                ),
                Self::chapter(
                    "src/appendix-credits.md",
                    include_str!("../../books/hello-playbook/src/appendix-credits.md"),
                ),
                Self::chapter(
                    "src/appendix-figures.md",
                    include_str!("../../books/hello-playbook/src/appendix-figures.md"),
                ),
                Self::chapter(
                    "src/appendix-back-matter.md",
                    include_str!("../../books/hello-playbook/src/appendix-back-matter.md"),
                ),
                Self::chapter(
                    "src/FOOTNOTES.md",
                    include_str!("../../books/hello-playbook/src/FOOTNOTES.md"),
                ),
            ])
            // The three parts of `SUMMARY.md`, grouped by the gate (EPIC-17). The
            // appendix sits under a separator, outside Part III.
            .with_parts(vec![
                PartMark::new(
                    "Part I: A repo and its gate",
                    "src/ch01-a-repo-that-builds.md",
                ),
                PartMark::new(
                    "Part II: What the gate checks",
                    "src/ch03-lints-and-format.md",
                ),
                PartMark::new("Part III: The gate at work", "src/ch06-ci.md"),
            ])
            .unwrap_or_else(|e| unreachable!("the sample's parts fit its chapters: {e}")),
            Self::hello_playbook_catalog(),
        )
    }

    /// The smallest possible book: one chapter, one create block.
    #[must_use]
    pub fn minimal() -> Fixture {
        Fixture::new(
            "minimal",
            BookSource::from_chapters(vec![Self::chapter(
                "ch01.md",
                concat!(
                    "# Hello\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" -->\n",
                    "```rust\npub fn hello() {}\n```\n",
                ),
            )]),
            Self::failers(),
        )
    }

    /// The spec § 9 worked example as an executable fixture: the `Rank` story
    /// from pkcore's DIARY — create, an intentionally failing region step, the
    /// fix plus appended tests as one multi-block step.
    #[must_use]
    pub fn rank_saga() -> Fixture {
        Fixture::new(
            "rank_saga",
            BookSource::from_chapters(vec![Self::chapter(
                "ch01-ranks.md",
                concat!(
                    "# Introduce Rank\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/rank.rs\" step=\"rank-enum\" -->\n",
                    "```rust\n",
                    "#[derive(Clone, Copy, Debug, Eq, PartialEq)]\n",
                    "pub enum Rank { Ace, King }\n",
                    "// bower:begin from_char\n",
                    "// bower:end from_char\n",
                    "// bower:begin tests\n",
                    "// bower:end tests\n",
                    "```\n\n",
                    "## The failing version\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/rank.rs\" op=\"region\" region=\"from_char\" step=\"from-char-broken\" expect=\"compile_fail\" -->\n",
                    "```rust\n",
                    "impl From<char> for Rank {\n",
                    "    fn from(c: char) -> Self { match c { 'A' => Rank::Ace } }\n",
                    "}\n",
                    "```\n\n",
                    "## The fix, tested the brute-force way\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/rank.rs\" op=\"region\" region=\"from_char\" step=\"from-char\" -->\n",
                    "```rust\n",
                    "impl From<char> for Rank {\n",
                    "    fn from(c: char) -> Self {\n",
                    "        match c { 'A' => Rank::Ace, _ => Rank::King }\n",
                    "    }\n",
                    "}\n",
                    "```\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/rank.rs\" op=\"region\" region=\"tests\" step=\"from-char\" -->\n",
                    "```rust\n",
                    "#[cfg(test)]\n",
                    "mod rank_tests {\n",
                    "    use super::*;\n",
                    "    #[test]\n",
                    "    fn from__ace() { assert_eq!(Rank::from('A'), Rank::Ace); }\n",
                    "}\n",
                    "```\n",
                ),
            )]),
            Self::failers(),
        )
    }

    /// One book feeding two repos, with an `after=` bend in the order.
    #[must_use]
    pub fn multi_repo() -> Fixture {
        Fixture::new(
            "multi_repo",
            BookSource::from_chapters(vec![Self::chapter(
                "ch01.md",
                concat!(
                    "# Two repos\n\n",
                    "<!-- bower repo=\"failers\" file=\"a.rs\" step=\"early\" after=\"late\" -->\n",
                    "```rust\nfn a() {}\n```\n\n",
                    "<!-- bower repo=\"clock\" file=\"c.rs\" -->\n",
                    "```rust\nfn c() {}\n```\n\n",
                    "<!-- bower repo=\"failers\" file=\"b.rs\" step=\"late\" -->\n",
                    "```rust\nfn b() {}\n```\n",
                ),
            )]),
            RepoCatalog::from_names(&["failers", "clock"]),
        )
    }

    /// Every display-marker texture at once: hidden lines, an anonymous span,
    /// named spans with a `show=` filter, and a fully-elided block.
    #[must_use]
    pub fn display_textures() -> Fixture {
        Fixture::new(
            "display_textures",
            BookSource::from_chapters(vec![Self::chapter(
                "ch02-display.md",
                concat!(
                    "# Display\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/show.rs\" step=\"show\" -->\n",
                    "```rust\n",
                    "# use std::fmt::Debug;\n",
                    "fn boilerplate() {}\n",
                    "// bower:show\n",
                    "pub fn the_point() {}\n",
                    "// bower:show end\n",
                    "```\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/named.rs\" step=\"named\" show=\"two\" -->\n",
                    "```rust\n",
                    "// bower:show begin one\n",
                    "fn first() {}\n",
                    "// bower:show end\n",
                    "// bower:show begin two\n",
                    "fn second() {}\n",
                    "// bower:show end\n",
                    "```\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/silent.rs\" step=\"silent\" hidden=\"false\" -->\n",
                    "```rust\n",
                    "# fn never_in_repo() {}\n",
                    "fn in_repo() {}\n",
                    "```\n",
                ),
            )]),
            Self::failers(),
        )
    }

    /// Every remaining op in one book: replace, append, delete (with `paths`),
    /// copy, and a prose-only step.
    #[must_use]
    pub fn op_sampler() -> Fixture {
        let mut book = BookSource::from_chapters(vec![Self::chapter(
            "ch03-ops.md",
            concat!(
                "# Ops\n\n",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nv1\n```\n\n",
                "<!-- bower repo=\"failers\" file=\"b.rs\" -->\n```rust\nkeep\n```\n\n",
                "<!-- bower repo=\"failers\" file=\"a.rs\" op=\"replace\" -->\n```rust\nv2\n```\n\n",
                "<!-- bower repo=\"failers\" file=\"a.rs\" op=\"append\" msg=\"grow a\" -->\n```rust\nv3\n```\n\n",
                "<!-- bower repo=\"failers\" file=\"logo.png\" op=\"copy\" src=\"img/logo.png\" -->\n\n",
                "<!-- bower repo=\"failers\" op=\"none\" msg=\"a refactor the book narrates\" expect=\"none\" -->\n\n",
                "<!-- bower repo=\"failers\" op=\"delete\" file=\"a.rs\" paths=\"logo.png\" -->\n",
            ),
        )]);
        book.assets
            .insert("img/logo.png".to_string(), vec![0x89, 0x50, 0x4e, 0x47]);
        Fixture::new("op_sampler", book, Self::failers())
    }

    /// The block library in use: chapter includes a library block and
    /// overrides its message; unicode in the message for good measure.
    #[must_use]
    pub fn include_library() -> Fixture {
        let mut book = BookSource::from_chapters(vec![Self::chapter(
            "ch04-include.md",
            "# Include\n\n<!-- bower include=\"blocks/rank.md\" msg=\"Rank enum — the café edition ♠\" -->\n",
        )]);
        book.library.insert(
            "blocks/rank.md".to_string(),
            concat!(
                "<!-- bower repo=\"failers\" file=\"src/rank.rs\" msg=\"library default\" -->\n",
                "```rust\npub enum Rank { Ace }\n```\n",
            )
            .to_string(),
        );
        Fixture::new("include_library", book, Self::failers())
    }

    /// Directives that must NOT be parsed: inside a foreign fence, and inside
    /// a wider fence showing Bower's own syntax.
    #[must_use]
    pub fn self_hosting_chapter() -> Fixture {
        Fixture::new(
            "self_hosting_chapter",
            BookSource::from_chapters(vec![Self::chapter(
                "ch05-meta.md",
                concat!(
                    "# How Bower works\n\n",
                    "````markdown\n",
                    "<!-- bower repo=\"failers\" file=\"would-be-a-bug.rs\" -->\n",
                    "```rust\nnot real\n```\n",
                    "````\n\n",
                    "<!-- bower repo=\"failers\" file=\"real.rs\" -->\n",
                    "```rust\nreal\n```\n",
                ),
            )]),
            Self::failers(),
        )
    }

    /// The § 15 play track: a step, a doc-order play cell bound to it, and
    /// an explicitly-bound play cell from a later chapter position.
    #[must_use]
    pub fn notebook_play() -> Fixture {
        Fixture::new(
            "notebook_play",
            BookSource::from_chapters(vec![Self::chapter(
                "ch06-notebook.md",
                concat!(
                    "# Playable Rank\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/rank.rs\" step=\"rank\" -->\n",
                    "```rust\npub enum Rank { Ace }\n```\n\n",
                    "<!-- bower repo=\"failers\" notebook=\"play\" -->\n",
                    "```python\nfrom failers import Rank\nRank.from_char(\"A\")\n```\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lo.rs\" step=\"lo\" -->\n",
                    "```rust\npub enum Lo { Wheel }\n```\n\n",
                    "<!-- bower repo=\"failers\" notebook=\"play\" step=\"rank\" -->\n",
                    "```python\nRank.from_char(\"Z\")  # now break it\n```\n",
                ),
            )]),
            Self::failers(),
        )
    }

    /// Every exercise form on every `expect`: a key form on a `compile_fail`
    /// step, a positional block form on a `pass` step, an explicitly bound block
    /// form on a `test_fail` step, and a key form on a prose (`none`) step. The
    /// last step carries none, because nothing follows it to be the answer.
    #[must_use]
    pub fn exercise_forms() -> Fixture {
        Fixture::new(
            "exercise_forms",
            BookSource::from_chapters(vec![Self::chapter(
                "ch07-exercises.md",
                concat!(
                    "# Your turn\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" step=\"broken\" expect=\"compile_fail\" exercise=\"Make this compile\" -->\n",
                    "```rust\npub fn answer() -> u32 { \"42\" }\n```\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" op=\"replace\" step=\"fixed\" -->\n",
                    "```rust\npub fn answer() -> u32 { 42 }\n```\n\n",
                    "<!-- bower repo=\"failers\" exercise=\"Do it without a literal\" -->\n",
                    "```markdown\nParse text instead.\n\n- `str::parse` is one way.\n```\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" op=\"append\" step=\"tested\" expect=\"test_fail\" -->\n",
                    "```rust\n#[test]\nfn answers() { assert_eq!(answer(), 41); }\n```\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" op=\"replace\" step=\"green\" -->\n",
                    "```rust\npub fn answer() -> u32 { 42 }\n#[test]\nfn answers() { assert_eq!(answer(), 42); }\n```\n\n",
                    "<!-- bower repo=\"failers\" exercise=\"Make the test pass\" step=\"tested\" -->\n",
                    "```markdown\nThe test is right. The function is not.\n```\n\n",
                    "<!-- bower repo=\"failers\" op=\"none\" step=\"narrated\" expect=\"none\" msg=\"docs: a refactor the book only describes\" exercise=\"Try the refactor yourself\" -->\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" op=\"append\" step=\"end\" -->\n",
                    "```rust\n// fin\n```\n",
                ),
            )]),
            Self::failers(),
        )
    }

    /// Strict exercises (EPIC-13): one names its test and is answered by the
    /// next step; one names a distant solution and hides it.
    #[must_use]
    pub fn exercise_solutions() -> Fixture {
        Fixture::new(
            "exercise_solutions",
            BookSource::from_chapters(vec![Self::chapter(
                "ch08-solutions.md",
                concat!(
                    "# Your turn, strictly\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" step=\"wrong\" expect=\"test_fail\" exercise=\"Make double right\" tests=\"doubles_two\" -->\n",
                    "```rust\npub fn double(x: u32) -> u32 { x + 1 }\n#[cfg(test)]\nmod tests {\n    use super::*;\n    #[test]\n    fn doubles_two() { assert_eq!(double(2), 4); }\n}\n```\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" op=\"replace\" step=\"right\" -->\n",
                    "```rust\npub fn double(x: u32) -> u32 { x * 2 }\n#[cfg(test)]\nmod tests {\n    use super::*;\n    #[test]\n    fn doubles_two() { assert_eq!(double(2), 4); }\n}\n```\n\n",
                    "<!-- bower repo=\"failers\" file=\"tests/half.rs\" step=\"halve\" expect=\"test_fail\" exercise=\"Write halve\" tests=\"halves_four\" solution=\"halve-done\" reveal=\"never\" -->\n",
                    "```rust\n#[test]\nfn halves_four() { assert_eq!(failers::halve(4), 2); }\n```\n\n",
                    "<!-- bower repo=\"failers\" file=\"NOTES.md\" step=\"aside\" -->\n",
                    "```markdown\nA step between the exercise and its solution.\n```\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" op=\"append\" step=\"halve-done\" -->\n",
                    "```rust\npub fn halve(x: u32) -> u32 { x / 2 }\n```\n",
                ),
            )]),
            Self::failers(),
        )
    }

    /// Every legal `capture × expect` pair, bound both ways: `check` on a green
    /// step and its `verify` reaching back by `step=` from the end of the chapter,
    /// a `run` on the green step, `check` on a `compile_fail` step, and `check`,
    /// `run` and `verify` on a `test_fail` step. Two fences
    /// are empty: recorded and not-yet-recorded outputs plan alike.
    #[must_use]
    pub fn captured_outputs() -> Fixture {
        Fixture::new(
            "captured_outputs",
            BookSource::from_chapters(vec![Self::chapter(
                "ch08-outputs.md",
                concat!(
                    "# What the compiler said\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" step=\"green\" -->\n",
                    "```rust\npub fn answer() -> u32 { 42 }\n```\n\n",
                    "<!-- bower repo=\"failers\" output=\"check\" -->\n",
                    "```text\n```\n\n",
                    "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q --example answer\" -->\n",
                    "```text\n42\n```\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" op=\"replace\" step=\"broken\" expect=\"compile_fail\" -->\n",
                    "```rust\npub fn answer() -> u32 { \"42\" }\n```\n\n",
                    "<!-- bower repo=\"failers\" output=\"check\" -->\n",
                    "```text\nerror[E0308]: mismatched types\n[...]\n```\n\n",
                    "<!-- bower repo=\"failers\" file=\"src/lib.rs\" op=\"replace\" step=\"red\" expect=\"test_fail\" -->\n",
                    "```rust\npub fn answer() -> u32 { 41 }\n#[test]\nfn answers() { assert_eq!(answer(), 42); }\n```\n\n",
                    "<!-- bower repo=\"failers\" output=\"check\" -->\n",
                    "```text\n```\n\n",
                    "<!-- bower repo=\"failers\" output=\"run\" run=\"cargo run -q --example answer\" -->\n",
                    "```text\n41\n```\n\n",
                    "<!-- bower repo=\"failers\" output=\"verify\" -->\n",
                    "```text\n[...]\ntest answers ... FAILED\n[...]\n```\n\n",
                    "Back to the green step, by name:\n\n",
                    "<!-- bower repo=\"failers\" output=\"verify\" step=\"green\" -->\n",
                    "```text\n[...]\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n```\n",
                ),
            )]),
            Self::failers(),
        )
    }

    /// [`BRANCH_SAGA`] as a fixture.
    #[must_use]
    pub fn branch_saga() -> Fixture {
        Fixture::new(
            "branch_saga",
            BookSource::from_chapters(vec![Self::chapter("ch01-saga.md", BRANCH_SAGA)]),
            Self::failers(),
        )
    }

    /// Every `line × expect` pair (EPIC-09): four main steps, four branches, and
    /// four merges, each set on `pass`, `compile_fail`, `test_fail`, and `none`.
    /// Every branch writes its own file, so nothing conflicts.
    #[must_use]
    pub fn line_textures() -> Fixture {
        Fixture::new(
            "line_textures",
            BookSource::from_chapters(vec![Self::chapter(
                "ch09-lines.md",
                concat!(
                    "# Every line, every claim\n\n",
                    "<!-- bower repo=\"failers\" step=\"m-pass\" file=\"a.rs\" -->\n```rust\na\n```\n",
                    "<!-- bower repo=\"failers\" step=\"m-cf\" file=\"a.rs\" op=\"append\" expect=\"compile_fail\" -->\n```rust\nb\n```\n",
                    "<!-- bower repo=\"failers\" step=\"m-tf\" file=\"a.rs\" op=\"append\" expect=\"test_fail\" -->\n```rust\nc\n```\n",
                    "<!-- bower repo=\"failers\" step=\"m-none\" op=\"none\" expect=\"none\" msg=\"a narrated step\" -->\n\n",
                    "<!-- bower repo=\"failers\" step=\"b-pass\" branch=\"b-pass\" file=\"b1.rs\" -->\n```rust\nx\n```\n",
                    "<!-- bower repo=\"failers\" step=\"j-pass\" merge=\"b-pass\" op=\"none\" msg=\"merge b-pass\" -->\n\n",
                    "<!-- bower repo=\"failers\" step=\"b-cf\" branch=\"b-cf\" file=\"b2.rs\" expect=\"compile_fail\" -->\n```rust\nx\n```\n",
                    "<!-- bower repo=\"failers\" step=\"j-cf\" merge=\"b-cf\" op=\"none\" expect=\"compile_fail\" msg=\"merge b-cf\" -->\n\n",
                    "<!-- bower repo=\"failers\" step=\"b-tf\" branch=\"b-tf\" file=\"b3.rs\" expect=\"test_fail\" -->\n```rust\nx\n```\n",
                    "<!-- bower repo=\"failers\" step=\"j-tf\" merge=\"b-tf\" op=\"none\" expect=\"test_fail\" msg=\"merge b-tf\" -->\n\n",
                    "<!-- bower repo=\"failers\" step=\"b-none\" branch=\"b-none\" file=\"b4.rs\" expect=\"none\" -->\n```rust\nx\n```\n",
                    "<!-- bower repo=\"failers\" step=\"j-none\" merge=\"b-none\" op=\"none\" expect=\"none\" msg=\"merge b-none\" -->\n",
                ),
            )]),
            Self::failers(),
        )
    }

    /// Back matter (EPIC-12): one file created, changed, deleted, and
    /// re-created; a touch that writes the bytes already there; a prose
    /// step; a `compile_fail`, a `test_fail`, and an `expect="none"`; two
    /// repos; and every `index=` form, whole-book and narrowed to a repo.
    #[must_use]
    pub fn back_matter() -> Fixture {
        Fixture::new(
            "back_matter",
            BookSource::from_chapters(vec![
                Self::chapter(
                    "ch01-scratch.md",
                    concat!(
                        "# Scratch, and failing\n\n",
                        "<!-- bower repo=\"failers\" step=\"init\" file=\"src/lib.rs\" -->\n```rust\npub fn a() {}\n```\n\n",
                        "<!-- bower repo=\"failers\" step=\"scratch\" file=\"src/scratch.rs\" expect=\"compile_fail\" -->\n```rust\nlet n: u32 = \"42\";\n```\n\n",
                        "<!-- bower repo=\"failers\" step=\"fixed\" file=\"src/scratch.rs\" op=\"replace\" -->\n```rust\nlet n: u32 = 42;\n```\n\n",
                        "<!-- bower repo=\"failers\" step=\"same\" file=\"src/scratch.rs\" op=\"replace\" -->\n```rust\nlet n: u32 = 42;\n```\n\n",
                        "<!-- bower repo=\"failers\" op=\"none\" step=\"talk\" expect=\"none\" msg=\"just prose\" -->\n\n",
                        "<!-- bower repo=\"failers\" step=\"red\" file=\"tests/t.rs\" expect=\"test_fail\" -->\n```rust\n#[test] fn t() { panic!() }\n```\n\n",
                        "<!-- bower repo=\"failers\" step=\"drop\" op=\"delete\" file=\"src/scratch.rs\" -->\n\n",
                        "<!-- bower repo=\"failers\" step=\"again\" file=\"src/scratch.rs\" -->\n```rust\n// back\n```\n\n",
                        "<!-- bower repo=\"winners\" step=\"other\" file=\"notes.txt\" -->\n```text\nn\n```\n",
                    ),
                ),
                Self::chapter(
                    "back-matter.md",
                    concat!(
                        "# Back matter\n\n",
                        "## Failures\n\n<!-- bower index=\"failures\" -->\n\n",
                        "## Steps\n\n<!-- bower index=\"steps\" -->\n\n",
                        "## Files in failers\n\n<!-- bower index=\"files\" repo=\"failers\" -->\n\n",
                        "## Files in winners\n\n<!-- bower index=\"files\" repo=\"winners\" -->\n",
                    ),
                ),
            ]),
            RepoCatalog::from_names(&["failers", "winners"]),
        )
    }

    /// Every valid fixture, for corpus-wide properties and the coverage report.
    #[must_use]
    pub fn valid() -> Vec<Fixture> {
        vec![
            Self::minimal(),
            Self::rank_saga(),
            Self::multi_repo(),
            Self::display_textures(),
            Self::op_sampler(),
            Self::include_library(),
            Self::self_hosting_chapter(),
            Self::notebook_play(),
            Self::exercise_forms(),
            Self::exercise_solutions(),
            Self::captured_outputs(),
            Self::branch_saga(),
            Self::line_textures(),
            Self::back_matter(),
            PartFixtures::part_groups(),
            MediaFixtures::narrated(),
            Self::hello_playbook(),
        ]
    }

    /// A broken book that is one chapter of `text`, named for the
    /// [`BowerError`] variant it must produce.
    fn single(name: &'static str, text: &str) -> (&'static str, Fixture) {
        (
            name,
            Fixture::new(
                name,
                BookSource::from_chapters(vec![Self::chapter("bad.md", text)]),
                Self::failers(),
            ),
        )
    }

    /// Every refusal an `index="…"` placement can raise (EPIC-12).
    fn broken_indices() -> Vec<(&'static str, Fixture)> {
        const STEP: &str = "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n";
        vec![
            Self::single(
                "IndexConflictingKeys",
                &format!("{STEP}<!-- bower index=\"steps\" file=\"a.rs\" -->\n"),
            ),
            Self::single(
                "IndexDuplicate",
                &format!("{STEP}<!-- bower index=\"steps\" -->\n<!-- bower index=\"steps\" -->\n"),
            ),
            (
                "IndexOnEmptyRepo",
                Fixture::new(
                    "IndexOnEmptyRepo",
                    BookSource::from_chapters(vec![Self::chapter(
                        "bad.md",
                        &format!("{STEP}<!-- bower index=\"files\" repo=\"winners\" -->\n"),
                    )]),
                    RepoCatalog::from_names(&["failers", "winners"]),
                ),
            ),
            (
                "IndexSharedStepId",
                Fixture::new(
                    "IndexSharedStepId",
                    BookSource::from_chapters(vec![Self::chapter(
                        "bad.md",
                        concat!(
                            "<!-- bower repo=\"failers\" step=\"init\" file=\"a.rs\" -->\n```rust\nx\n```\n",
                            "<!-- bower repo=\"winners\" step=\"init\" file=\"b.rs\" -->\n```rust\ny\n```\n",
                            "<!-- bower index=\"steps\" -->\n",
                        ),
                    )]),
                    RepoCatalog::from_names(&["failers", "winners"]),
                ),
            ),
        ]
    }

    /// Errors raised while reading the book source: directives, fences, and
    /// the block library.
    fn broken_source() -> Vec<(&'static str, Fixture)> {
        vec![
            Self::single(
                "UnknownRepo",
                "<!-- bower repo=\"typo\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "MissingKey",
                "<!-- bower repo=\"failers\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "UnknownKey",
                "<!-- bower repo=\"failers\" file=\"a.rs\" flavor=\"salt\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "BadValue",
                "<!-- bower repo=\"failers\" file=\"a.rs\" op=\"explode\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "DirectiveParse",
                "<!-- bower repo=\"failers file=\"a.rs\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "DirectiveWithoutBlock",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\nprose instead\n",
            ),
            Self::single(
                "UnclosedFence",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nnever closes\n",
            ),
            Self::single(
                "IncludeMissing",
                "<!-- bower include=\"blocks/ghost.md\" -->\n",
            ),
        ]
    }

    /// Errors raised while folding steps into a tree, and while ordering them.
    fn broken_tree() -> Vec<(&'static str, Fixture)> {
        vec![
            Self::single(
                "FileAlreadyExists",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\ny\n```\n",
            ),
            Self::single(
                "FileNotCreated",
                "<!-- bower repo=\"failers\" file=\"a.rs\" op=\"append\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "RegionMissing",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nplain\n```\n<!-- bower repo=\"failers\" file=\"a.rs\" op=\"region\" region=\"ghost\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "RegionUnbalanced",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\n// bower:begin b\n```\n<!-- bower repo=\"failers\" file=\"a.rs\" op=\"region\" region=\"b\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "RegionNested",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\n// bower:begin outer\n// bower:begin inner\n// bower:end inner\n// bower:end outer\n```\n",
            ),
            Self::single(
                "DuplicateFileInStep",
                "<!-- bower repo=\"failers\" file=\"a.rs\" step=\"s\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" file=\"a.rs\" step=\"s\" op=\"append\" -->\n```rust\ny\n```\n",
            ),
            Self::single(
                "ConflictingExpectInStep",
                "<!-- bower repo=\"failers\" file=\"a.rs\" step=\"s\" expect=\"pass\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" file=\"b.rs\" step=\"s\" expect=\"test_fail\" -->\n```rust\ny\n```\n",
            ),
            Self::single(
                "OrphanAfter",
                "<!-- bower repo=\"failers\" file=\"a.rs\" after=\"ghost\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "OrderingCycle",
                "<!-- bower repo=\"failers\" file=\"a.rs\" step=\"a\" after=\"b\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" file=\"b.rs\" step=\"b\" after=\"a\" -->\n```rust\ny\n```\n",
            ),
        ]
    }

    /// Errors raised by display spans, copied assets, and notebook play cells.
    fn broken_display() -> Vec<(&'static str, Fixture)> {
        vec![
            Self::single(
                "UnclosedShowSpan",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\n// bower:show\nx\n```\n",
            ),
            Self::single(
                "NestedShowSpan",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\n// bower:show\n// bower:show\nx\n// bower:show end\n```\n",
            ),
            Self::single(
                "OrphanShowEnd",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\n// bower:show end\nx\n```\n",
            ),
            Self::single(
                "UnknownShowSpan",
                "<!-- bower repo=\"failers\" file=\"a.rs\" show=\"ghost\" -->\n```rust\n// bower:show begin real\nx\n// bower:show end\n```\n",
            ),
            Self::single(
                "AssetMissing",
                "<!-- bower repo=\"failers\" file=\"logo.png\" op=\"copy\" src=\"img/ghost.png\" -->\n",
            ),
            Self::single(
                "PlayCellUnbound",
                "<!-- bower repo=\"failers\" notebook=\"play\" -->\n```python\nx\n```\n<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "PlayCellUnknownStep",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" notebook=\"play\" step=\"ghost\" -->\n```python\nx\n```\n",
            ),
            Self::single(
                "PlayCellConflictingKeys",
                "<!-- bower repo=\"failers\" notebook=\"play\" file=\"a.rs\" -->\n```python\nx\n```\n",
            ),
        ]
    }

    /// Errors raised by exercises: binding, duplication, the missing answer, and
    /// the play-cell collision.
    fn broken_exercises() -> Vec<(&'static str, Fixture)> {
        /// A fence defining test `t`, and a green step after it.
        const TEST: &str = "```rust\n#[test]\nfn t() {}\n```\n";
        const FIX: &str = "<!-- bower repo=\"failers\" file=\"a.rs\" op=\"replace\" step=\"fix\" -->\n```rust\n#[test]\nfn t() {}\n```\n";
        vec![
            Self::single(
                "ExerciseUnbound",
                "<!-- bower repo=\"failers\" exercise=\"Try\" -->\n```markdown\nx\n```\n<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "ExerciseUnknownStep",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" exercise=\"Try\" step=\"ghost\" -->\n```markdown\nx\n```\n",
            ),
            Self::single(
                "ExerciseDuplicate",
                "<!-- bower repo=\"failers\" file=\"a.rs\" step=\"one\" exercise=\"First\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" exercise=\"Second\" -->\n```markdown\nx\n```\n<!-- bower repo=\"failers\" file=\"b.rs\" -->\n```rust\ny\n```\n",
            ),
            Self::single(
                "ExerciseWithoutAnswer",
                "<!-- bower repo=\"failers\" file=\"a.rs\" exercise=\"Try\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "ExerciseConflictingKeys",
                "<!-- bower repo=\"failers\" notebook=\"play\" exercise=\"Try\" -->\n```python\nx\n```\n",
            ),
            Self::single(
                "ExerciseKeyWithoutExercise",
                "<!-- bower repo=\"failers\" file=\"a.rs\" tests=\"t\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "ExerciseTestsNeedTestFail",
                &format!(
                    "<!-- bower repo=\"failers\" file=\"a.rs\" expect=\"compile_fail\" exercise=\"Try\" tests=\"t\" -->\n{TEST}{FIX}"
                ),
            ),
            Self::single(
                "ExerciseTestAbsent",
                &format!(
                    "<!-- bower repo=\"failers\" file=\"a.rs\" expect=\"test_fail\" exercise=\"Try\" tests=\"ghost\" -->\n{TEST}{FIX}"
                ),
            ),
            Self::single(
                "SolutionDropsTest",
                "<!-- bower repo=\"failers\" file=\"a.rs\" expect=\"test_fail\" exercise=\"Try\" tests=\"t\" -->\n```rust\n#[test]\nfn t() {}\n```\n<!-- bower repo=\"failers\" file=\"a.rs\" op=\"replace\" -->\n```rust\nfn gone() {}\n```\n",
            ),
            Self::single(
                "SolutionUnknownStep",
                &format!(
                    "<!-- bower repo=\"failers\" file=\"a.rs\" exercise=\"Try\" solution=\"ghost\" -->\n{TEST}{FIX}"
                ),
            ),
            Self::single(
                "SolutionNotAfterExercise",
                &format!(
                    "<!-- bower repo=\"failers\" file=\"z.rs\" step=\"early\" -->\n```rust\nz\n```\n<!-- bower repo=\"failers\" file=\"a.rs\" exercise=\"Try\" solution=\"early\" -->\n{TEST}{FIX}"
                ),
            ),
            Self::single(
                "SolutionNotGreen",
                &format!(
                    "<!-- bower repo=\"failers\" file=\"a.rs\" exercise=\"Try\" solution=\"fix\" -->\n{TEST}<!-- bower repo=\"failers\" file=\"a.rs\" op=\"replace\" step=\"fix\" expect=\"test_fail\" -->\n{TEST}"
                ),
            ),
            Self::single(
                "SolutionShared",
                &format!(
                    "<!-- bower repo=\"failers\" file=\"a.rs\" exercise=\"One\" solution=\"fix\" -->\n{TEST}<!-- bower repo=\"failers\" file=\"b.rs\" exercise=\"Two\" solution=\"fix\" -->\n{TEST}<!-- bower repo=\"failers\" file=\"c.rs\" step=\"fix\" -->\n{TEST}"
                ),
            ),
        ]
    }

    /// Errors raised by output blocks: binding, a key of another kind of block, a
    /// second block for one capture (for `run`, one command), a capture the
    /// verifier never runs, and a `run=` command missing or misplaced.
    fn broken_outputs() -> Vec<(&'static str, Fixture)> {
        vec![
            Self::single(
                "OutputUnbound",
                "<!-- bower repo=\"failers\" output=\"check\" -->\n```text\n```\n<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "OutputUnknownStep",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" output=\"check\" step=\"ghost\" -->\n```text\n```\n",
            ),
            Self::single(
                "OutputConflictingKeys",
                "<!-- bower repo=\"failers\" output=\"check\" file=\"a.rs\" -->\n```text\n```\n",
            ),
            Self::single(
                "OutputDuplicate",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" output=\"check\" -->\n```text\n```\n<!-- bower repo=\"failers\" output=\"check\" -->\n```text\n```\n",
            ),
            Self::single(
                "OutputNeverRuns",
                "<!-- bower repo=\"failers\" file=\"a.rs\" expect=\"compile_fail\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" output=\"verify\" -->\n```text\n```\n",
            ),
            Self::single(
                "RunCommandMissing",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" output=\"run\" -->\n```text\n```\n",
            ),
            Self::single(
                "RunCommandMisplaced",
                "<!-- bower repo=\"failers\" file=\"a.rs\" run=\"cargo run -q\" -->\n```rust\nx\n```\n",
            ),
        ]
    }

    /// Errors raised by lines of history (EPIC-09): names, keys that disagree,
    /// the fold, and pull requests.
    fn broken_branches() -> Vec<(&'static str, Fixture)> {
        vec![
            Self::single(
                "InvalidBranchName",
                "<!-- bower repo=\"failers\" file=\"a.rs\" branch=\"main\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "ConflictingLineInStep",
                "<!-- bower repo=\"failers\" file=\"a.rs\" step=\"s\" branch=\"x\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" file=\"b.rs\" step=\"s\" branch=\"y\" -->\n```rust\ny\n```\n",
            ),
            Self::single(
                "MergeUnknownBranch",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" step=\"m\" merge=\"ghost\" op=\"none\" -->\n",
            ),
            Self::single(
                "MergeOnBranch",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" step=\"side\" branch=\"b\" file=\"b.rs\" -->\n```rust\ny\n```\n<!-- bower repo=\"failers\" step=\"m\" branch=\"b\" merge=\"b\" op=\"none\" -->\n",
            ),
            Self::single(
                "BranchAlreadyMerged",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" step=\"side\" branch=\"b\" file=\"b.rs\" -->\n```rust\ny\n```\n<!-- bower repo=\"failers\" step=\"m\" merge=\"b\" op=\"none\" -->\n<!-- bower repo=\"failers\" step=\"late\" branch=\"b\" file=\"b.rs\" op=\"append\" -->\n```rust\nz\n```\n",
            ),
            Self::single(
                "UnknownFrom",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" step=\"side\" branch=\"b\" from=\"ghost\" file=\"b.rs\" -->\n```rust\ny\n```\n",
            ),
            Self::single(
                "FromNotOnMain",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" step=\"x\" branch=\"x\" file=\"x.rs\" -->\n```rust\ny\n```\n<!-- bower repo=\"failers\" step=\"side\" branch=\"b\" from=\"x\" file=\"b.rs\" -->\n```rust\nz\n```\n",
            ),
            Self::single(
                "FromOnLaterStep",
                "<!-- bower repo=\"failers\" step=\"base\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" step=\"s1\" branch=\"b\" file=\"b.rs\" -->\n```rust\ny\n```\n<!-- bower repo=\"failers\" step=\"s2\" branch=\"b\" from=\"base\" file=\"b.rs\" op=\"append\" -->\n```rust\nz\n```\n",
            ),
            Self::single(
                "MergeConflict",
                "<!-- bower repo=\"failers\" step=\"base\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" step=\"side\" branch=\"b\" file=\"a.rs\" op=\"append\" -->\n```rust\ny\n```\n<!-- bower repo=\"failers\" step=\"later\" file=\"a.rs\" op=\"replace\" -->\n```rust\nz\n```\n<!-- bower repo=\"failers\" step=\"m\" merge=\"b\" op=\"none\" -->\n",
            ),
            Self::single(
                "PrWithoutBranch",
                "<!-- bower repo=\"failers\" file=\"a.rs\" pr=\"On main\" -->\n```rust\nx\n```\n",
            ),
            Self::single(
                "PrUnknownBranch",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" branch=\"ghost\" pr=\"Nowhere\" -->\n```markdown\nx\n```\n",
            ),
            Self::single(
                "PrDuplicate",
                "<!-- bower repo=\"failers\" file=\"a.rs\" -->\n```rust\nx\n```\n<!-- bower repo=\"failers\" step=\"side\" branch=\"b\" file=\"b.rs\" pr=\"One\" -->\n```rust\ny\n```\n<!-- bower repo=\"failers\" branch=\"b\" pr=\"Two\" -->\n```markdown\nx\n```\n",
            ),
        ]
    }

    /// Broken books, one per error family. The paired name states the
    /// [`BowerError`] variant the fixture must produce.
    #[must_use]
    pub fn broken() -> Vec<(&'static str, Fixture)> {
        let mut cases = Self::broken_source();
        cases.extend(Self::broken_tree());
        cases.extend(Self::broken_display());
        cases.extend(Self::broken_exercises());
        cases.extend(Self::broken_outputs());
        cases.extend(Self::broken_branches());
        cases.extend(PartFixtures::broken());
        cases.extend(ReplFixtures::broken());
        cases.extend(Self::broken_indices());

        let mut malformed_include = BookSource::from_chapters(vec![Self::chapter(
            "bad.md",
            "<!-- bower include=\"blocks/empty.md\" -->\n",
        )]);
        malformed_include
            .library
            .insert("blocks/empty.md".to_string(), "no fence here\n".to_string());
        cases.push((
            "IncludeMalformed",
            Fixture::new("IncludeMalformed", malformed_include, Self::failers()),
        ));

        cases
    }
}
