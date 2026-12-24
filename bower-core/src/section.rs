//! Sections: a chapter's headings, by the ids mdBook gives them (EPIC-26).
//!
//! A reader's URL is `ch01.html#running-it`, so a recording is bound to that
//! same string. The kernel cannot ask mdBook, so [`Section::id`] is computed
//! here by mdBook's rule and pinned against a real build in the ignored
//! preprocessor lane (Decision 5).
//!
//! Only ATX headings (`## Title`) are sections, as everywhere in the kernel.
//! One inside a fence or an HTML comment is content, not a section.

use std::collections::HashSet;

use crate::block::Fence;
use crate::digest::Digest;
use crate::directive::Directive;
use crate::source::{Chapter, Location};

/// A heading and everything under it, down to the next heading of any level.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Section {
    /// The anchor mdBook gives the heading: `#id` on the page.
    pub id: String,
    /// The heading as a reader sees it: no markup, no `{#id}`.
    pub title: String,
    /// 1 to 6.
    pub level: usize,
    /// The heading's own line.
    pub loc: Location,
    /// The source, from the heading line to the line before the next heading.
    pub text: String,
}

impl Section {
    /// What a listener could hear: the section's source with its directive
    /// lines, blank lines and trailing spaces left out (Decision 6). Code
    /// stays in, because a narrator may describe it. A directive *shown* in a
    /// fence is content.
    #[must_use]
    pub fn spoken(&self) -> String {
        Self::spoken_in(&self.text)
    }

    /// The digest of [`Section::spoken`]: what `bower media --record` stamps.
    #[must_use]
    pub fn digest(&self) -> String {
        Digest::of(&self.spoken())
    }

    pub(crate) fn spoken_in(text: &str) -> String {
        let lines: Vec<&str> = text.lines().collect();
        let content = Self::content_lines(&lines);
        let mut out = String::with_capacity(text.len());
        for (line, content) in lines.iter().zip(content) {
            if line.trim().is_empty() || (!content && Directive::is_directive_line(line)) {
                continue;
            }
            out.push_str(line.trim_end());
            out.push('\n');
        }
        out
    }

    /// For each line, whether it is inside a fence or a multi-line HTML
    /// comment, where neither a heading nor a directive is one.
    fn content_lines(lines: &[&str]) -> Vec<bool> {
        let mut out = vec![false; lines.len()];
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            let end = if let Some(width) = Fence::width(line) {
                Fence::skip(lines, i, width)
            } else if let Some(width) = Self::tildes(line) {
                Self::past(lines, i + 1, |l| {
                    Self::tildes(l).is_some_and(|w| w >= width)
                        && l.trim().trim_matches('~').is_empty()
                })
            } else if line.trim_start().starts_with("<!--") && !line.contains("-->") {
                Self::past(lines, i + 1, |l| l.contains("-->"))
            } else {
                i += 1;
                continue;
            };
            out[i..end].fill(true);
            i = end;
        }
        out
    }

    /// The index just past the first line from `from` that `closes`.
    fn past(lines: &[&str], from: usize, closes: impl Fn(&str) -> bool) -> usize {
        (from..lines.len())
            .find(|&k| closes(lines[k]))
            .map_or(lines.len(), |k| k + 1)
    }

    /// The width of a `~~~` fence line, if it is one.
    fn tildes(line: &str) -> Option<usize> {
        let count = line.trim_start().chars().take_while(|&c| c == '~').count();
        (count >= 3).then_some(count)
    }

    /// An ATX heading's level and content: up to three spaces, one to six
    /// `#`, then a space, a tab, or the end of the line. A closing run of `#`
    /// is dropped, as `CommonMark` drops it.
    fn atx(line: &str) -> Option<(usize, &str)> {
        let t = line.trim_start_matches(' ');
        if line.len() - t.len() > 3 {
            return None;
        }
        let level = t.chars().take_while(|&c| c == '#').count();
        let rest = &t[level..];
        if !(1..=6).contains(&level) || !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
            return None;
        }
        let content = rest.trim();
        let open = content.trim_end_matches('#');
        Some((
            level,
            if open.is_empty() || open.ends_with([' ', '\t']) {
                open.trim_end()
            } else {
                content
            },
        ))
    }

    /// A heading's content without its trailing `{#id .class}`, and the id
    /// that pins, if it names one.
    fn attributes(content: &str) -> (&str, Option<String>) {
        let Some((before, attrs)) = content
            .strip_suffix('}')
            .and_then(|c| c.rsplit_once('{'))
            .filter(|(before, _)| !before.ends_with('\\'))
        else {
            return (content, None);
        };
        let id = attrs
            .split_whitespace()
            .filter_map(|a| a.strip_prefix('#'))
            .rfind(|a| !a.is_empty())
            .map(str::to_string);
        (before.trim_end(), id)
    }

    /// mdBook's id for a heading of this text: lowercase, letters, digits,
    /// `_` and `-` kept, each space a `-`, everything else dropped.
    fn slug(title: &str) -> String {
        title
            .trim()
            .to_lowercase()
            .chars()
            .filter_map(|c| {
                if c.is_alphanumeric() || c == '_' || c == '-' {
                    Some(c)
                } else {
                    c.is_whitespace().then_some('-')
                }
            })
            .collect()
    }

    /// `id`, or the first of `id-1`, `id-2`, … not used yet.
    fn unique(id: &str, used: &mut HashSet<String>) -> String {
        let mut candidate = id.to_string();
        let mut n = 1_usize;
        while !used.insert(candidate.clone()) {
            candidate = format!("{id}-{n}");
            n += 1;
        }
        candidate
    }
}

