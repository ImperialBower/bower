//! Section media (EPIC-26): the author's recordings, bound to the book.
//!
//! A media sheet, `media/ch01.media`, says where each recording of
//! `src/ch01.md` is and where in the file it starts. [`MediaSheet`] reads and
//! rewrites one; [`MediaPlan::resolve`] binds its marks to the chapter's
//! sections and steps. That is a fold of its own: `BookPlan` never sees a
//! sheet, so a chapter read aloud moves no lock line, tag or SHA (Decision 4).
//!
//! The format is `.bower/steps`'s ([`crate::follow`]): a `format 1` header,
//! `#` comments, one record per line, `key=value` fields, quoted strings.
//! Nothing here opens a recording. A file is a name.

use std::fmt::{self, Write as _};

use crate::digest::Digest;
use crate::follow::Manifest;
use crate::plan::BookPlan;
use crate::section::Section;
use crate::source::{BookSource, Chapter, Location};
use crate::{BowerError, Errors};

/// The only sheet version this kernel reads and writes.
pub const SHEET_FORMAT: u32 = 1;

/// What a recording is.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum MediaKind {
    Audio,
    Video,
}

impl fmt::Display for MediaKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Audio => "audio",
            Self::Video => "video",
        })
    }
}

/// What a mark points at.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Anchor {
    /// A section, by its id.
    Section(String),
    /// A step, by its id: `step:cargo-init` in the sheet.
    Step(String),
}

impl Anchor {
    /// The anchor's `#fragment` on the page, without the `#`.
    #[must_use]
    pub fn fragment(&self) -> String {
        match self {
            Self::Section(id) => id.clone(),
            Self::Step(id) => format!("step-{id}"),
        }
    }
}

impl fmt::Display for Anchor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Section(id) => f.write_str(id),
            Self::Step(id) => write!(f, "step:{id}"),
        }
    }
}

/// A position in a recording, in milliseconds.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct MediaTime(pub u64);

/// One line of a sheet: this anchor's recording is in this file, from here.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Mark {
    pub kind: MediaKind,
    pub anchor: Anchor,
    /// Under `media/files/`, `/`-separated.
    pub file: String,
    pub at: MediaTime,
    /// The digest of the text it was recorded from. `None` until the author
    /// signs it with `bower media --record` (Decision 7).
    pub text: Option<String>,
    /// A video's still, under `media/files/`.
    pub poster: Option<String>,
    /// A video's `WebVTT` captions, under `media/files/`.
    pub captions: Option<String>,
}

/// A line of a sheet, kept as the author wrote it.
#[derive(Clone, Debug, Eq, PartialEq)]
struct SheetLine {
    raw: String,
    /// `None` for a comment, a blank line, or the `format` header.
    mark: Option<Mark>,
}

/// One chapter's sheet. Rewriting it changes only stamps: comments, blank
/// lines and the author's column spacing are kept.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MediaSheet {
    lines: Vec<SheetLine>,
}

/// Where a section, or a mark, stands against its recording.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Narration {
    /// No recording. Not an error: a book is narrated a chapter at a time.
    Unnarrated,
    /// Recorded, and the text is what was recorded.
    Narrated,
    /// Recorded, but nobody has said from which text.
    Unstamped,
    /// Recorded, and the text has changed since.
    Stale,
}

/// A mark, bound to its place in the book.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundMark {
    pub mark: Mark,
    /// The mark's line in its sheet.
    pub loc: Location,
    /// The heading, or the step's directive, in the chapter.
    pub target: Location,
    /// What a listener is told is playing.
    pub title: String,
    /// Where the recording stops: the next mark in the same file, anywhere
    /// in the book. `None` is the file's end.
    pub until: Option<MediaTime>,
    /// The digest of the text as it is now.
    pub current: String,
}

/// A section and how it stands.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SectionMedia {
    pub section: Section,
    pub narration: Narration,
}

/// A chapter that has a sheet.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChapterMedia {
    pub chapter: String,
    /// The sheet's path: `media/ch01.media`.
    pub sheet: String,
    /// Every section of the chapter, narrated or not.
    pub sections: Vec<SectionMedia>,
    /// The sheet's marks, in its order.
    pub marks: Vec<BoundMark>,
}

/// Every sheet in the book, bound, in chapter order.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MediaPlan {
    pub chapters: Vec<ChapterMedia>,
}

