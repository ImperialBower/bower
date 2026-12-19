//! `bower push` — the command, and the guard.
//!
//! **No test here touches the network, ever.** The sample book declares no
//! `github` key, so driving the binary can only reach the "does not publish"
//! path; everything else is exercised through `FakeForge`, which counts calls
//! and sends nothing.

#![allow(clippy::unwrap_used, clippy::expect_used, non_snake_case)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use bower::config::BookConfig;
use bower::forge::{FakeForge, RemoteState};
use bower::loader::BookLoader;
use bower::materialize::Materialize;
use bower::push::PushPlan;
use bower::replay::Replayer;
use bower::trailers::Trailers;
use bower_core::prelude::{BookPlan, RepoPlan};

/// A fingerprint standing in for a real book's. These tests are about the
/// gate, not about what makes a render stale.
const FP: &str = "0123456789abcdef";

#[test]
fn a_book_without_a_github_key_publishes_nothing_and_says_so() {
    let book = Fx::book_that_does_not_publish("no-github-key");
    let out = Command::new(env!("CARGO_BIN_EXE_bower"))
        .arg("--book")
        .arg(&book)
        .args(["push", "-o", "/nonexistent"])
        .output()
        .expect("the bower binary must run");

    assert!(
        out.status.success(),
        "a book that does not publish is normal: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("does not publish it"), "{text}");
}

#[test]
fn the_sample_book_now_declares_a_remote() {
    // The counterweight, and the thing the old test was accidentally asserting.
    let cfg = BookConfig::load(&Fx::book_root()).unwrap();
    assert_eq!(
        cfg.repos["hello-playbook"].github.as_deref(),
        Some("abstecker/hello-playbook")
    );
}

#[test]
fn dry_run_is_the_default_and_no_flag_overrides_the_guard() {
    // Exit criterion 5, made a test rather than a promise: the help text is the
    // whole surface a user can reach, and it must offer no way past the gate.
    let out = Fx::bower(&["push", "--help"]);
    let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
    assert!(text.contains("--execute"), "{text}");
    for escape in [
        "--force",
        "--override",
        "--skip",
        "--no-verify",
        "--yes",
        "--merge-pr",
        "--close-pr",
    ] {
        assert!(
            !text.contains(escape),
            "`{escape}` would be a way around the guard: {text}"
        );
    }
}

#[test]
fn push__has_no_merge_or_close_flag() {
    // EPIC-09 Decision 22: Bower never merges or closes a PR on the forge,
    // and offers no way to.
    let out = Fx::bower(&["push", "--help"]);
    let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
    for flag in ["--merge-pr", "--close-pr", "--merge", "--close"] {
        assert!(!text.contains(flag), "`{flag}`: {text}");
    }
}

#[test]
fn a_remote_that_is_not_ours_is_refused_and_nothing_is_sent() {
    // The assertion that matters: not that a refusal was printed, but that the
    // forge was never asked to change anything.
    let (cfg, p) = Fx::sample_plan();
    let mut cfg = cfg;
    cfg.repos.get_mut("hello-playbook").unwrap().github = Some("ImperialBower/pkcore".to_string());
    let dir = Fx::built("not-ours", &p, &cfg);

    let forge = FakeForge::new(RemoteState::HasContent, None);
    let got = PushPlan::plan_push(
        &forge,
        &cfg,
        FP,
        &p,
        &dir,
        Path::new("/no-site"),
        &Fx::seal_of(Path::new("/no-site")),
        &Fx::book_root(),
    )
    .unwrap();

    let PushPlan::Blocked { reason, .. } = got else {
        panic!("expected Blocked, got {got:?}");
    };
    assert!(reason.contains("ImperialBower/pkcore"), "{reason}");
    assert!(!forge.mutated(), "{:?}", forge.calls());
}

#[test]
fn a_declared_edition_ships_its_downloads_and_the_dry_run_still_sends_nothing() {
    let (cfg, p) = Fx::sample_plan();
    let mut cfg = cfg;
    let repo = cfg.repos.get_mut("hello-playbook").unwrap();
    repo.github = Some("ImperialBower/hello-playbook".to_string());
    repo.site_branch = None;
    repo.assets = Some(PathBuf::from("published"));
    cfg.version = Some("0.1.0".to_string());

    // The book's own fixture, so the test does not depend on anyone having run
    // `make pdf` — and does not write into the real book to get there.
    // Named `hello-playbook`, because the marker every blob carries is the
    // book's *directory* name — a copy under any other name reads as a
    // different book and the repository looks stale.
    let root = Fx::scratch("release-book").join("hello-playbook");
    Fx::copy_dir(&Fx::book_root(), &root);
    let published = root.join("published");
    // The copy brings the real book's `published/` with it, so emptying it is
    // what makes the sentence above true rather than lucky. It used to be
    // lucky: the fixture names collided with the rendered ones and overwrote
    // them, and the day rendered artifacts started carrying their version the
    // collision stopped happening and this test counted four assets.
    let _ = std::fs::remove_dir_all(&published);
    std::fs::create_dir_all(&published).unwrap();
    for name in [
        "hello-playbook_0.1.0.epub",
        "hello-playbook_0.1.0.pdf",
        "body.typ",
    ] {
        std::fs::write(published.join(name), "x").unwrap();
    }
    let dir = Fx::built("release-repo", &p, &cfg);

    let steps = format!("# Steps\n\n{}\n", Trailers::marker_line("hello-playbook"));
    let forge = FakeForge::new(RemoteState::HasContent, Some(steps));
    let got = PushPlan::plan_push(
        &forge,
        &cfg,
        FP,
        &p,
        &dir,
        Path::new("/no-site"),
        &Fx::seal_of(Path::new("/no-site")),
        &root,
    )
    .unwrap();

    let PushPlan::Ready { release, .. } = got else {
        panic!("expected Ready, got {got:?}");
    };
    let release = release.expect("a version plus artifacts is a release");
    assert_eq!(release.tag, "v0.1.0");
    assert_eq!(
        release.assets.len(),
        2,
        "the epub and the pdf, and nothing else: {:?}",
        release.assets
    );
    assert!(release.notes.contains("32 steps"), "{}", release.notes);
    // Deciding is not doing — and on this trait a release counts as doing.
    assert!(!forge.mutated(), "{:?}", forge.calls());
    assert!(forge.releases().is_empty(), "nothing may be uploaded");
}

#[test]
fn our_own_remote_is_ready_and_the_dry_run_still_sends_nothing() {
    let (cfg, p) = Fx::sample_plan();
    let mut cfg = cfg;
    cfg.repos.get_mut("hello-playbook").unwrap().github =
        Some("ImperialBower/hello-playbook".to_string());
    // This test is about the code branch. Say so, rather than inheriting
    // whatever the live sample book happens to declare today. `assets` joins
    // `site_branch` here for the same reason and by the same route: the sample
    // book started declaring one, and `make clean` empties the directory it
    // names, so a test that inherited it would pass or fail on whether someone
    // had run `make pdf` lately.
    cfg.repos.get_mut("hello-playbook").unwrap().site_branch = None;
    cfg.repos.get_mut("hello-playbook").unwrap().assets = None;
    let dir = Fx::built("ours", &p, &cfg);

    let steps = format!("# Steps\n\n{}\n", Trailers::marker_line("hello-playbook"));
    let forge = FakeForge::new(RemoteState::HasContent, Some(steps));
    let got = PushPlan::plan_push(
        &forge,
        &cfg,
        FP,
        &p,
        &dir,
        Path::new("/no-site"),
        &Fx::seal_of(Path::new("/no-site")),
        &Fx::book_root(),
    )
    .unwrap();

    let PushPlan::Ready { tags, create, .. } = got else {
        panic!("expected Ready, got {got:?}");
    };
    assert_eq!(tags, 41, "32 step tags plus 9 chapter-end tags");
    assert!(!create, "the remote already exists");
    // Deciding is not doing.
    assert!(!forge.mutated(), "{:?}", forge.calls());
}

struct Fx;

impl Fx {
    /// The seal store a site rendered by `rendered` was sealed in: beside
    /// it, never the user's own cache.
    fn seal_of(site: &Path) -> bower::seal::SiteSeal {
        bower::seal::SiteSeal::at(site.parent().unwrap_or(site).join("records"))
    }

    fn book_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("books")
            .join("hello-playbook")
    }

    fn scratch(case: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bower-pushtest-{case}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn bower(args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_bower"))
            .arg("--book")
            .arg(Self::book_root())
            .args(args)
            .output()
            .expect("the bower binary must run")
    }

    fn sample_plan() -> (BookConfig, RepoPlan) {
        let cfg = BookConfig::load(&Self::book_root()).unwrap();
        let book = BookLoader::new(&Self::book_root()).load().unwrap();
        let mut resolved = BookPlan::resolve(&book, &cfg.catalog()).unwrap();
        (cfg, resolved.repos.remove(0))
    }

    /// A repository shaped like `bower build`'s output, without running git.
    fn built(case: &str, p: &RepoPlan, cfg: &BookConfig) -> PathBuf {
        let dir = Self::scratch(case);
        std::fs::create_dir_all(&dir).unwrap();
        let tags = dir.join(".git").join("refs").join("tags");
        std::fs::create_dir_all(&tags).unwrap();
        for tag in Replayer::expected_tags(p) {
            std::fs::write(tags.join(tag), "0\n").unwrap();
        }
        for branch in Replayer::expected_branches(p) {
            let head = dir.join(".git").join("refs").join("heads").join(&branch);
            std::fs::create_dir_all(head.parent().unwrap()).unwrap();
            std::fs::write(head, "0\n").unwrap();
        }
        let name = Replayer::book_name(&Self::book_root(), &p.repo.0);
        let scaffold = Replayer::scaffolding(cfg, &Self::book_root(), &p.repo.0).unwrap();
        Materialize::write_files(&dir, &Replayer::final_blobs(p, &name, cfg, &scaffold)).unwrap();
        dir
    }

    /// A copy of the sample book with its `github` key removed.
    ///
    /// The test below owns its fixture rather than leaning on the sample book's
    /// configuration: the sample now publishes to a real remote, and a test that
    /// asserts what it does *not* declare breaks the day someone configures it —
    /// which is exactly what happened on 2 September 2026.
    fn book_that_does_not_publish(case: &str) -> PathBuf {
        let dir = Self::scratch(case);
        Self::copy_dir(&Self::book_root(), &dir);
        let toml = dir.join("bower.toml");
        let text = std::fs::read_to_string(&toml).unwrap();
        let stripped: String = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("github ="))
            .collect::<Vec<_>>()
            .join("\n");
        std::fs::write(&toml, stripped).unwrap();
        dir
    }

    fn copy_dir(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap();
            if name == "book" {
                continue;
            }
            let target = to.join(name);
            if path.is_dir() {
                Self::copy_dir(&path, &target);
            } else {
                std::fs::copy(&path, &target).unwrap();
            }
        }
    }
}
