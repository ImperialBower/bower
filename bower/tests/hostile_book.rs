//! EPIC-29 6a: every hostile book from `bower_testkit::hostile`, through
//! every command that reads a book. Each command refuses the book, or has
//! nothing to refuse; either way it prints no raw control byte, and nothing
//! under the test's root changes outside the command's own output directory.
//! That root holds the book, the victim it aims at, and the `HOME`, cache
//! and temp directories the command runs with.

#![cfg(unix)]
#![allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]

use bower_testkit::hostile::{Entry, Hostile, HostileBook, Snapshot};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[test]
fn hostile_book__every_command_refuses_or_escapes() {
    for hostile in Hostile::ALL {
        for cmd in Cmd::ALL {
            Fx::run_case(hostile, cmd);
        }
    }
}

#[test]
fn hostile_book__the_honest_twin_passes_every_command_that_needs_no_tools() {
    // Without this, a typo in the fixture would make every hostile book fail
    // for the typo, and the refusals above would prove nothing.
    for cmd in [Cmd::Build, Cmd::Verify, Cmd::Status] {
        let root = Fx::scratch(&format!("honest-{cmd:?}"));
        let book = HostileBook::honest(&root).unwrap();
        let (args, _) = cmd.args(&root);
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = Fx::bower(&root, &book.book, &args);
        assert!(
            out.status.success(),
            "honest {cmd:?} failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn hostile_book__a_control_title_is_shown_escaped_not_stripped() {
    // Stripping would also pass the no-control-byte check; the escaped form
    // proves the title reached the message and was made safe.
    let root = Fx::scratch("escaped");
    let book = Hostile::ControlTitle.write(&root).unwrap();
    let out = Fx::bower(&root, &book.book, &["status"]);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("\\x1b]0;pwned\\x07"), "{stderr}");
}

/// A command that reads a book.
#[derive(Clone, Copy, Debug)]
enum Cmd {
    Build,
    Verify,
    Status,
    Publish,
}

/// What a command must do with a hostile book.
#[derive(Clone, Copy, Debug)]
enum Expect {
    /// Fail, with this text in its error.
    Refuses(&'static str),
    /// It reads only what the trick does not touch. The `.git` path is a
    /// directive's target, and `status` and `publish` replay no repo tree.
    Harmless,
}

impl Cmd {
    const ALL: [Cmd; 4] = [Cmd::Build, Cmd::Verify, Cmd::Status, Cmd::Publish];

    /// The arguments, and the directory the command may write, if any.
    fn args(self, root: &Path) -> (Vec<String>, Option<PathBuf>) {
        let at = |name: &str, flag: &str, pre: &[&str]| {
            let dir = root.join(name);
            let mut args: Vec<String> = pre.iter().map(ToString::to_string).collect();
            args.push(flag.to_string());
            args.push(dir.display().to_string());
            (args, Some(dir))
        };
        match self {
            Cmd::Build => at("out", "-o", &["build"]),
            Cmd::Verify => at("work", "--work", &["verify"]),
            Cmd::Status => (vec!["status".to_string()], None),
            Cmd::Publish => at("site", "-o", &["publish", "--target", "html"]),
        }
    }

    fn expect(self, hostile: Hostile) -> Expect {
        match (hostile, self) {
            (Hostile::LinkOut | Hostile::LinkCycle, _) => Expect::Refuses("symbolic link"),
            (Hostile::GitPath, Cmd::Build | Cmd::Verify) => {
                Expect::Refuses("writes into a `.git` directory")
            }
            (Hostile::GitPath, Cmd::Status | Cmd::Publish) => Expect::Harmless,
            (Hostile::ControlTitle, _) => Expect::Refuses("has no chapter under it"),
            (Hostile::DotDotRepo, _) => Expect::Refuses("repo name \"..\""),
        }
    }
}

struct Fx;

impl Fx {
    fn run_case(hostile: Hostile, cmd: Cmd) {
        let case = format!("{}-{cmd:?}", hostile.name());
        let root = Fx::scratch(&case);
        let book = hostile.write(&root).unwrap();
        let (args, output_dir) = cmd.args(&root);
        let skip: Vec<&Path> = output_dir.iter().map(PathBuf::as_path).collect();
        let before = HostileBook::snapshot(&root, &skip).unwrap();

        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = Fx::bower(&root, &book.book, &args);

        let stderr = String::from_utf8_lossy(&out.stderr);
        if let Expect::Refuses(why) = cmd.expect(hostile) {
            assert!(!out.status.success(), "{case}: succeeded\n{stderr}");
            assert!(
                stderr.contains(why),
                "{case}: expected `{why}`, got\n{stderr}"
            );
        }
        for (stream, bytes) in [("stdout", &out.stdout), ("stderr", &out.stderr)] {
            assert!(
                !bytes.iter().any(|&b| Fx::is_control(b)),
                "{case}: a raw control byte on {stream}:\n{}",
                String::from_utf8_lossy(bytes).escape_debug()
            );
        }
        let after = HostileBook::snapshot(&root, &skip).unwrap();
        let changed: Vec<String> = before
            .changes(&after)
            .into_iter()
            .filter(|c| !Fx::allowed(c, &after))
            .collect();
        assert!(
            changed.is_empty(),
            "{case}: changed outside its output:\n{}",
            changed.join("\n")
        );
    }

    /// A command may create its own directories in the user cache
    /// (`status` opens the site seals whether or not the book has a site),
    /// but no file in them.
    fn allowed(change: &str, after: &Snapshot) -> bool {
        change.strip_prefix("+ ").is_some_and(|path| {
            path.starts_with("cache/bower") && after.0.get(Path::new(path)) == Some(&Entry::Dir)
        })
    }

    fn is_control(b: u8) -> bool {
        (b < 0x20 && b != b'\n' && b != b'\t') || b == 0x7f
    }

    /// A fresh root, with the `HOME`, cache and temp directories a command
    /// runs with inside it.
    fn scratch(case: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("bower-hostile-{case}"));
        let _ = std::fs::remove_dir_all(&root);
        for dir in ["home", "cache", "tmp"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        root
    }

    fn bower(root: &Path, book: &Path, args: &[&str]) -> Output {
        // mdbook-bower beside bower, so `publish` is judged on the book and
        // not on whether the preprocessor is installed.
        let bin = Path::new(env!("CARGO_BIN_EXE_bower")).parent().unwrap();
        let path = std::env::join_paths(std::iter::once(bin.to_path_buf()).chain(
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()),
        ))
        .unwrap();
        Command::new(env!("CARGO_BIN_EXE_bower"))
            .arg("--book")
            .arg(book)
            .args(args)
            .env("HOME", root.join("home"))
            .env("XDG_CACHE_HOME", root.join("cache"))
            .env("TMPDIR", root.join("tmp"))
            .env("PATH", path)
            .output()
            .expect("the bower binary must run")
    }
}