impl MediaTime {
    /// `m:ss`, `h:mm:ss`, or either with `.mmm`. Minutes may pass 59 when
    /// there are no hours; every other field is two digits, below 60.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let digits = |s: &str| -> Option<u64> {
            let plain = !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
            plain.then(|| s.parse().ok())?
        };
        let sexagesimal = |s: &str| digits(s).filter(|n| s.len() == 2 && *n < 60);
        let (clock, millis) = match text.split_once('.') {
            Some((clock, ms)) => (clock, digits(ms).filter(|_| ms.len() == 3)?),
            None => (text, 0),
        };
        let parts: Vec<&str> = clock.split(':').collect();
        let minutes = match parts[..] {
            [m, _] => digits(m)?,
            [h, m, _] => digits(h)?.checked_mul(60)?.checked_add(sexagesimal(m)?)?,
            _ => return None,
        };
        let seconds = minutes
            .checked_mul(60)?
            .checked_add(sexagesimal(parts.last()?)?)?;
        Some(Self(seconds.checked_mul(1000)?.checked_add(millis)?))
    }

    /// Seconds, as a media fragment writes them: `102`, or `102.050`.
    #[must_use]
    pub fn seconds(self) -> String {
        match self.0 % 1000 {
            0 => (self.0 / 1000).to_string(),
            ms => format!("{}.{ms:03}", self.0 / 1000),
        }
    }
}

impl fmt::Display for MediaTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total = self.0 / 1000;
        let (h, m, s) = (total / 3600, total / 60 % 60, total % 60);
        if h > 0 {
            write!(f, "{h}:{m:02}:{s:02}")?;
        } else {
            write!(f, "{m}:{s:02}")?;
        }
        match self.0 % 1000 {
            0 => Ok(()),
            ms => write!(f, ".{ms:03}"),
        }
    }
}

impl Mark {
    /// Every file the mark names, under `media/files/`.
    #[must_use]
    pub fn files(&self) -> Vec<&str> {
        [
            Some(&self.file),
            self.poster.as_ref(),
            self.captions.as_ref(),
        ]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect()
    }

    /// One record: `audio one file=a.m4a at=0:00`.
    fn parse(line: &str, loc: &Location) -> Result<Self, Box<BowerError>> {
        let bad = |reason: String| {
            Box::new(BowerError::MediaParse {
                loc: loc.clone(),
                reason,
            })
        };
        let line = line.trim();
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let kind = match word {
            "audio" => MediaKind::Audio,
            "video" => MediaKind::Video,
            other => {
                return Err(bad(format!(
                    "`{other}` is not a mark; a mark opens with `audio` or `video`"
                )));
            }
        };
        let (anchor, mut rest) = Manifest::value(rest)
            .map_err(|_| bad(format!("`{word}` needs a section id, or `step:<id>`")))?;
        let anchor = match anchor.strip_prefix("step:") {
            Some(step) => Anchor::Step(step.to_string()),
            None => Anchor::Section(anchor),
        };
        let (mut file, mut at, mut text, mut poster, mut captions) = (None, None, None, None, None);
        while !rest.trim_start().is_empty() {
            let (key, value, tail) = Manifest::field(rest).map_err(bad)?;
            rest = tail;
            let slot = match key {
                "file" => &mut file,
                "at" => &mut at,
                "text" => &mut text,
                "poster" if kind == MediaKind::Video => &mut poster,
                "captions" if kind == MediaKind::Video => &mut captions,
                "poster" | "captions" => return Err(bad(format!("only a video has `{key}=`"))),
                other => return Err(bad(format!("unknown mark key `{other}`"))),
            };
            if slot.replace(value).is_some() {
                return Err(bad(format!("`{key}=` is given twice")));
            }
        }
        let missing = |key: &str| bad(format!("the mark for `{anchor}` has no `{key}=`"));
        let file = file.ok_or_else(|| missing("file"))?;
        let at = at.ok_or_else(|| missing("at"))?;
        let at = MediaTime::parse(&at).ok_or_else(|| {
            Box::new(BowerError::MediaBadTime {
                loc: loc.clone(),
                value: at,
            })
        })?;
        if let Some(stamp) = &text
            && !(stamp.len() == 16 && stamp.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            return Err(bad(format!(
                "`text={stamp}` is not a stamp; leave `text=` to `bower media --record`"
            )));
        }
        let mark = Self {
            kind,
            anchor,
            file,
            at,
            text,
            poster,
            captions,
        };
        match mark.files().into_iter().find(|f| !Self::is_plain(f)) {
            Some(f) => Err(bad(format!("`{f}` is not a plain path under media/files/"))),
            None => Ok(mark),
        }
    }

    /// Whether `file` is a relative path of ordinary names, so it stays under
    /// `media/files/` on disk and on the site.
    fn is_plain(file: &str) -> bool {
        !file.contains(['\\', ':'])
            && !file.chars().any(char::is_control)
            && file.split('/').all(|part| !matches!(part, "" | "." | ".."))
    }
}

