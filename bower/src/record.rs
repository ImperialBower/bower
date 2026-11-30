//! `bower verify --record`: writing what the compiler said back into the book.
//!
//! The only code path that edits a chapter. It rewrites fence bodies and
//! nothing else (`bower_core::prelude::rewrite`), and only the fences whose
//! output is missing or has drifted: a fence that still matches is left alone,
//! so an author's `[...]` trim survives every re-record while it holds
//! (EPIC-11 Decision 5). A broken step's output is never written (Decision 6).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use bower_core::prelude::Recorded;

use crate::materialize::BookPath;
use crate::verify::{OutputResult, VerifyReport};

/// One fence to rewrite.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Recording {
    /// Book-root-relative, as the loader names chapters: `src/ch04-….md`.
    pub chapter: String,
    /// The output directive's 1-based line.
    pub line: usize,
    /// The normalized live output to write.
    pub lines: Vec<String>,
}

impl Recording {
    /// Which fences `--record` rewrites: every output of an upheld step that is
    /// not recorded yet or has drifted. Nothing else: not a REPL transcript
    /// (EPIC-25), whose inputs only the author can place.
    #[must_use]
    pub fn from_reports(reports: &[VerifyReport]) -> Vec<Self> {
        reports
            .iter()
            .flat_map(VerifyReport::outputs)
            .filter(|(_, o)| {
                !o.repl
                    && matches!(
                        o.result,
                        OutputResult::NotRecorded | OutputResult::Drifted(_)
                    )
            })
            .map(|(_, o)| Self {
                chapter: o.loc.chapter.clone(),
                line: o.loc.line,
                lines: o.live.clone(),
            })
            .collect()
    }

    /// Fold the recordings into the chapter texts. Bottom-up within a chapter: a
    /// fence that grows moves every line below it, and none above. Returns only
    /// the chapters whose text changed.
    #[must_use]
    pub fn apply(texts: &BTreeMap<String, String>, recs: &[Self]) -> BTreeMap<String, String> {
        let mut by_chapter: BTreeMap<&str, Vec<&Self>> = BTreeMap::new();
        for r in recs {
            by_chapter.entry(r.chapter.as_str()).or_default().push(r);
        }
        let mut changed = BTreeMap::new();
        for (chapter, mut list) in by_chapter {
            let Some(original) = texts.get(chapter) else {
                continue;
            };
            list.sort_by_key(|r| std::cmp::Reverse(r.line));
            let text = list.iter().fold(original.clone(), |t, r| {
                Recorded::rewrite(&t, r.line, &r.lines)
            });
            if &text != original {
                changed.insert(chapter.to_string(), text);
            }
        }
        changed
    }
}

/// Writes recorded chapters back into the book.
#[derive(Clone, Copy, Debug)]
pub struct ChapterWriter;

impl ChapterWriter {
    /// Write each changed chapter under `book_root`. Every path is checked before
    /// anything is written: chapter paths come from the book, which is not trusted
    /// to name only its own files (`docs/DEFECT_Path_Traversal.md`).
    ///
    /// This is the only code path that edits an author's source, so no chapter is
    /// ever truncated in place. Every chapter is first written in full to a
    /// temporary sibling; only when all of them are written is each renamed over
    /// its chapter. A failed write leaves every chapter as it was, and a process
    /// killed partway leaves each chapter either old or new, never cut short.
    ///
    /// # Errors
    ///
    /// An unsafe path (`InvalidInput`), or a failed write or rename.
    pub fn write(book_root: &Path, changed: &BTreeMap<String, String>) -> std::io::Result<()> {
        // Every path resolved before anything is written: `BookPath` keeps
        // `check_path`'s rules and refuses a symlink anywhere in the path
        // (EPIC-29, Q1), so a linked `src/` subdirectory cannot aim the
        // rename at a file outside the book.
        let mut dests = Vec::with_capacity(changed.len());
        for (path, text) in changed {
            dests.push((BookPath::resolve(book_root, path)?, text));
        }
        let mut staged = Vec::with_capacity(changed.len());
        for (dest, text) in dests {
            match StagedChapter::stage(dest.path(), text) {
                Ok(s) => staged.push(s),
                Err(e) => {
                    staged.iter().for_each(StagedChapter::discard);
                    return Err(e);
                }
            }
        }
        let mut pending = staged.iter();
        while let Some(s) = pending.next() {
            if let Err(e) = s.commit() {
                s.discard();
                pending.for_each(StagedChapter::discard);
                return Err(e);
            }
        }
        Ok(())
    }
}

