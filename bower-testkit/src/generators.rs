//! Proptest strategies over the kernel's input space: arbitrary *valid*
//! books. Properties proven over these hold for any book an author can
//! legally write — the generators are the state-space walker, the
//! properties in `tests/` are the invariants.

use std::fmt::Write as _;

use bower_core::prelude::*;
use proptest::prelude::*;

/// One generated modification to a file.
#[derive(Clone, Debug)]
pub struct GenMod {
    /// `true` → `op="replace"`, `false` → `op="append"`.
    pub replace: bool,
    pub lines: Vec<String>,
    /// Wrap the content in a `bower:show` span.
    pub marked: bool,
}

/// One generated file: a create block plus follow-up modifications.
#[derive(Clone, Debug)]
pub struct GenFile {
    pub create: Vec<String>,
    pub mods: Vec<GenMod>,
}

/// Cutting a book's `create` fences into part groups (EPIC-24): the same
/// writes, spelled as several fences with prose between.
pub struct PartSplit;

impl PartSplit {
    /// An arbitrary valid book, the same book with every `create` fence cut
    /// into parts at arbitrary points, and their catalog. Odd parts are
    /// fenced `rust,ignore`, which still matches a `rust` head.
    pub fn arb() -> impl Strategy<Value = (BookSource, BookSource, RepoCatalog)> {
        (
            Generators::arb_book(),
            prop::collection::vec(any::<usize>(), 0..=4),
        )
            .prop_map(|((book, catalog), cuts)| {
                let cut = Self::cut(&book, &cuts);
                (book, cut, catalog)
            })
    }

    /// `book` with each `create` fence of n lines cut before line index
    /// `c % n` for every `c` in `cuts` (a cut at 0 is no cut).
    #[must_use]
    pub fn cut(book: &BookSource, cuts: &[usize]) -> BookSource {
        let chapters = book
            .chapters
            .iter()
            .map(|c| Chapter::new(&c.path, &Self::cut_text(&c.text, cuts)))
            .collect();
        BookSource::from_chapters(chapters)
    }

    fn cut_text(text: &str, cuts: &[usize]) -> String {
        let lines: Vec<&str> = text.lines().collect();
        let mut out = String::new();
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            i += 1;
            if !(line.contains("op=\"create\"") && line.ends_with(" -->")) {
                out.push_str(line);
                out.push('\n');
                continue;
            }
            // The head, then its fence: opener, body, closer.
            let _ = writeln!(out, "{} part=\"p0\" -->", line.trim_end_matches(" -->"));
            out.push_str(lines[i]);
            out.push('\n');
            let body_start = i + 1;
            let mut end = body_start;
            while !lines[end].starts_with("```") {
                end += 1;
            }
            let body = &lines[body_start..end];
            let mut at: Vec<usize> = cuts
                .iter()
                .map(|c| c % body.len())
                .filter(|&k| k > 0)
                .collect();
            at.sort_unstable();
            at.dedup();
            for (k, l) in body.iter().enumerate() {
                if let Some(n) = at.iter().position(|&a| a == k) {
                    let info = if n % 2 == 0 { "rust,ignore" } else { "rust" };
                    let _ = write!(
                        out,
                        "```\n\nProse between parts.\n\n<!-- bower part=\"p{}\" -->\n```{info}\n",
                        n + 1
                    );
                }
                out.push_str(l);
                out.push('\n');
            }
            i = end;
        }
        out
    }

    /// Lock text with every chapter line number removed: cutting a fence
    /// adds lines, so later anchors move, and nothing else may.
    #[must_use]
    pub fn unlined(lock: &str) -> String {
        let mut out = String::with_capacity(lock.len());
        let mut rest = lock;
        while let Some(at) = rest.find(".md:") {
            out.push_str(&rest[..at + 3]);
            rest = rest[at + 4..].trim_start_matches(|c: char| c.is_ascii_digit());
        }
        out.push_str(rest);
        out
    }
}

/// The proptest strategies: arbitrary books, branching books, raw outputs.
pub struct Generators;

impl Generators {
    fn line() -> impl Strategy<Value = String> {
        // Lowercase words: can never collide with directives, fences, markers,
        // hidden-line prefixes, or headings.
        "[a-z]{1,8}"
    }

