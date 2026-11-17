//! What a command printed, made comparable (EPIC-11).
//!
//! Pure string functions: the edge runs the command and hands the text in.
//! Nothing here knows about cargo beyond the shape of its output lines.

use crate::block;

/// Machine-specific path prefixes and what replaces each: the scratch tree,
/// the shared target directory, cargo's home. The edge knows them; the kernel
/// only replaces text (EPIC-11 Decision 4). Applied longest prefix first, so
/// `/w/tree/` is replaced before `/w/tree`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Scrub(pub Vec<(String, String)>);

/// The verbs cargo right-aligns in its status column. All are shorter than the
/// column, so a status line always starts with a space.
const STATUS_VERBS: &[&str] = &[
    "Compiling",
    "Checking",
    "Finished",
    "Running",
    "Doc-tests",
    "Blocking",
    "Locking",
    "Updating",
    "Downloading",
    "Downloaded",
    "Adding",
    "Fresh",
];

/// The width of cargo's status column: every verb is right-aligned in it.
const STATUS_COLUMN: usize = 12;

/// A recorded line that is exactly this stands for zero or more live lines —
/// the editorial ellipsis of any quotation. Not `...`: rustc prints that in
/// the gutter of a long multi-line span (EPIC-11 Decision 5).
pub const ELISION: &str = "[...]";

/// The first place a recording and the live output disagree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Drift {
    /// 1-based, within the recorded lines.
    pub line: usize,
    /// The recorded line there; `None` when the recording has ended.
    pub recorded: Option<String>,
    /// The live line there; `None` when the output has ended, or when an
    /// unanchored piece appears nowhere after the piece before it.
    pub live: Option<String>,
}

/// What a command printed, as a book records it: normalized, tidied, compared
/// with a live run, and written back into a chapter.
pub struct Recorded;

impl Recorded {
    /// Reduce what a command printed to the lines that depend only on what the
    /// compiler said — not the machine, path, clock, terminal, or scheduling.
    /// Pure and idempotent: normalizing normalized text changes nothing.
    #[must_use]
    pub fn normalize(raw: &str, scrub: &Scrub) -> Vec<String> {
        let text = raw.replace("\r\n", "\n"); // rule 1
        let text = Self::strip_ansi(&text); // rule 2
        let text = Self::scrub_paths(&text, scrub); // rule 3
        let mut lines: Vec<String> = text
            .lines()
            .filter(|l| !Self::is_cargo_status(l)) // rule 4
            .map(Self::drop_thread_id) // rule 5
            .map(|l| Self::strip_test_timing(&l)) // rule 6
            // Trimmed before sorting, so trailing blanks cannot change an order.
            .map(|l| l.trim_end().to_string())
            .collect();
        Self::sort_test_runs(&mut lines); // rule 7
        Self::tidy(&lines) // rule 8
    }

