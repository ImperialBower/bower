//! `output="run"`: what a program prints, verified.
//!
//! Throwaway books in a temp directory. Most cases set `check` and `verify` to
//! `true` and write their programs as `sh` scripts, so they never wait on a
//! compiler. The one case that is about Cargo examples is at the end of this
//! file.

#![allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The middle line changes on every run: a shell's process id.
const DEAL: &str = "echo \"Deck created with 52 cards.\"\necho \"Card 1: $$\"\necho \"Remaining cards in deck: 51\"\n";

#[test]
fn run__an_elided_recording_holds() {
    let root = Fx::scratch("holds");
    Fx::book(
        &root.join("b"),
        "",
        &Fx::chapter(
            DEAL,
            "sh deal.sh",
            "Deck created with 52 cards.\n[...]\nRemaining cards in deck: 51\n",
        ),
    );
    let out = Fx::verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("ok   output=run"), "{stdout}");
    assert!(stdout.contains("$ sh deal.sh"), "{stdout}");
    assert!(stdout.contains("every claim holds"), "{stdout}");
}

#[test]
fn run__drift_fails_and_names_the_command() {
    let root = Fx::scratch("drift");
    Fx::book(
        &root.join("b"),
        "",
        &Fx::chapter(
            DEAL,
            "sh deal.sh",
            "Deck created with 52 cards.\n[...]\nRemaining cards in deck: 50\n",
        ),
    );
    let out = Fx::verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(!out.status.success(), "{stdout}");
    assert!(stdout.contains("drft output=run"), "{stdout}");
    assert!(
        stderr.contains("the `sh deal.sh` output of step `deal` has drifted"),
        "{stderr}"
    );
    assert!(stderr.contains("if the program is right"), "{stderr}");
}

#[test]
fn run__exit_status_is_not_a_claim() {
    let root = Fx::scratch("exit");
    Fx::book(
        &root.join("b"),
        "",
        &Fx::chapter("echo dealt\nexit 3\n", "sh deal.sh", "dealt\n"),
    );
    let out = Fx::verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("ok   output=run"), "{stdout}");
}

#[test]
fn run__a_broken_claim_leaves_the_run_unjudged() {
    // `verify = "true"` passes, so a `test_fail` claim is false.
    let root = Fx::scratch("unjudged");
    let text = Fx::chapter(DEAL, "sh deal.sh", "not what it prints\n")
        .replace("file=\"deal.sh\"", "file=\"deal.sh\" expect=\"test_fail\"");
    Fx::book(&root.join("b"), "", &text);
    let out = Fx::verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(!out.status.success(), "{stdout}");
    assert!(stdout.contains("skip output=run"), "{stdout}");
    assert!(!stderr.contains("has drifted"), "{stderr}");
}