/// A chapter's new text, written in full beside it and not yet in place.
struct StagedChapter {
    tmp: PathBuf,
    dest: PathBuf,
}

impl StagedChapter {
    /// Write `text` to a hidden sibling of `dest`, in the same directory so
    /// the rename that commits it never crosses a filesystem. The chapter's
    /// permissions carry over, since the rename replaces the file.
    fn stage(dest: &Path, text: &str) -> std::io::Result<Self> {
        let name = dest
            .file_name()
            .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidInput))?
            .to_string_lossy();
        let tmp = dest.with_file_name(format!(".{name}.{}.bower-record", std::process::id()));
        let staged = Self {
            tmp,
            dest: dest.to_path_buf(),
        };
        // Created exclusively and owner-only, so a file or link already at the
        // staging name is refused rather than followed or truncated, and no one
        // else can read the text before the chapter's own mode is applied
        // (Aikido 1156678497). That mode is set after the write and before the
        // rename, so the chapter never has the staging file's.
        // A file already at the staging name is not ours, so a failure to
        // create is returned before anything is discarded.
        let mut file = Self::create_private(&staged.tmp)?;
        let written = std::io::Write::write_all(&mut file, text.as_bytes()).and_then(|()| {
            match std::fs::metadata(&staged.dest) {
                Ok(meta) => std::fs::set_permissions(&staged.tmp, meta.permissions()),
                Err(_) => Ok(()),
            }
        });
        match written {
            Ok(()) => Ok(staged),
            Err(e) => {
                staged.discard();
                Err(e)
            }
        }
    }

    /// A new file at `path`, mode `0600` on Unix; an error if anything is
    /// already there, a dangling link included.
    fn create_private(path: &Path) -> std::io::Result<std::fs::File> {
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
        opts.open(path)
    }

    fn commit(&self) -> std::io::Result<()> {
        std::fs::rename(&self.tmp, &self.dest)
    }

    /// Remove the temporary file, if it is still there.
    fn discard(&self) {
        let _ = std::fs::remove_file(&self.tmp);
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod record_tests {
    use super::*;
    use crate::verify::{OutputVerdict, StepVerdict, Verdict};
    use bower_core::prelude::{Capture, Drift, Expect, Location, StepId};

    struct Fx;

    impl Fx {
        fn v(lines: &[&str]) -> Vec<String> {
            lines.iter().map(ToString::to_string).collect()
        }

        fn report(outputs: Vec<(usize, OutputResult, &[&str])>) -> VerifyReport {
            VerifyReport {
                repo: "r".to_string(),
                verdicts: vec![StepVerdict {
                    seq: 1,
                    id: StepId("s".to_string()),
                    anchor: Location::new("src/ch.md", 1),
                    expect: Expect::CompileFail,
                    verdict: Verdict::Upheld,
                    outputs: outputs
                        .into_iter()
                        .map(|(line, result, live)| OutputVerdict {
                            loc: Location::new("src/ch.md", line),
                            capture: Capture::Check,
                            run: None,
                            live: Self::v(live),
                            result,
                            repl: false,
                        })
                        .collect(),
                }],
                unpinned_step: None,
            }
        }

        fn texts() -> BTreeMap<String, String> {
            BTreeMap::from([("src/ch.md".to_string(), CH.to_string())])
        }
    }

    const CH: &str = concat!(
        "<!-- bower repo=\"r\" output=\"check\" -->\n", // 1
        "```text\n[...]\nerror: kept\n[...]\n```\n",    // 2-6
        "<!-- bower repo=\"r\" output=\"check\" -->\n", // 7
        "```text\nerror: old\n```\n",                   // 8-10
    );

    #[cfg(unix)]
    #[test]
    fn record__staging_file_is_never_world_readable() {
        // Aikido 1156678497: the text was written with the umask's mode and
        // only then narrowed. A new chapter has no mode to copy, so the
        // staging file keeps its own: owner-only from the start.
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let staged = StagedChapter::stage(&dir.path().join("new.md"), "text").unwrap();
        let mode = std::fs::metadata(&staged.tmp).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        staged.discard();
    }

    #[cfg(unix)]
    #[test]
    fn record__refuses_a_link_at_the_staging_name_and_leaves_it() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("ch.md");
        std::fs::write(&dest, "old").unwrap();
        let victim = dir.path().join("victim");
        std::fs::write(&victim, "keep me").unwrap();
        let tmp = dest.with_file_name(format!(".ch.md.{}.bower-record", std::process::id()));
        std::os::unix::fs::symlink(&victim, &tmp).unwrap();

        assert!(StagedChapter::stage(&dest, "new").is_err());
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "keep me");
        assert!(
            std::fs::symlink_metadata(&tmp).is_ok(),
            "not ours to remove"
        );
        assert_eq!(std::fs::read_to_string(&dest).unwrap(), "old");
    }
    #[test]
    fn record__keeps_a_trim_that_still_matches() {
        let recs = Recording::from_reports(&[Fx::report(vec![(
            1,
            OutputResult::Matches,
            &["a", "error: kept", "b"],
        )])]);
        assert!(recs.is_empty(), "{recs:?}");
        assert!(
            Recording::apply(&Fx::texts(), &recs).is_empty(),
            "nothing changed, nothing written"
        );
    }

    #[test]
    fn record__never_writes_a_repl_transcript() {
        let drifted = OutputResult::Drifted(Drift {
            line: 1,
            recorded: Some("Hello, Ada!".to_string()),
            live: Some("Hi, Ada!".to_string()),
        });
        let mut r = Fx::report(vec![(7, drifted, &["Hi, Ada!"])]);
        r.verdicts[0].outputs[0].repl = true;
        assert_eq!(Recording::from_reports(&[r]).len(), 0);
    }

    #[test]
    fn record__replaces_a_drifted_trim_with_the_full_output() {
        let drifted = OutputResult::Drifted(Drift {
            line: 2,
            recorded: Some("error: kept".to_string()),
            live: None,
        });
        let recs =
            Recording::from_reports(&[Fx::report(vec![(1, drifted, &["a", "error: new", "b"])])]);
        let changed = Recording::apply(&Fx::texts(), &recs);
        assert!(
            changed["src/ch.md"].starts_with(
                "<!-- bower repo=\"r\" output=\"check\" -->\n```text\na\nerror: new\nb\n```\n"
            ),
            "{changed:?}"
        );
    }

    #[test]
    fn record__never_writes_an_unjudged_output() {
        assert!(
            Recording::from_reports(&[Fx::report(vec![(7, OutputResult::Unjudged, &[])])])
                .is_empty(),
            "{:?}",
            Recording::from_reports(&[Fx::report(vec![(7, OutputResult::Unjudged, &[])])])
        );
    }

    #[test]
    fn record__rewrites_bottom_up_so_both_fences_land() {
        let recs = Recording::from_reports(&[Fx::report(vec![
            (1, OutputResult::NotRecorded, &["one", "two", "three"]),
            (7, OutputResult::NotRecorded, &["four"]),
        ])]);
        let changed = Recording::apply(&Fx::texts(), &recs);
        assert_eq!(
            changed["src/ch.md"],
            concat!(
                "<!-- bower repo=\"r\" output=\"check\" -->\n```text\none\ntwo\nthree\n```\n",
                "<!-- bower repo=\"r\" output=\"check\" -->\n```text\nfour\n```\n",
            )
        );
    }

    #[test]
    fn record__refuses_a_chapter_path_that_climbs_out() {
        let dir = std::env::temp_dir()
            .join("bower-record-escape")
            .join("book");
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
        std::fs::create_dir_all(&dir).unwrap();
        let changed = BTreeMap::from([("../ESCAPED.md".to_string(), "no".to_string())]);
        let err = ChapterWriter::write(&dir, &changed).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        assert!(!dir.parent().unwrap().join("ESCAPED.md").exists());
    }

    /// EPIC-29 Q1: `src/linked` is a link out of the book, so writing
    /// `src/linked/a.md` would rewrite a file the book does not own.
    #[cfg(unix)]
    #[test]
    fn chapter_writer__refuses_a_chapter_under_a_symlinked_parent() {
        let dir = ScratchBook::with_a("bower-record-link-parent");
        let elsewhere = std::env::temp_dir().join("bower-record-link-elsewhere");
        let _ = std::fs::remove_dir_all(&elsewhere);
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::write(elsewhere.join("a.md"), "theirs\n").unwrap();
        std::os::unix::fs::symlink(&elsewhere, dir.join("src/linked")).unwrap();
        let changed = BTreeMap::from([("src/linked/a.md".to_string(), "ours\n".to_string())]);

        let err = ChapterWriter::write(&dir, &changed).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
        assert_eq!(
            std::fs::read_to_string(elsewhere.join("a.md")).unwrap(),
            "theirs\n"
        );
        assert_eq!(
            ScratchBook::entries(&elsewhere),
            ["a.md"],
            "no temp file left there"
        );
    }

    /// Scratch books on disk for the `ChapterWriter` tests.
    struct ScratchBook;

    impl ScratchBook {
        /// A fresh book root under the system temp directory, with `src/a.md`.
        fn with_a(name: &str) -> std::path::PathBuf {
            let dir = std::env::temp_dir().join(name);
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("src")).unwrap();
            std::fs::write(dir.join("src/a.md"), "# A\n\nold\n").unwrap();
            dir
        }

        /// The names in `dir`, sorted.
        fn entries(dir: &Path) -> Vec<String> {
            let mut names: Vec<String> = std::fs::read_dir(dir)
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        }
    }

    #[test]
    fn chapter_writer__a_failed_chapter_leaves_every_chapter_as_it_was() {
        // `src/missing/` does not exist, so the second chapter cannot be
        // written. The first must not have been rewritten either: the lock
        // is only written after every chapter is, and a half-recorded book
        // would disagree with it.
        let dir = ScratchBook::with_a("bower-record-partial");
        let changed = BTreeMap::from([
            ("src/a.md".to_string(), "# A\n\nnew\n".to_string()),
            ("src/missing/b.md".to_string(), "# B\n".to_string()),
        ]);

        assert!(ChapterWriter::write(&dir, &changed).is_err());
        assert_eq!(
            std::fs::read_to_string(dir.join("src/a.md")).unwrap(),
            "# A\n\nold\n"
        );
        assert_eq!(
            ScratchBook::entries(&dir.join("src")),
            ["a.md"],
            "no temp file left"
        );
    }

    #[cfg(unix)]
    #[test]
    fn chapter_writer__keeps_the_chapters_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let dir = ScratchBook::with_a("bower-record-mode");
        let a = dir.join("src/a.md");
        std::fs::set_permissions(&a, std::fs::Permissions::from_mode(0o600)).unwrap();
        let changed = BTreeMap::from([("src/a.md".to_string(), "# A\n\nnew\n".to_string())]);

        ChapterWriter::write(&dir, &changed).unwrap();
        let mode = std::fs::metadata(&a).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "the rename must not reset the chapter's mode");
    }

    #[test]
    fn chapter_writer__leaves_only_the_chapters_behind() {
        let dir = ScratchBook::with_a("bower-record-clean");
        let changed = BTreeMap::from([("src/a.md".to_string(), "# A\n\nnew\n".to_string())]);

        ChapterWriter::write(&dir, &changed).unwrap();
        assert_eq!(
            std::fs::read_to_string(dir.join("src/a.md")).unwrap(),
            "# A\n\nnew\n"
        );
        assert_eq!(
            ScratchBook::entries(&dir.join("src")),
            ["a.md"],
            "no temp file left"
        );
    }
}