/// The mark as a sheet writes it.
impl fmt::Display for Mark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {} file={:?} at={}",
            self.kind,
            Manifest::token(&self.anchor.to_string()),
            self.file,
            self.at
        )?;
        if let Some(text) = &self.text {
            write!(f, " text={text}")?;
        }
        if let Some(poster) = &self.poster {
            write!(f, " poster={poster:?}")?;
        }
        if let Some(captions) = &self.captions {
            write!(f, " captions={captions:?}")?;
        }
        Ok(())
    }
}

impl MediaSheet {
    /// What a sheet's name ends with.
    pub const EXTENSION: &'static str = ".media";

    /// Parse the sheet at `path`. Every bad line is reported, except in a
    /// sheet of another format, whose lines mean nothing here.
    ///
    /// # Errors
    ///
    /// [`BowerError::MediaParse`] and [`BowerError::MediaBadTime`], at their
    /// lines.
    pub fn parse(path: &str, text: &str) -> Result<Self, Errors> {
        let mut lines = Vec::new();
        let mut errors = Errors::default();
        let mut format = false;
        for (i, raw) in text.lines().enumerate() {
            let loc = Location::new(path, i + 1);
            let line = raw.trim();
            let mut mark = None;
            if line.is_empty() || line.starts_with('#') {
                // The author's own.
            } else if let Some(version) = line.strip_prefix("format ").filter(|_| !format) {
                if version.trim() != SHEET_FORMAT.to_string() {
                    return Err(Errors(vec![BowerError::MediaParse {
                        loc,
                        reason: format!(
                            "format {version} is not one this version reads (it reads {SHEET_FORMAT}); upgrade bower"
                        ),
                    }]));
                }
                format = true;
            } else if !format {
                return Err(Errors(vec![Self::no_format(loc)]));
            } else {
                match Mark::parse(line, &loc) {
                    Ok(m) => mark = Some(m),
                    Err(e) => errors.push(*e),
                }
            }
            lines.push(SheetLine {
                raw: raw.to_string(),
                mark,
            });
        }
        if !format {
            errors.push(Self::no_format(Location::new(path, 1)));
        }
        if errors.is_empty() {
            Ok(Self { lines })
        } else {
            Err(errors)
        }
    }

    fn no_format(loc: Location) -> BowerError {
        BowerError::MediaParse {
            loc,
            reason: format!("a media sheet opens with `format {SHEET_FORMAT}`"),
        }
    }

    /// The sheet's text.
    #[must_use]
    pub fn text(&self) -> String {
        self.lines
            .iter()
            .flat_map(|l| [l.raw.as_str(), "\n"])
            .collect()
    }

    /// Every mark with its 1-based line, in order.
    pub fn marks(&self) -> impl Iterator<Item = (usize, &Mark)> {
        self.lines
            .iter()
            .enumerate()
            .filter_map(|(i, l)| Some((i + 1, l.mark.as_ref()?)))
    }

    /// Stamp the mark on 1-based `line` with `digest`, leaving the rest of
    /// the line as written. Returns whether that changed anything.
    pub fn stamp(&mut self, line: usize, digest: &str) -> bool {
        let Some(SheetLine {
            raw,
            mark: Some(mark),
        }) = line.checked_sub(1).and_then(|i| self.lines.get_mut(i))
        else {
            return false;
        };
        if mark.text.as_deref() == Some(digest) {
            return false;
        }
        *raw = match Self::stamp_range(raw) {
            Some((from, to)) => format!("{}text={digest}{}", &raw[..from], &raw[to..]),
            None => format!("{} text={digest}", raw.trim_end()),
        };
        mark.text = Some(digest.to_string());
        true
    }

    /// Where `text=…` sits in a mark's line, found field by field so that a
    /// quoted file name is never mistaken for it.
    fn stamp_range(raw: &str) -> Option<(usize, usize)> {
        let (_, rest) = raw.trim_start().split_once(char::is_whitespace)?;
        let (_, mut rest) = Manifest::value(rest).ok()?;
        loop {
            let from = raw.len() - rest.trim_start().len();
            let (key, _, tail) = Manifest::field(rest).ok()?;
            if key == "text" {
                return Some((from, raw.len() - tail.len()));
            }
            rest = tail;
        }
    }

    /// The sheet for a chapter: `src/sub/ch.md` has `media/sub/ch.media`.
    #[must_use]
    pub fn path_for(chapter: &str) -> String {
        let name = chapter.strip_prefix("src/").unwrap_or(chapter);
        format!(
            "media/{}{}",
            name.strip_suffix(".md").unwrap_or(name),
            Self::EXTENSION
        )
    }

