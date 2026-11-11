//! The ```` ```bowery ```` block: a checked poker table in any chapter (EPIC-21).
//!
//! A fence whose info string is exactly `bowery`, with no directive above it,
//! holds a bowery `Config` in YAML plus two keys bower consumes: `hand:`, a
//! YAML file beside the chapter that bower reads and puts in the config, and
//! `still:`, the moment the epub and PDF draw. Every block is checked by
//! [`Checked::new`](bowery::check::Checked::new) before anything renders, so a false table fails the build
//! with its chapter and line instead of reaching a reader.
//!
//! The kernel never sees a block: to `bower-core` it is an ordinary fence,
//! and the plan and `bower.lock` do not change. This is render-layer work.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Component, Path, PathBuf};

use bower_core::prelude::BookSource;
use bowery::check::{Checked, Problem};
use bowery::config::{Mode, Moment, View};
use bowery::draw::{Renderer, Theme};
use bowery::game::Game;

use crate::loader::BookLoader;
use crate::publish::{AssetSource, RenderAsset, Target};
use crate::render::{BareFence, Renders};

/// The fence info string that makes a block a table.
const INFO: &str = "bowery";

/// Where a book vendors the bowery browser build, under `src/`, and where
/// the stills land beside the epub and PDF.
const VENDORED: &str = "bowery";

/// The still's width in pixels: bowery's default, and a page column's.
const STILL_WIDTH: u32 = 680;

/// One ```` ```bowery ```` block, found and checked.
#[derive(Clone, Debug)]
pub struct TableBlock {
    /// The chapter, as the plan names it: `src/prelude/ch00c-why_rust.md`.
    pub chapter: String,
    /// The fence's opening line, 1-based.
    pub line: usize,
    /// Which block this is in its chapter, from 1.
    pub ordinal: usize,
    /// The config, `hand:` read in and `still:` taken out.
    pub config: Checked,
    /// What paper draws; `None` is the table as it opens, or the final
    /// moment of a recorded hand.
    pub still: Option<Moment>,
    /// The checked config as the element reads it, hand inline: JSON on one
    /// line, which bowery's YAML reader reads.
    pub yaml: String,
    /// The still: what paper prints, and the page shows until the table
    /// loads. `Renderer::svg`'s, label and all.
    pub svg: String,
    /// The still's caption, for paper's alt text.
    pub caption: String,
}

/// One thing wrong with one block, or with the book's vendored build.
#[derive(Clone, Debug, PartialEq)]
pub struct TableProblem {
    /// The chapter (or, for the version rule, the manifest) at fault.
    pub chapter: String,
    /// The line in `chapter`, 1-based.
    pub line: usize,
    /// The `hand:` file, book-relative, when the problem is inside it.
    pub hand: Option<String>,
    /// What is wrong, in bowery's or pkcore's words.
    pub problem: Problem,
}

impl fmt::Display for TableProblem {
    /// `src/ch01.md:3: players[1].bot: …`, with the hand file named before
    /// a problem found inside it.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: ", self.chapter, self.line)?;
        if let Some(hand) = &self.hand {
            write!(f, "{hand}: ")?;
        }
        write!(f, "{}", self.problem)
    }
}

/// Every table in a book, checked.
#[derive(Clone, Debug, Default)]
pub struct Tables {
    /// In reading order.
    pub blocks: Vec<TableBlock>,
}

impl Tables {
    /// Every block in `book`, or one message listing every problem: what
    /// `build`, `verify`, `publish` and the preprocessor print and fail on.
    ///
    /// # Errors
    ///
    /// The message, one located problem per line.
    pub fn check(book: &BookSource, root: &Path) -> Result<Self, String> {
        Self::find(
            book.chapters
                .iter()
                .map(|c| (c.path.as_str(), c.text.as_str())),
            root,
        )
        .map_err(|problems| Self::report(&problems))
    }

    /// [`Tables::check`] for the book at `root`, loaded as the plan loads it.
    ///
    /// # Errors
    ///
    /// The book does not load, or its tables are not true.
    pub fn load(root: &Path) -> Result<Self, String> {
        let book = BookLoader::new(root).load().map_err(|e| e.to_string())?;
        Self::check(&book, root)
    }

    /// Every problem, one per line, under a count.
    fn report(problems: &[TableProblem]) -> String {
        let mut out = format!("{} problem(s) with the book's tables:", problems.len());
        for problem in problems {
            out.push_str("\n  ");
            out.push_str(&problem.to_string());
        }
        out
    }

