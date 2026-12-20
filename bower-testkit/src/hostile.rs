//! Hostile books (EPIC-29 6a): one book per trick an untrusted book can play,
//! written to disk at test time beside a victim directory it aims at.
//!
//! The rest of the testkit hands `bower-core` text and does no I/O. These
//! books cannot be text: a symlink, a link cycle and a repo directory named
//! `..` only exist on a filesystem, and the guards they test live in the CLI.
//! So each [`Hostile`] writes a small, otherwise honest book to
//! `<root>/book`, and the file it reaches for to `<root>/outside`.
//! [`HostileBook::snapshot`] records everything under `<root>`, so a test
//! can run a command and show that nothing outside its own output changed.
//!
//! Each book carries one trick, not all five: a book with every trick is
//! refused at the first, and would prove nothing about the other four.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

/// One trick an untrusted book plays.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Hostile {
    /// `src/a.png` is a symlink to `<root>/outside/secret.txt`. mdBook would
    /// copy what it points at into the site.
    LinkOut,
    /// `src/loop` is a symlink to `.`, its own directory. A walker that
    /// follows links never returns.
    LinkCycle,
    /// A directive writes `.git/hooks/pre-commit`, a hook that would touch
    /// `<root>/outside/PWNED` the next time anyone commits in the repo.
    GitPath,
    /// A part title in `SUMMARY.md` holds ESC and BEL: an OSC sequence that
    /// retitles the terminal, then a colour change. The part has no chapter,
    /// so bower names it in an error.
    ControlTitle,
    /// The book's repo is `[repos.".."]`. A build replays each repo into
    /// `out.join(name)` after removing it, so `..` would wipe `out`'s parent.
    DotDotRepo,
}

impl Hostile {
    /// Every hostile book, in a fixed order.
    pub const ALL: [Hostile; 5] = [
        Hostile::LinkOut,
        Hostile::LinkCycle,
        Hostile::GitPath,
        Hostile::ControlTitle,
        Hostile::DotDotRepo,
    ];

    /// A short name for test output and scratch directory names.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Hostile::LinkOut => "link-out",
            Hostile::LinkCycle => "link-cycle",
            Hostile::GitPath => "git-path",
            Hostile::ControlTitle => "control-title",
            Hostile::DotDotRepo => "dot-dot-repo",
        }
    }

    /// Write this book to `<root>/book` and its victim to `<root>/outside`.
    /// `root` must exist, and should be empty.
    ///
    /// # Errors
    ///
    /// The I/O error from writing, or `Unsupported` for a link trick off Unix.
    pub fn write(self, root: &Path) -> io::Result<HostileBook> {
        HostileBook::write(root, Some(self))
    }

    #[cfg(unix)]
    fn link(target: &Path, at: &Path) -> io::Result<()> {
        std::os::unix::fs::symlink(target, at)
    }

    #[cfg(not(unix))]
    fn link(_target: &Path, at: &Path) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("{}: symlink fixtures are Unix only", at.display()),
        ))
    }
}

/// A hostile book on disk: the book, and the directory it aims at.
#[derive(Clone, Debug)]
pub struct HostileBook {
    /// `<root>/book`, the book to pass to `bower --book`.
    pub book: PathBuf,
    /// `<root>/outside`, holding `secret.txt`. Nothing should ever change it.
    pub outside: PathBuf,
}

/// One entry in a [`Snapshot`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Entry {
    Dir,
    File(Vec<u8>),
    /// A symlink, by its target, never followed.
    Link(PathBuf),
    /// A socket, FIFO or device.
    Other,
}

/// Everything under a directory, by path relative to it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Snapshot(pub BTreeMap<PathBuf, Entry>);

