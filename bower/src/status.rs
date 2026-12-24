//! `bower status` — what here is out of date?
//!
//! Three artifacts can disagree: the book on disk, the `bower.lock` written by
//! the last `bower plan`, and a repository written by the last `bower build`.
//! This module compares them and says which is stale, naming the steps, tags,
//! and files involved.
//!
//! Nothing here talks to a network, and nothing repairs anything. Reporting is
//! the whole job; the fix is always to re-run `plan` or `build`.

use std::fmt;

use crate::display::Shown;
use std::path::{Path, PathBuf};

use bower_core::prelude::{BookPlan, RepoPlan};

use crate::materialize::{Blobs, Materialize};
use crate::media::MediaCount;
use crate::replay::{BRANCH, Replayer};
use crate::seal::Sealed;

#[derive(Debug)]
pub enum StatusError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

impl fmt::Display for StatusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}

impl std::error::Error for StatusError {}

/// The `bower.lock` on disk, against the one this book would produce now.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LockDrift {
    /// No `bower.lock`. Normal for a book nobody has planned yet — an honest
    /// state, not a failure.
    NeverPlanned,
    InSync,
    Stale {
        /// Lines the file has that a fresh plan would not write.
        only_in_lock: Vec<String>,
        /// Lines a fresh plan would write that the file lacks.
        only_in_book: Vec<String>,
    },
}

/// A built repository, against the plan that should have produced it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RepoDrift {
    /// No directory, or a directory with no `.git`. An honest state.
    NeverBuilt,
    /// The repository keeps its tags in `.git/packed-refs`, which this reader
    /// does not parse. Admitted rather than guessed: reporting "no tags" would
    /// be a confident wrong answer. A freshly replayed repository has loose
    /// refs, so this is only reached after `git gc` or a clone.
    TagsPacked,
    InSync,
    Stale {
        missing_tags: Vec<String>,
        unexpected_tags: Vec<String>,
        /// Branches the plan has and the repository lacks, and the reverse —
        /// by name, as tags are (EPIC-09 Decision 17). `main` is never either.
        missing_branches: Vec<String>,
        unexpected_branches: Vec<String>,
        differing_files: Vec<String>,
        missing_files: Vec<String>,
        unexpected_files: Vec<String>,
    },
}

/// The rendered book on disk, against the plan the book produces now.
///
/// Deliberately about the **local** render, not the remote. Reading the
/// remote's marker needs a network call, and `status` is the one command in
/// this project that touches nothing outside the machine. `push` does the
/// remote check, because `push` is already talking to a forge.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SiteDrift {
    /// The book declares no `site_branch`. A book that ships no site is normal.
    NotConfigured,
    /// Configured, but nothing rendered — or rendered without a marker, which
    /// is the same thing as far as publishing is concerned.
    NeverPublished,
    InSync {
        files: usize,
        /// The seal the files matched ([`crate::seal::SiteSeal::digest`]).
        digest: String,
    },
    /// Rendered from the current plan, but its files are not what was
    /// rendered: one was changed, added, removed or linked since (EPIC-29
    /// Phase 6, Aikido 1156678481). Publishing it would serve whatever was
    /// planted.
    Altered,
    /// Rendered from the current plan, but with no seal here: on another
    /// machine, by another user, or before seals existed. Nothing vouches
    /// for its files until it is rendered again.
    Unsealed,
    /// Rendered from a different plan. Publishing it would serve yesterday's
    /// book beside today's code, and every link would still answer 200.
    Stale {
        rendered_from: String,
        current: String,
    },
}

impl SiteDrift {
    /// Whether rendering the site again is the fix: it is stale, altered or
    /// unsealed. Absence is not drift (EPIC-04), and needs no render to be
    /// honest.
    #[must_use]
    pub fn needs_render(&self) -> bool {
        matches!(self, Self::Stale { .. } | Self::Altered | Self::Unsealed)
    }
}

/// One repository's verdict.
#[derive(Clone, Debug)]
pub struct StatusReport {
    pub repo: String,
    pub steps: usize,
    pub lock: LockDrift,
    pub repo_state: RepoDrift,
    pub site: SiteDrift,
    /// The book's recordings (EPIC-26); `None` for a book with no sheets.
    pub media: Option<MediaCount>,
}

impl StatusReport {
    /// True when something compared is out of date.
    ///
    /// Absent artifacts are **not** drift. A book nobody has planned and a
    /// repository nobody has built are honest states, not failures — without
    /// that distinction every fresh checkout is a red build, and a red build
    /// nobody believes is one they mute. `TagsPacked` is likewise an admission
    /// that a check could not run, not a claim that it failed.
    ///
    /// A stale recording is not drift here either: nothing bower can rebuild
    /// is out of date, and `bower media` is the command that fails for it.
    #[must_use]
    pub fn has_drift(&self) -> bool {
        matches!(self.lock, LockDrift::Stale { .. })
            || matches!(self.repo_state, RepoDrift::Stale { .. })
            // `NeverPublished` is absence, not drift — the rule EPIC-04
            // settled, and the reason this is usable in CI.
            || self.site.needs_render()
    }
}