    /// The first sheet for `chapter`: every section, commented out, with no
    /// time. It marks nothing until the author uncomments a line, so the book
    /// still builds.
    #[must_use]
    pub fn template(chapter: &Chapter) -> String {
        let mut out = format!(
            "# {} — uncomment a line per recorded section, name its file under\n\
             # media/files/, and set where it starts (m:ss). Then listen, and sign with\n\
             # `bower media --record`.\n\
             format {SHEET_FORMAT}\n\n",
            Self::path_for(&chapter.path)
        );
        let file = format!("{}.m4a", chapter.stem());
        for section in chapter.sections() {
            let _ = writeln!(
                out,
                "# audio {} file={file:?} at=",
                Manifest::token(&section.id)
            );
        }
        out
    }
}

impl BoundMark {
    /// Where the mark stands against the text it was recorded from.
    #[must_use]
    pub fn narration(&self) -> Narration {
        match &self.mark.text {
            None => Narration::Unstamped,
            Some(stamp) if *stamp == self.current => Narration::Narrated,
            Some(_) => Narration::Stale,
        }
    }
}

impl MediaPlan {
    /// Bind every sheet of `book` to its chapter. A book without sheets gets
    /// an empty plan.
    ///
    /// # Errors
    ///
    /// Every false mark in the book, at its line in its sheet: a bad line, an
    /// unknown section or step, a duplicate, times that do not increase within
    /// one file, or a sheet for no chapter. An unnarrated section is not one.
    pub fn resolve(book: &BookSource, plan: &BookPlan) -> Result<Self, Errors> {
        let mut errors = Errors::default();
        let mut chapters = Vec::new();
        for chapter in &book.chapters {
            let path = MediaSheet::path_for(&chapter.path);
            let Some(text) = book.media.get(&path) else {
                continue;
            };
            match MediaSheet::parse(&path, text) {
                Ok(sheet) => {
                    chapters.push(Self::bind(chapter, &path, &sheet, plan, &mut errors));
                }
                Err(e) => errors.extend(e),
            }
        }
        for path in book.media.keys() {
            if !book
                .chapters
                .iter()
                .any(|c| MediaSheet::path_for(&c.path) == *path)
            {
                let stem = path.strip_prefix("media/").unwrap_or(path);
                let stem = stem.strip_suffix(MediaSheet::EXTENSION).unwrap_or(stem);
                errors.push(BowerError::MediaParse {
                    loc: Location::new(path, 1),
                    reason: format!(
                        "this sheet is for `src/{stem}.md`, which is not a chapter of the book"
                    ),
                });
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Self::set_ends(&mut chapters);
        Ok(Self { chapters })
    }

    fn bind(
        chapter: &Chapter,
        path: &str,
        sheet: &MediaSheet,
        plan: &BookPlan,
        errors: &mut Errors,
    ) -> ChapterMedia {
        let sections = chapter.sections();
        let mut marks: Vec<BoundMark> = Vec::new();
        for (line, mark) in sheet.marks() {
            let loc = Location::new(path, line);
            let twin = |m: &&BoundMark| m.mark.kind == mark.kind && m.mark.anchor == mark.anchor;
            if marks.iter().any(|m| twin(&m)) {
                errors.push(BowerError::MediaDuplicate {
                    loc,
                    kind: mark.kind,
                    anchor: mark.anchor.clone(),
                });
                continue;
            }
            let before = marks.iter().rfind(|m| m.mark.file == mark.file);
            if let Some(before) = before.filter(|b| b.mark.at >= mark.at) {
                errors.push(BowerError::MediaOutOfOrder {
                    loc: loc.clone(),
                    file: mark.file.clone(),
                    at: mark.at,
                    after: before.mark.at,
                });
            }
            match Self::target(chapter, &sections, &mark.anchor, plan, &loc) {
                Ok((target, title, current)) => marks.push(BoundMark {
                    mark: mark.clone(),
                    loc,
                    target,
                    title,
                    until: None,
                    current,
                }),
                Err(e) => errors.push(*e),
            }
        }
        let sections = sections
            .into_iter()
            .map(|section| SectionMedia {
                narration: marks
                    .iter()
                    .filter(|m| m.mark.anchor == Anchor::Section(section.id.clone()))
                    .map(BoundMark::narration)
                    .max()
                    .unwrap_or(Narration::Unnarrated),
                section,
            })
            .collect();
        ChapterMedia {
            chapter: chapter.path.clone(),
            sheet: path.to_string(),
            sections,
            marks,
        }
    }

    /// Where `anchor` is in the chapter, what it is called, and the digest of
    /// its text now. A step's text is the section it sits in.
    fn target(
        chapter: &Chapter,
        sections: &[Section],
        anchor: &Anchor,
        plan: &BookPlan,
        loc: &Location,
    ) -> Result<(Location, String, String), Box<BowerError>> {
        match anchor {
            Anchor::Section(id) => sections
                .iter()
                .find(|s| s.id == *id)
                .map(|s| (s.loc.clone(), s.title.clone(), s.digest()))
                .ok_or_else(|| {
                    Box::new(BowerError::MediaUnknownSection {
                        loc: loc.clone(),
                        section: id.clone(),
                        chapter: chapter.path.clone(),
                        known: sections.iter().map(|s| s.id.clone()).collect(),
                    })
                }),
            Anchor::Step(id) => {
                let step = plan
                    .repos
                    .iter()
                    .flat_map(|r| &r.steps)
                    .find(|s| s.id.0 == *id && s.anchor.chapter == chapter.path)
                    .ok_or_else(|| {
                        Box::new(BowerError::MediaUnknownStep {
                            loc: loc.clone(),
                            step: id.clone(),
                            chapter: chapter.path.clone(),
                        })
                    })?;
                let current = sections
                    .iter()
                    .rfind(|s| s.loc.line <= step.anchor.line)
                    .map_or_else(|| Self::lead_digest(chapter, sections), Section::digest);
                Ok((step.anchor.clone(), step.msg.clone(), current))
            }
        }
    }

    /// The digest of the text above the first heading, which is no section's.
    fn lead_digest(chapter: &Chapter, sections: &[Section]) -> String {
        let end = sections.first().map_or(usize::MAX, |s| s.loc.line - 1);
        let lead: Vec<&str> = chapter.text.lines().take(end).collect();
        Digest::of(&Section::spoken_in(&lead.join("\n")))
    }

    /// A mark ends where the next one in its file starts, whichever chapter
    /// that is in: a book may be read into one file.
    fn set_ends(chapters: &mut [ChapterMedia]) {
        let starts: Vec<(String, MediaTime)> = chapters
            .iter()
            .flat_map(|c| &c.marks)
            .map(|m| (m.mark.file.clone(), m.mark.at))
            .collect();
        for m in chapters.iter_mut().flat_map(|c| &mut c.marks) {
            m.until = starts
                .iter()
                .filter(|(file, at)| *file == m.mark.file && *at > m.mark.at)
                .map(|(_, at)| *at)
                .min();
        }
    }

    /// Every mark whose text has changed since it was recorded, in order.
    #[must_use]
    pub fn stale(&self) -> Vec<&BoundMark> {
        self.marks()
            .filter(|m| m.narration() == Narration::Stale)
            .collect()
    }

    /// Every mark in the book, in chapter order.
    pub fn marks(&self) -> impl Iterator<Item = &BoundMark> {
        self.chapters.iter().flat_map(|c| &c.marks)
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod media_tests {
    use super::*;
    use crate::source::RepoCatalog;

    struct Fx;

    impl Fx {
        const PATH: &'static str = "media/ch.media";
        const CHAPTER: &'static str = concat!(
            "# One\n\nFirst.\n\n",
            "## Two\n\nSecond.\n\n",
            "<!-- bower repo=\"r\" step=\"init\" file=\"a.rs\" -->\n\n```rust\nx\n```\n\n",
            "## Three\n\nThird.\n",
        );

        fn book(sheet: &str) -> BookSource {
            let mut book = BookSource::from_chapters(vec![
                Chapter::new("src/ch.md", Self::CHAPTER),
                Chapter::new("src/other.md", "# Other\n"),
            ]);
            book.media.insert(Self::PATH.to_string(), sheet.to_string());
            book
        }

        fn plan(book: &BookSource) -> Result<MediaPlan, Errors> {
            let resolved = BookPlan::resolve(book, &RepoCatalog::from_names(&["r"])).unwrap();
            MediaPlan::resolve(book, &resolved)
        }

        fn errors(sheet: &str) -> Vec<String> {
            let errs = Self::plan(&Self::book(sheet)).unwrap_err();
            errs.0.iter().map(ToString::to_string).collect()
        }

        fn parse_errors(sheet: &str) -> Vec<String> {
            let errs = MediaSheet::parse(Self::PATH, sheet).unwrap_err();
            errs.0.iter().map(ToString::to_string).collect()
        }

        /// `sheet` with every mark stamped from the book as it is.
        fn stamped(sheet: &str) -> String {
            let plan = Self::plan(&Self::book(sheet)).unwrap();
            let mut parsed = MediaSheet::parse(Self::PATH, sheet).unwrap();
            for m in &plan.chapters[0].marks {
                parsed.stamp(m.loc.line, &m.current);
            }
            parsed.text()
        }

        fn narration(plan: &MediaPlan) -> Vec<(&str, Narration)> {
            plan.chapters[0]
                .sections
                .iter()
                .map(|s| (s.section.id.as_str(), s.narration))
                .collect()
        }
    }

    #[test]
    fn time__parses_and_prints() {
        for (text, ms, canonical) in [
            ("0:00", 0, "0:00"),
            ("1:42", 102_000, "1:42"),
            ("75:09", 4_509_000, "1:15:09"),
            ("1:02:03", 3_723_000, "1:02:03"),
            ("1:42.050", 102_050, "1:42.050"),
        ] {
            let at = MediaTime::parse(text).unwrap();
            assert_eq!(at, MediaTime(ms), "{text}");
            assert_eq!(at.to_string(), canonical);
        }
        for bad in [
            "",
            "42",
            "1:2",
            "1:60",
            "1:60:00",
            "1:2:03",
            "-1:00",
            "1:00.5",
            "1:00.",
            "a:00",
            "1:2:3:4",
            "+1:00",
            "99999999999999999999:00",
            "18446744073709551615:00",
        ] {
            assert_eq!(MediaTime::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn sheet__round_trips_with_comments() {
        let text = concat!(
            "# the morning take\n",
            "format 1\n\n",
            "audio one              file=\"ch 01.m4a\" at=0:00 text=9f3c2a1be07d5544\n",
            "# the dog barked here\n",
            "video step:init  file=init.mp4 at=0:01.500 poster=\"init.jpg\" captions=init.vtt\n",
        );
        let sheet = MediaSheet::parse(Fx::PATH, text).unwrap();
        assert_eq!(sheet.text(), text);
        let marks: Vec<_> = sheet.marks().collect();
        assert_eq!(marks.len(), 2);
        assert_eq!(marks[0].0, 4, "1-based lines");
        assert_eq!(marks[0].1.file, "ch 01.m4a");
        assert_eq!(marks[0].1.text.as_deref(), Some("9f3c2a1be07d5544"));
        assert_eq!(marks[1].1.anchor, Anchor::Step("init".to_string()));
        assert_eq!(marks[1].1.captions.as_deref(), Some("init.vtt"));
        // A mark printed on its own reads back as itself.
        for (_, mark) in sheet.marks() {
            let again = MediaSheet::parse(Fx::PATH, &format!("format 1\n{mark}\n")).unwrap();
            assert_eq!(again.marks().next().unwrap().1, mark);
        }
    }

    #[test]
    fn sheet__a_stamp_changes_nothing_else_on_the_line() {
        let text = "format 1\n  audio one   file=\"a.m4a\"  at=0:00  \naudio two file=a.m4a at=0:09 text=0000000000000000 # x\n";
        assert!(
            MediaSheet::parse(Fx::PATH, text).is_err(),
            "no trailing comment"
        );
        let text = "format 1\naudio one   file=\"a.m4a\"  at=0:00  \naudio two text=0000000000000000   file=\"text=0000000000000000\" at=0:09\n";
        let mut sheet = MediaSheet::parse(Fx::PATH, text).unwrap();
        assert!(sheet.stamp(2, "9f3c2a1be07d5544"));
        assert!(sheet.stamp(3, "41d0c7aa90e2b6f1"));
        assert!(!sheet.stamp(3, "41d0c7aa90e2b6f1"), "already so");
        assert!(!sheet.stamp(1, "41d0c7aa90e2b6f1"), "not a mark");
        assert_eq!(
            sheet.text(),
            "format 1\naudio one   file=\"a.m4a\"  at=0:00 text=9f3c2a1be07d5544\naudio two text=41d0c7aa90e2b6f1   file=\"text=0000000000000000\" at=0:09\n"
        );
    }

    #[test]
    fn sheet__bad_time_is_located() {
        assert_eq!(
            Fx::parse_errors("format 1\n\naudio one file=\"a.m4a\" at=1:75\n"),
            [
                "media/ch.media:3: `1:75` is not a time; write `m:ss` or `h:mm:ss`, with `.mmm` if needed"
            ]
        );
    }

    #[test]
    fn sheet__every_bad_line_is_reported_at_its_line() {
        let got = Fx::parse_errors(concat!(
            "format 1\n",
            "music one file=\"a.m4a\" at=0:00\n",
            "audio one at=0:00\n",
            "audio one file=\"a.m4a\"\n",
            "audio one file=\"a.m4a\" at=0:00 volume=11\n",
            "audio one file=\"a.m4a\" file=\"b.m4a\" at=0:00\n",
            "audio one file=\"a.m4a\" at=0:00 text=nope\n",
            "audio one file=\"a.m4a\" at=0:00 poster=\"a.jpg\"\n",
            "audio\n",
        ));
        let lines: Vec<&str> = got.iter().map(|e| &e[..16]).collect();
        assert_eq!(
            lines,
            (2..=9)
                .map(|n| format!("media/ch.media:{n}"))
                .collect::<Vec<_>>(),
            "{got:#?}"
        );
    }

    #[test]
    fn sheet__a_file_stays_under_media_files() {
        for bad in [
            "../a.m4a",
            "/a.m4a",
            "a/../../b",
            "a\\\\b",
            "https://x.y/a.m4a",
            "",
            "a//b",
            "./a",
        ] {
            let got = Fx::parse_errors(&format!("format 1\naudio one file=\"{bad}\" at=0:00\n"));
            assert_eq!(got.len(), 1, "{bad}");
            assert!(got[0].contains("media/files/"), "{got:?}");
        }
    }

    #[test]
    fn sheet__needs_a_format_it_knows() {
        assert!(Fx::parse_errors("audio one file=\"a.m4a\" at=0:00\n")[0].contains("format 1"));
        assert!(Fx::parse_errors("")[0].contains("format 1"));
        let newer = Fx::parse_errors("format 2\nhologram one\n");
        assert_eq!(
            newer.len(),
            1,
            "a newer sheet's lines are not judged: {newer:?}"
        );
        assert!(
            newer[0].starts_with("media/ch.media:1: format 2"),
            "{newer:?}"
        );
    }

    #[test]
    fn sheet__the_template_is_a_valid_sheet_that_marks_nothing() {
        let chapter = Chapter::new("src/sub/ch.md", Fx::CHAPTER);
        assert_eq!(MediaSheet::path_for(&chapter.path), "media/sub/ch.media");
        let text = MediaSheet::template(&chapter);
        for id in ["one", "two", "three"] {
            assert!(
                text.contains(&format!("\n# audio {id} file=\"ch.m4a\" at=")),
                "{text}"
            );
        }
        let sheet = MediaSheet::parse(Fx::PATH, &text).unwrap();
        assert_eq!(sheet.marks().count(), 0);
    }

    #[test]
    fn media_plan__binds_marks_to_sections_and_steps() {
        let plan = Fx::plan(&Fx::book(concat!(
            "format 1\n",
            "audio one file=\"ch.m4a\" at=0:00\n",
            "audio two file=\"ch.m4a\" at=0:30\n",
            "video step:init file=\"init.mp4\" at=0:00\n",
        )))
        .unwrap();
        assert_eq!(plan.chapters.len(), 1, "only chapters with a sheet");
        let c = &plan.chapters[0];
        assert_eq!(
            (c.chapter.as_str(), c.sheet.as_str()),
            ("src/ch.md", Fx::PATH)
        );
        assert_eq!(c.marks[0].target, Location::new("src/ch.md", 1));
        assert_eq!(c.marks[0].title, "One");
        assert_eq!(c.marks[0].until, Some(MediaTime(30_000)));
        assert_eq!(c.marks[1].target, Location::new("src/ch.md", 5));
        assert_eq!(c.marks[1].until, None);
        assert_eq!(c.marks[2].target, Location::new("src/ch.md", 9));
        assert_eq!(c.marks[2].loc, Location::new(Fx::PATH, 4));
    }

    #[test]
    fn media_plan__a_file_read_across_chapters_stops_at_the_next_chapters_mark() {
        let mut book = Fx::book("format 1\naudio three file=\"all.m4a\" at=1:00\n");
        book.media.insert(
            "media/other.media".to_string(),
            "format 1\naudio other file=\"all.m4a\" at=2:00\n".to_string(),
        );
        let plan = Fx::plan(&book).unwrap();
        assert_eq!(plan.chapters[0].marks[0].until, Some(MediaTime(120_000)));
    }

    #[test]
    fn media_plan__unknown_section_is_refused_at_its_line() {
        assert_eq!(
            Fx::errors("format 1\n\naudio tow file=\"a.m4a\" at=0:00\n"),
            [
                "media/ch.media:3: `src/ch.md` has no section `tow`; its sections are: one, two, three"
            ]
        );
    }

    #[test]
    fn media_plan__unknown_step_is_refused() {
        assert_eq!(
            Fx::errors("format 1\nvideo step:gone file=\"a.mp4\" at=0:00\n"),
            ["media/ch.media:2: `src/ch.md` has no step `gone`"]
        );
    }

    #[test]
    fn media_plan__a_second_mark_of_a_kind_is_refused_and_another_kind_is_not() {
        let got = Fx::errors(concat!(
            "format 1\n",
            "audio one file=\"a.m4a\" at=0:00\n",
            "video one file=\"a.mp4\" at=0:00\n",
            "audio one file=\"b.m4a\" at=0:00\n",
        ));
        assert_eq!(
            got,
            ["media/ch.media:4: `one` already has a mark for audio"]
        );
    }

    #[test]
    fn media_plan__times_must_increase_within_one_file() {
        let got = Fx::errors(concat!(
            "format 1\n",
            "audio one file=\"a.m4a\" at=0:10\n",
            "audio two file=\"a.m4a\" at=0:10\n",
            "audio three file=\"a.m4a\" at=0:05\n",
        ));
        assert_eq!(
            got,
            [
                "media/ch.media:3: `a.m4a` at 0:10 does not come after the mark before it, at 0:10",
                "media/ch.media:4: `a.m4a` at 0:05 does not come after the mark before it, at 0:10",
            ]
        );
    }

    #[test]
    fn media_plan__two_files_in_one_chapter_are_legal() {
        let plan = Fx::plan(&Fx::book(concat!(
            "format 1\n",
            "audio one file=\"a.m4a\" at=0:10\n",
            "audio two file=\"b.m4a\" at=0:00\n",
            "audio three file=\"a.m4a\" at=0:20\n",
        )))
        .unwrap();
        assert_eq!(plan.chapters[0].marks[0].until, Some(MediaTime(20_000)));
        assert_eq!(plan.chapters[0].marks[1].until, None);
    }

    #[test]
    fn media_plan__a_sheet_for_no_chapter_is_refused() {
        // A renamed chapter must not lose its recordings without a word.
        let mut book = Fx::book("format 1\n");
        book.media
            .insert("media/gone.media".to_string(), "format 1\n".to_string());
        let errs = Fx::plan(&book).unwrap_err();
        assert_eq!(
            errs.to_string(),
            "media/gone.media:1: this sheet is for `src/gone.md`, which is not a chapter of the book\n"
        );
    }

    #[test]
    fn media_plan__a_book_without_sheets_plans_empty() {
        let mut book = Fx::book("");
        book.media.clear();
        assert_eq!(Fx::plan(&book).unwrap(), MediaPlan::default());
    }

    #[test]
    fn narration__edited_section_is_stale_and_its_neighbours_are_not() {
        let sheet = Fx::stamped(concat!(
            "format 1\n",
            "audio one file=\"ch.m4a\" at=0:00\n",
            "audio two file=\"ch.m4a\" at=0:30\n",
            "video step:init file=\"init.mp4\" at=0:00\n",
            "audio three file=\"ch.m4a\" at=1:00\n",
        ));
        let mut book = Fx::book(&sheet);
        let before = Fx::plan(&book).unwrap();
        assert_eq!(before.stale(), Vec::<&BoundMark>::new());
        book.chapters[0].text = book.chapters[0].text.replace("Second.", "Changed.");
        let after = Fx::plan(&book).unwrap();
        assert_eq!(
            Fx::narration(&after),
            [
                ("one", Narration::Narrated),
                ("two", Narration::Stale),
                ("three", Narration::Narrated)
            ]
        );
        // The step sits in the edited section, so its video is stale too.
        let stale: Vec<String> = after
            .stale()
            .iter()
            .map(|m| m.mark.anchor.to_string())
            .collect();
        assert_eq!(stale, ["two", "step:init"]);
    }

    #[test]
    fn narration__no_mark_and_no_stamp_are_told_apart() {
        let plan = Fx::plan(&Fx::book(
            "format 1\naudio two file=\"ch.m4a\" at=0:00\nvideo step:init file=\"i.mp4\" at=0:00\n",
        ))
        .unwrap();
        assert_eq!(
            Fx::narration(&plan),
            [
                ("one", Narration::Unnarrated),
                ("two", Narration::Unstamped),
                ("three", Narration::Unnarrated)
            ]
        );
        assert_eq!(
            plan.stale(),
            Vec::<&BoundMark>::new(),
            "unstamped is not drift"
        );
    }

    #[test]
    fn media_plan__a_step_above_the_first_heading_is_stamped_from_the_lead() {
        let mut book = BookSource::from_chapters(vec![Chapter::new(
            "src/ch.md",
            "Lead.\n\n<!-- bower repo=\"r\" step=\"s\" file=\"a.rs\" -->\n```rust\nx\n```\n\n# One\n",
        )]);
        book.media.insert(
            Fx::PATH.to_string(),
            "format 1\nvideo step:s file=\"a.mp4\" at=0:00\n".to_string(),
        );
        let before = Fx::plan(&book).unwrap().chapters[0].marks[0]
            .current
            .clone();
        book.chapters[0].text = book.chapters[0].text.replace("# One", "# Uno");
        assert_eq!(
            Fx::plan(&book).unwrap().chapters[0].marks[0].current,
            before
        );
        book.chapters[0].text = book.chapters[0].text.replace("Lead.", "Led.");
        assert_ne!(
            Fx::plan(&book).unwrap().chapters[0].marks[0].current,
            before
        );
    }
}