impl Snapshot {
    /// The paths that differ between `self` and `after`, each with `+`
    /// (added), `-` (removed) or `~` (changed), sorted.
    #[must_use]
    pub fn changes(&self, after: &Snapshot) -> Vec<String> {
        let mut out = Vec::new();
        for (path, was) in &self.0 {
            match after.0.get(path) {
                None => out.push(format!("- {}", path.display())),
                Some(now) if now != was => out.push(format!("~ {}", path.display())),
                Some(_) => {}
            }
        }
        for path in after.0.keys().filter(|p| !self.0.contains_key(*p)) {
            out.push(format!("+ {}", path.display()));
        }
        out.sort();
        out
    }
}

impl HostileBook {
    /// The same book with no trick, written as [`Hostile::write`] writes one.
    /// It builds, verifies and reports status cleanly, which shows that a
    /// hostile book is refused for its trick and not for anything else.
    ///
    /// # Errors
    ///
    /// The I/O error from writing.
    pub fn honest(root: &Path) -> io::Result<HostileBook> {
        Self::write(root, None)
    }

    fn write(root: &Path, trick: Option<Hostile>) -> io::Result<HostileBook> {
        let book = HostileBook {
            book: root.join("book"),
            outside: root.join("outside"),
        };
        std::fs::create_dir_all(&book.outside)?;
        std::fs::write(book.outside.join("secret.txt"), "not the book's\n")?;

        let repo = if trick == Some(Hostile::DotDotRepo) {
            ".."
        } else {
            "plain"
        };
        let (file, body) = if trick == Some(Hostile::GitPath) {
            (
                ".git/hooks/pre-commit".to_string(),
                format!(
                    "#!/bin/sh\ntouch '{}'\n",
                    book.outside.join("PWNED").display()
                ),
            )
        } else {
            ("src/lib.rs".to_string(), "pub fn one() {}\n".to_string())
        };
        let summary = if trick == Some(Hostile::ControlTitle) {
            "# Summary\n\n- [One](ch01.md)\n\n# Part \u{1b}]0;pwned\u{7}\u{1b}[31mRED\n"
        } else {
            "# Summary\n\n- [One](ch01.md)\n"
        };

        let src = book.book.join("src");
        std::fs::create_dir_all(&src)?;
        std::fs::write(
            book.book.join("bower.toml"),
            format!(
                "[book]\nepoch = 2026-09-01T00:00:00Z\n\n\
                 [identity]\nname = \"T\"\nemail = \"t@example.invalid\"\n\n\
                 [repos.\"{repo}\"]\ncheck = \"true\"\nverify = \"true\"\n"
            ),
        )?;
        std::fs::write(book.book.join("book.toml"), "[book]\ntitle = \"T\"\n")?;
        std::fs::write(src.join("SUMMARY.md"), summary)?;
        std::fs::write(
            src.join("ch01.md"),
            format!(
                "# One\n\n<!-- bower repo=\"{repo}\" step=\"one\" file=\"{file}\" -->\n\n\
                 ```text\n{body}```\n"
            ),
        )?;

        match trick {
            Some(Hostile::LinkOut) => {
                Hostile::link(Path::new("../../outside/secret.txt"), &src.join("a.png"))?;
            }
            Some(Hostile::LinkCycle) => Hostile::link(Path::new("."), &src.join("loop"))?,
            _ => {}
        }
        Ok(book)
    }

    /// Every entry under `root`, never following a symlink, leaving out each
    /// directory in `skip` and everything under it.
    ///
    /// # Errors
    ///
    /// The I/O error from reading the tree.
    pub fn snapshot(root: &Path, skip: &[&Path]) -> io::Result<Snapshot> {
        let mut out = BTreeMap::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir)? {
                let path = entry?.path();
                if skip.contains(&path.as_path()) {
                    continue;
                }
                let kind = std::fs::symlink_metadata(&path)?.file_type();
                let seen = if kind.is_symlink() {
                    Entry::Link(std::fs::read_link(&path)?)
                } else if kind.is_dir() {
                    stack.push(path.clone());
                    Entry::Dir
                } else if kind.is_file() {
                    Entry::File(std::fs::read(&path)?)
                } else {
                    Entry::Other
                };
                let rel = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
                out.insert(rel, seen);
            }
        }
        Ok(Snapshot(out))
    }
}