/// At most this many items of any one drift kind are printed; the rest are
/// summarized. A report longer than a screen is a report nobody reads.
const SHOWN: usize = 5;

impl fmt::Display for StatusReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{} — {} steps", self.repo, self.steps)?;

        match &self.lock {
            LockDrift::NeverPlanned => {
                writeln!(f, "  lock      never planned — run `bower plan`")?;
            }
            LockDrift::InSync => writeln!(f, "  lock      in sync")?,
            LockDrift::Stale {
                only_in_lock,
                only_in_book,
            } => {
                let n = only_in_lock.len() + only_in_book.len();
                writeln!(
                    f,
                    "  lock      STALE — {n} line(s) differ; run `bower plan`"
                )?;
                StatusReport::diff(f, '-', only_in_lock)?;
                StatusReport::diff(f, '+', only_in_book)?;
            }
        }

        match &self.repo_state {
            RepoDrift::NeverBuilt => {
                writeln!(f, "  repo      never built — run `bower build`")?;
            }
            RepoDrift::TagsPacked => {
                writeln!(f, "  repo      tags are packed; cannot check them here")?;
            }
            RepoDrift::InSync => writeln!(f, "  repo      in sync")?,
            RepoDrift::Stale {
                missing_tags,
                unexpected_tags,
                missing_branches,
                unexpected_branches,
                differing_files,
                missing_files,
                unexpected_files,
            } => {
                writeln!(f, "  repo      STALE — run `bower build`")?;
                StatusReport::list(f, "missing tag", missing_tags)?;
                StatusReport::list(f, "extra tag", unexpected_tags)?;
                StatusReport::list(f, "missing branch", missing_branches)?;
                StatusReport::list(f, "extra branch", unexpected_branches)?;
                StatusReport::list(f, "differs", differing_files)?;
                StatusReport::list(f, "missing", missing_files)?;
                StatusReport::list(f, "extra", unexpected_files)?;
            }
        }

        match &self.site {
            SiteDrift::NotConfigured => {}
            SiteDrift::NeverPublished => {
                writeln!(
                    f,
                    "  site      never published — run `bower publish --target html`"
                )?;
            }
            SiteDrift::InSync { files, .. } => {
                writeln!(f, "  site      in sync — {files} files")?;
            }
            SiteDrift::Altered => {
                writeln!(
                    f,
                    "  site      ALTERED — its files changed since bower rendered them"
                )?;
                writeln!(f, "              run `bower publish --target html`")?;
            }
            SiteDrift::Unsealed => {
                writeln!(
                    f,
                    "  site      UNSEALED — no record of rendering it here, as this user"
                )?;
                writeln!(f, "              run `bower publish --target html`")?;
            }
            SiteDrift::Stale {
                rendered_from,
                current,
            } => {
                writeln!(
                    f,
                    "  site      STALE — rendered from {}, book is now {}",
                    Shown(rendered_from),
                    Shown(current)
                )?;
                writeln!(f, "              run `bower publish --target html`")?;
            }
        }

        if let Some(m) = &self.media {
            write!(
                f,
                "  media     {} of {} sections narrated",
                m.narrated, m.sections
            )?;
            if m.unstamped > 0 {
                write!(f, ", {} unstamped", m.unstamped)?;
            }
            if !m.stale.is_empty() {
                write!(f, ", {} stale", m.stale.len())?;
            }
            writeln!(f)?;
            StatusReport::list(f, "stale", &m.stale)?;
        }
        Ok(())
    }
}