impl Chapter {
    /// Every heading in the chapter with the text under it, in order. Text
    /// before the first heading belongs to no section.
    #[must_use]
    pub fn sections(&self) -> Vec<Section> {
        let lines: Vec<&str> = self.text.lines().collect();
        let content = Section::content_lines(&lines);
        let heads: Vec<(usize, usize, &str)> = lines
            .iter()
            .enumerate()
            .filter(|(i, _)| !content[*i])
            .filter_map(|(i, line)| Section::atx(line).map(|(level, text)| (i, level, text)))
            .collect();
        let mut used = HashSet::new();
        heads
            .iter()
            .enumerate()
            .map(|(k, &(at, level, heading))| {
                let (heading, pinned) = Section::attributes(heading);
                let title = Inline::plain(heading).trim().to_string();
                let end = heads.get(k + 1).map_or(lines.len(), |next| next.0);
                let mut text = lines[at..end].join("\n");
                text.push('\n');
                Section {
                    // A pinned id is not numbered, and numbers nothing.
                    id: pinned
                        .unwrap_or_else(|| Section::unique(&Section::slug(&title), &mut used)),
                    title,
                    level,
                    loc: Location::new(&self.path, at + 1),
                    text,
                }
            })
            .collect()
    }

    /// The section that 1-based `line` sits in; `None` above the first
    /// heading.
    #[must_use]
    pub fn section_at(&self, line: usize) -> Option<Section> {
        self.sections().into_iter().rfind(|s| s.loc.line <= line)
    }
}

/// A heading's inline markdown, reduced to the text a reader sees. Enough of
/// `CommonMark` for a heading, not a parser: a reference link is taken as one
/// without looking for its definition, and an entity outside
/// [`Inline::ENTITIES`] is left as written.
struct Inline {
    chars: Vec<char>,
    /// The text so far; `true` marks a character no delimiter rule may touch.
    out: Vec<(char, bool)>,
}