/// `--record` never writes a REPL transcript (only the author can place
/// replies between inputs), so a drifted one must still fail the run.
#[test]
fn record__a_drifted_transcript_still_fails() {
    let root = Fx::scratch("record-repl");
    let b = root.join("b");
    Fx::book(
        &b,
        "",
        "# Greet\n\n\
         <!-- bower repo=\"deck\" step=\"greet\" file=\"greet.sh\" -->\n\n\
         ```sh\nwhile read name; do echo \"Hi, $name!\"; done\n```\n\n\
         <!-- bower repo=\"deck\" repl=\"sh greet.sh\" -->\n\n\
         ```text\n> Ada\nHello, Ada!\n```\n",
    );
    let out = Fx::verify(&b, &root.join("w"), &["--record"]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(!out.status.success(), "{stdout}\n{stderr}");
    assert!(!stdout.contains("every claim holds"), "{stdout}");
    assert!(stderr.contains("transcript"), "{stderr}");
    assert!(stderr.contains("has drifted"), "{stderr}");
}

#[test]
fn run__record_fills_an_empty_fence() {
    let root = Fx::scratch("record");
    let b = root.join("b");
    Fx::book(
        &b,
        "",
        &Fx::chapter("echo \"Deck created with 52 cards.\"\n", "sh deal.sh", ""),
    );
    let out = Fx::verify(&b, &root.join("w"), &["--record"]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
    let ch = std::fs::read_to_string(b.join("src").join("ch01.md")).unwrap();
    assert!(
        ch.contains("```text\nDeck created with 52 cards.\n```"),
        "{ch}"
    );
    let again = Fx::verify(&b, &root.join("w"), &[]);
    assert!(again.status.success(), "{}", Fx::texts(&again).1);
}

#[test]
fn run__a_hung_program_times_out_and_is_never_recorded() {
    let root = Fx::scratch("timeout");
    let b = root.join("b");
    Fx::book(
        &b,
        "timeout = 1\n",
        &Fx::chapter("echo started\nexec sleep 30\n", "sh deal.sh", ""),
    );
    let before = std::fs::read_to_string(b.join("src").join("ch01.md")).unwrap();
    for extra in [&[][..], &["--record"][..]] {
        let out = Fx::verify(&b, &root.join("w"), extra);
        let (stdout, stderr) = Fx::texts(&out);
        assert!(!out.status.success(), "{extra:?}: {stdout}");
        assert!(stdout.contains("time output=run"), "{stdout}");
        assert!(stderr.contains("ran past the timeout"), "{stderr}");
    }
    let after = std::fs::read_to_string(b.join("src").join("ch01.md")).unwrap();
    assert_eq!(before, after, "a timed-out run must never be recorded");
}

#[test]
fn run__no_shell_means_a_pipe_is_an_argument() {
    // `sh deal.sh | wc -l` runs `sh` with arguments `deal.sh`, `|`, `wc`,
    // `-l`: the script's own output, not a line count.
    let root = Fx::scratch("noshell");
    Fx::book(
        &root.join("b"),
        "",
        &Fx::chapter(
            "echo \"Deck created with 52 cards.\"\n",
            "sh deal.sh | wc -l",
            "Deck created with 52 cards.\n",
        ),
    );
    let out = Fx::verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("ok   output=run"), "{stdout}");
}

#[test]
fn run__a_missing_program_is_named() {
    let root = Fx::scratch("missing");
    Fx::book(
        &root.join("b"),
        "",
        &Fx::chapter("echo hi\n", "no-such-program-bower", "hi\n"),
    );
    let out = Fx::verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(!out.status.success(), "{stdout}");
    assert!(stderr.contains("no-such-program-bower"), "{stderr}");
}

#[test]
fn run__stdin_is_empty() {
    let root = Fx::scratch("stdin");
    Fx::book(
        &root.join("b"),
        "timeout = 5\n",
        &Fx::chapter("read line\necho \"got:$line\"\n", "sh deal.sh", "got:\n"),
    );
    let out = Fx::verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("ok   output=run"), "{stdout}");
}

#[test]
fn examples__all_targets_catches_the_broken_one_and_runs_the_fix() {
    let root = Fx::scratch("examples-all-targets");
    Fx::cargo_book(&root.join("b"), "cargo check --all-targets");
    let out = Fx::verify(&root.join("b"), &root.join("w"), &[]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("$ cargo run -q --example card"), "{stdout}");
}