    fn lines(max: usize) -> impl Strategy<Value = Vec<String>> {
        prop::collection::vec(Self::line(), 1..=max)
    }

    fn arb_mod() -> impl Strategy<Value = GenMod> {
        (any::<bool>(), Self::lines(3), any::<bool>()).prop_map(|(replace, lines, marked)| GenMod {
            replace,
            lines,
            marked,
        })
    }

    fn arb_file() -> impl Strategy<Value = GenFile> {
        (
            Self::lines(4),
            prop::collection::vec(Self::arb_mod(), 0..=2),
        )
            .prop_map(|(create, mods)| GenFile { create, mods })
    }

    /// An arbitrary valid book against a one-repo catalog. Every generated
    /// book must plan cleanly; a generated book that errors is itself a bug —
    /// in the generator or in the kernel — and the properties treat it as one.
    pub fn arb_book() -> impl Strategy<Value = (BookSource, RepoCatalog)> {
        prop::collection::vec(Self::arb_file(), 1..=3).prop_map(|files| Self::build(&files))
    }

    /// An arbitrary valid set of part marks over `book` (EPIC-17): any in-order
    /// subset of its chapters, each opening a part with a generated title. Every
    /// set it draws passes [`BookSource::with_parts`].
    pub fn arb_parts(book: &BookSource) -> impl Strategy<Value = Vec<PartMark>> + use<> {
        let paths: Vec<String> = book.chapters.iter().map(|c| c.path.clone()).collect();
        let n = paths.len();
        prop::sample::subsequence(paths, 0..=n).prop_flat_map(|firsts| {
            let count = firsts.len();
            prop::collection::vec("Part [A-Za-z ]{1,12}", count).prop_map(move |titles| {
                titles
                    .iter()
                    .zip(&firsts)
                    .map(|(t, f)| PartMark::new(t, f))
                    .collect()
            })
        })
    }

    /// An arbitrary valid book with a valid media sheet (EPIC-26): headings
    /// that often repeat, so ids get numbered, and a mark for some of them,
    /// in one of two files, with comments and blank lines between.
    pub fn arb_narrated_book() -> impl Strategy<Value = (BookSource, RepoCatalog)> {
        let heading = ("[a-c]{1,2}", Self::line());
        let mark = (any::<bool>(), any::<bool>(), 1..90_000_u64, 0..3_usize);
        (
            Self::arb_book(),
            prop::collection::vec(heading, 1..=5),
            prop::collection::vec(prop::option::of(mark), 6),
        )
            .prop_map(|((mut book, catalog), headings, marks)| {
                let chapter = &mut book.chapters[0];
                for (title, prose) in &headings {
                    let _ = write!(chapter.text, "## {title}\n\n{prose}\n\n");
                }
                let mut sheet = String::from("# generated\nformat 1\n");
                let mut at = [0_u64; 2];
                for (section, mark) in chapter.sections().into_iter().zip(marks) {
                    let Some((video, second, gap, quiet)) = mark else {
                        continue;
                    };
                    let file = usize::from(second);
                    at[file] += gap;
                    let mark = Mark {
                        kind: if video {
                            MediaKind::Video
                        } else {
                            MediaKind::Audio
                        },
                        anchor: Anchor::Section(section.id),
                        file: format!("take {file}.m4a"),
                        at: MediaTime(at[file]),
                        text: None,
                        poster: None,
                        captions: None,
                    };
                    let _ = writeln!(sheet, "{}{mark}", ["", "\n", "# a note\n"][quiet]);
                }
                let path = MediaSheet::path_for(&chapter.path);
                book.media.insert(path, sheet);
                (book, catalog)
            })
    }

    fn build(files: &[GenFile]) -> (BookSource, RepoCatalog) {
        let mut text = String::from("# Generated\n\n");

        for (i, f) in files.iter().enumerate() {
            text.push_str(&Self::directive_line(i, "create", None));
            text.push_str("```rust\n");
            for l in &f.create {
                text.push_str(l);
                text.push('\n');
            }
            text.push_str("```\n\n");
        }
        for (i, f) in files.iter().enumerate() {
            for m in &f.mods {
                let op = if m.replace { "replace" } else { "append" };
                text.push_str(&Self::directive_line(i, op, None));
                text.push_str("```rust\n");
                if m.marked {
                    text.push_str("// bower:show\n");
                }
                for l in &m.lines {
                    text.push_str(l);
                    text.push('\n');
                }
                if m.marked {
                    text.push_str("// bower:show end\n");
                }
                text.push_str("```\n\n");
            }
        }

        (
            BookSource::from_chapters(vec![Chapter::new("generated.md", &text)]),
            RepoCatalog::from_names(&["gen"]),
        )
    }