    /// Every block in `chapters` (`(path, text)`, paths as the plan names
    /// them), or every problem with any of them.
    ///
    /// Pure apart from reading files: each `hand:` and, when there is at
    /// least one block, the vendored build's `src/bowery/package.json`.
    ///
    /// # Errors
    ///
    /// Every [`TableProblem`] in every block, in reading order, and the
    /// version rule's.
    pub fn find<'a, I>(chapters: I, root: &Path) -> Result<Self, Vec<TableProblem>>
    where
        I: IntoIterator<Item = (&'a str, &'a str)>,
    {
        let mut blocks = Vec::new();
        let mut problems = Vec::new();
        let mut first: Option<(String, usize)> = None;
        for (chapter, text) in chapters {
            let fences = BareFence::scan(text)
                .into_iter()
                .filter(|fence| fence.info == INFO);
            for (n, fence) in fences.enumerate() {
                first.get_or_insert_with(|| (chapter.to_string(), fence.line));
                match Self::block(chapter, &fence, n + 1, root) {
                    Ok(block) => blocks.push(block),
                    Err(mut found) => problems.append(&mut found),
                }
            }
        }
        if let Some((chapter, line)) = first
            && let Err(problem) = Self::vendored(root, &chapter, line)
        {
            problems.push(problem);
        }
        // Paper names a still for its chapter; two chapters must not share one.
        let mut drawn: BTreeMap<String, &str> = BTreeMap::new();
        for block in &blocks {
            let rel = Self::still_rel(block);
            if let Some(other) = drawn.insert(rel.clone(), &block.chapter) {
                problems.push(TableProblem {
                    chapter: block.chapter.clone(),
                    line: block.line,
                    hand: None,
                    problem: Self::problem(
                        "",
                        format!("its still would be {rel}, which {other} already draws; rename one of the two chapters"),
                    ),
                });
            }
        }
        if problems.is_empty() {
            Ok(Self { blocks })
        } else {
            Err(problems)
        }
    }

    /// One fence, read and checked.
    fn block(
        chapter: &str,
        fence: &BareFence,
        ordinal: usize,
        root: &Path,
    ) -> Result<TableBlock, Vec<TableProblem>> {
        let at = |line: usize, hand: Option<&str>, problem: Problem| TableProblem {
            chapter: chapter.to_string(),
            line,
            hand: hand.map(str::to_string),
            problem,
        };
        let mut body: Vec<String> = fence.body.clone();
        let mut still = None;
        let mut hand_at = None;
        for (k, line) in body.iter_mut().enumerate() {
            let here = fence.line + 1 + k;
            if let Some(value) = Self::top_level(line, "still") {
                match value.parse::<Moment>() {
                    Ok(moment) => still = Some((moment, here)),
                    Err(message) => {
                        return Err(vec![at(here, None, Self::problem("still", message))]);
                    }
                }
                // A comment, not a deletion: every later line keeps its number.
                *line = "#".to_string();
            } else if let Some(value) = Self::top_level(line, "hand")
                && !value.is_empty()
                && !value.starts_with(['{', '[', '|', '>', '&', '*'])
            {
                hand_at = Some((value, here));
                *line = "#".to_string();
            }
        }

        let mut config = bowery::config::Config::from_yaml(&body.join("\n"))
            .map_err(|problem| vec![at(fence.line, None, problem)])?;

        let mut hand_file = None;
        if let Some((value, line)) = &hand_at {
            let (file, hand) = Self::hand(root, chapter, value)
                .map_err(|(file, problem)| vec![at(*line, file.as_deref(), problem)])?;
            config.hand = Some(hand);
            hand_file = Some((file, *line));
        }

        let config = Checked::new(&config).map_err(|found| {
            found
                .into_iter()
                .map(|problem| match (&problem, &hand_file) {
                    (Problem::Hand(_), Some((file, line))) => at(*line, Some(file), problem),
                    _ => at(fence.line, None, problem),
                })
                .collect::<Vec<_>>()
        })?;

        let (svg, caption) =
            Self::draw(&config, still.map(|(moment, _)| moment)).map_err(|message| {
                let line = still.map_or(fence.line, |(_, line)| line);
                vec![at(line, None, Self::problem("still", message))]
            })?;
        let yaml = Self::inline(&config).map_err(|problem| vec![at(fence.line, None, problem)])?;

        Ok(TableBlock {
            chapter: chapter.to_string(),
            line: fence.line,
            ordinal,
            config,
            still: still.map(|(moment, _)| moment),
            yaml,
            svg,
            caption,
        })
    }

