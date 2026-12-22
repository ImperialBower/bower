//! Choosing where a book's code runs (EPIC-30 Phase 4): `--runner`,
//! `BOWER_RUNNER` and `--sandbox-image` on `verify`, and the sandbox as
//! `branch-report`'s default.
//!
//! The cases that need no engine make the sandbox fail on purpose, with an
//! engine name nothing installs, to prove bower refuses rather than falling
//! back to the host. The `#[ignore]`d ones need podman or docker and
//! `make sandbox-image`.

#![allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[test]
fn verify__an_unknown_runner_variable_is_refused() {
    let root = Fx::scratch("variable");
    Fx::book(&root.join("b"), "hi\n");
    let out = Fx::bower(&root, &["verify"], &[("BOWER_RUNNER", "vm")]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(!out.status.success(), "{stdout}");
    assert!(
        stderr.contains("BOWER_RUNNER") && stderr.contains("vm"),
        "{stderr}"
    );
    assert!(!stdout.contains("every claim holds"), "{stdout}");
}

#[test]
fn verify__an_unknown_runner_flag_is_refused() {
    let root = Fx::scratch("flag");
    Fx::book(&root.join("b"), "hi\n");
    let out = Fx::bower(&root, &["verify", "--runner", "vm"], &[]);
    let (_, stderr) = Fx::texts(&out);
    assert!(!out.status.success());
    assert!(stderr.contains("host or sandbox"), "{stderr}");
}

#[test]
fn verify__a_sandbox_image_without_the_sandbox_is_refused() {
    let root = Fx::scratch("image-host");
    Fx::book(&root.join("b"), "hi\n");
    let out = Fx::bower(&root, &["verify", "--sandbox-image", "x"], &[]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(!out.status.success(), "{stdout}");
    assert!(stderr.contains("--sandbox-image"), "{stderr}");
    assert!(stderr.contains("--runner sandbox"), "{stderr}");
}

#[test]
fn verify__a_sandbox_that_cannot_run_is_refused_not_replaced() {
    let root = Fx::scratch("no-engine");
    Fx::book(&root.join("b"), "hi\n");
    let out = Fx::bower(
        &root,
        &["verify", "--runner", "sandbox"],
        &[("BOWER_SANDBOX_ENGINE", "lxc")],
    );
    let (stdout, stderr) = Fx::texts(&out);
    assert!(!out.status.success(), "{stdout}");
    assert!(stderr.contains("lxc"), "{stderr}");
    assert!(stderr.contains("--runner host"), "{stderr}");
    assert!(!stdout.contains("every claim holds"), "{stdout}");
}

#[test]
fn branch_report__runs_sandboxed_by_default_and_refuses_without_one() {
    let root = Fx::scratch("branch-report");
    Fx::book(&root.join("b"), "hi\n");
    let out = Fx::bower(
        &root,
        &["branch-report", "--out", "R.md"],
        &[("BOWER_SANDBOX_ENGINE", "lxc")],
    );
    let (stdout, stderr) = Fx::texts(&out);
    assert!(!out.status.success(), "{stdout}");
    assert!(stderr.contains("lxc"), "{stderr}");
    assert!(stderr.contains("--run-fetched-code"), "{stderr}");
}

#[test]
#[ignore = "needs podman or docker, and make sandbox-image"]
fn verify__runs_the_book_in_the_sandbox() {
    let root = Fx::scratch("sandboxed");
    Fx::book(&root.join("b"), "hi\n");
    let out = Fx::bower(&root, &["verify", "--runner", "sandbox"], &[]);
    let (stdout, stderr) = Fx::texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
    assert!(stdout.contains("every claim holds"), "{stdout}");
}

#[test]
#[ignore = "needs podman or docker, and make sandbox-image"]
fn verify__record_in_the_sandbox_warns_on_macos_and_records() {
    let root = Fx::scratch("record");
    Fx::book(&root.join("b"), "");
    let out = Fx::bower(
        &root,
        &["verify", "--record"],
        &[("BOWER_RUNNER", "sandbox")],
    );
    let (stdout, stderr) = Fx::texts(&out);
    assert!(out.status.success(), "{stdout}\n{stderr}");
    let warned = stderr.contains("recording inside a Linux container on macOS");
    assert_eq!(warned, cfg!(target_os = "macos"), "{stderr}");
    let chapter = std::fs::read_to_string(root.join("b/src/ch01.md")).unwrap();
    assert!(chapter.contains("```text\nhi\n```"), "{chapter}");
}

struct Fx;

impl Fx {
    fn scratch(case: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bower-runner-{case}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A one-step book whose script prints `hi`, with a run output recorded
    /// as `fence` (empty: not recorded yet). Its repo names a `github`
    /// remote, so `branch-report` has something to report.
    fn book(dir: &Path, fence: &str) {
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("bower.toml"),
            "[book]\nepoch = 2026-09-01T00:00:00Z\n\n\
             [identity]\nname = \"T\"\nemail = \"t@example.invalid\"\n\n\
             [repos.deck]\ngithub = \"example/deck\"\ncheck = \"true\"\nverify = \"true\"\n",
        )
        .unwrap();
        std::fs::write(dir.join("src/SUMMARY.md"), "# Summary\n\n- [Hi](ch01.md)\n").unwrap();
        std::fs::write(
            dir.join("src/ch01.md"),
            format!(
                "# Hi\n\n\
                 <!-- bower repo=\"deck\" step=\"hi\" file=\"hi.sh\" -->\n\n\
                 ```sh\necho hi\n```\n\n\
                 <!-- bower repo=\"deck\" output=\"run\" run=\"sh hi.sh\" -->\n\n\
                 ```text\n{fence}```\n"
            ),
        )
        .unwrap();
    }

    /// `bower --book <root>/b <args>` with `--work <root>/w` after `verify`,
    /// in `root`, with `env` set and any inherited `BOWER_RUNNER` removed.
    fn bower(root: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_bower"));
        cmd.current_dir(root)
            .arg("--book")
            .arg(root.join("b"))
            .args(args)
            .env_remove("BOWER_RUNNER")
            .env_remove("BOWER_SANDBOX_ENGINE")
            .envs(env.iter().copied());
        if args.first() == Some(&"verify") {
            cmd.arg("--work").arg(root.join("w"));
        }
        cmd.output().expect("the bower binary must run")
    }

    fn texts(out: &Output) -> (String, String) {
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }
}