impl StatusReport {
    /// Compare `<book_root>/bower.lock` against what `plan` would write now.
    ///
    /// The comparison is over rendered text rather than a parsed structure on
    /// purpose: [`BookPlan::lock_text`] is the only definition of that format, and a parser
    /// would be a second one, free to disagree with it. The cost is that changing
    /// `lock_text`'s formatting reads as drift in every book until each is
    /// re-planned — which is correct, because the file on disk really is not what
    /// the tool would write now.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] if the lock exists but cannot be read.
    pub fn lock_drift(book_root: &Path, plan: &BookPlan) -> Result<LockDrift, StatusError> {
        let path = book_root.join("bower.lock");
        let found = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok(LockDrift::NeverPlanned);
            }
            Err(source) => return Err(StatusError::Io { path, source }),
        };

        let expected = plan.lock_text();
        if found == expected {
            return Ok(LockDrift::InSync);
        }

        Ok(LockDrift::Stale {
            only_in_lock: Self::lines_missing_from(&found, &expected),
            only_in_book: Self::lines_missing_from(&expected, &found),
        })
    }

    /// Non-blank lines of `a` that do not appear anywhere in `b`.
    ///
    /// A line-set difference rather than a positional diff: the lock is one line
    /// per step, so "this step's line changed" is the question, and a step moving
    /// position is already visible in its own `NNN` prefix.
    fn lines_missing_from(a: &str, b: &str) -> Vec<String> {
        let theirs: Vec<&str> = b.lines().collect();
        a.lines()
            .filter(|l| !l.trim().is_empty())
            .filter(|l| !theirs.contains(l))
            .map(str::to_string)
            .collect()
    }

    /// Compare a built repository at `dir` against `plan` and the files its final
    /// step should leave behind.
    ///
    /// `expected` is passed in rather than computed here: the caller already builds
    /// the final blobs in order to account for `STEPS.md`, and doing it twice would
    /// be two chances to do it differently.
    ///
    /// Tags are read as loose refs from `.git/refs/tags` rather than through `gix`,
    /// the same choice `bower/tests/determinism.rs` makes and for the same reason —
    /// a drift report that shares a library with the thing it inspects can share a
    /// bug with it.
    ///
    /// Branches are compared by name, as tags are. A branch that moved is not
    /// reported: saying so needs the SHA a replay would produce, and `status`
    /// never replays (EPIC-09 Decision 17).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] if the directory exists but cannot be walked.
    pub fn repo_drift(
        dir: &Path,
        plan: &RepoPlan,
        expected: &Blobs,
    ) -> Result<RepoDrift, StatusError> {
        let git = dir.join(".git");
        if !dir.is_dir() || !git.is_dir() {
            return Ok(RepoDrift::NeverBuilt);
        }

        let tags_dir = git.join("refs").join("tags");
        let found_tags = match Self::loose_refs(&tags_dir) {
            Ok(t) => t,
            Err(source) => {
                return Err(StatusError::Io {
                    path: tags_dir,
                    source,
                });
            }
        };
        if found_tags.is_empty() && git.join("packed-refs").exists() {
            return Ok(RepoDrift::TagsPacked);
        }

        let want_tags = Replayer::expected_tags(plan);
        let missing_tags: Vec<String> = want_tags
            .iter()
            .filter(|t| !found_tags.contains(t))
            .cloned()
            .collect();
        let unexpected_tags: Vec<String> = found_tags
            .iter()
            .filter(|t| !want_tags.contains(t))
            .cloned()
            .collect();

        let heads_dir = git.join("refs").join("heads");
        let main = BRANCH.trim_start_matches("refs/heads/");
        let found_branches: Vec<String> = Self::loose_refs(&heads_dir)
            .map_err(|source| StatusError::Io {
                path: heads_dir.clone(),
                source,
            })?
            .into_iter()
            .filter(|b| b != main)
            .collect();
        let want_branches = Replayer::expected_branches(plan);
        let missing_branches: Vec<String> = want_branches
            .iter()
            .filter(|b| !found_branches.contains(b))
            .cloned()
            .collect();
        let unexpected_branches: Vec<String> = found_branches
            .iter()
            .filter(|b| !want_branches.contains(b))
            .cloned()
            .collect();

        let found_files =
            Materialize::read_dir_recursive(dir).map_err(|source| StatusError::Io {
                path: dir.to_path_buf(),
                source,
            })?;

        let mut missing_files = Vec::new();
        let mut differing_files = Vec::new();
        for (path, (bytes, _)) in expected {
            match found_files.get(path) {
                None => missing_files.push(path.clone()),
                Some((found, _)) if found != bytes => differing_files.push(path.clone()),
                Some(_) => {}
            }
        }
        let unexpected_files: Vec<String> = found_files
            .keys()
            // `.git` is the repository, not its content.
            .filter(|p| !p.starts_with(".git/"))
            .filter(|p| !expected.contains_key(*p))
            .cloned()
            .collect();

        if missing_tags.is_empty()
            && unexpected_tags.is_empty()
            && missing_branches.is_empty()
            && unexpected_branches.is_empty()
            && differing_files.is_empty()
            && missing_files.is_empty()
            && unexpected_files.is_empty()
        {
            return Ok(RepoDrift::InSync);
        }

        Ok(RepoDrift::Stale {
            missing_tags,
            unexpected_tags,
            missing_branches,
            unexpected_branches,
            differing_files,
            missing_files,
            unexpected_files,
        })
    }

    /// Loose ref names under `dir`, recursively — a tag may be `release/1.0` and a
    /// branch `try/lookup-table`, which git stores as nested paths.
    fn loose_refs(dir: &Path) -> std::io::Result<Vec<String>> {
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        let mut stack = vec![(dir.to_path_buf(), String::new())];
        while let Some((path, prefix)) = stack.pop() {
            for entry in std::fs::read_dir(&path)? {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().into_owned();
                let full = if prefix.is_empty() {
                    name.clone()
                } else {
                    format!("{prefix}/{name}")
                };
                if entry.path().is_dir() {
                    stack.push((entry.path(), full));
                } else {
                    out.push(full);
                }
            }
        }
        out.sort();
        Ok(out)
    }

    /// Compare the rendered book at `site_dir` against `fingerprint`, the
    /// plan the book produces now, and its files against `seal`, what was
    /// rendered there (EPIC-29 Phase 6).
    #[must_use]
    pub fn site_drift(
        site_dir: &Path,
        book: &str,
        fingerprint: &str,
        configured: bool,
        seal: &crate::seal::SiteSeal,
    ) -> SiteDrift {
        if !configured {
            return SiteDrift::NotConfigured;
        }
        let Ok(text) = std::fs::read_to_string(site_dir.join(".bower-site")) else {
            return SiteDrift::NeverPublished;
        };
        if crate::trailers::Trailers::book_named_in(&text) != Some(book) {
            return SiteDrift::NeverPublished;
        }
        let current = fingerprint.to_string();
        match crate::publish::Publish::site_plan_digest(&text) {
            Some(d) if d == current => match seal.check(site_dir) {
                Sealed::Matches(digest) => SiteDrift::InSync {
                    files: Self::count_files(site_dir),
                    digest,
                },
                Sealed::Altered => SiteDrift::Altered,
                Sealed::Unsealed => SiteDrift::Unsealed,
            },
            Some(d) => SiteDrift::Stale {
                rendered_from: d.to_string(),
                current,
            },
            None => SiteDrift::NeverPublished,
        }
    }

    fn count_files(dir: &Path) -> usize {
        let mut n = 0;
        let mut stack = vec![dir.to_path_buf()];
        while let Some(d) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&d) else {
                continue;
            };
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else {
                    n += 1;
                }
            }
        }
        n
    }

    /// Diff-shaped lines, where the marker is one character and the content is the
    /// point. Padding it into a column would push every line off the screen.
    fn diff(f: &mut fmt::Formatter<'_>, mark: char, items: &[String]) -> fmt::Result {
        for item in items.iter().take(SHOWN) {
            writeln!(f, "              {mark} {}", Shown(item))?;
        }
        if items.len() > SHOWN {
            writeln!(f, "              {mark} … and {} more", items.len() - SHOWN)?;
        }
        Ok(())
    }

    /// Labelled lines, where the label names the kind of drift.
    fn list(f: &mut fmt::Formatter<'_>, label: &str, items: &[String]) -> fmt::Result {
        for item in items.iter().take(SHOWN) {
            writeln!(f, "              {label:<12} {}", Shown(item))?;
        }
        if items.len() > SHOWN {
            writeln!(
                f,
                "              {:<12} … and {} more",
                "",
                items.len() - SHOWN
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]
mod status_tests {
    use super::*;
    use bower_core::prelude::{BookPlan, BookSource, Chapter, RepoCatalog};

    struct Fx;

    impl Fx {
        fn scratch(case: &str) -> PathBuf {
            let dir = std::env::temp_dir().join(format!("bower-status-{case}"));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            dir
        }

        fn book_plan(expect: &str) -> BookPlan {
            let text = format!(
                concat!(
                    "# One\n\n",
                    "<!-- bower repo=\"r\" step=\"first\" file=\"src/lib.rs\" expect=\"{}\" -->\n",
                    "```rust\npub fn f() {{}}\n```\n",
                ),
                expect
            );
            let book = BookSource::from_chapters(vec![Chapter::new("src/ch01.md", &text)]);
            BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"])).unwrap()
        }
    }

    #[test]
    fn lock__absent_is_never_planned() {
        let dir = Fx::scratch("absent");
        assert_eq!(
            StatusReport::lock_drift(&dir, &Fx::book_plan("pass")).unwrap(),
            LockDrift::NeverPlanned
        );
    }

    #[test]
    fn lock__identical_text_is_in_sync() {
        let dir = Fx::scratch("insync");
        let p = Fx::book_plan("pass");
        std::fs::write(dir.join("bower.lock"), p.lock_text()).unwrap();
        assert_eq!(
            StatusReport::lock_drift(&dir, &p).unwrap(),
            LockDrift::InSync
        );
    }

    #[test]
    fn lock__a_changed_step_shows_both_lines() {
        // A report that says "something changed" without saying what is not a
        // report. Both the stale line and the fresh one must appear.
        let dir = Fx::scratch("stale");
        std::fs::write(dir.join("bower.lock"), Fx::book_plan("pass").lock_text()).unwrap();

        let drift = StatusReport::lock_drift(&dir, &Fx::book_plan("test_fail")).unwrap();
        let LockDrift::Stale {
            only_in_lock,
            only_in_book,
        } = drift
        else {
            panic!("expected Stale, got {drift:?}");
        };

        assert!(
            only_in_lock.iter().any(|l| l.contains("expect=pass")),
            "{only_in_lock:?}"
        );
        assert!(
            only_in_book.iter().any(|l| l.contains("expect=test_fail")),
            "{only_in_book:?}"
        );
    }

    #[test]
    fn lock__an_unreadable_lock_is_an_error_not_a_verdict() {
        // A directory where a file should be: reporting "in sync" here would
        // be a lie, and reporting "never planned" would hide a real problem.
        let dir = Fx::scratch("unreadable");
        std::fs::create_dir_all(dir.join("bower.lock")).unwrap();
        assert!(StatusReport::lock_drift(&dir, &Fx::book_plan("pass")).is_err());
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]
mod repo_tests {
    use super::*;
    use crate::materialize::Materialize;
    use crate::replay::Replayer;
    use bower_core::prelude::{BookPlan, BookSource, Chapter, Line, RepoCatalog};

    struct Fx;

    impl Fx {
        fn scratch(case: &str) -> PathBuf {
            let dir = std::env::temp_dir().join(format!("bower-repodrift-{case}"));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            dir
        }

        fn one_step_plan() -> RepoPlan {
            let text = concat!(
                "# One\n\n",
                "<!-- bower repo=\"r\" step=\"first\" file=\"src/lib.rs\" -->\n",
                "```rust\npub fn f() {}\n```\n",
            );
            let book = BookSource::from_chapters(vec![Chapter::new("src/ch01.md", text)]);
            BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"]))
                .unwrap()
                .repos
                .remove(0)
        }

        fn expected_blobs(plan: &RepoPlan) -> Blobs {
            let last = plan
                .steps
                .iter()
                .rev()
                .find(|s| s.line == Line::Main)
                .unwrap();
            Materialize::blobs_of(&last.tree)
        }

        /// A repository shaped like one `bower build` would leave, without running
        /// git: loose tag files and a working tree.
        fn fake_repo(case: &str, plan: &RepoPlan, blobs: &Blobs) -> PathBuf {
            let dir = Self::scratch(case);
            let tags = dir.join(".git").join("refs").join("tags");
            std::fs::create_dir_all(&tags).unwrap();
            for tag in Replayer::expected_tags(plan) {
                std::fs::write(tags.join(tag), "0000000\n").unwrap();
            }
            for branch in Replayer::expected_branches(plan) {
                let head = dir.join(".git").join("refs").join("heads").join(&branch);
                std::fs::create_dir_all(head.parent().unwrap()).unwrap();
                std::fs::write(head, "0000000\n").unwrap();
            }
            crate::materialize::Materialize::write_files(&dir, blobs).unwrap();
            dir
        }

        fn branch_plan() -> RepoPlan {
            let text = concat!(
                "<!-- bower repo=\"r\" step=\"base\" file=\"src/lib.rs\" -->\n```rust\npub fn f() {}\n```\n",
                "<!-- bower repo=\"r\" step=\"side\" branch=\"try/side\" file=\"src/side.rs\" -->\n```rust\npub fn g() {}\n```\n",
            );
            let book = BookSource::from_chapters(vec![Chapter::new("src/ch01.md", text)]);
            BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"]))
                .unwrap()
                .repos
                .remove(0)
        }
    }

    #[test]
    fn repo__a_matching_repo_with_branches_is_in_sync() {
        let p = Fx::branch_plan();
        let blobs = Fx::expected_blobs(&p);
        let dir = Fx::fake_repo("branches-insync", &p, &blobs);
        assert_eq!(
            StatusReport::repo_drift(&dir, &p, &blobs).unwrap(),
            RepoDrift::InSync
        );
    }

    #[test]
    fn status__reports_a_missing_branch_ref() {
        let p = Fx::branch_plan();
        let blobs = Fx::expected_blobs(&p);
        let dir = Fx::fake_repo("missbranch", &p, &blobs);
        std::fs::remove_file(dir.join(".git/refs/heads/try/side")).unwrap();

        let RepoDrift::Stale {
            missing_branches, ..
        } = StatusReport::repo_drift(&dir, &p, &blobs).unwrap()
        else {
            panic!("expected Stale");
        };
        assert_eq!(missing_branches, vec!["try/side"]);
    }

    #[test]
    fn status__names_a_branch_the_plan_does_not_have() {
        let p = Fx::one_step_plan();
        let blobs = Fx::expected_blobs(&p);
        let dir = Fx::fake_repo("strayhead", &p, &blobs);
        std::fs::create_dir_all(dir.join(".git/refs/heads")).unwrap();
        std::fs::write(dir.join(".git/refs/heads/stray"), "0\n").unwrap();

        let RepoDrift::Stale {
            unexpected_branches,
            ..
        } = StatusReport::repo_drift(&dir, &p, &blobs).unwrap()
        else {
            panic!("expected Stale");
        };
        assert_eq!(unexpected_branches, vec!["stray"]);
    }

    #[test]
    fn status__main_is_not_an_unexpected_branch() {
        let p = Fx::one_step_plan();
        let blobs = Fx::expected_blobs(&p);
        let dir = Fx::fake_repo("mainhead", &p, &blobs);
        std::fs::create_dir_all(dir.join(".git/refs/heads")).unwrap();
        std::fs::write(dir.join(".git/refs/heads/main"), "0\n").unwrap();
        assert_eq!(
            StatusReport::repo_drift(&dir, &p, &blobs).unwrap(),
            RepoDrift::InSync
        );
    }

    #[test]
    fn repo__missing_directory_is_never_built() {
        let p = Fx::one_step_plan();
        let drift =
            StatusReport::repo_drift(Path::new("/nonexistent-repo"), &p, &Fx::expected_blobs(&p))
                .unwrap();
        assert_eq!(drift, RepoDrift::NeverBuilt);
    }

    #[test]
    fn repo__directory_without_git_is_never_built() {
        let dir = Fx::scratch("nogit");
        let p = Fx::one_step_plan();
        assert_eq!(
            StatusReport::repo_drift(&dir, &p, &Fx::expected_blobs(&p)).unwrap(),
            RepoDrift::NeverBuilt
        );
    }

    #[test]
    fn repo__a_matching_repo_is_in_sync() {
        let p = Fx::one_step_plan();
        let blobs = Fx::expected_blobs(&p);
        let dir = Fx::fake_repo("insync", &p, &blobs);
        assert_eq!(
            StatusReport::repo_drift(&dir, &p, &blobs).unwrap(),
            RepoDrift::InSync
        );
    }

    #[test]
    fn repo__missing_tag_is_named() {
        let p = Fx::one_step_plan();
        let blobs = Fx::expected_blobs(&p);
        let dir = Fx::fake_repo("misstag", &p, &blobs);
        std::fs::remove_file(dir.join(".git/refs/tags/step-001-first")).unwrap();

        let RepoDrift::Stale { missing_tags, .. } =
            StatusReport::repo_drift(&dir, &p, &blobs).unwrap()
        else {
            panic!("expected Stale");
        };
        assert_eq!(missing_tags, vec!["step-001-first"]);
    }

    #[test]
    fn repo__changed_file_is_named() {
        let p = Fx::one_step_plan();
        let blobs = Fx::expected_blobs(&p);
        let dir = Fx::fake_repo("changed", &p, &blobs);
        std::fs::write(dir.join("src/lib.rs"), "pub fn tampered() {}\n").unwrap();

        let RepoDrift::Stale {
            differing_files, ..
        } = StatusReport::repo_drift(&dir, &p, &blobs).unwrap()
        else {
            panic!("expected Stale");
        };
        assert_eq!(differing_files, vec!["src/lib.rs"]);
    }

    #[test]
    fn repo__unexpected_file_is_named() {
        let p = Fx::one_step_plan();
        let blobs = Fx::expected_blobs(&p);
        let dir = Fx::fake_repo("extra", &p, &blobs);
        std::fs::write(dir.join("STOWAWAY.md"), "not from the book\n").unwrap();

        let RepoDrift::Stale {
            unexpected_files, ..
        } = StatusReport::repo_drift(&dir, &p, &blobs).unwrap()
        else {
            panic!("expected Stale");
        };
        assert_eq!(unexpected_files, vec!["STOWAWAY.md"]);
    }

    #[test]
    fn repo__missing_file_is_named() {
        let p = Fx::one_step_plan();
        let blobs = Fx::expected_blobs(&p);
        let dir = Fx::fake_repo("deleted", &p, &blobs);
        std::fs::remove_file(dir.join("src/lib.rs")).unwrap();

        let RepoDrift::Stale { missing_files, .. } =
            StatusReport::repo_drift(&dir, &p, &blobs).unwrap()
        else {
            panic!("expected Stale");
        };
        assert_eq!(missing_files, vec!["src/lib.rs"]);
    }

    #[test]
    fn repo__packed_tags_are_admitted_not_guessed() {
        // Every tag would look missing. Saying so is better than a confident
        // wrong answer.
        let p = Fx::one_step_plan();
        let blobs = Fx::expected_blobs(&p);
        let dir = Fx::fake_repo("packed", &p, &blobs);
        std::fs::remove_dir_all(dir.join(".git/refs/tags")).unwrap();
        std::fs::write(dir.join(".git/packed-refs"), "# pack-refs with: peeled\n").unwrap();

        assert_eq!(
            StatusReport::repo_drift(&dir, &p, &blobs).unwrap(),
            RepoDrift::TagsPacked
        );
    }

    #[test]
    fn repo__git_internals_are_not_unexpected_files() {
        // `.git` is the repository, not its content. Counting it as drift
        // would make every built repo report as stale.
        let p = Fx::one_step_plan();
        let blobs = Fx::expected_blobs(&p);
        let dir = Fx::fake_repo("gitdir", &p, &blobs);
        std::fs::write(dir.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();

        assert_eq!(
            StatusReport::repo_drift(&dir, &p, &blobs).unwrap(),
            RepoDrift::InSync
        );
    }

    #[test]
    fn expected_tags__covers_every_step_and_one_end_tag_per_chapter() {
        let p = Fx::one_step_plan();
        assert_eq!(
            Replayer::expected_tags(&p),
            vec!["step-001-first", "ch01-end"]
        );
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]
mod report_tests {
    use super::*;

    struct Fx;

    impl Fx {
        /// A site directory as the renderer leaves it for book `b` at
        /// fingerprint `0123456789abcdef`, sealed in a record store of its
        /// own.
        fn sealed_site(case: &str) -> (PathBuf, crate::seal::SiteSeal) {
            let root = std::env::temp_dir().join(format!("bower-{case}"));
            let _ = std::fs::remove_dir_all(&root);
            let dir = root.join("site");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("index.html"), "<p>hi</p>").unwrap();
            crate::publish::Publish::write_site_files(
                &dir,
                &crate::publish::Publish::site_marker("b", "0123456789abcdef"),
            )
            .unwrap();
            let seal = crate::seal::SiteSeal::at(root.join("records"));
            seal.record(&dir, &crate::seal::SiteSeal::digest(&dir).unwrap())
                .unwrap();
            (dir, seal)
        }

        fn report(lock: LockDrift, repo_state: RepoDrift) -> StatusReport {
            StatusReport {
                repo: "r".to_string(),
                steps: 1,
                lock,
                repo_state,
                site: SiteDrift::NotConfigured,
                media: None,
            }
        }
    }

    #[test]
    fn status__a_filename_with_esc_is_shown_escaped() {
        // Aikido 1156678498: a file name or lock line from the book reached the
        // terminal raw, so ESC or CR in it could rewrite the report.
        let mut r = Fx::report(
            LockDrift::Stale {
                only_in_lock: vec!["old\rFAKE: in sync".to_string()],
                only_in_book: vec![],
            },
            RepoDrift::Stale {
                missing_tags: vec![],
                unexpected_tags: vec![],
                missing_branches: vec![],
                unexpected_branches: vec![],
                differing_files: vec!["src/\x1b[2Jlib.rs".to_string()],
                missing_files: vec![],
                unexpected_files: vec![],
            },
        );
        r.site = SiteDrift::Stale {
            rendered_from: "aa\x07".to_string(),
            current: "bb".to_string(),
        };
        let text = r.to_string();
        assert!(
            !text.contains('\x1b') && !text.contains('\r') && !text.contains('\x07'),
            "{text:?}"
        );
        assert!(text.contains("src/\\x1b[2Jlib.rs"), "{text}");
        assert!(text.contains("old\\rFAKE: in sync"), "{text}");
        assert!(text.contains("aa\\x07"), "{text}");
    }
    #[test]
    fn report__absent_artifacts_are_not_drift() {
        // The distinction that makes this usable in CI. Without it every
        // fresh checkout is a red build, and a red build nobody believes is
        // one they mute.
        let r = Fx::report(LockDrift::NeverPlanned, RepoDrift::NeverBuilt);
        assert!(!r.has_drift());
        let text = r.to_string();
        assert!(text.contains("never planned"), "{text}");
        assert!(text.contains("never built"), "{text}");
    }

    #[test]
    fn report__packed_tags_are_not_drift_either() {
        // An admission that a check could not run, not a claim it failed.
        let r = Fx::report(LockDrift::InSync, RepoDrift::TagsPacked);
        assert!(!r.has_drift());
        assert!(r.to_string().contains("cannot check"), "{r}");
    }

    #[test]
    fn report__a_stale_lock_is_drift() {
        let r = Fx::report(
            LockDrift::Stale {
                only_in_lock: vec!["001 a expect=pass".to_string()],
                only_in_book: vec!["001 a expect=test_fail".to_string()],
            },
            RepoDrift::InSync,
        );
        assert!(r.has_drift());
        let text = r.to_string();
        assert!(text.contains("- 001 a expect=pass"), "{text}");
        assert!(text.contains("+ 001 a expect=test_fail"), "{text}");
        assert!(text.contains("bower plan"), "the fix must be named: {text}");
    }

    #[test]
    fn report__a_stale_repo_is_drift() {
        let r = Fx::report(
            LockDrift::InSync,
            RepoDrift::Stale {
                missing_tags: vec!["step-001-a".to_string()],
                unexpected_tags: vec![],
                missing_branches: vec![],
                unexpected_branches: vec![],
                differing_files: vec!["src/lib.rs".to_string()],
                missing_files: vec![],
                unexpected_files: vec![],
            },
        );
        assert!(r.has_drift());
        let text = r.to_string();
        assert!(text.contains("missing tag  step-001-a"), "{text}");
        assert!(text.contains("differs      src/lib.rs"), "{text}");
    }

    #[test]
    fn report__a_missing_branch_is_named() {
        let r = Fx::report(
            LockDrift::InSync,
            RepoDrift::Stale {
                missing_tags: vec![],
                unexpected_tags: vec![],
                missing_branches: vec!["try/side".to_string()],
                unexpected_branches: vec![],
                differing_files: vec![],
                missing_files: vec![],
                unexpected_files: vec![],
            },
        );
        assert!(r.has_drift());
        assert!(r.to_string().contains("missing branch try/side"), "{r}");
    }

    #[test]
    fn report__long_lists_are_capped() {
        // A report longer than a screen is a report nobody reads.
        let many: Vec<String> = (0..12).map(|i| format!("file{i}.rs")).collect();
        let r = Fx::report(
            LockDrift::InSync,
            RepoDrift::Stale {
                missing_tags: vec![],
                unexpected_tags: vec![],
                missing_branches: vec![],
                unexpected_branches: vec![],
                differing_files: many,
                missing_files: vec![],
                unexpected_files: vec![],
            },
        );
        let text = r.to_string();
        assert!(text.contains("file4.rs"), "{text}");
        assert!(!text.contains("file5.rs"), "{text}");
        assert!(text.contains("and 7 more"), "{text}");
    }

    #[test]
    fn site__not_configured_is_not_drift() {
        // A book that ships no site must not turn CI red, and must not print a
        // row about something it does not have.
        let r = Fx::report(LockDrift::InSync, RepoDrift::InSync);
        assert!(!r.has_drift());
        assert!(!r.to_string().contains("site"), "{r}");
    }

    #[test]
    fn site__never_published_is_not_drift_either() {
        // Absence is an honest state, the rule EPIC-04 settled.
        let mut r = Fx::report(LockDrift::InSync, RepoDrift::InSync);
        r.site = SiteDrift::NeverPublished;
        assert!(!r.has_drift());
        assert!(r.to_string().contains("never published"), "{r}");
    }

    #[test]
    fn site__a_stale_render_is_drift_and_names_the_fix() {
        // The failure this EPIC exists to catch: every link still answers 200
        // while serving last week's chapters.
        let mut r = Fx::report(LockDrift::InSync, RepoDrift::InSync);
        r.site = SiteDrift::Stale {
            rendered_from: "aaaa1111".to_string(),
            current: "bbbb2222".to_string(),
        };
        assert!(r.has_drift());
        let text = r.to_string();
        assert!(text.contains("site      STALE"), "{text}");
        assert!(text.contains("aaaa1111"), "the old digest: {text}");
        assert!(text.contains("bbbb2222"), "the new one: {text}");
        assert!(
            text.contains("publish --target html"),
            "a report that cannot be acted on gets ignored: {text}"
        );
    }

    #[test]
    fn site_drift__reads_what_the_renderer_wrote() {
        let (dir, seal) = Fx::sealed_site("sitedrift");
        let fp = "0123456789abcdef";

        assert!(matches!(
            StatusReport::site_drift(&dir, "b", fp, true, &seal),
            SiteDrift::InSync { .. }
        ));
        // A different fingerprint is stale; a different book is not ours at all.
        assert!(matches!(
            StatusReport::site_drift(&dir, "b", "fedcba9876543210", true, &seal),
            SiteDrift::Stale { .. }
        ));
        assert_eq!(
            StatusReport::site_drift(&dir, "other-book", fp, true, &seal),
            SiteDrift::NeverPublished
        );
        assert_eq!(
            StatusReport::site_drift(&dir, "b", fp, false, &seal),
            SiteDrift::NotConfigured
        );
    }

    #[test]
    fn site_drift__a_page_changed_after_the_render_is_altered() {
        // Aikido 1156678481: the marker and its plan digest still match.
        let (dir, seal) = Fx::sealed_site("sitedrift-altered");
        std::fs::write(dir.join("index.html"), "<script>evil()</script>").unwrap();
        assert_eq!(
            StatusReport::site_drift(&dir, "b", "0123456789abcdef", true, &seal),
            SiteDrift::Altered
        );
    }

    #[test]
    fn site_drift__a_render_with_no_seal_is_unsealed() {
        let (dir, _) = Fx::sealed_site("sitedrift-unsealed");
        let elsewhere = crate::seal::SiteSeal::at(dir.with_extension("other-records"));
        assert_eq!(
            StatusReport::site_drift(&dir, "b", "0123456789abcdef", true, &elsewhere),
            SiteDrift::Unsealed
        );
    }

    #[test]
    fn needs_render__is_true_exactly_when_a_new_render_is_the_fix() {
        let stale = SiteDrift::Stale {
            rendered_from: "a".to_string(),
            current: "b".to_string(),
        };
        for site in [stale, SiteDrift::Altered, SiteDrift::Unsealed] {
            assert!(site.needs_render(), "{site:?}");
        }
        let in_sync = SiteDrift::InSync {
            files: 1,
            digest: "d".to_string(),
        };
        for site in [SiteDrift::NotConfigured, SiteDrift::NeverPublished, in_sync] {
            assert!(!site.needs_render(), "{site:?}");
        }
    }

    #[test]
    fn site__altered_and_unsealed_are_drift_and_name_the_fix() {
        for site in [SiteDrift::Altered, SiteDrift::Unsealed] {
            let mut r = Fx::report(LockDrift::InSync, RepoDrift::InSync);
            r.site = site;
            assert!(r.has_drift());
            let text = r.to_string();
            assert!(text.contains("publish --target html"), "{text}");
        }
    }
}
