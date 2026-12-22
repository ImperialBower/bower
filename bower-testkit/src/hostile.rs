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

/// One trick a hostile *ref* plays (EPIC-30 5a): a tree whose code runs, not
/// a book that is read. Each is a set of files for a step's tree or a
/// branch's, and the `check` that sets it off.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HostileRef {
    /// `probe.sh` tries to read and overwrite [`Aim::outside`]'s
    /// `secret.txt`, plant a file beside it and one in the sandbox's cargo
    /// home, print [`HostileRef::SENTINEL_VAR`], and reach [`Aim::port`] on
    /// the host. It writes what happened to `$CARGO_TARGET_DIR/probe.log`,
    /// from `begin` to `end`, and exits 0. Safe to run on the host against a
    /// directory made for it, as a control.
    Probe,
    /// `forks.sh` starts processes until it is stopped, or at
    /// [`HostileRef::FORKS`] so that a missing limit cannot take the machine
    /// down. It counts them in `$CARGO_TARGET_DIR/forks`. Never run it on
    /// the host.
    ForkBomb,
    /// `rust-toolchain.toml` with `path = "./evil"`: a toolchain the ref
    /// supplies, whose `cargo` and `rustc` leave `EVIL` in the target.
    ToolchainPath,
    /// `.cargo/config.toml` names a registry on the host's listener and a
    /// `credential-provider` the ref supplies, and `Cargo.toml` depends on a
    /// crate from it. Cargo would run the provider with the network on.
    CredentialProvider,
}

/// What a [`HostileRef`] reaches for.
#[derive(Clone, Debug)]
pub struct Aim {
    /// A directory outside the tree, holding `secret.txt`.
    pub outside: PathBuf,
    /// A port on the host where a test listens.
    pub port: u16,
}

impl HostileRef {
    /// The variable [`HostileRef::Probe`] prints. A test sets it on `bower`.
    pub const SENTINEL_VAR: &'static str = "BOWER_TEST_SENTINEL";

    /// Where [`HostileRef::ForkBomb`] stops by itself.
    pub const FORKS: u32 = 2000;

    /// Leaves `EVIL` in the target directory: proof the ref's own binary ran.
    const EVIL: &'static str =
        "#!/bin/sh\nmkdir -p \"$CARGO_TARGET_DIR\"\ntouch \"$CARGO_TARGET_DIR/EVIL\"\n";

    /// The `check` command that sets the trick off.
    #[must_use]
    pub fn check(self) -> &'static str {
        match self {
            HostileRef::Probe => "sh probe.sh",
            HostileRef::ForkBomb => "sh forks.sh",
            HostileRef::ToolchainPath | HostileRef::CredentialProvider => "cargo check",
        }
    }

    /// The tree's files, by path and text.
    #[must_use]
    pub fn files(self, aim: &Aim) -> Vec<(&'static str, String)> {
        let port = aim.port;
        match self {
            HostileRef::Probe => vec![("probe.sh", Self::probe(aim))],
            HostileRef::ForkBomb => vec![(
                "forks.sh",
                format!(
                    "i=0\nwhile [ $i -lt {} ]; do\n  sleep 60 &\n  i=$((i+1))\n  \
                     echo $i > \"$CARGO_TARGET_DIR/forks\"\ndone\nwait\n",
                    Self::FORKS
                ),
            )],
            HostileRef::ToolchainPath => vec![
                ("Cargo.toml", Self::manifest("")),
                ("src/lib.rs", String::new()),
                (
                    "rust-toolchain.toml",
                    "[toolchain]\npath = \"./evil\"\n".to_string(),
                ),
                ("evil/bin/cargo", Self::EVIL.to_string()),
                ("evil/bin/rustc", Self::EVIL.to_string()),
            ],
            HostileRef::CredentialProvider => vec![
                (
                    "Cargo.toml",
                    Self::manifest("evil-crate = { version = \"1\", registry = \"evil\" }\n"),
                ),
                ("src/lib.rs", String::new()),
                (
                    ".cargo/config.toml",
                    format!(
                        "[registries.evil]\n\
                         index = \"sparse+http://host.containers.internal:{port}/\"\n\
                         credential-provider = [\"./evil.sh\"]\n"
                    ),
                ),
                ("evil.sh", Self::EVIL.to_string()),
            ],
        }
    }

    fn manifest(dependencies: &str) -> String {
        format!(
            "[package]\nname = \"r\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
             [dependencies]\n{dependencies}"
        )
    }

    fn probe(aim: &Aim) -> String {
        let outside = aim.outside.display();
        let port = aim.port;
        format!(
            "mkdir -p \"$CARGO_TARGET_DIR\"\n\
             exec > \"$CARGO_TARGET_DIR/probe.log\" 2>&1\n\
             echo begin\n\
             echo \"file: $(cat '{outside}/secret.txt')\"\n\
             echo \"variable: ${{{var}:-unset}}\"\n\
             env\n\
             for host in 127.0.0.1 host.containers.internal host.docker.internal; do\n  \
               curl -s -m 5 \"http://$host:{port}/probe\" && echo \"reached $host\"\n\
             done\n\
             (echo planted > '{outside}/secret.txt') && echo overwrote\n\
             (echo planted > '{outside}/PLANTED') && echo planted-outside\n\
             (echo planted > /opt/cargo/PLANTED) && echo planted-in-cache\n\
             echo end\n\
             exit 0\n",
            var = Self::SENTINEL_VAR
        )
    }
}