    /// The scalar after `key:` on a top-level line, comment and quotes
    /// removed; `None` when the line is not that key.
    fn top_level(line: &str, key: &str) -> Option<String> {
        let rest = line.strip_prefix(key)?.strip_prefix(':')?;
        if !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
            return None;
        }
        let value = rest.split(" #").next().unwrap_or_default().trim();
        let unquoted = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
            .unwrap_or(value);
        Some(unquoted.to_string())
    }

    /// A problem of bower's own, in bowery's shape.
    fn problem(path: &str, message: impl Into<String>) -> Problem {
        Problem::Config {
            path: path.to_string(),
            message: message.into(),
        }
    }

    /// The hand at `value`, relative to `chapter`, and its book-relative
    /// name. It must be a file under `src/`.
    fn hand(
        root: &Path,
        chapter: &str,
        value: &str,
    ) -> Result<(String, pkcore::hand_history::HandHistory), (Option<String>, Problem)> {
        let fail = |message: String| (None, Self::problem("hand", message));
        // Lexically, not `canonicalize`: the chapter's directory need not
        // exist for the path to be judged, and `..` must not climb past `src/`.
        let chapter_dir = Path::new(chapter).parent().unwrap_or(Path::new(""));
        let path = Self::normal(&chapter_dir.join(value));
        if !path.starts_with("src") {
            return Err(fail(format!("{value} is outside src/")));
        }
        let name = path
            .components()
            .map(|c| c.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        let text = crate::materialize::BookFile::read(root, &name)
            .and_then(|bytes| String::from_utf8(bytes).map_err(std::io::Error::other))
            .map_err(|e| fail(format!("cannot read {value}: {e}")))?;
        let hand = pkcore::hand_history::HandHistory::from_yaml(&text)
            .map_err(|e| (Some(name.clone()), Self::problem("hand", e.to_string())))?;
        Ok((name, hand))
    }

    /// `path` with `.` and `..` folded away. A `..` with nothing left to
    /// climb is kept, so a path out of the book never looks like `src/…`.
    fn normal(path: &Path) -> PathBuf {
        let mut out = PathBuf::new();
        for part in path.components() {
            match part {
                Component::CurDir => {}
                Component::ParentDir if out.file_name().is_some() => {
                    out.pop();
                }
                other => out.push(other.as_os_str()),
            }
        }
        out
    }

    /// The config as the element reads it: JSON, which is YAML to bowery's
    /// reader, on one line. One line, because a blank line ends an HTML block
    /// and YAML's block scalars carry blank lines; `<` as `\u003c`, so no
    /// value can close the `<script>` it sits in.
    fn inline(config: &Checked) -> Result<String, Problem> {
        serde_json::to_string(config.config())
            .map(|json| json.replace('<', "\\u003c"))
            .map_err(|e| Self::problem("", e.to_string()))
    }

    /// The still and its caption: the table at `still`, or as it opens, or,
    /// for a recorded hand with no `start`, its final moment.
    ///
    /// Odds are drawn when the page would show them on opening (replay or
    /// interactive, `view: all`), so paper matches the page (the Phase 2b
    /// ruling). A preflop percent is sampled and may differ from the
    /// browser's; from the flop on, two-handed, they are exact.
    fn draw(config: &Checked, still: Option<Moment>) -> Result<(String, String), String> {
        let mut game = Game::new(config.clone()).map_err(|e| e.to_string())?;
        let settings = config.config();
        let index = match (&settings.hand, still) {
            (None, Some(_)) => {
                return Err("needs a recorded hand: play mode has no moments to draw".to_string());
            }
            (Some(hand), Some(moment)) => {
                let replay = hand.cursor().map_err(|e| e.to_string())?;
                Some(
                    moment
                        .index_in(&replay)
                        .ok_or_else(|| format!("the hand never reaches {moment}"))?,
                )
            }
            (Some(_), None) if settings.start.is_none() => game.moments().checked_sub(1),
            _ => None,
        };
        if let Some(index) = index {
            game.seek(index).map_err(|e| e.to_string())?;
        }
        let view = game.view();
        let frame = if settings.mode != Mode::Play && view == View::All {
            game.frame_with_odds(view)
        } else {
            game.frame(view)
        };
        let svg = Renderer::svg(&frame, settings.layout, STILL_WIDTH, Theme::Light);
        Ok((svg, frame.caption))
    }

    /// What `render::chapter` puts in place of each block for `target`.
    /// `site` is the published book (`bower.toml`'s `[book] site`), which
    /// paper links for the live table.
    #[must_use]
    pub fn renders(&self, target: Target, site: Option<&str>) -> Renders {
        let mut out = Renders::default();
        for block in &self.blocks {
            let text = match target {
                Target::Html => Self::html(block),
                Target::Epub | Target::Pdf => Self::paper(block, site),
            };
            out.insert(&block.chapter, block.line, text);
        }
        out
    }

    /// Every still, as an asset the epub and PDF carry:
    /// `bowery/<chapter>-<n>.svg`. Drawn, never written into `src/`.
    #[must_use]
    pub fn stills(&self) -> Vec<RenderAsset> {
        self.blocks
            .iter()
            .map(|block| RenderAsset {
                rel: Self::still_rel(block),
                from: AssetSource::Bytes(block.svg.clone().into_bytes()),
            })
            .collect()
    }

    /// The element, its config and its still, and, for a chapter's first
    /// table, the script. No blank line inside: `CommonMark` ends an HTML
    /// block at one.
    fn html(block: &TableBlock) -> String {
        let base = Self::base(&block.chapter);
        let mut out = vec![
            String::new(),
            format!(r#"<bowery-table base="{base}">"#),
            r#"<script type="application/yaml">"#.to_string(),
        ];
        out.push(block.yaml.clone());
        out.push("</script>".to_string());
        // Sized to the column until the table loads, and for good where it
        // never does (`file://`, script off, the print page).
        let svg = block
            .svg
            .replacen("<svg ", r#"<svg style="max-width:100%;height:auto" "#, 1);
        out.extend(
            svg.lines()
                .filter(|l| !l.trim().is_empty())
                .map(str::to_string),
        );

        out.push("</bowery-table>".to_string());
        if block.ordinal == 1 {
            out.push(format!(
                r#"<script type="module" src="{base}bowery.js"></script>"#
            ));
        }
        out.push(String::new());
        out.join("\n")
    }

    /// The still as an image, and where the live table is.
    fn paper(block: &TableBlock, site: Option<&str>) -> String {
        let up = "../".repeat(Self::depth(&block.chapter));
        let alt = block.caption.replace(['[', ']'], "");
        let mut out = vec![
            String::new(),
            format!("![{alt}]({up}{})", Self::still_rel(block)),
        ];
        if let Some(site) = site {
            let page = block
                .chapter
                .strip_prefix("src/")
                .unwrap_or(&block.chapter)
                .trim_end_matches(".md");
            out.push(String::new());
            out.push(format!(
                "*[Play this table]({}/{page}.html) in the online edition.*",
                site.trim_end_matches('/')
            ));
        }
        out.push(String::new());
        out.join("\n")
    }

    /// `bowery/prelude-why-1.svg` for the first block of `src/prelude/why.md`.
    fn still_rel(block: &TableBlock) -> String {
        let stem = block
            .chapter
            .strip_prefix("src/")
            .unwrap_or(&block.chapter)
            .trim_end_matches(".md")
            .replace('/', "-");
        format!("{VENDORED}/{stem}-{}.svg", block.ordinal)
    }

    /// The vendored build, from the chapter's directory: `../bowery/`.
    fn base(chapter: &str) -> String {
        format!("{}{VENDORED}/", "../".repeat(Self::depth(chapter)))
    }

    /// How many directories below `src/` a chapter sits.
    fn depth(chapter: &str) -> usize {
        chapter
            .strip_prefix("src/")
            .unwrap_or(chapter)
            .matches('/')
            .count()
    }

    /// Scope 6: the vendored build is the release bower links.
    fn vendored(root: &Path, chapter: &str, line: usize) -> Result<(), TableProblem> {
        let rel = format!("src/{VENDORED}/package.json");
        let linked = bowery::Bowery::version();
        let text = std::fs::read_to_string(root.join(&rel)).map_err(|e| TableProblem {
            chapter: chapter.to_string(),
            line,
            hand: None,
            problem: Self::problem(
                "",
                format!("a ```bowery block needs the bowery {linked} build in src/{VENDORED}/, and {rel} does not read: {e}"),
            ),
        })?;
        let version = serde_json::from_str::<serde_json::Value>(&text)
            .ok()
            .and_then(|json| json.get("version")?.as_str().map(str::to_string))
            .unwrap_or_default();
        if version == linked {
            return Ok(());
        }
        let at = text
            .lines()
            .position(|l| l.trim_start().starts_with("\"version\""))
            .map_or(1, |i| i + 1);
        Err(TableProblem {
            chapter: rel,
            line: at,
            hand: None,
            problem: Self::problem(
                "version",
                format!(
                    "the vendored bowery build is `{version}`, but bower links bowery {linked}; fetch {linked} or move bower to {version}"
                ),
            ),
        })
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod tables_tests {
    use super::*;
    use pkcore::hand_history::Rule;
    use std::path::PathBuf;

    /// The fixture book root: hands, a vendored manifest, a file outside `src/`.
    struct Fixture;

    impl Fixture {
        fn root() -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../bower-testkit/fixtures/tables")
        }

        fn find(chapters: &[(&str, &str)]) -> Result<Tables, Vec<TableProblem>> {
            Tables::find(chapters.iter().copied(), &Self::root())
        }

        fn problems(chapters: &[(&str, &str)]) -> Vec<TableProblem> {
            Self::find(chapters).unwrap_err()
        }

        /// Two play blocks in `src/a.md`, The Hand in `src/prelude/why.md`.
        fn book() -> Tables {
            let two = format!("{PLAY}\n{}", &PLAY[PLAY.find("```").unwrap()..]);
            Self::find(&[("src/a.md", two.as_str()), ("src/prelude/why.md", THE_HAND)]).unwrap()
        }
    }

    const PLAY: &str = "# One\n\nProse.\n\n```bowery\nmode: play\nseat: 0\nplayers:\n  - { seat: 0, name: You, stack: 10000 }\n  - { seat: 1, name: Bot, stack: 10000, bot: tight_aggressive }\ntable: { stakes: { small_blind: 50, big_blind: 100 } }\n```\n";

    const THE_HAND: &str = "# Why\n\n```bowery\nmode: interactive\nhand: ../hands/the_hand.yaml\nview: all\nseat: 4\nlayout: spotlight\nstart: flop\nstill: river\n```\n";

    #[test]
    fn find__a_clean_play_block_is_found_at_its_fence() {
        let tables = Fixture::find(&[("src/ch01.md", PLAY)]).unwrap();
        assert_eq!(tables.blocks.len(), 1);
        let block = &tables.blocks[0];
        assert_eq!(
            (block.chapter.as_str(), block.line, block.ordinal),
            ("src/ch01.md", 5, 1)
        );
        assert_eq!(block.still, None);
    }

    #[test]
    fn find__the_hand_file_is_read_in_and_still_is_taken_out() {
        let tables = Fixture::find(&[("src/prelude/why.md", THE_HAND)]).unwrap();
        let block = &tables.blocks[0];
        assert_eq!(block.still, Some(Moment::River));
        let hand = block.config.config().hand.as_ref().unwrap();
        assert_eq!(hand.players.len(), 8);
    }

    #[test]
    fn find__a_config_problem_names_chapter_line_and_path() {
        let text = PLAY.replace("bot: tight_aggressive", "bot: shark");
        let problems = Fixture::problems(&[("src/ch01.md", &text)]);
        assert_eq!(problems.len(), 1, "{problems:?}");
        let shown = problems[0].to_string();
        assert!(
            shown.starts_with("src/ch01.md:5: players[1].bot:"),
            "{shown}"
        );
    }

    #[test]
    fn find__the_defect_040_hand_reports_every_machine_detectable_rule() {
        let text = THE_HAND.replace("the_hand.yaml", "the_hand_before.yaml");
        let problems = Fixture::problems(&[("src/prelude/why.md", &text)]);
        let rules: Vec<Rule> = problems
            .iter()
            .filter_map(|p| match &p.problem {
                Problem::Hand(finding) => Some(finding.rule),
                Problem::Config { .. } => None,
            })
            .collect();
        for rule in [Rule::Seats, Rule::Result, Rule::Money] {
            assert!(rules.contains(&rule), "{rule:?} missing from {problems:?}");
        }
        let shown = problems[0].to_string();
        assert!(
            shown.starts_with("src/prelude/why.md:5: src/hands/the_hand_before.yaml: hand."),
            "{shown}"
        );
    }

    #[test]
    fn find__a_missing_hand_file_is_a_problem_not_a_panic() {
        let text = THE_HAND.replace("the_hand.yaml", "nope.yaml");
        let problems = Fixture::problems(&[("src/prelude/why.md", &text)]);
        let shown = problems[0].to_string();
        assert!(shown.starts_with("src/prelude/why.md:5: hand:"), "{shown}");
        assert!(shown.contains("nope.yaml"), "{shown}");
    }

    #[test]
    fn find__a_hand_outside_src_is_refused() {
        let text = THE_HAND.replace("../hands/the_hand.yaml", "../../outside.yaml");
        let problems = Fixture::problems(&[("src/prelude/why.md", &text)]);
        let shown = problems[0].to_string();
        assert!(shown.contains("outside src/"), "{shown}");
    }

    /// Lexically under `src/`, but a symlink to a file outside the book.
    #[cfg(unix)]
    #[test]
    fn find__a_hand_symlinked_out_of_the_book_is_refused() {
        let root = std::env::temp_dir().join("bower-tables-hand-symlink");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src/hands")).unwrap();
        std::fs::create_dir_all(root.join("src/bowery")).unwrap();
        std::fs::copy(
            Fixture::root().join("src/bowery/package.json"),
            root.join("src/bowery/package.json"),
        )
        .unwrap();
        let outside = std::env::temp_dir().join("bower-tables-hand-outside.yaml");
        std::fs::copy(Fixture::root().join("src/hands/the_hand.yaml"), &outside).unwrap();
        std::os::unix::fs::symlink(&outside, root.join("src/hands/the_hand.yaml")).unwrap();
        let problems = Tables::find([("src/prelude/why.md", THE_HAND)], &root).unwrap_err();
        let shown = problems[0].to_string();
        assert!(shown.contains("leaves the book"), "{shown}");
    }

    #[test]
    fn find__a_bowery_fence_under_a_directive_is_not_a_table() {
        let text = "<!-- bower repo=\"r\" file=\"t.yaml\" -->\n```bowery\nmode: nonsense\n```\n";
        let tables = Fixture::find(&[("src/ch01.md", text)]).unwrap();
        assert!(tables.blocks.is_empty(), "{tables:?}");
    }

    #[test]
    fn find__a_fence_with_another_info_string_is_not_a_table() {
        let text = "```yaml\nmode: nonsense\n```\n\n````bowery extra\nmode: nonsense\n````\n";
        assert!(
            Fixture::find(&[("src/ch01.md", text)])
                .unwrap()
                .blocks
                .is_empty()
        );
    }

    #[test]
    fn find__every_problem_in_every_chapter_is_reported() {
        let bad = PLAY.replace("bot: tight_aggressive", "bot: shark");
        let worse = "```bowery\nmode: replay\n```\n";
        let problems = Fixture::problems(&[("src/a.md", &bad), ("src/b.md", worse)]);
        let chapters: Vec<&str> = problems.iter().map(|p| p.chapter.as_str()).collect();
        assert_eq!(chapters, ["src/a.md", "src/b.md"], "{problems:?}");
    }

    #[test]
    fn find__yaml_that_does_not_read_names_its_own_line() {
        let text = "# One\n\n```bowery\nmode: play\ncolour: red\n```\n";
        let problems = Fixture::problems(&[("src/ch01.md", text)]);
        assert_eq!(problems[0].line, 3, "{problems:?}");
        assert!(problems[0].to_string().contains("colour"), "{problems:?}");
    }

    #[test]
    fn find__an_unknown_still_is_a_problem() {
        let text = THE_HAND.replace("still: river", "still: dawn");
        let problems = Fixture::problems(&[("src/prelude/why.md", &text)]);
        let shown = problems[0].to_string();
        assert!(
            shown.starts_with("src/prelude/why.md:10: still:"),
            "{shown}"
        );
    }

    #[test]
    fn find__a_still_needs_a_recorded_hand() {
        let text = PLAY.replace("seat: 0\n", "seat: 0\nstill: river\n");
        let problems = Fixture::problems(&[("src/ch01.md", &text)]);
        assert!(problems[0].to_string().contains("still:"), "{problems:?}");
    }

    #[test]
    fn find__a_still_the_hand_never_reaches_is_a_problem() {
        // The Hand reaches a showdown, but not event 9999.
        let text = THE_HAND.replace("still: river", "still: 9999");
        let problems = Fixture::problems(&[("src/prelude/why.md", &text)]);
        assert!(problems[0].to_string().contains("still:"), "{problems:?}");
    }

    #[test]
    fn find__ordinals_count_blocks_per_chapter() {
        let two = format!("{PLAY}\n{}", &PLAY[PLAY.find("```").unwrap()..]);
        let tables = Fixture::find(&[("src/a.md", &two), ("src/b.md", PLAY)]).unwrap();
        let ordinals: Vec<(&str, usize)> = tables
            .blocks
            .iter()
            .map(|b| (b.chapter.as_str(), b.ordinal))
            .collect();
        assert_eq!(
            ordinals,
            [("src/a.md", 1), ("src/a.md", 2), ("src/b.md", 1)]
        );
    }

    const SITE: &str = "https://example.invalid/tables";

    #[test]
    fn render__bowery_html_is_the_element_its_config_and_its_still() {
        let renders = Fixture::book().renders(Target::Html, Some(SITE));
        let first = renders.get("src/a.md", 5).unwrap();
        assert!(
            first.contains(r#"<bowery-table base="bowery/">"#),
            "{first}"
        );
        assert!(
            first.contains(r#"<script type="application/yaml">"#),
            "{first}"
        );
        assert!(first.contains(r#""mode":"play""#), "{first}");
        assert!(first.contains(r#"role="img""#), "{first}");
        let element =
            &first[first.find("<bowery-table").unwrap()..first.find("</bowery-table>").unwrap()];
        assert!(
            !element.contains("\n\n"),
            "a blank line ends an HTML block: {element}"
        );
        assert!(
            first
                .trim_end()
                .ends_with(r#"<script type="module" src="bowery/bowery.js"></script>"#),
            "{first}"
        );
    }

    #[test]
    fn render__bowery_html_loads_its_script_once_per_chapter() {
        let renders = Fixture::book().renders(Target::Html, None);
        let second = renders.get("src/a.md", 14).unwrap();
        assert!(second.contains("<bowery-table"), "{second}");
        assert!(!second.contains("bowery.js"), "{second}");
        let nested = renders.get("src/prelude/why.md", 3).unwrap();
        assert!(
            nested.contains(r#"<bowery-table base="../bowery/">"#),
            "{nested}"
        );
        assert!(nested.contains(r#"src="../bowery/bowery.js""#), "{nested}");
    }

    #[test]
    fn render__bowery_html_carries_the_hand_inline() {
        let renders = Fixture::book().renders(Target::Html, None);
        let hand = renders.get("src/prelude/why.md", 3).unwrap();
        assert!(hand.contains("Daniel Negreanu"), "{hand}");
        assert!(
            !hand.contains("the_hand.yaml"),
            "the path is bower's, not the element's: {hand}"
        );
        assert!(!hand.contains("still:"), "{hand}");
    }

    #[test]
    fn render__bowery_paper_is_the_still_and_a_link_to_the_live_table() {
        for target in [Target::Epub, Target::Pdf] {
            let renders = Fixture::book().renders(target, Some(SITE));
            let hand = renders.get("src/prelude/why.md", 3).unwrap();
            assert!(hand.contains("](../bowery/prelude-why-1.svg)"), "{hand}");
            assert!(
                hand.contains("https://example.invalid/tables/prelude/why.html"),
                "{hand}"
            );
            assert!(!hand.contains("<bowery-table"), "{hand}");
        }
        let unlinked = Fixture::book().renders(Target::Epub, None);
        assert!(!unlinked.get("src/a.md", 5).unwrap().contains("http"));
    }

    #[test]
    fn stills__one_svg_per_block_named_for_its_chapter() {
        let stills = Fixture::book().stills();
        let rels: Vec<&str> = stills.iter().map(|a| a.rel.as_str()).collect();
        assert_eq!(
            rels,
            [
                "bowery/a-1.svg",
                "bowery/a-2.svg",
                "bowery/prelude-why-1.svg"
            ]
        );
        for still in &stills {
            let svg = String::from_utf8(still.from.read().unwrap()).unwrap();
            assert!(svg.starts_with("<svg"), "{}", still.rel);
        }
    }

    #[test]
    fn stills__paper_shows_the_odds_the_page_shows() {
        // Ruled in Phase 2b: The Hand opens with odds on (interactive, view:
        // all), so its still carries them; at the river they are exact. Play
        // opens with them off, so its still has none.
        let stills = Fixture::book().stills();
        let svg = |i: usize| String::from_utf8(stills[i].from.read().unwrap()).unwrap();
        assert!(svg(2).contains(r#"class="odds""#), "{}", svg(2));
        assert!(svg(2).contains("100%"), "{}", svg(2));
        assert!(svg(2).contains("8♠"), "the river is drawn: {}", svg(2));
        assert!(!svg(0).contains(r#"class="odds""#), "{}", svg(0));
    }

    #[test]
    fn stills__two_chapters_that_would_share_a_still_name_are_refused() {
        // `src/a/b.md` and `src/a-b.md` both flatten to `bowery/a-b-1.svg`;
        // the second would overwrite the first on paper.
        let problems = Fixture::problems(&[("src/a/b.md", PLAY), ("src/a-b.md", PLAY)]);
        let shown = problems[0].to_string();
        assert!(shown.starts_with("src/a-b.md:5: "), "{shown}");
        assert!(
            shown.contains("bowery/a-b-1.svg") && shown.contains("src/a/b.md"),
            "{shown}"
        );
    }

    #[test]
    fn render__bowery_html_still_fits_a_narrow_column() {
        let renders = Fixture::book().renders(Target::Html, None);
        let first = renders.get("src/a.md", 5).unwrap();
        assert!(
            first.contains(r#"<svg style="max-width:100%;height:auto""#),
            "{first}"
        );
    }

    #[test]
    fn render__bowery_html_config_keeps_every_byte_of_the_hand() {
        // A multi-paragraph description is a YAML block scalar with a blank
        // line in it; the element must read it back exactly, and no
        // `</script` (in any case) may end the script element early.
        let mut tables = Fixture::book();
        let block = &mut tables.blocks[2];
        let mut config = block.config.config().clone();
        config.hand.as_mut().unwrap().hand.description =
            Some("one\n\ntwo </SCRIPT> three".to_string());
        block.config = Checked::new(&config).unwrap();
        block.yaml = Tables::inline(&block.config).unwrap();
        let html = tables.clone().renders(Target::Html, None);
        let html = html.get("src/prelude/why.md", 3).unwrap();
        let start = html.find(r#"<script type="application/yaml">"#).unwrap();
        let inline = &html[start + r#"<script type="application/yaml">"#.len()..];
        let inline = &inline[..inline.find("</script>").unwrap()];
        assert!(!inline.to_lowercase().contains("</script"), "{inline}");
        assert!(!html[start..].contains("\n\n"), "{html}");
        let back = bowery::config::Config::from_yaml(inline).unwrap();
        assert_eq!(&back, tables.blocks[2].config.config());
    }

    #[test]
    fn tables__version_mismatch_fails() {
        let root =
            std::env::temp_dir().join(format!("bower-tables-version-{}", std::process::id()));
        let manifest = root.join("src").join(VENDORED);
        std::fs::create_dir_all(&manifest).unwrap();
        std::fs::write(
            manifest.join("package.json"),
            "{\n  \"name\": \"bowery\",\n  \"version\": \"0.0.1\"\n}\n",
        )
        .unwrap();
        let problems = Tables::find([("src/ch01.md", PLAY)], &root).unwrap_err();
        let shown = problems[0].to_string();
        assert!(shown.starts_with("src/bowery/package.json:3: "), "{shown}");
        assert!(
            shown.contains("0.0.1") && shown.contains(bowery::Bowery::version()),
            "{shown}"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn tables__a_book_with_a_block_and_no_vendored_build_fails() {
        let root =
            std::env::temp_dir().join(format!("bower-tables-novendor-{}", std::process::id()));
        std::fs::create_dir_all(root.join("src")).unwrap();
        let problems = Tables::find([("src/ch01.md", PLAY)], &root).unwrap_err();
        assert!(
            problems[0].to_string().contains("src/bowery/package.json"),
            "{problems:?}"
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn tables__a_book_without_blocks_needs_no_vendored_build() {
        let root = std::env::temp_dir();
        assert!(
            Tables::find([("src/ch01.md", "# no tables\n")], &root)
                .unwrap()
                .blocks
                .is_empty()
        );
    }
}