    fn directive_line(file_idx: usize, op: &str, step: Option<&str>) -> String {
        let step_key = step.map(|s| format!(" step=\"{s}\"")).unwrap_or_default();
        format!("<!-- bower repo=\"gen\" file=\"f{file_idx}.rs\" op=\"{op}\"{step_key} -->\n")
    }

    /// An arbitrary valid book with one branch (EPIC-09): a main file, a branch
    /// that creates and grows its own file, sometimes a main step after the fork,
    /// and sometimes a merge. Main and the branch never write one file, so every
    /// generated book plans cleanly.
    pub fn arb_branch_book() -> impl Strategy<Value = (BookSource, RepoCatalog)> {
        (
            Self::lines(3),
            prop::collection::vec(Self::lines(3), 1..=3),
            prop::option::of(Self::lines(2)),
            any::<bool>(),
        )
            .prop_map(|(base, side, main_after, merged)| {
                Self::build_branching(&base, &side, main_after.as_deref(), merged)
            })
    }

    fn build_branching(
        base: &[String],
        side: &[Vec<String>],
        main_after: Option<&[String]>,
        merged: bool,
    ) -> (BookSource, RepoCatalog) {
        fn fence(text: &mut String, lines: &[String]) {
            text.push_str("```rust\n");
            for l in lines {
                text.push_str(l);
                text.push('\n');
            }
            text.push_str("```\n\n");
        }

        let mut text = String::from("# Branching\n\n");
        text.push_str("<!-- bower repo=\"gen\" step=\"base\" file=\"base.rs\" -->\n");
        fence(&mut text, base);
        for (i, lines) in side.iter().enumerate() {
            let op = if i == 0 { "create" } else { "append" };
            let _ = writeln!(
                text,
                "<!-- bower repo=\"gen\" step=\"side-{i}\" branch=\"side\" file=\"side.rs\" op=\"{op}\" -->"
            );
            fence(&mut text, lines);
        }
        if let Some(lines) = main_after {
            text.push_str("<!-- bower repo=\"gen\" step=\"main-after\" file=\"main.rs\" -->\n");
            fence(&mut text, lines);
        }
        if merged {
            text.push_str(
                "<!-- bower repo=\"gen\" step=\"join\" merge=\"side\" op=\"none\" msg=\"merge side\" -->\n",
            );
        }
        (
            BookSource::from_chapters(vec![Chapter::new("branching.md", &text)]),
            RepoCatalog::from_names(&["gen"]),
        )
    }

    /// Arbitrary command output: printable ASCII lines — backticks and brackets
    /// included — some in colour, joined by LF or CRLF. The input space of
    /// `normalize`, which is not a compiler's grammar, and that is the point.
    pub fn arb_raw_output() -> impl Strategy<Value = String> {
        (
            prop::collection::vec(("[ -~]{0,24}", any::<bool>()), 0..=8),
            any::<bool>(),
        )
            .prop_map(|(lines, crlf)| {
                let eol = if crlf { "\r\n" } else { "\n" };
                lines
                    .into_iter()
                    .map(|(l, coloured)| {
                        if coloured {
                            format!("\x1b[1m\x1b[91m{l}\x1b[0m")
                        } else {
                            l
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(eol)
            })
    }

    /// Plain printable lines: what [`Generators::arb_raw_output`] draws before colour and
    /// line endings.
    pub fn arb_plain_lines() -> impl Strategy<Value = Vec<String>> {
        prop::collection::vec("[ -~]{0,24}", 0..=8)
    }

    /// Lowercase words, one per line: prose that can never be a fence or a
    /// directive.
    pub fn arb_words() -> impl Strategy<Value = Vec<String>> {
        prop::collection::vec(Self::line(), 0..=4)
    }
}