    /// Rule 2. A CSI sequence (`ESC [ … final byte`) and an OSC sequence
    /// (`ESC ] … BEL` or `ESC ] … ESC \`) go whole; any other escape character
    /// goes alone. No escape character survives, so a second pass finds nothing.
    /// Hand-written: the kernel takes no `regex`.
    fn strip_ansi(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            if c != '\x1b' {
                out.push(c);
                continue;
            }
            match chars.peek() {
                Some('[') => {
                    chars.next();
                    // Parameters and intermediates, then one final byte in `@`..=`~`.
                    for n in chars.by_ref() {
                        if ('@'..='~').contains(&n) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    chars.next();
                    while let Some(n) = chars.next() {
                        if n == '\x07' {
                            break;
                        }
                        if n == '\x1b' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// Rule 3. Longest prefix first, so a path that contains another is never cut
    /// in half.
    fn scrub_paths(text: &str, scrub: &Scrub) -> String {
        let mut pairs: Vec<&(String, String)> = scrub
            .0
            .iter()
            .filter(|(from, _)| !from.is_empty())
            .collect();
        pairs.sort_by_key(|(from, _)| std::cmp::Reverse(from.len()));
        pairs.iter().fold(text.to_string(), |t, (from, to)| {
            t.replace(from.as_str(), to)
        })
    }

    /// Rule 4: build chatter that varies with the cache, and a `Running` line
    /// that names a hashed binary. Matched by cargo's exact layout — the verb
    /// right-aligned in a twelve-column field — so a program's own indented line
    /// that happens to start with a verb is kept.
    fn is_cargo_status(line: &str) -> bool {
        let t = line.trim_start();
        let indent = line.len() - t.len();
        STATUS_VERBS.iter().any(|v| {
            indent + v.len() == STATUS_COLUMN
                && t.strip_prefix(v).is_some_and(|rest| rest.starts_with(' '))
        })
    }

    /// Rule 5: `thread 'name' (691424) panicked at` → `thread 'name' panicked at`.
    /// The number is an OS thread ID, new every run (EPIC-11 Decision 13). Only a
    /// parenthesized number directly before `panicked at` is removed, which keeps
    /// the rule idempotent.
    fn drop_thread_id(line: &str) -> String {
        if let Some(rest) = line.strip_prefix("thread '")
            && let Some(close) = rest.find("' (")
        {
            let after = &rest[close + 3..];
            let digits = after.bytes().take_while(u8::is_ascii_digit).count();
            if digits > 0 && after[digits..].starts_with(") panicked at") {
                return format!("thread '{}'{}", &rest[..close], &after[digits + 1..]);
            }
        }
        line.to_string()
    }

    /// Rule 6: `; finished in 0.42s` off a libtest summary.
    fn strip_test_timing(line: &str) -> String {
        if line.starts_with("test result: ")
            && let Some(at) = line.find("; finished in ")
        {
            return line[..at].to_string();
        }
        line.to_string()
    }

    /// One libtest progress line: `test <name> ... <result>`.
    fn is_test_line(line: &str) -> bool {
        line.starts_with("test ") && line.contains(" ... ")
    }

    /// Rule 7: sort each contiguous run of test lines.
    fn sort_test_runs(lines: &mut [String]) {
        let mut i = 0;
        while i < lines.len() {
            if !Self::is_test_line(&lines[i]) {
                i += 1;
                continue;
            }
            let end = (i..lines.len())
                .find(|&k| !Self::is_test_line(&lines[k]))
                .unwrap_or(lines.len());
            lines[i..end].sort();
            i = end;
        }
    }

    /// Does the recording hold against the live output?
    ///
    /// Without a `[...]` line the two must be equal. With one, the recording is
    /// split into pieces at each `[...]`; every piece must appear as consecutive
    /// live lines, in order. A piece with no `[...]` before it must start the
    /// output, and one with none after it must end it. An empty recording is not
    /// judged here: the caller reports it as not recorded yet.
    #[must_use]
    pub fn drift(recorded: &[String], live: &[String]) -> Option<Drift> {
        if !recorded.iter().any(|l| l == ELISION) {
            return Self::compare_at(recorded, 0, live, 0, recorded.len().max(live.len()));
        }

        // (index of the piece's first line in `recorded`, the piece)
        let mut pieces: Vec<(usize, &[String])> = Vec::new();
        let mut start = 0;
        for (i, line) in recorded.iter().enumerate() {
            if line == ELISION {
                if i > start {
                    pieces.push((start, &recorded[start..i]));
                }
                start = i + 1;
            }
        }
        if start < recorded.len() {
            pieces.push((start, &recorded[start..]));
        }

        let anchored_start = recorded.first().is_some_and(|l| l != ELISION);
        let anchored_end = recorded.last().is_some_and(|l| l != ELISION);
        let last = pieces.len().saturating_sub(1);
        let mut pos = 0;

        for (k, &(start, piece)) in pieces.iter().enumerate() {
            if k == 0 && anchored_start {
                if let Some(d) = Self::compare_at(piece, start, live, 0, piece.len()) {
                    return Some(d);
                }
                pos = piece.len();
            } else if k == last && anchored_end {
                if live.len() < pos + piece.len() {
                    return Some(Drift {
                        line: start + 1,
                        recorded: Some(piece[0].clone()),
                        live: None,
                    });
                }
                let at = live.len() - piece.len();
                if let Some(d) = Self::compare_at(piece, start, live, at, piece.len()) {
                    return Some(d);
                }
                pos = live.len();
            } else {
                let found = (pos..=live.len().saturating_sub(piece.len()))
                    .find(|&at| live.get(at..at + piece.len()) == Some(piece));
                let Some(at) = found else {
                    return Some(Drift {
                        line: start + 1,
                        recorded: Some(piece[0].clone()),
                        live: None,
                    });
                };
                pos = at + piece.len();
            }
        }
        None
    }

    /// Compare `piece` (which starts at recorded index `start`) against `live`
    /// from index `at`, for `len` lines — longer than the piece when the live
    /// output must also end where it does.
    fn compare_at(
        piece: &[String],
        start: usize,
        live: &[String],
        at: usize,
        len: usize,
    ) -> Option<Drift> {
        (0..len).find_map(|i| {
            let r = piece.get(i);
            let l = live.get(at + i);
            (r != l).then(|| Drift {
                line: start + i + 1,
                recorded: r.cloned(),
                live: l.cloned(),
            })
        })
    }

    /// The rustc error codes an output names, from its `error[E0004]` and
    /// `warning[E0004]` headlines: first-seen order, each once. The one parser
    /// both the render caption and EPIC-12's failure index use.
    #[must_use]
    pub fn error_codes(lines: &[String]) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for line in lines {
            let t = line.trim_start();
            let Some(rest) = t
                .strip_prefix("error[")
                .or_else(|| t.strip_prefix("warning["))
            else {
                continue;
            };
            let Some(end) = rest.find(']') else { continue };
            let code = &rest[..end];
            let is_code = code.len() == 5
                && code.starts_with('E')
                && code[1..].bytes().all(|b| b.is_ascii_digit());
            if is_code && !out.iter().any(|c| c == code) {
                out.push(code.to_string());
            }
        }
        out
    }

    /// The rustc error codes that made an output fail: [`Recorded::error_codes`]
    /// without the warnings. A warning beside an error is not what failed
    /// (EPIC-12's failure index keys on these).
    #[must_use]
    pub fn failure_codes(lines: &[String]) -> Vec<String> {
        let errors: Vec<String> = lines
            .iter()
            .filter(|l| l.trim_start().starts_with("error["))
            .cloned()
            .collect();
        Self::error_codes(&errors)
    }

    /// The lints that made an output fail, first-seen order, each once:
    /// rustc's and clippy's `= note:` naming a lint at `deny` or `forbid`
    /// level, as `` `-D clippy::doc-markdown` `` or
    /// `` `#[deny(clippy::doc_markdown)]` ``. Only the first backticked name
    /// on the line is the lint: what follows `implied by` is the group that
    /// turned it on. A lint at `warn` failed nothing. Hyphens become
    /// underscores, the name the lint is documented under (EPIC-12 open
    /// question 5).
    #[must_use]
    pub fn failure_lints(lines: &[String]) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for line in lines {
            let Some(note) = line.trim_start().strip_prefix("= note: `") else {
                continue;
            };
            let Some(end) = note.find('`') else { continue };
            let spec = &note[..end];
            let lint = spec.strip_prefix("-D ").or_else(|| {
                ["#[deny(", "#[forbid("]
                    .iter()
                    .find_map(|p| spec.strip_prefix(p))
                    .and_then(|r| r.strip_suffix(")]"))
            });
            if let Some(lint) = lint.map(|l| l.trim().replace('-', "_"))
                && !lint.is_empty()
                && !out.contains(&lint)
            {
                out.push(lint);
            }
        }
        out
    }

    /// The tests an output says failed, first-seen order, each once: libtest's
    /// `test <name> ... FAILED`, and the `thread '<name>' panicked` headline an
    /// elided recording keeps. A binary's own `main` is not a test.
    #[must_use]
    pub fn failing_tests(lines: &[String]) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for line in lines {
            let t = line.trim();
            let name = t
                .strip_prefix("test ")
                .and_then(|r| r.strip_suffix(" ... FAILED"))
                .or_else(|| {
                    let r = t.strip_prefix("thread '")?;
                    let end = r.find("' panicked")?;
                    Some(&r[..end])
                });
            if let Some(name) = name
                && name != "main"
                && !out.iter().any(|n| n == name)
            {
                out.push(name.to_string());
            }
        }
        out
    }

    /// The first `error…` line of an output, trimmed: the one-line summary
    /// of what the compiler said.
    #[must_use]
    pub fn headline(lines: &[String]) -> Option<String> {
        lines
            .iter()
            .map(|l| l.trim())
            .find(|l| l.starts_with("error"))
            .map(str::to_string)
    }

    /// Replace the body of the fence that follows the directive on
    /// `directive_line` (1-based) with `lines`, and touch nothing else: every byte
    /// outside the fence, line endings included, is copied back. The fence is
    /// widened when a new line would close it. Without a fence after the
    /// directive, the text comes back unchanged.
    #[must_use]
    pub fn rewrite(chapter_text: &str, directive_line: usize, lines: &[String]) -> String {
        // Pieces keep their own line endings; `bare` is what the scanner reads.
        let pieces: Vec<&str> = chapter_text.split_inclusive('\n').collect();
        let bare: Vec<&str> = pieces
            .iter()
            .map(|p| p.trim_end_matches(['\n', '\r']))
            .collect();
        if directive_line == 0 {
            return chapter_text.to_string();
        }
        let Some((open, Some(close))) = block::Fence::span(&bare, directive_line) else {
            return chapter_text.to_string();
        };

        let eol = if pieces[open].ends_with("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let width = block::Fence::width(bare[open]).unwrap_or(3);
        let needed = lines
            .iter()
            .filter_map(|l| block::Fence::width(l))
            .max()
            .map_or(width, |w| width.max(w + 1));
        let widen = |line: &str| {
            let indent = &line[..line.len() - line.trim_start().len()];
            let info = &line.trim_start()[width..];
            format!("{indent}{}{info}", "`".repeat(needed))
        };
        let (opener, closer) = if needed == width {
            (bare[open].to_string(), bare[close].to_string())
        } else {
            (widen(bare[open]), widen(bare[close]))
        };

        let mut out: String = pieces[..open].concat();
        out.push_str(&opener);
        out.push_str(eol);
        for line in lines {
            out.push_str(line);
            out.push_str(eol);
        }
        out.push_str(&closer);
        // The closer keeps whatever ended it: a newline, or nothing at the end of
        // the file.
        out.push_str(&pieces[close][bare[close].len()..]);
        out.push_str(&pieces[close + 1..].concat());
        out
    }

    /// Rule 8, shared by both sides of every comparison: trailing whitespace off
    /// each line, blank lines off both ends. A recorded fence goes through this at
    /// plan time, so an editor that strips trailing spaces changes nothing.
    #[must_use]
    pub fn tidy(lines: &[String]) -> Vec<String> {
        let trimmed: Vec<String> = lines.iter().map(|l| l.trim_end().to_string()).collect();
        let start = trimmed
            .iter()
            .position(|l| !l.is_empty())
            .unwrap_or(trimmed.len());
        let end = trimmed
            .iter()
            .rposition(|l| !l.is_empty())
            .map_or(start, |i| i + 1);
        trimmed[start..end].to_vec()
    }
}

/// Deprecated: kept for one release after the move into [`Recorded`].
#[deprecated(since = "0.2.2", note = "use `Recorded::drift`")]
#[must_use]
pub fn drift(recorded: &[String], live: &[String]) -> Option<Drift> {
    Recorded::drift(recorded, live)
}

/// Deprecated: kept for one release after the move into [`Recorded`].
#[deprecated(since = "0.2.2", note = "use `Recorded::error_codes`")]
#[must_use]
pub fn error_codes(lines: &[String]) -> Vec<String> {
    Recorded::error_codes(lines)
}

/// Deprecated: kept for one release after the move into [`Recorded`].
#[deprecated(since = "0.2.2", note = "use `Recorded::normalize`")]
#[must_use]
pub fn normalize(raw: &str, scrub: &Scrub) -> Vec<String> {
    Recorded::normalize(raw, scrub)
}

/// Deprecated: kept for one release after the move into [`Recorded`].
#[deprecated(since = "0.2.2", note = "use `Recorded::rewrite`")]
#[must_use]
pub fn rewrite(chapter_text: &str, directive_line: usize, lines: &[String]) -> String {
    Recorded::rewrite(chapter_text, directive_line, lines)
}

/// Deprecated: kept for one release after the move into [`Recorded`].
#[deprecated(since = "0.2.2", note = "use `Recorded::tidy`")]
#[must_use]
pub fn tidy(lines: &[String]) -> Vec<String> {
    Recorded::tidy(lines)
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod capture_tests {
    use super::*;

    #[test]
    fn failure_codes__reads_every_error_code_once_and_no_warning() {
        let lines = Fx::v(&[
            "warning[E0599]: unused",
            "error[E0308]: mismatched types",
            "error[E0502]: cannot borrow",
            "error[E0308]: mismatched types",
            "error: could not compile `x` (lib) due to 3 previous errors",
        ]);
        assert_eq!(Recorded::failure_codes(&lines), ["E0308", "E0502"]);
    }

    #[test]
    fn failure_codes__none_in_a_manifest_error() {
        let lines = Fx::v(&[
            "error: failed to parse manifest at `/w/Cargo.toml`",
            "Caused by:",
            "  missing field `name`",
        ]);
        assert_eq!(Recorded::failure_codes(&lines), Vec::<String>::new());
    }

    #[test]
    fn failure_lints__reads_a_lint_denied_on_the_command_line() {
        // Clippy's own words, from `cargo clippy -- -D warnings`.
        let lines = Fx::v(&[
            "error: item in documentation is missing backticks",
            "   --> bower-core/src/backmatter.rs:137:31",
            "    |",
            "    = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.99.0/index.html#doc_markdown",
            "    = note: `-D clippy::doc-markdown` implied by `-D warnings`",
            "error: this function has too many lines (105/100)",
            "    = note: `-D clippy::too-many-lines` implied by `-D warnings`",
            "error: could not compile `bower-core` (lib) due to 2 previous errors",
        ]);
        assert_eq!(
            Recorded::failure_lints(&lines),
            ["clippy::doc_markdown", "clippy::too_many_lines"]
        );
    }

    #[test]
    fn failure_lints__reads_deny_and_forbid_attributes_and_rustc_lints() {
        let lines = Fx::v(&[
            "error: unused variable: `x`",
            "  = note: `#[deny(unused_variables)]` on by default",
            "error: used `unwrap()` on an `Option` value",
            "  = note: `#[forbid(clippy::unwrap_used)]` implied by `#[forbid(clippy::restriction)]`",
            "error: item in documentation is missing backticks",
            "  = note: `#[deny(clippy::doc_markdown)]` implied by `#[deny(clippy::pedantic)]`",
            "  = note: `#[deny(clippy::doc_markdown)]` implied by `#[deny(clippy::pedantic)]`",
        ]);
        assert_eq!(
            Recorded::failure_lints(&lines),
            [
                "unused_variables",
                "clippy::unwrap_used",
                "clippy::doc_markdown"
            ]
        );
    }

    #[test]
    fn failure_lints__a_warning_did_not_fail_anything() {
        let lines = Fx::v(&[
            "warning: unused variable: `x`",
            "  = note: `#[warn(unused_variables)]` on by default",
            "warning: 1 warning emitted",
        ]);
        assert_eq!(Recorded::failure_lints(&lines), Vec::<String>::new());
    }

    #[test]
    fn failing_tests__reads_libtest_failed_lines() {
        let lines = Fx::v(&[
            "running 3 tests",
            "test tests::fine ... ok",
            "test tests::greet_ignores_stray_whitespace ... FAILED",
            "test tests::other ... FAILED",
            "failures:",
            "    tests::greet_ignores_stray_whitespace",
            "test result: FAILED. 1 passed; 2 failed; 0 ignored",
        ]);
        assert_eq!(
            Recorded::failing_tests(&lines),
            ["tests::greet_ignores_stray_whitespace", "tests::other"]
        );
    }

    #[test]
    fn failing_tests__reads_a_panic_headline_with_a_backtrace() {
        // What an elided recording keeps: the panic, not the summary.
        let lines = Fx::v(&[
            "[...]",
            "thread 'tests::greet_ignores_stray_whitespace' panicked at src/lib.rs:20:9:",
            "assertion `left == right` failed",
            "stack backtrace:",
            "   0: rust_begin_unwind",
            "test tests::greet_ignores_stray_whitespace ... FAILED",
            "thread 'main' panicked at src/main.rs:1:1:",
        ]);
        assert_eq!(
            Recorded::failing_tests(&lines),
            ["tests::greet_ignores_stray_whitespace"]
        );
    }

    #[test]
    fn headline__is_the_first_error_line() {
        let lines = Fx::v(&[
            "   Compiling x v0.1.0",
            "warning: unused variable",
            "error[E0308]: mismatched types",
            "error: could not compile `x`",
        ]);
        assert_eq!(
            Recorded::headline(&lines).as_deref(),
            Some("error[E0308]: mismatched types")
        );
        assert_eq!(Recorded::headline(&Fx::v(&["all fine"])), None);
    }

    struct Fx;

    impl Fx {
        fn v(lines: &[&str]) -> Vec<String> {
            lines.iter().map(ToString::to_string).collect()
        }

        fn norm(raw: &str) -> Vec<String> {
            Recorded::normalize(raw, &Scrub::default())
        }
    }

    #[test]
    fn tidy__trims_line_ends_and_outer_blanks() {
        assert_eq!(
            Recorded::tidy(&Fx::v(&["", "  ", "a  ", "", "b\t", ""])),
            Fx::v(&["a", "", "b"])
        );
        assert!(
            Recorded::tidy(&Fx::v(&["", " "])).is_empty(),
            "{:?}",
            Recorded::tidy(&Fx::v(&["", " "]))
        );
    }

    #[test]
    fn normalize__is_empty_for_silence() {
        assert!(Fx::norm("").is_empty(), "{:?}", Fx::norm(""));
        assert!(Fx::norm("\n\n").is_empty(), "{:?}", Fx::norm("\n\n"));
    }

    #[test]
    fn normalize__folds_crlf() {
        // A Windows runner must record what a Mac records.
        assert_eq!(Fx::norm("a\r\nb\r\n"), Fx::v(&["a", "b"]));
    }

    #[test]
    fn normalize__strips_ansi() {
        // CARGO_TERM_COLOR=always in someone's shell. The second line is an
        // OSC 8 hyperlink, which cargo emits on terminals that support one.
        let raw = "\x1b[1m\x1b[91merror\x1b[0m: x\n\x1b]8;;http://x.invalid\x07link\x1b]8;;\x07\n";
        assert_eq!(Fx::norm(raw), Fx::v(&["error: x", "link"]));
    }

    #[test]
    fn normalize__scrubs_the_tree_prefix() {
        // Given in the wrong order on purpose: longest first is the
        // function's job, not the caller's.
        let scrub = Scrub(vec![
            ("/w/tree".to_string(), ".".to_string()),
            ("/w/tree/".to_string(), String::new()),
        ]);
        assert_eq!(
            Recorded::normalize("at `/w/tree/Cargo.toml` in /w/tree", &scrub),
            Fx::v(&["at `Cargo.toml` in ."])
        );
    }

    #[test]
    fn normalize__never_scrubs_an_empty_prefix() {
        // `str::replace("", …)` inserts between every character.
        let scrub = Scrub(vec![(String::new(), "X".to_string())]);
        assert_eq!(Recorded::normalize("abc", &scrub), Fx::v(&["abc"]));
    }

    #[test]
    fn normalize__drops_cargo_status_lines() {
        let raw = concat!(
            "   Compiling a v0.1.0 (/x)\n",
            "    Checking a v0.1.0 (/x)\n",
            "    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.31s\n",
            "     Running unittests src/lib.rs (/x/deps/a-08506271f5924bd7)\n",
            "   Doc-tests a\n",
            "    Blocking waiting for file lock on build directory\n",
            "error: real\n",
        );
        assert_eq!(Fx::norm(raw), Fx::v(&["error: real"]));
    }

    #[test]
    fn normalize__keeps_a_verb_that_is_not_right_aligned() {
        // Only cargo indents its status verbs. A program's own line that
        // starts with `Running` is the program's.
        assert_eq!(
            Fx::norm("Running the numbers\n"),
            Fx::v(&["Running the numbers"])
        );
    }

    #[test]
    fn normalize__keeps_a_programs_indented_verb() {
        // Indented is not enough: cargo right-aligns its verbs in a column
        // twelve wide. A program's own indented `Running` line is the
        // program's, and a run output must quote it.
        let raw = "Totals:\n  Running total: 47\n  Adding 5 cards\n";
        assert_eq!(
            Fx::norm(raw),
            Fx::v(&["Totals:", "  Running total: 47", "  Adding 5 cards"])
        );
    }

    #[test]
    fn normalize__keeps_cargo_summary_lines() {
        // A reader sees these, and they do not vary between runs.
        let raw = concat!(
            "error[E0308]: mismatched types\n",
            "error: could not compile `a` (lib) due to 1 previous error\n",
            "warning: `a` (lib) generated 1 warning\n",
            "error: test failed, to rerun pass `--lib`\n",
        );
        assert_eq!(Fx::norm(raw).len(), 4);
    }

    #[test]
    fn normalize__removes_the_panicking_thread_id() {
        assert_eq!(
            Fx::norm("thread 'tests::a' (691424) panicked at src/lib.rs:31:9:"),
            Fx::v(&["thread 'tests::a' panicked at src/lib.rs:31:9:"])
        );
        // A thread with no ID (before Rust 1.91) is left alone.
        assert_eq!(
            Fx::norm("thread 'main' panicked at src/main.rs:1:1:"),
            Fx::v(&["thread 'main' panicked at src/main.rs:1:1:"])
        );
    }

    #[test]
    fn normalize__strips_test_timings() {
        assert_eq!(
            Fx::norm(
                "test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s"
            ),
            Fx::v(&["test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out"])
        );
    }

    #[test]
    fn normalize__sorts_parallel_test_lines() {
        // libtest reports tests as they finish. `verify` runs a recorded step
        // on one thread; this rule serves output recorded anywhere else.
        let raw =
            "running 3 tests\ntest c ... ok\ntest a ... FAILED\ntest b ... ok\n\ntest result: x\n";
        assert_eq!(
            Fx::norm(raw),
            Fx::v(&[
                "running 3 tests",
                "test a ... FAILED",
                "test b ... ok",
                "test c ... ok",
                "",
                "test result: x"
            ])
        );
    }

    #[test]
    fn normalize__trims_line_ends_and_outer_blanks() {
        // A snapshot must survive an editor.
        assert_eq!(Fx::norm("\n\nerror: x   \n\n"), Fx::v(&["error: x"]));
    }

    #[test]
    fn drift__none_when_equal() {
        assert_eq!(
            Recorded::drift(&Fx::v(&["a", "b"]), &Fx::v(&["a", "b"])),
            None
        );
    }

    #[test]
    fn drift__names_the_first_differing_line() {
        assert_eq!(
            Recorded::drift(&Fx::v(&["a", "b", "c"]), &Fx::v(&["a", "x", "c"])),
            Some(Drift {
                line: 2,
                recorded: Some("b".into()),
                live: Some("x".into())
            })
        );
    }

    #[test]
    fn drift__a_shorter_live_output_is_drift() {
        assert_eq!(
            Recorded::drift(&Fx::v(&["a", "b"]), &Fx::v(&["a"])),
            Some(Drift {
                line: 2,
                recorded: Some("b".into()),
                live: None
            })
        );
    }

    #[test]
    fn drift__a_longer_live_output_is_drift() {
        // A new note at the end is a rewording too. Only `[...]` excuses it.
        assert_eq!(
            Recorded::drift(&Fx::v(&["a"]), &Fx::v(&["a", "b"])),
            Some(Drift {
                line: 2,
                recorded: None,
                live: Some("b".into())
            })
        );
    }

    #[test]
    fn drift__elision_matches_a_middle_piece() {
        let live = Fx::v(&[
            "w1",
            "w2",
            "thread panicked",
            "left: 1",
            "right: 2",
            "summary",
        ]);
        let recorded = Fx::v(&[ELISION, "thread panicked", "left: 1", "right: 2", ELISION]);
        assert_eq!(Recorded::drift(&recorded, &live), None);
    }

    #[test]
    fn drift__elision_at_neither_end_anchors_both() {
        let live = Fx::v(&["head", "middle", "tail"]);
        assert_eq!(
            Recorded::drift(&Fx::v(&["head", ELISION, "tail"]), &live),
            None
        );
        assert_eq!(Recorded::drift(&Fx::v(&["head", ELISION]), &live), None);
        assert_eq!(Recorded::drift(&Fx::v(&[ELISION, "tail"]), &live), None);
        // Anchored: `middle` is neither the first line nor the last.
        assert_eq!(
            Recorded::drift(&Fx::v(&["middle", ELISION]), &live),
            Some(Drift {
                line: 1,
                recorded: Some("middle".into()),
                live: Some("head".into())
            })
        );
        assert_eq!(
            Recorded::drift(&Fx::v(&[ELISION, "middle"]), &live),
            Some(Drift {
                line: 2,
                recorded: Some("middle".into()),
                live: Some("tail".into())
            })
        );
    }

    #[test]
    fn drift__elided_pieces_must_keep_their_order() {
        let live = Fx::v(&["a", "b", "c"]);
        assert_eq!(
            Recorded::drift(&Fx::v(&[ELISION, "a", ELISION, "c", ELISION]), &live),
            None
        );
        assert_eq!(
            Recorded::drift(&Fx::v(&[ELISION, "c", ELISION, "a", ELISION]), &live),
            Some(Drift {
                line: 4,
                recorded: Some("a".into()),
                live: None
            })
        );
    }

    #[test]
    fn drift__an_elided_piece_that_is_gone_names_its_first_line() {
        assert_eq!(
            Recorded::drift(&Fx::v(&[ELISION, "z", "y", ELISION]), &Fx::v(&["a", "b"])),
            Some(Drift {
                line: 2,
                recorded: Some("z".into()),
                live: None
            })
        );
    }

    #[test]
    fn drift__an_elision_may_stand_for_no_lines() {
        assert_eq!(
            Recorded::drift(&Fx::v(&["a", ELISION, "b"]), &Fx::v(&["a", "b"])),
            None
        );
        assert_eq!(Recorded::drift(&Fx::v(&[ELISION]), &Fx::v(&["x"])), None);
    }

    #[test]
    fn drift__anchored_ends_may_not_overlap() {
        // `a [...] a` against the single line `a`: both ends cannot claim it.
        assert_eq!(
            Recorded::drift(&Fx::v(&["a", ELISION, "a"]), &Fx::v(&["a"])),
            Some(Drift {
                line: 3,
                recorded: Some("a".into()),
                live: None
            })
        );
    }

    #[test]
    fn error_codes__in_order_once_each() {
        let lines = Fx::v(&[
            "error[E0308]: mismatched types",
            "  = note: see E0004",
            "error[E0004]: non-exhaustive patterns",
            "error[E0308]: again",
            "warning: unused variable",
            "For more information about this error, try `rustc --explain E0308`.",
        ]);
        assert_eq!(Recorded::error_codes(&lines), vec!["E0308", "E0004"]);
    }

    #[test]
    fn error_codes__only_headline_codes_count() {
        let lines = Fx::v(&[
            "error[E12]: short",
            "error[X0001]: not rustc",
            "error: plain",
            "error[E0004",
        ]);
        assert!(
            Recorded::error_codes(&lines).is_empty(),
            "{:?}",
            Recorded::error_codes(&lines)
        );
    }

    const CH: &str = "# T\n\n<!-- bower repo=\"r\" output=\"check\" -->\n\n```text\nold one\nold two\n```\n\nAfter.\n";

    #[test]
    fn rewrite__replaces_only_the_fence_body() {
        assert_eq!(
            Recorded::rewrite(CH, 3, &Fx::v(&["new"])),
            "# T\n\n<!-- bower repo=\"r\" output=\"check\" -->\n\n```text\nnew\n```\n\nAfter.\n"
        );
    }

    #[test]
    fn rewrite__fills_an_empty_fence() {
        let empty = "<!-- bower repo=\"r\" output=\"check\" -->\n```text\n```\n";
        assert_eq!(
            Recorded::rewrite(empty, 1, &Fx::v(&["a", "b"])),
            "<!-- bower repo=\"r\" output=\"check\" -->\n```text\na\nb\n```\n"
        );
    }

    #[test]
    fn rewrite__empties_a_fence() {
        assert_eq!(
            Recorded::rewrite(CH, 3, &[]),
            "# T\n\n<!-- bower repo=\"r\" output=\"check\" -->\n\n```text\n```\n\nAfter.\n"
        );
    }

    #[test]
    fn rewrite__widens_the_fence_when_output_holds_backticks() {
        let out = Recorded::rewrite(CH, 3, &Fx::v(&["```rust", "x", "```"]));
        assert!(out.contains("\n````text\n```rust\nx\n```\n````\n"), "{out}");
    }

    #[test]
    fn rewrite__keeps_crlf_line_endings() {
        let crlf =
            "<!-- bower repo=\"r\" output=\"check\" -->\r\n```text\r\nold\r\n```\r\nAfter.\r\n";
        assert_eq!(
            Recorded::rewrite(crlf, 1, &Fx::v(&["new"])),
            "<!-- bower repo=\"r\" output=\"check\" -->\r\n```text\r\nnew\r\n```\r\nAfter.\r\n"
        );
    }

    #[test]
    fn rewrite__keeps_a_missing_final_newline() {
        let bare = "<!-- bower repo=\"r\" output=\"check\" -->\n```text\nold\n```";
        assert_eq!(
            Recorded::rewrite(bare, 1, &Fx::v(&["new"])),
            "<!-- bower repo=\"r\" output=\"check\" -->\n```text\nnew\n```"
        );
    }

    #[test]
    fn rewrite__without_a_fence_changes_nothing() {
        let text = "<!-- bower repo=\"r\" output=\"check\" -->\nprose\n";
        assert_eq!(Recorded::rewrite(text, 1, &Fx::v(&["x"])), text);
        assert_eq!(Recorded::rewrite(text, 0, &Fx::v(&["x"])), text);
    }
}