impl Inline {
    const ENTITIES: [(&'static str, char); 6] = [
        ("amp", '&'),
        ("lt", '<'),
        ("gt", '>'),
        ("quot", '"'),
        ("apos", '\''),
        ("nbsp", '\u{a0}'),
    ];

    fn plain(text: &str) -> String {
        Self::settle(&Self::scan(text.chars().collect()))
    }

    fn scan(chars: Vec<char>) -> Vec<(char, bool)> {
        let mut s = Self {
            out: Vec::with_capacity(chars.len()),
            chars,
        };
        let mut i = 0;
        while i < s.chars.len() {
            let next = match s.chars[i] {
                '\\' => s.escape(i),
                '`' => Some(s.code(i)),
                '<' => s.tag(i),
                '&' => s.entity(i),
                '!' => s.link(i + 1, false),
                '[' => s.link(i, true),
                _ => None,
            };
            i = next.unwrap_or_else(|| {
                s.out.push((s.chars[i], false));
                i + 1
            });
        }
        s.out
    }

    fn escape(&mut self, i: usize) -> Option<usize> {
        let c = *self.chars.get(i + 1)?;
        c.is_ascii_punctuation().then(|| {
            self.out.push((c, true));
            i + 2
        })
    }

    /// A code span: its content, exactly as written.
    fn code(&mut self, i: usize) -> usize {
        let run = |at: usize| self.chars[at..].iter().take_while(|&&c| c == '`').count();
        let width = run(i);
        let mut close = i + width;
        while close < self.chars.len() {
            let w = run(close);
            if w == width {
                let content = self.chars[i + width..close].iter().map(|&c| (c, true));
                self.out.extend(content);
                return close + width;
            }
            close += w.max(1);
        }
        // Unmatched: the whole run is text, not a shorter opener.
        self.out.extend(std::iter::repeat_n(('`', true), width));
        i + width
    }

    /// An autolink's address, or nothing for an HTML tag.
    fn tag(&mut self, i: usize) -> Option<usize> {
        let end = self.find(i, '>')?;
        let inner = &self.chars[i + 1..end];
        let first = inner.first()?;
        let spaced = inner.iter().any(|c| c.is_whitespace());
        if !spaced && (inner.contains(&':') || inner.contains(&'@')) {
            self.out.extend(inner.iter().map(|&c| (c, true)));
        } else if !(first.is_ascii_alphabetic() || matches!(first, '/' | '!' | '?')) {
            return None;
        }
        Some(end + 1)
    }

    fn entity(&mut self, i: usize) -> Option<usize> {
        let end = self.find(i, ';')?;
        let name: String = self.chars[i + 1..end].iter().collect();
        let c = if let Some(number) = name.strip_prefix('#') {
            let code = match number.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16),
                None => number.parse(),
            };
            char::from_u32(code.ok()?)?
        } else {
            Self::ENTITIES.iter().find(|(n, _)| *n == name)?.1
        };
        self.out.push((c, true));
        Some(end + 1)
    }

    /// A link's text, or nothing for an image: its alt is no text. `i` is
    /// at the `[`.
    fn link(&mut self, i: usize, text: bool) -> Option<usize> {
        let close = self.balanced(i, '[', ']')?;
        let end = match self.chars.get(close + 1)? {
            '(' => self.balanced(close + 1, '(', ')')?,
            '[' => self.balanced(close + 1, '[', ']')?,
            _ => return None,
        };
        if text {
            let inner = Self::scan(self.chars[i + 1..close].to_vec());
            self.out.extend(inner);
        }
        Some(end + 1)
    }

    fn find(&self, from: usize, c: char) -> Option<usize> {
        (from + 1..self.chars.len()).find(|&k| self.chars[k] == c)
    }

    /// The index closing the bracket at `from`; `None` if `from` is not one,
    /// or it never closes.
    fn balanced(&self, from: usize, open: char, close: char) -> Option<usize> {
        if self.chars.get(from) != Some(&open) {
            return None;
        }
        let mut depth = 0_usize;
        let mut k = from;
        while k < self.chars.len() {
            match self.chars[k] {
                '\\' => k += 1,
                c if c == open => depth += 1,
                c if c == close => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(k);
                    }
                }
                _ => {}
            }
            k += 1;
        }
        None
    }

    /// Drop matched emphasis runs, and make each run of hyphens the dash
    /// mdBook's smart punctuation makes it.
    fn settle(text: &[(char, bool)]) -> String {
        let mut drop = vec![false; text.len()];
        let mut open: Vec<(char, usize, usize)> = Vec::new();
        let mut out = String::with_capacity(text.len());
        let mut dashes = Vec::new();
        let mut i = 0;
        while i < text.len() {
            let (c, literal) = text[i];
            let run = text[i..].iter().take_while(|&&t| t == (c, false)).count();
            if literal || !matches!(c, '*' | '_' | '~' | '-') {
                i += 1;
                continue;
            }
            if c == '-' {
                if run > 1 {
                    dashes.push(i);
                    drop[i + 1..i + run].fill(true);
                }
                i += run;
                continue;
            }
            let before = i.checked_sub(1).map_or(' ', |k| text[k].0);
            let after = text.get(i + run).map_or(' ', |t| t.0);
            // An `_` inside a word is part of the word.
            let inside = c == '_' && before.is_alphanumeric() && after.is_alphanumeric();
            let opener = open.iter().rposition(|&(oc, _, n)| oc == c && n == run);
            if let Some(at) = opener.filter(|_| !inside && !before.is_whitespace()) {
                let (_, start, _) = open[at];
                drop[start..start + run].fill(true);
                drop[i..i + run].fill(true);
                open.truncate(at);
            } else if !inside && !after.is_whitespace() {
                open.push((c, i, run));
            }
            i += run;
        }
        for (i, &(c, _)) in text.iter().enumerate() {
            if !drop[i] {
                out.push(if dashes.contains(&i) { '–' } else { c });
            }
        }
        out
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod section_tests {
    use super::*;

    struct Fx;

    impl Fx {
        fn sections(text: &str) -> Vec<Section> {
            Chapter::new("src/ch.md", text).sections()
        }

        fn ids(text: &str) -> Vec<String> {
            Self::sections(text).into_iter().map(|s| s.id).collect()
        }

        fn digest(text: &str) -> String {
            Self::sections(text)[0].digest()
        }
    }

    #[test]
    fn sections__headings_in_a_fence_are_not_sections() {
        let text = concat!(
            "# One\n\n```sh\n# a comment\n```\n\n",
            "~~~\n# tilde\n~~~\n\n",
            "<!--\n# commented out\n-->\n\n",
            "    # indented code\n\n#NoSpace\n\n## Two\n",
        );
        assert_eq!(Fx::ids(text), ["one", "two"]);
    }

    #[test]
    fn sections__a_comment_opener_quoted_in_prose_hides_nothing() {
        assert_eq!(
            Fx::ids("# One\n\nA comment opens with `<!--` there.\n\n## Two\n"),
            ["one", "two"]
        );
    }

    #[test]
    fn sections__duplicate_titles_get_numbered_ids() {
        assert_eq!(
            Fx::ids("# Setup\n## Setup\n## Setup\n## Setup-1\n"),
            ["setup", "setup-1", "setup-2", "setup-1-1"]
        );
    }

    #[test]
    fn sections__text_ends_at_the_next_heading_of_any_level() {
        let got = Fx::sections("lead\n\n# One\n\nbody\n\n### Deep\n\nmore\n");
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].text, "# One\n\nbody\n\n");
        assert_eq!(got[0].loc, Location::new("src/ch.md", 3));
        assert_eq!((got[1].level, got[1].loc.line), (3, 7));
        assert_eq!(got[1].text, "### Deep\n\nmore\n");
    }

    #[test]
    fn sections__a_heading_attribute_pins_the_id() {
        // As mdBook: a pinned id is used as written, and does not take part
        // in the numbering.
        let got = Fx::sections("# Pinned {#my-pin}\n## my-pin\n## Classy {.big}\n");
        let ids: Vec<&str> = got.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["my-pin", "my-pin", "classy"]);
        assert_eq!(got[0].title, "Pinned");
    }

    /// Each heading with the id mdBook 0.5.4 gave it, measured.
    #[test]
    fn sections__ids_are_mdbooks() {
        for (heading, id) in [
            ("## Hi Jeffercodians!", "hi-jeffercodians"),
            ("## `op=\"none\"` & friends <T>", "opnone--friends"),
            (
                "## Über_Straße 2.0 — it's *emph* and **bold**",
                "über_straße-20--its-emph-and-bold",
            ),
            ("## A [link](http://x.y/z) here ##", "a-link-here"),
            ("  ### two spaces", "two-spaces"),
            ("## !!!", ""),
            ("## A  double  space", "a--double--space"),
            // Smart punctuation makes `--` a dash, and a dash is dropped.
            ("## a -- b's \"quote\"...", "a--bs-quote"),
            ("## `--passes`: add more passes", "--passes-add-more-passes"),
            (
                "## snake_case_name and a\\*b &amp; c",
                "snake_case_name-and-ab--c",
            ),
            ("## _emphasised_ word", "emphasised-word"),
            ("## ![img alt](x.png) pic", "pic"),
            ("## Trailing # hash#", "trailing--hash"),
            ("##\tTab heading", "tab-heading"),
        ] {
            assert_eq!(Fx::ids(heading), [id], "{heading}");
        }
    }

    #[test]
    fn sections__the_title_is_plain_text() {
        assert_eq!(
            Fx::sections("## The `op=\"none\"` *step* & [more](x.md)\n")[0].title,
            "The op=\"none\" step & more"
        );
    }

    #[test]
    fn spoken__a_directive_edit_is_not_a_spoken_change() {
        let before =
            "# One\n\nSay this.\n\n<!-- bower repo=\"r\" file=\"a.rs\" -->\n\n```rust\nx\n```\n";
        let renamed = before.replace("file=\"a.rs\"", "file=\"b.rs\" msg=\"m\"");
        let trailing = before.replace("Say this.", "Say this.  ");
        let dropped = before.replace("<!-- bower repo=\"r\" file=\"a.rs\" -->\n\n", "");
        for edited in [renamed, trailing, dropped] {
            assert_ne!(edited, before);
            assert_eq!(Fx::digest(&edited), Fx::digest(before), "{edited}");
        }
    }

    #[test]
    fn spoken__a_code_edit_is_a_spoken_change() {
        let before = "# One\n\n```rust\nlet x = 1;\n```\n";
        assert_ne!(Fx::digest(&before.replace('1', "2")), Fx::digest(before));
    }

    #[test]
    fn spoken__a_directive_shown_in_a_fence_is_content() {
        let before = "# One\n\n```markdown\n<!-- bower home=\"cover\" -->\n```\n";
        assert_ne!(
            Fx::digest(&before.replace("cover", "media")),
            Fx::digest(before)
        );
    }

    #[test]
    fn section_at__is_the_nearest_heading_above() {
        let chapter = Chapter::new("src/ch.md", "lead\n# One\nbody\n## Two\n");
        assert!(chapter.section_at(1).is_none());
        assert_eq!(chapter.section_at(3).unwrap().id, "one");
        assert_eq!(chapter.section_at(4).unwrap().id, "two");
    }
}