#[test]
fn examples__plain_cargo_check_misses_the_broken_one() {
    // Plain `cargo check` skips `examples/`; `cargo test` builds them. The
    // `compile_fail` claim is then reported false — loud, which is why books
    // with examples set `--all-targets`.
    let root = Fx::scratch("examples-plain-check");
    Fx::cargo_book(&root.join("b"), "cargo check");
    let out = Fx::verify(&root.join("b"), &root.join("w"), &["--step", "gemini"]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(!out.status.success(), "{stdout}");
    assert!(
        stderr.contains("step `gemini` claims `compile_fail`, but"),
        "{stderr}"
    );
}

#[test]
fn run__a_bad_command_is_reported_at_its_block_and_the_rest_still_records() {
    // A `run=` typo is book content: it is reported where it is written, and
    // it does not throw away the rest of the run.
    let root = Fx::scratch("bad-command");
    let b = root.join("b");
    Fx::book(
        &b,
        "",
        concat!(
            "# Deal\n\n",
            "<!-- bower repo=\"deck\" step=\"one\" file=\"one.sh\" -->\n\n",
            "```sh\necho one\n```\n\n",
            "<!-- bower repo=\"deck\" output=\"run\" run=\"sh one.sh\" -->\n\n",
            "```text\n```\n\n",
            "<!-- bower repo=\"deck\" step=\"two\" file=\"two.sh\" -->\n\n",
            "```sh\necho two\n```\n\n",
            "<!-- bower repo=\"deck\" output=\"run\" run=\"shh two.sh\" -->\n\n",
            "```text\n```\n",
        ),
    );
    let out = Fx::verify(&b, &root.join("w"), &["--jobs", "1", "--record"]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(!out.status.success(), "{stdout}");
    assert!(
        stderr.contains("src/ch01.md:20: the `shh two.sh` output of step `two` could not start"),
        "{stderr}"
    );
    assert!(stderr.contains("shh"), "{stderr}");
    let ch = std::fs::read_to_string(b.join("src").join("ch01.md")).unwrap();
    assert!(
        ch.contains("```text\none\n```"),
        "step one must still record:\n{ch}"
    );
}

struct Fx;

impl Fx {
    fn scratch(case: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bower-run-{case}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// A one-chapter book feeding repo `deck`. `repo_extra` lands under
    /// `[repos.deck]`, after `check` and `verify`.
    fn book(dir: &Path, repo_extra: &str, chapter: &str) {
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("bower.toml"),
            format!(
                "[book]\nepoch = 2026-09-01T00:00:00Z\n\n\
                 [identity]\nname = \"T\"\nemail = \"t@example.invalid\"\n\n\
                 [repos.deck]\ncheck = \"true\"\nverify = \"true\"\n{repo_extra}"
            ),
        )
        .unwrap();
        std::fs::write(
            dir.join("src").join("SUMMARY.md"),
            "# Summary\n\n- [Deal](ch01.md)\n",
        )
        .unwrap();
        std::fs::write(dir.join("src").join("ch01.md"), chapter).unwrap();
    }

    /// A step `deal` writing `deal.sh` with `script`, then one run output.
    fn chapter(script: &str, run: &str, fence: &str) -> String {
        format!(
            "# Deal\n\n\
             <!-- bower repo=\"deck\" step=\"deal\" file=\"deal.sh\" -->\n\n\
             ```sh\n{script}```\n\n\
             <!-- bower repo=\"deck\" output=\"run\" run=\"{run}\" -->\n\n\
             ```text\n{fence}```\n"
        )
    }

    fn verify(book: &Path, work: &Path, extra: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_bower"))
            .arg("--book")
            .arg(book)
            .arg("verify")
            .arg("--work")
            .arg(work)
            .args(extra)
            .output()
            .expect("the bower binary must run")
    }

    fn texts(out: &Output) -> (String, String) {
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    /// The case the feature exists for: a Cargo example that does not compile,
    /// fixed, then run. Real cargo, two tiny builds.
    fn cards_chapter() -> String {
        let broken = "#[derive(Clone, Copy)]\nenum Suit { Clubs, Spades }\n\nfn symbol(s: Suit) -> char {\n    match s {\n        Suit.Clubs => '♣',\n        Suit.Spades => '♠',\n    }\n}\n\nfn main() {\n    println!(\"{}{}\", symbol(Suit::Clubs), symbol(Suit::Spades));\n}\n";
        let fixed = broken.replace("Suit.", "Suit::");
        format!(
            "# Cards\n\n\
             <!-- bower repo=\"deck\" step=\"crate\" file=\"Cargo.toml\" -->\n\n\
             ```toml\n[package]\nname = \"deck\"\nversion = \"0.1.0\"\nedition = \"2024\"\n```\n\n\
             <!-- bower repo=\"deck\" step=\"crate\" file=\"src/lib.rs\" -->\n\n\
             ```rust\n//! A deck.\n```\n\n\
             <!-- bower repo=\"deck\" step=\"gemini\" file=\"examples/card.rs\" expect=\"compile_fail\" -->\n\n\
             ```rust\n{broken}```\n\n\
             <!-- bower repo=\"deck\" output=\"check\" -->\n\n\
             ```text\n[...]\nerror: expected a pattern, found an expression\n[...]\n```\n\n\
             <!-- bower repo=\"deck\" step=\"fixed\" file=\"examples/card.rs\" op=\"replace\" -->\n\n\
             ```rust\n{fixed}```\n\n\
             <!-- bower repo=\"deck\" output=\"run\" run=\"cargo run -q --example card\" -->\n\n\
             ```text\n♣♠\n```\n"
        )
    }

    /// `Self::book()` with real cargo commands instead of `true`.
    fn cargo_book(dir: &Path, check: &str) {
        Self::book(dir, "", &Self::cards_chapter());
        let toml = std::fs::read_to_string(dir.join("bower.toml"))
            .unwrap()
            .replace("check = \"true\"", &format!("check = \"{check}\""))
            .replace("verify = \"true\"", "verify = \"cargo test\"");
        std::fs::write(dir.join("bower.toml"), toml).unwrap();
    }
}
