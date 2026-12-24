//! The `bower` CLI — the replay layer's front door.
//!
//! Everything the kernel refuses to do lives here: reading a book off disk,
//! parsing `bower.toml`, and writing git objects. `bower-core` stays pure, and
//! CI asserts that with `cargo tree -p bower-core -e normal`.
//!
//! `plan` resolves the book and writes `bower.lock`; `build` replays the plan
//! into a git repository, one commit per step, from an empty tree every time;
//! `verify` runs a compiler against every step's tree and checks that what the
//! book declared is what actually happens.

#![warn(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use bower_core::prelude::{BookPlan, BookSource, MediaPlan, PlannedStep};
use clap::{Parser, Subcommand};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use bower::backmatter::Indices;
use bower::config::BookConfig;
use bower::forge::{Forge, GitHubForge, PagesAction, Release};
use bower::loader::BookLoader;
use bower::media::Media;
use bower::publish::{
    BookMeta, MdBookRenderer, PandocRenderer, RenderPlan, Renderer, Target, TypstRenderer,
};
use bower::push::{PushPlan, ReleasePush, SitePush};
use bower::replay::Replayer;
use bower::status::{LockDrift, RepoDrift, StatusReport};
use bower::tables::Tables;
use bower::verify::{
    HandsOnKind, HandsOnReport, OutputResult, OutputVerdict, Verdict, Verifier, VerifyReport,
};

#[derive(Debug, Parser)]
#[command(
    name = "bower",
    version,
    about = "Replay a book into deterministic git repositories."
)]
struct Cli {
    /// The book's root directory — the one holding `bower.toml`.
    #[arg(long, default_value = ".", global = true)]
    book: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Run `bower-follow`, the reader's CLI, with these arguments. Needs no
    /// `bower.toml`: it works inside a generated repository (EPIC-14).
    #[command(disable_help_flag = true)]
    Follow {
        /// Passed to `bower-follow` unchanged: `start`, `where`, `diff`,
        /// `next`, `check`, `help`.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Resolve the book into a plan, print it, and write `bower.lock`.
    Plan {
        /// Limit the run to one target repository.
        #[arg(long)]
        repo: Option<String>,
    },
    /// Report which sections have a recording, and which recordings no longer
    /// match their text. Fails when one is stale, or a sheet is wrong.
    Media {
        /// Write a media sheet for this chapter, listing its sections. Never
        /// overwrites one.
        #[arg(long, value_name = "CHAPTER", conflicts_with = "record")]
        init: Option<String>,

        /// Sign every recording against its section's text as it is now. It
        /// means you listened, and it says what the section says.
        #[arg(long)]
        record: bool,
    },
    /// Render the book: `--target html` or `--target epub`.
    Publish {
        /// Which artifact to produce. Required: silently producing the wrong
        /// one is worse than asking.
        #[arg(long)]
        target: Target,

        /// Where to write it.
        #[arg(short, long, default_value = "published")]
        out: PathBuf,
    },
    /// Publish a built repository to its configured remote.
    ///
    /// Reports what it would do and changes nothing unless `--execute` is
    /// given. Refuses to force-push over any repository Bower did not generate,
    /// and there is no way to override that.
    Push {
        /// Limit the run to one target repository.
        #[arg(long)]
        repo: Option<String>,

        /// The built repository to publish.
        #[arg(short, long, default_value = "out")]
        out: PathBuf,

        /// The rendered book to publish to the site branch. Defaults to
        /// mdBook's own output directory inside the book.
        #[arg(long)]
        site: Option<PathBuf>,

        /// Actually push. Without this the command only reports.
        #[arg(long)]
        execute: bool,
    },
    /// Report what is out of date: the lock, a built repo, or neither.
    Status {
        /// Limit the run to one target repository.
        #[arg(long)]
        repo: Option<String>,

        /// A previously built repository to check. Absent means "not built",
        /// which is reported rather than treated as an error.
        #[arg(short, long, default_value = "out")]
        out: PathBuf,

        /// The rendered book to check. Defaults to mdBook's own output
        /// directory inside the book.
        #[arg(long)]
        site: Option<PathBuf>,
    },
    /// Check every step's declared `expect` against a real compiler.
    Verify {
        /// Limit the run to one target repository.
        #[arg(long)]
        repo: Option<String>,

        /// Verify only this step.
        #[arg(long, conflicts_with = "from")]
        step: Option<String>,

        /// Verify from this step onward.
        #[arg(long)]
        from: Option<String>,

        /// Scratch directory for the trees under test and their shared cargo
        /// target directory.
        ///
        /// Defaults to a fresh, private directory under the system temp
        /// directory for this run alone, removed when the run succeeds and kept
        /// (its path printed) when it fails; the cargo targets then live in the
        /// per-user cache, so a rerun builds warm. Not `target/`: a scratch
        /// cargo package written inside the book's own workspace is one cargo
        /// refuses to build.
        ///
        /// An explicit directory is yours to secure. bower writes into it and
        /// deletes trees under it as given, so do not point it at a directory
        /// other users can write to.
        #[arg(long)]
        work: Option<PathBuf>,

        /// Write what each command printed into the output fences that are
        /// empty or no longer match, then rewrite `bower.lock`. A fence that
        /// still matches is left alone, so a `[...]` trim survives.
        #[arg(long)]
        record: bool,

        /// How many steps to verify at once. Each runs its own cargo builds in
        /// its own target directory. Defaults to the number of cores, at most
        /// four.
        #[arg(long, value_parser = clap::value_parser!(u16).range(1..))]
        jobs: Option<u16>,

        /// Judge each step as a hands-on reader meets it: its parent's tree
        /// with only the given files laid down (`[repos.X.follow] given`).
        /// Reports which steps are real exercises, which are trivial, mixed
        /// or reading. Reports only; never fails on a trivial step.
        #[arg(long, conflicts_with = "record")]
        hands_on: bool,

        /// Where the book's commands run: `host`, this machine as you, or
        /// `sandbox`, a rootless container with no network and no host
        /// files (EPIC-30). Defaults to `BOWER_RUNNER`, else `host`. CI that
        /// verifies pull requests should pass `--runner sandbox`.
        #[arg(long, value_name = "host|sandbox")]
        runner: Option<bower::sandbox::RunnerKind>,

        /// The sandbox's image, in place of `bower-sandbox:<version>` from
        /// `make sandbox-image`. Never pulled. Only with the sandbox.
        #[arg(long, value_name = "IMAGE")]
        sandbox_image: Option<String>,
    },
    /// Replay the plan into a local git repository, one commit per step.
    Build {
        /// Limit the run to one target repository.
        #[arg(long)]
        repo: Option<String>,

        /// Where to write. One repo uses this directory as-is; several get a
        /// subdirectory each, because two repos cannot share a working tree.
        #[arg(short, long, default_value = "out")]
        out: PathBuf,
    },
    /// Fetch every branch and tag on a book's published remote and report its
    /// compile state against the book's own check/verify commands.
    ///
    /// Each ref's check and verify run in the sandbox (EPIC-30): a rootless
    /// container with no network and no host files, from the image
    /// `make sandbox-image` builds. With no podman or docker it refuses.
    /// `--run-fetched-code` runs them on this machine instead.
    BranchReport {
        /// Limit the run to one target repository. Naming one with no
        /// `github` key is an error; left unset, every repo that has one is
        /// reported and the rest are silently skipped.
        #[arg(long)]
        repo: Option<String>,

        /// Where to write. With one repo selected, written here directly;
        /// with more than one, this path names a directory instead, and
        /// each repo's report is written inside it as its own
        /// `<name>-BRANCH_REPORT.md`.
        #[arg(short, long, default_value = "BRANCH_REPORT.md")]
        out: PathBuf,

        /// Scratch directory for every branch's fetched tree and its own
        /// cargo target directory (`target-NNN` per branch — never shared
        /// between them).
        ///
        /// Defaults to a fresh, unpredictable directory created directly
        /// under the system temp directory for this run alone; removed
        /// again once the run succeeds, or kept (and its path printed) if
        /// it fails, so a failing run can still be inspected.
        ///
        /// An explicit directory is yours to secure. bower removes and
        /// recreates trees under it, so a directory another user can write to
        /// lets them redirect that cleanup.
        #[arg(long)]
        work: Option<PathBuf>,

        /// Run each fetched ref's check and verify on this machine.
        ///
        /// A ref's check is its own code: a `build.rs`, a proc macro or a
        /// script runs as you, with your files and your network. Anyone who
        /// can push a branch or a tag to the remote chooses that code. Pass
        /// this only for a remote whose every writer you trust.
        #[arg(long)]
        run_fetched_code: bool,

        /// The sandbox's image, in place of `bower-sandbox:<version>` from
        /// `make sandbox-image`. Never pulled.
        #[arg(long, value_name = "IMAGE", conflicts_with = "run_fetched_code")]
        sandbox_image: Option<String>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    // Before the config: a reader runs this in a generated repo, where there
    // is no `bower.toml` to load (EPIC-14 4c).
    if let Command::Follow { args } = &cli.command {
        return Cli::run_follow(args);
    }

    let cfg = match BookConfig::load(&cli.book) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("bower: {e}");
            return ExitCode::FAILURE;
        }
    };

    match cli.command {
        Command::Follow { args } => Cli::run_follow(&args),
        Command::Plan { repo } => Cli::run_plan(&cli.book, &cfg, repo.as_deref()),
        Command::Build { repo, out } => Cli::run_build(&cli.book, &cfg, repo.as_deref(), &out),
        Command::Media { init, record } => Cli::run_media(&cli.book, &cfg, init.as_deref(), record),
        Command::Status { repo, out, site } => {
            let site = site.unwrap_or_else(|| cli.book.join("book"));
            Cli::run_status(&cli.book, &cfg, repo.as_deref(), &out, &site)
        }
        Command::Publish { target, out } => Cli::run_publish(&cli.book, &cfg, target, &out),
        Command::Push {
            repo,
            out,
            site,
            execute,
        } => {
            // mdBook's own output directory, so `make book` and `bower push`
            // agree about where the rendered book lives without being told.
            let site = site.unwrap_or_else(|| cli.book.join("book"));
            Cli::run_push(&cli.book, &cfg, repo.as_deref(), &out, &site, execute)
        }
        Command::Verify {
            repo,
            step,
            from,
            work,
            record,
            jobs,
            hands_on,
            runner,
            sandbox_image,
        } => {
            let jobs = jobs.map_or_else(bower::verify::Verifier::default_jobs, usize::from);
            let Some((kind, runner)) = Cli::verify_runner(runner, sandbox_image.as_deref(), record)
            else {
                return ExitCode::FAILURE;
            };
            Cli::with_verify_work(&cli.book, work, jobs, kind, runner.as_ref(), |scratch| {
                if hands_on {
                    Cli::run_verify_hands_on(
                        &cli.book,
                        &cfg,
                        repo.as_deref(),
                        step.as_deref(),
                        from.as_deref(),
                        scratch,
                    )
                } else {
                    Cli::run_verify(
                        &cli.book,
                        &cfg,
                        repo.as_deref(),
                        step.as_deref(),
                        from.as_deref(),
                        scratch,
                        record,
                    )
                }
            })
        }
        Command::BranchReport {
            repo,
            out,
            work,
            run_fetched_code,
            sandbox_image,
        } => Cli::branch_report(
            &cfg,
            repo.as_deref(),
            &out,
            work,
            run_fetched_code,
            sandbox_image.as_deref(),
        ),
    }
}

/// Where `bower verify` works, and how many steps it runs at once.
struct VerifyWork<'a> {
    /// The trees under test.
    work: PathBuf,
    /// The workers' cargo target directories.
    cache: PathBuf,
    jobs: usize,
    /// Where the book's commands run (EPIC-30).
    runner: &'a dyn bower::runner::Runner,
}

impl Cli {
    /// `bower verify`'s runner, chosen from `--runner`, then `BOWER_RUNNER`
    /// (EPIC-30 § Choosing a runner). Prints why and returns `None` when it
    /// cannot be had; never swaps the sandbox for the host.
    fn verify_runner(
        flag: Option<bower::sandbox::RunnerKind>,
        image: Option<&str>,
        record: bool,
    ) -> Option<(bower::sandbox::RunnerKind, Box<dyn bower::runner::Runner>)> {
        use bower::sandbox::{RunnerKind, SandboxRunner};
        let variable = std::env::var(RunnerKind::VARIABLE).ok();
        let kind = match RunnerKind::for_verify(flag, variable.as_deref()) {
            Ok(kind) => kind,
            Err(e) => {
                eprintln!("bower: {e}");
                return None;
            }
        };
        match kind {
            RunnerKind::Host => {
                if image.is_some() {
                    eprintln!(
                        "bower: --sandbox-image names the sandbox's image, and this run is on \
                         the host; pass --runner sandbox"
                    );
                    return None;
                }
                Some((kind, Box::new(bower::runner::HostRunner)))
            }
            RunnerKind::Sandbox => {
                let runner = Self::sandbox(image, "--runner host")?;
                if let Some(warning) =
                    SandboxRunner::record_warning(cfg!(target_os = "macos"), record)
                {
                    eprintln!("{warning}");
                }
                Some((kind, Box::new(runner)))
            }
        }
    }

    /// `bower branch-report`: choose the runner, make or take the scratch
    /// directory, report, and clean up a defaulted one after a success.
    fn branch_report(
        cfg: &BookConfig,
        repo: Option<&str>,
        out: &Path,
        work: Option<PathBuf>,
        run_fetched_code: bool,
        sandbox_image: Option<&str>,
    ) -> ExitCode {
        // Before the scratch directory and the forge: a run that cannot
        // run fetched code safely stops here.
        let Some(runner) = Self::branch_report_runner(run_fetched_code, sandbox_image) else {
            return ExitCode::FAILURE;
        };
        // No `--work`: a fresh, unpredictable directory created directly
        // under the system temp directory (see `fresh_work_dir`'s own
        // doc comment) — never a path derivable from the book's own
        // name, which another local user could pre-seed ahead of time,
        // and never a second, fixed, app-named directory either, which
        // would lock out every *other* local user the moment the first
        // one created it. An explicit `--work` is the caller's own
        // directory, kept exactly as given on every exit, success or
        // failure, because it is the caller's to manage, not ours;
        // `ensure_scratch_bare`'s ownership check is what guards reusing
        // *that* one.
        let (work, cleanup_on_success) = match work {
            Some(w) => (w, false),
            None => match bower::branch_report::BranchReport::fresh_work_dir(&std::env::temp_dir())
            {
                Ok(w) => (w, true),
                Err(e) => {
                    eprintln!("bower: cannot create a scratch directory: {e}");
                    return ExitCode::FAILURE;
                }
            },
        };
        let ok = Self::run_branch_report(cfg, repo, out, &work, runner.as_ref());
        // Only a defaulted `--work` is ours to clean up. Every branch's
        // fetched tree and build output in it was scratch space for
        // this run alone, so a successful run leaves nothing worth
        // keeping; a failed one (a bad fetch, a broken `verify`, even
        // `GitHubForge::preflight()` failing before anything else ran)
        // is left on disk, with its path printed, so it can still be
        // inspected instead of vanishing with the process — the same
        // tradeoff a crash dump makes.
        if cleanup_on_success {
            if ok {
                let _ = std::fs::remove_dir_all(&work);
            } else {
                eprintln!(
                    "bower: kept the scratch directory for inspection: {}",
                    work.display()
                );
            }
        }
        if ok {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        }
    }

    /// `bower branch-report`'s runner: the sandbox, or the host under
    /// `--run-fetched-code`. `None` after printing why.
    fn branch_report_runner(
        run_fetched_code: bool,
        image: Option<&str>,
    ) -> Option<Box<dyn bower::runner::Runner>> {
        use bower::sandbox::RunnerKind;
        match RunnerKind::for_branch_report(run_fetched_code) {
            RunnerKind::Host => Some(Box::new(bower::runner::HostRunner)),
            RunnerKind::Sandbox => Self::sandbox(image, "--run-fetched-code")
                .map(|r| Box::new(r) as Box<dyn bower::runner::Runner>),
        }
    }

    /// The sandbox, ready, or `None` after printing why and `host_flag`, the
    /// one other way forward.
    fn sandbox(image: Option<&str>, host_flag: &str) -> Option<bower::sandbox::SandboxRunner> {
        use bower::sandbox::SandboxRunner;
        match SandboxRunner::ready(image) {
            Ok(runner) => {
                if let Some(notice) = runner.engine().notice() {
                    eprintln!("{notice}");
                }
                Some(runner)
            }
            Err(e) => {
                eprintln!("bower: {}", SandboxRunner::refusal(&e, host_flag));
                None
            }
        }
    }

    /// Run `verify` in its directories. An explicit `--work` is the caller's:
    /// trees and cargo targets both go there, and it is kept, as before.
    /// Without one, the trees go in a fresh private directory for this run
    /// alone, removed when it succeeds and kept, and named, when it fails so
    /// the trees can be inspected (EPIC-29 2b).
    fn with_verify_work(
        book: &Path,
        work: Option<PathBuf>,
        jobs: usize,
        kind: bower::sandbox::RunnerKind,
        runner: &dyn bower::runner::Runner,
        run: impl FnOnce(&VerifyWork<'_>) -> ExitCode,
    ) -> ExitCode {
        let Some(work) = work else {
            let (scratch, owned) = match Cli::default_verify_work(book, jobs, kind, runner) {
                Ok(pair) => pair,
                Err(e) => {
                    eprintln!("bower: cannot create a scratch directory: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let code = run(&scratch);
            if code != ExitCode::SUCCESS {
                eprintln!(
                    "bower: kept the scratch directory for inspection: {}",
                    owned.keep().display()
                );
            }
            return code;
        };
        run(&VerifyWork {
            // Under the sandbox, its own: see `RunnerKind::work_targets`.
            cache: kind.work_targets(&work),
            work,
            jobs,
            runner,
        })
    }

    /// `bower verify`'s directories when `--work` is not given: trees in a
    /// fresh `0700` directory under the system temp directory, never a path
    /// another local user could create first (Aikido 1156678504, 1156678546,
    /// 1156678491); cargo targets in the per-user cache. Not `target/`: a
    /// scratch cargo package written inside the book's own workspace is one
    /// cargo refuses to build.
    ///
    /// If the cache cannot be used (no `HOME`, or a directory there fails its
    /// ownership check), the targets go in the scratch directory too: a cold
    /// build, but never an untrusted one.
    fn default_verify_work<'a>(
        book: &Path,
        jobs: usize,
        kind: bower::sandbox::RunnerKind,
        runner: &'a dyn bower::runner::Runner,
    ) -> std::io::Result<(VerifyWork<'a>, bower::scratch::Scratch)> {
        use bower::scratch::{Scratch, UserCache};
        let scratch = Scratch::new("bower-verify-")?;
        // Host and sandbox never share targets: `RunnerKind::verify_cache`.
        let cache = match UserCache::dir(&[kind.verify_cache(), &UserCache::book_key(book)]) {
            Ok(dir) => dir,
            Err(e) => {
                eprintln!("bower: not caching builds between runs: {e}");
                scratch.path().to_path_buf()
            }
        };
        let work = VerifyWork {
            work: scratch.path().to_path_buf(),
            cache,
            jobs,
            runner,
        };
        Ok((work, scratch))
    }

    /// `bower follow …`: hand over to `bower-follow`. `BOWER_FOLLOW` names the
    /// binary; else the one beside this `bower`; else the one on `PATH`. On
    /// Unix the process is replaced, so exit codes (0/1/2) pass through.
    fn run_follow(args: &[String]) -> ExitCode {
        let name = format!("bower-follow{}", std::env::consts::EXE_SUFFIX);
        let program = std::env::var_os("BOWER_FOLLOW")
            .map(PathBuf::from)
            .or_else(|| {
                let beside = std::env::current_exe().ok()?.parent()?.join(&name);
                beside.is_file().then_some(beside)
            })
            .unwrap_or_else(|| PathBuf::from(&name));
        let mut cmd = std::process::Command::new(&program);
        cmd.args(args);
        #[cfg(unix)]
        let err = std::os::unix::process::CommandExt::exec(&mut cmd);
        #[cfg(not(unix))]
        let err = match cmd.status() {
            Ok(status) => {
                return ExitCode::from(
                    status
                        .code()
                        .and_then(|c| u8::try_from(c).ok())
                        .unwrap_or(2),
                );
            }
            Err(e) => e,
        };
        eprintln!(
            "bower: cannot run {} ({err}); install it with \
             `cargo install --git https://github.com/ImperialBower/bower bower-follow`",
            program.display()
        );
        ExitCode::from(2)
    }

    /// Load the book and resolve it through the kernel, reporting either failure in
    /// the same shape.
    fn resolve(book_root: &Path, cfg: &BookConfig) -> Option<BookPlan> {
        let book = match BookLoader::new(book_root).load() {
            Ok(b) => b,
            Err(e) => {
                eprintln!("bower: {e}");
                return None;
            }
        };
        match BookPlan::resolve(&book, &cfg.catalog()) {
            Ok(p) => Some(p),
            Err(errs) => {
                eprintln!("bower: the book does not resolve:\n{errs}");
                None
            }
        }
    }

    /// The book's recordings, bound — or `None` after saying why not.
    fn media(book: &BookSource, resolved: &BookPlan) -> Option<MediaPlan> {
        MediaPlan::resolve(book, resolved)
            .map_err(|errs| eprintln!("bower: the media sheets do not fit the book:\n{errs}"))
            .ok()
    }

    /// How much of the book is narrated: `None` for a book with no sheets, or
    /// `Err` (said on stderr) for a sheet that does not fit it.
    fn media_count(
        book: &BookSource,
        resolved: &BookPlan,
    ) -> Result<Option<bower::media::MediaCount>, ()> {
        let media = Self::media(book, resolved).ok_or(())?;
        Ok((!media.chapters.is_empty()).then(|| Media::count(book, resolved, &media)))
    }

    fn run_media(book_root: &Path, cfg: &BookConfig, init: Option<&str>, record: bool) -> ExitCode {
        match Self::media_command(book_root, cfg, init, record) {
            Ok(code) => code,
            Err(e) => {
                eprintln!("bower: {e}");
                ExitCode::FAILURE
            }
        }
    }

    fn media_command(
        book_root: &Path,
        cfg: &BookConfig,
        init: Option<&str>,
        record: bool,
    ) -> Result<ExitCode, String> {
        let book = BookLoader::new(book_root)
            .load()
            .map_err(|e| e.to_string())?;
        if let Some(chapter) = init {
            let path = Media::init(&book, book_root, chapter)?;
            println!("wrote {path}; uncomment a line for each section you record");
            return Ok(ExitCode::SUCCESS);
        }
        let resolved = BookPlan::resolve(&book, &cfg.catalog())
            .map_err(|errs| format!("the book does not resolve:\n{errs}"))?;
        let Some(media) = Self::media(&book, &resolved) else {
            return Ok(ExitCode::FAILURE);
        };
        if record {
            let signed = Media::record(&book, &media, book_root)?;
            if signed.is_empty() {
                println!("nothing to sign: every recording already matches its text");
            }
            for mark in signed {
                println!("signed {}", bower::display::Shown(&mark));
            }
            return Ok(ExitCode::SUCCESS);
        }
        print!("{}", Media::report(&book, &resolved, &media, book_root));
        if media.stale().is_empty() {
            return Ok(ExitCode::SUCCESS);
        }
        eprintln!(
            "\na section changed after it was recorded. listen again, re-record what no longer fits, then run `bower media --record`"
        );
        Ok(ExitCode::FAILURE)
    }

    fn run_plan(book_root: &Path, cfg: &BookConfig, only: Option<&str>) -> ExitCode {
        let Some(resolved) = Self::resolve(book_root, cfg) else {
            return ExitCode::FAILURE;
        };

        let selected: Vec<_> = resolved
            .repos
            .iter()
            .filter(|r| only.is_none_or(|want| want == r.repo.0))
            .collect();

        // `build`, `status`, and `push` all refuse an unmatched `--repo`. Printing
        // nothing and exiting 0 reads as success, which is worse than an error.
        if selected.is_empty() {
            eprintln!("bower: no repo matched");
            return ExitCode::FAILURE;
        }

        for repo in selected {
            println!("{} — {} steps", repo.repo, repo.steps.len());
            for step in &repo.steps {
                println!(
                    "  {:<28} {:<12} {}",
                    PlannedStep::tag(step),
                    step.expect,
                    step.msg
                );
            }
        }

        match Self::write_lock(book_root, &resolved) {
            Ok(path) => {
                println!("\nwrote {}", path.display());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("bower: {e}");
                ExitCode::FAILURE
            }
        }
    }

    /// Write `bower.lock` for `resolved`. One function, so `plan` and
    /// `verify --record` cannot write two different formats.
    fn write_lock(book_root: &Path, resolved: &BookPlan) -> Result<PathBuf, String> {
        let lock_path = book_root.join("bower.lock");
        std::fs::write(&lock_path, resolved.lock_text())
            .map_err(|e| format!("cannot write {}: {e}", lock_path.display()))?;
        Ok(lock_path)
    }

    /// `--record`: rewrite every fence whose output is missing or has drifted,
    /// then re-plan and rewrite the lock — a fence's new length moves every later
    /// anchor in its chapter (EPIC-11 Decision 8). Returns how many fences were
    /// written.
    fn record_outputs(
        book_root: &Path,
        cfg: &BookConfig,
        reports: &[VerifyReport],
    ) -> Result<usize, String> {
        let recs = bower::record::Recording::from_reports(reports);
        if recs.is_empty() {
            return Ok(0);
        }
        let book = BookLoader::new(book_root)
            .load()
            .map_err(|e| e.to_string())?;
        let texts: std::collections::BTreeMap<String, String> = book
            .chapters
            .iter()
            .map(|c| (c.path.clone(), c.text.clone()))
            .collect();
        let changed = bower::record::Recording::apply(&texts, &recs);
        bower::record::ChapterWriter::write(book_root, &changed).map_err(|e| e.to_string())?;
        let resolved =
            Self::resolve(book_root, cfg).ok_or("the book no longer resolves after recording")?;
        Self::write_lock(book_root, &resolved)?;
        Ok(recs.len())
    }

    /// Where `repo`'s output goes: `out` itself when it is the only repo, else
    /// `out/<repo>`.
    ///
    /// `build` wipes this directory before replaying into it. [`BookConfig`]
    /// already refuses a repo name that is not one plain path component; this
    /// refuses again here, where the path is made, so no other route to a
    /// `RepoName` can aim the wipe outside `out`.
    fn repo_dir(out: &Path, single: bool, repo: &str) -> Option<PathBuf> {
        if single {
            return Some(out.to_path_buf());
        }
        if BookConfig::is_plain_repo_name(repo) {
            Some(out.join(repo))
        } else {
            eprintln!("bower: refusing repo name {repo:?}: it is not one plain directory name");
            None
        }
    }

    fn run_build(book_root: &Path, cfg: &BookConfig, only: Option<&str>, out: &Path) -> ExitCode {
        let Some(resolved) = Self::resolve(book_root, cfg) else {
            return ExitCode::FAILURE;
        };
        // A false table (EPIC-21) is a false claim, like a broken step.
        if let Err(e) = Tables::load(book_root) {
            eprintln!("bower: {e}");
            return ExitCode::FAILURE;
        }

        let selected: Vec<_> = resolved
            .repos
            .iter()
            .filter(|r| only.is_none_or(|want| want == r.repo.0))
            .collect();

        if selected.is_empty() {
            eprintln!("bower: no repo matched");
            return ExitCode::FAILURE;
        }
        let single = selected.len() == 1;

        for repo in selected {
            let Some(dir) = Self::repo_dir(out, single, &repo.repo.0) else {
                return ExitCode::FAILURE;
            };
            let replayer = Replayer {
                config: cfg,
                book_root,
                out_dir: &dir,
            };
            match replayer.run(repo) {
                Ok(report) => println!(
                    "{}: {} commits, {} tags{}, HEAD {} → {}",
                    report.repo,
                    report.commits,
                    report.tags.len(),
                    // Only when there are any: a straight line's report is unchanged.
                    if report.branches.is_empty() {
                        String::new()
                    } else {
                        format!(", {} branches", report.branches.len())
                    },
                    report.head,
                    dir.display()
                ),
                Err(e) => {
                    eprintln!("bower: replaying {} failed: {e}", repo.repo);
                    return ExitCode::FAILURE;
                }
            }
        }
        ExitCode::SUCCESS
    }

    /// `bower branch-report`: fetch every branch and tag on each selected repo's
    /// remote and report its `check`/`verify` state.
    ///
    /// Thin by design — `bower::branch_report::BranchReport::run_branch_report` does the
    /// selection, scratch-directory naming, and the writing of each report's
    /// `Display` output to disk (so that work is unit-testable with a
    /// `FakeForge` directly, without the compiled binary; see
    /// `branch_report.rs`'s own tests). This function supplies the one thing
    /// only the binary can: the real, `preflight`-checked `GitHubForge`, plus a
    /// clock for `generated_at`. It then only has to print each report and fold
    /// its pass/fail into a plain `bool`.
    ///
    /// Returns `bool`, not `ExitCode`: the caller needs to know whether the run
    /// succeeded *before* deciding whether to clean up a defaulted `--work`
    /// directory, and `ExitCode` exposes no way to inspect one after the fact.
    fn run_branch_report(
        cfg: &BookConfig,
        only: Option<&str>,
        out: &Path,
        work: &Path,
        runner: &dyn bower::runner::Runner,
    ) -> bool {
        let forge = match GitHubForge::preflight() {
            Ok(f) => f,
            Err(e) => {
                eprintln!("bower: {e}");
                return false;
            }
        };

        let generated_at = match OffsetDateTime::now_utc().format(&Rfc3339) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("bower: cannot format the current time: {e}");
                return false;
            }
        };

        let reports = match bower::branch_report::BranchReport::run_branch_report(
            &forge,
            &cfg.repos,
            only,
            out,
            work,
            &generated_at,
            Some(runner),
        ) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("bower: {e}");
                return false;
            }
        };

        let mut failed = false;
        for report in &reports {
            print!("{report}");
            failed |= report.has_failure();
        }

        !failed
    }

    fn run_verify(
        book_root: &Path,
        cfg: &BookConfig,
        only_repo: Option<&str>,
        step: Option<&str>,
        from: Option<&str>,
        scratch: &VerifyWork<'_>,
        record: bool,
    ) -> ExitCode {
        let Some(resolved) = Self::resolve(book_root, cfg) else {
            return ExitCode::FAILURE;
        };
        // A false table (EPIC-21) is counted like a broken claim, and every step
        // is still judged, so one run reports both.
        let false_tables = match Tables::load(book_root) {
            Ok(_) => false,
            Err(e) => {
                eprintln!("bower: {e}");
                true
            }
        };

        let selected: Vec<_> = resolved
            .repos
            .iter()
            .filter(|r| only_repo.is_none_or(|want| want == r.repo.0))
            .collect();

        if selected.is_empty() {
            eprintln!("bower: no repo matched");
            return ExitCode::FAILURE;
        }

        let named_step = step.or(from);
        let mut broken_total = 0_usize;
        let mut reports = Vec::new();
        let mut ran_any = false;

        for repo in selected {
            // A step id belongs to one repo. Judging `--step` against every repo's
            // plan makes a valid request fail on whichever repo happens to sort
            // first — so skip the repos that do not hold it, and let the check
            // below catch a name that no repo holds at all.
            if let Some(id) = named_step
                && !repo.steps.iter().any(|s| s.id.0 == id)
            {
                continue;
            }
            ran_any = true;
            let verifier = Verifier {
                config: cfg,
                book_root,
                work_dir: &scratch.work,
                cache_dir: &scratch.cache,
                jobs: scratch.jobs,
                runner: scratch.runner,
            };
            let report = match verifier.run(repo, step, from) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("bower: {e}");
                    return ExitCode::FAILURE;
                }
            };

            Self::print_rows(&report);
            broken_total += Self::print_broken(&report);
            Self::warn_unpinned(&report);
            reports.push(report);
        }

        // Skipping repos that lack the step must not turn a typo into a silent
        // success.
        if let (false, Some(id)) = (ran_any, named_step) {
            eprintln!("bower: no step named `{id}` in any repo");
            return ExitCode::FAILURE;
        }

        if record {
            match Self::record_outputs(book_root, cfg, &reports) {
                Ok(0) => println!("\nnothing to record"),
                Ok(n) => println!("\nrecorded {n} output(s) and rewrote bower.lock"),
                Err(e) => {
                    eprintln!("bower: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }

        // `--record` has just written every output it can; a REPL transcript is
        // not one of them (`Recording::from_reports`), so its problems still count.
        let (drifted, unrecorded) = Self::print_output_problems(&reports, record);
        let (unstarted, timed_out) = Self::print_run_failures(&reports);
        if broken_total + drifted + unrecorded + unstarted + timed_out == 0 && !false_tables {
            println!("\nevery claim holds");
            return ExitCode::SUCCESS;
        }
        if false_tables {
            eprintln!("\nthe book's tables are not true");
        }
        if broken_total > 0 {
            eprintln!("\n{broken_total} claim(s) in the book are not true");
        }
        if drifted > 0 {
            eprintln!("{drifted} recorded output(s) no longer match what the compiler says");
        }
        if unrecorded > 0 {
            eprintln!("{unrecorded} output(s) are not recorded yet");
        }
        if unstarted > 0 {
            eprintln!("{unstarted} program(s) could not start");
        }
        if timed_out > 0 {
            eprintln!("{timed_out} program(s) ran past the timeout");
        }
        ExitCode::FAILURE
    }

    /// `bower verify --hands-on`: every step's hands-on tree against its claim,
    /// sorted into exercise / trivial / mixed / reading (EPIC-14 3d). Exits 0
    /// whatever it finds (open question 2); only a verifier fault fails.
    fn run_verify_hands_on(
        book_root: &Path,
        cfg: &BookConfig,
        only_repo: Option<&str>,
        step: Option<&str>,
        from: Option<&str>,
        scratch: &VerifyWork<'_>,
    ) -> ExitCode {
        let Some(resolved) = Self::resolve(book_root, cfg) else {
            return ExitCode::FAILURE;
        };
        let named_step = step.or(from);
        let mut ran_any = false;
        for repo in resolved
            .repos
            .iter()
            .filter(|r| only_repo.is_none_or(|want| want == r.repo.0))
        {
            if let Some(id) = named_step
                && !repo.steps.iter().any(|s| s.id.0 == id)
            {
                continue;
            }
            ran_any = true;
            let verifier = Verifier {
                config: cfg,
                book_root,
                work_dir: &scratch.work,
                cache_dir: &scratch.cache,
                jobs: scratch.jobs,
                runner: scratch.runner,
            };
            match verifier.run_hands_on(repo, step, from) {
                Ok(report) => Self::print_hands_on(&report),
                Err(e) => {
                    eprintln!("bower: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }
        if !ran_any {
            match named_step {
                Some(id) => eprintln!("bower: no step named `{id}` in any repo"),
                None => eprintln!("bower: no repo matched"),
            }
            return ExitCode::FAILURE;
        }
        ExitCode::SUCCESS
    }

    fn print_hands_on(report: &HandsOnReport) {
        println!("{} — {} step(s), hands-on", report.repo, report.steps.len());
        let mut counts = [0_usize; 5];
        for s in &report.steps {
            let (i, word, note) = match &s.kind {
                HandsOnKind::Exercise => (0, "exercise", format!("yours: {}", s.yours.join(", "))),
                HandsOnKind::Trivial => (
                    1,
                    "trivial ",
                    "the claim holds before you write anything".to_string(),
                ),
                HandsOnKind::Mixed(files) => {
                    (2, "mixed   ", format!("refused: {}", files.join(", ")))
                }
                HandsOnKind::Reading => (3, "reading ", String::new()),
                HandsOnKind::Unjudged => (4, "unjudged", "expect=none".to_string()),
            };
            counts[i] += 1;
            println!("  {word} {:03} {:<28} {note}", s.seq, s.id.0);
        }
        println!(
            "\n{} exercise(s), {} trivial, {} mixed, {} reading, {} unjudged",
            counts[0], counts[1], counts[2], counts[3], counts[4]
        );
    }

    /// One row per step, and under it one row per output block.
    fn print_rows(report: &VerifyReport) {
        println!("{} — {} step(s)", report.repo, report.verdicts.len());
        for v in &report.verdicts {
            let mark = match &v.verdict {
                Verdict::Upheld => "ok  ",
                Verdict::Skipped => "skip",
                Verdict::Broken { .. } => "FAIL",
            };
            println!("  {mark} {:03} {:<28} expect={}", v.seq, v.id.0, v.expect);
            for o in &v.outputs {
                let mark = match &o.result {
                    OutputResult::Matches => "ok  ",
                    OutputResult::Drifted(_) => "drft",
                    OutputResult::NotRecorded => "todo",
                    OutputResult::Unjudged => "skip",
                    OutputResult::TimedOut => "time",
                    OutputResult::CouldNotRun(_) => "err ",
                };
                let command = o
                    .run
                    .as_deref()
                    .map(|c| format!(" $ {c}"))
                    .unwrap_or_default();
                if o.repl {
                    println!("       {mark} repl          {}{command}", o.loc);
                } else {
                    println!("       {mark} output={:<6} {}{command}", o.capture, o.loc);
                }
            }
        }
    }

    /// The report for every step whose claim did not hold; returns how many.
    fn print_broken(report: &VerifyReport) -> usize {
        let mut count = 0;
        for v in report.broken() {
            count += 1;
            let Verdict::Broken {
                happened,
                command,
                output,
            } = &v.verdict
            else {
                continue;
            };
            eprintln!(
                "\n{}: step `{}` claims `{}`, but {happened}.",
                v.anchor, v.id.0, v.expect
            );
            eprintln!("    (`{command}` in the step's tree)");
            let tail: Vec<&str> = output.lines().rev().take(8).collect();
            for line in tail.iter().rev() {
                eprintln!("    {line}");
            }
        }
        count
    }

    /// Recorded output that depends on this machine's default compiler is a
    /// snapshot nobody else can reproduce (EPIC-11 Decision 10).
    fn warn_unpinned(report: &VerifyReport) {
        if let Some(id) = &report.unpinned_step {
            eprintln!(
                "\nwarning: step `{id}` of `{repo}` records compiler output, but its tree pins no \
                 toolchain and bower.toml sets no `toolchain` for it, so what it records depends \
                 on this machine's default compiler. Pin one under [repos.{repo}].",
                repo = report.repo
            );
        }
    }

    /// The report for every output that is not what the book holds. Returns
    /// (drifted, not recorded). After `--record` (`recorded`), only REPL
    /// transcripts, which recording never writes.
    fn print_output_problems(reports: &[VerifyReport], recorded: bool) -> (usize, usize) {
        let (mut drifted, mut unrecorded) = (0, 0);
        for (v, o) in reports
            .iter()
            .flat_map(VerifyReport::outputs)
            .filter(|(_, o)| !recorded || o.repl)
        {
            let record = format!("bower verify --record --step {}", v.id);
            match &o.result {
                OutputResult::Drifted(d) => {
                    drifted += 1;
                    if o.repl {
                        eprintln!(
                            "\n{}: the {} transcript of step `{}` has drifted, at reply line {}.",
                            o.loc,
                            Self::label(o),
                            v.id,
                            d.line
                        );
                    } else {
                        eprintln!(
                            "\n{}: the {} output of step `{}` has drifted, at line {} of the recording.",
                            o.loc,
                            Self::label(o),
                            v.id,
                            d.line
                        );
                    }
                    eprintln!(
                        "    recorded: {}",
                        d.recorded
                            .as_deref()
                            .unwrap_or("(nothing: the recording ends here)")
                    );
                    eprintln!(
                        "    live:     {}",
                        d.live
                            .as_deref()
                            .unwrap_or("(nothing: not in the live output)")
                    );
                    if o.repl {
                        // --record cannot place replies between the inputs.
                        eprintln!("    fix the transcript's replies, or the program");
                    } else {
                        let who = if o.run.is_some() {
                            "program"
                        } else {
                            "compiler"
                        };
                        eprintln!("    if the {who} is right, run: {record}");
                    }
                }
                OutputResult::NotRecorded if o.repl => {
                    unrecorded += 1;
                    eprintln!(
                        "\n{}: the {} transcript of step `{}` has inputs but no replies.",
                        o.loc,
                        Self::label(o),
                        v.id
                    );
                }
                OutputResult::NotRecorded => {
                    unrecorded += 1;
                    eprintln!(
                        "\n{}: the {} output of step `{}` is not recorded yet.",
                        o.loc,
                        Self::label(o),
                        v.id
                    );
                    eprintln!("    run: {record}");
                }
                OutputResult::Matches
                | OutputResult::Unjudged
                | OutputResult::TimedOut
                | OutputResult::CouldNotRun(_) => {}
            }
        }
        (drifted, unrecorded)
    }

    /// How a report names an output: its capture, or a run output's command.
    fn label(o: &OutputVerdict) -> String {
        match &o.run {
            Some(command) => format!("`{command}`"),
            None => format!("`{}`", o.capture),
        }
    }

    /// Every run output whose program could not start or ran past the timeout;
    /// returns (could not start, timed out). Reported with or without
    /// `--record`: there is nothing to record.
    fn print_run_failures(reports: &[VerifyReport]) -> (usize, usize) {
        let (mut unstarted, mut timed_out) = (0, 0);
        for report in reports {
            for (v, o) in report.outputs() {
                match &o.result {
                    OutputResult::CouldNotRun(reason) => {
                        unstarted += 1;
                        eprintln!(
                            "\n{}: the {} output of step `{}` could not start: {reason}.",
                            o.loc,
                            Self::label(o),
                            v.id
                        );
                        eprintln!(
                            "    run=\"…\" is split on spaces and started without a shell; \
                             run a script as `sh script.sh`, or give it a shebang"
                        );
                    }
                    OutputResult::TimedOut => {
                        timed_out += 1;
                        eprintln!(
                            "\n{}: the {} output of step `{}` ran past the timeout and was killed.",
                            o.loc,
                            Self::label(o),
                            v.id
                        );
                        eprintln!(
                            "    make the program finish, or raise `timeout` under [repos.{}] in bower.toml",
                            report.repo
                        );
                    }
                    _ => {}
                }
            }
        }
        (unstarted, timed_out)
    }

    /// How to bring everything `status` found out of date up to date.
    ///
    /// The verdicts say *what* drifted; this says what to type. The hint has to
    /// carry `--book`, or it is wrong from anywhere but the book's own directory
    /// — which is exactly where `make` never runs it. bower is not installed
    /// anywhere, only run from this workspace, so the hint is the `cargo run`
    /// that works there.
    fn print_fixes(book_root: &Path, fixes: &[String]) {
        let book = if book_root == Path::new(".") {
            String::new()
        } else {
            format!(" --book {}", book_root.display())
        };
        eprintln!("\nsomething is out of date. to fix it, run:");
        for fix in fixes {
            eprintln!("  cargo run -q -p bower --{book} {fix}");
        }
    }

    fn run_status(
        book_root: &Path,
        cfg: &BookConfig,
        only: Option<&str>,
        out: &Path,
        site_dir: &Path,
    ) -> ExitCode {
        let Some(resolved) = Self::resolve(book_root, cfg) else {
            return ExitCode::FAILURE;
        };
        // The site's fingerprint covers the chapters' prose and figures, not only
        // the plan.
        let Some((book_for_site, site_assets)) = Self::site_inputs(book_root) else {
            return ExitCode::FAILURE;
        };
        let Ok(narrated) = Self::media_count(&book_for_site, &resolved) else {
            return ExitCode::FAILURE;
        };
        let Some(seal) = Self::site_seal() else {
            return ExitCode::FAILURE;
        };

        let lock = match StatusReport::lock_drift(book_root, &resolved) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("bower: {e}");
                return ExitCode::FAILURE;
            }
        };

        let selected: Vec<_> = resolved
            .repos
            .iter()
            .filter(|r| only.is_none_or(|want| want == r.repo.0))
            .collect();

        if selected.is_empty() {
            eprintln!("bower: no repo matched");
            return ExitCode::FAILURE;
        }
        let single = selected.len() == 1;
        let mut drifted = false;
        // In the order they must run: building and publishing read the lock, so
        // a stale lock is fixed first.
        let mut fixes = Vec::new();
        if matches!(lock, LockDrift::Stale { .. }) {
            fixes.push("plan".to_string());
        }

        for repo in selected {
            let Some(dir) = Self::repo_dir(out, single, &repo.repo.0) else {
                return ExitCode::FAILURE;
            };
            let name = Replayer::book_name(book_root, &repo.repo.0);
            let scaffold = match Replayer::scaffolding(cfg, book_root, &repo.repo.0) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("bower: cannot read the template: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let expected = Replayer::final_blobs(repo, &name, cfg, &scaffold);

            let repo_state = match StatusReport::repo_drift(&dir, repo, &expected) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("bower: {e}");
                    return ExitCode::FAILURE;
                }
            };

            let report = StatusReport {
                repo: repo.repo.0.clone(),
                steps: repo.steps.len(),
                site: StatusReport::site_drift(
                    site_dir,
                    &name,
                    &bower::publish::Publish::site_fingerprint(
                        &book_for_site,
                        &resolved.lock_text(),
                        &site_assets,
                    ),
                    cfg.repos
                        .get(&repo.repo.0)
                        .is_some_and(|r| r.site_branch.is_some()),
                    &seal,
                ),
                // The lock covers the whole book, so every repo reports the same
                // verdict for it. Repeating it beats hiding it above the repo it
                // applies to.
                lock: lock.clone(),
                repo_state,
                media: narrated.clone(),
            };
            print!("{report}");
            drifted |= report.has_drift();
            if matches!(report.repo_state, RepoDrift::Stale { .. }) {
                let only = if single {
                    String::new()
                } else {
                    format!(" --repo {}", repo.repo.0)
                };
                fixes.push(format!("build{only} -o {}", out.display()));
            }
            if report.site.needs_render() && !fixes.iter().any(|f| f.starts_with("publish")) {
                fixes.push(format!("publish --target html -o {}", site_dir.display()));
            }
        }

        if drifted {
            Self::print_fixes(book_root, &fixes);
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        }
    }

    fn run_push(
        book_root: &Path,
        cfg: &BookConfig,
        only: Option<&str>,
        out: &Path,
        site_dir: &Path,
        execute: bool,
    ) -> ExitCode {
        let Some(resolved) = Self::resolve(book_root, cfg) else {
            return ExitCode::FAILURE;
        };

        let forge = match GitHubForge::preflight() {
            Ok(f) => f,
            Err(e) => {
                eprintln!("bower: {e}");
                return ExitCode::FAILURE;
            }
        };

        // The site's fingerprint covers the chapters' prose, not only the plan.
        let Some((book, site_assets)) = Self::site_inputs(book_root) else {
            return ExitCode::FAILURE;
        };
        let Some(seal) = Self::site_seal() else {
            return ExitCode::FAILURE;
        };
        let fingerprint =
            bower::publish::Publish::site_fingerprint(&book, &resolved.lock_text(), &site_assets);

        let selected: Vec<_> = resolved
            .repos
            .iter()
            .filter(|r| only.is_none_or(|want| want == r.repo.0))
            .collect();

        if selected.is_empty() {
            eprintln!("bower: no repo matched");
            return ExitCode::FAILURE;
        }
        let single = selected.len() == 1;
        let mut blocked = false;

        for repo in selected {
            let Some(dir) = Self::repo_dir(out, single, &repo.repo.0) else {
                return ExitCode::FAILURE;
            };

            let plan = match PushPlan::plan_push(
                &forge,
                cfg,
                &fingerprint,
                repo,
                &dir,
                site_dir,
                &seal,
                book_root,
            ) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("bower: {e}");
                    return ExitCode::FAILURE;
                }
            };

            if !Self::report_push(&forge, plan, &dir, book_root, execute, &mut blocked) {
                return ExitCode::FAILURE;
            }
        }

        if blocked {
            eprintln!("\nnothing was published");
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        }
    }

    /// The book's `template.typ`, `None` when it has none, or `Err` (said on
    /// stderr) when it is refused. Through `BookPath`, so a link is refused,
    /// not followed (EPIC-29, Q1). Typst reads it later, by path.
    fn typst_template(book_root: &Path) -> Result<Option<PathBuf>, ()> {
        match bower::materialize::BookPath::resolve(book_root, "template.typ") {
            Ok(t) => Ok(Some(t.path().to_path_buf())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => {
                eprintln!("bower: template.typ: {e}");
                Err(())
            }
        }
    }

    fn run_publish(book_root: &Path, cfg: &BookConfig, target: Target, out: &Path) -> ExitCode {
        let Some((book, site_assets)) = Self::site_inputs(book_root) else {
            return ExitCode::FAILURE;
        };
        let bound = Self::resolve(book_root, cfg)
            .and_then(|plan| Self::media(&book, &plan).map(|media| (plan, media)));
        let Some((resolved, media)) = bound else {
            return ExitCode::FAILURE;
        };
        let tables = Tables::check(&book, book_root).map_err(|e| eprintln!("bower: {e}"));
        let Ok(tables) = tables else {
            return ExitCode::FAILURE;
        };
        let meta = match BookMeta::load(book_root) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("bower: {e}");
                return ExitCode::FAILURE;
            }
        };

        let links: std::collections::BTreeMap<_, _> = cfg
            .repos
            .iter()
            .map(|(name, r)| (name.clone(), r.links.clone()))
            .collect();

        // The edition names the artifact: an `.epub` on a release page should say
        // which edition it is without the page around it.
        // A table's still (EPIC-21) is an asset like any image, drawn rather
        // than found, so paper's link to it is rebased with the rest.
        let mut assets = bower::publish::Publish::book_assets(book_root);
        assets.extend(tables.stills());
        // The home page's blocks (EPIC-28) and the back matter (EPIC-12) go
        // through the same seam as a table.
        let mut renders = tables.renders(target, cfg.site.as_deref());
        renders.extend(bower::home::Home::new(meta.clone(), cfg).renders(&book, &resolved, &media));
        renders.extend(Media::renders(
            &media,
            &resolved,
            target,
            cfg.site.as_deref(),
        ));
        renders.extend(Indices::renders(&book, &resolved, &links, target));
        let plan: RenderPlan = renders.render_plan(
            &book,
            &resolved,
            meta,
            target,
            &links,
            cfg.version.clone(),
            assets,
        );

        let extra = match Self::site_extra(target, &resolved, &media, cfg, book_root) {
            Ok(extra) => extra,
            Err(e) => {
                eprintln!("bower: {e}");
                return ExitCode::FAILURE;
            }
        };

        // Every renderer is checked before anything is written, so a missing
        // binary costs nothing and says how to fix itself.
        let Ok(template) = Self::typst_template(book_root) else {
            return ExitCode::FAILURE;
        };
        let Ok(seal) = Self::render_seal(cfg, target) else {
            return ExitCode::FAILURE;
        };
        let renderer: Box<dyn Renderer> = match target {
            Target::Epub => Box::new(PandocRenderer),
            Target::Html => Box::new(MdBookRenderer {
                book_root: book_root.to_path_buf(),
                extra,
                // Only a book that ships a site needs the marker beside its HTML.
                // Marked exactly when sealed: when the book ships a site.
                site_marker: seal.is_some().then(|| {
                    let name = Replayer::book_name(book_root, "book");
                    // The fingerprint, not the lock: prose changes the render
                    // without changing the plan.
                    let fp = bower::publish::Publish::site_fingerprint(
                        &book,
                        &resolved.lock_text(),
                        &site_assets,
                    );
                    bower::publish::Publish::site_marker(&name, &fp)
                }),
                seal,
                // Where the site is served decides `404.html`'s `<base href>`.
                site_path: cfg.site.as_deref().map(MdBookRenderer::site_path),
            }),
            Target::Pdf => Box::new(TypstRenderer {
                // One epoch, every artifact: the value that already pins commit
                // times pins the PDF's too.
                epoch: cfg.epoch.unix_timestamp(),
                template,
            }),
        };
        if let Err(e) = renderer.preflight() {
            eprintln!("bower: {e}");
            return ExitCode::FAILURE;
        }

        println!(
            "{} — {} chapters → {target}",
            plan.meta.title,
            plan.chapters.len()
        );
        match renderer.render(&plan, out) {
            Ok(a) => {
                println!("wrote {} ({} bytes)", a.path.display(), a.bytes);
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("bower: {e}");
                ExitCode::FAILURE
            }
        }
    }

    /// What the HTML book carries beside its pages: the recordings and their
    /// player (EPIC-26), and the modules its REPL controls load (EPIC-25).
    /// The recordings first: a missing file costs nothing, a module a build.
    fn site_extra(
        target: Target,
        resolved: &BookPlan,
        media: &MediaPlan,
        cfg: &BookConfig,
        book_root: &Path,
    ) -> Result<Vec<bower::publish::RenderAsset>, String> {
        let mut extra = match target {
            Target::Html => Media::assets(media, book_root)?,
            Target::Epub | Target::Pdf => Vec::new(),
        };
        extra.extend(bower::repl::Repl::modules_for(
            target, resolved, cfg, book_root,
        )?);
        Ok(extra)
    }

    /// Print one repo's push plan and, with `--execute`, carry it out.
    ///
    /// Split out of `run_push` because the two halves — deciding what to say, and
    /// deciding whether to act — read better apart, and together they ran past the
    /// line limit.
    /// Push the rendered book, then make GitHub actually serve it.
    ///
    /// Its own function because a pushed branch is not a served site, and saying so
    /// takes enough lines to push `report_push` over the length limit — which is
    /// the second time that limit has noticed this exact seam.
    fn publish_site(forge: &dyn Forge, remote: &str, s: &SitePush) -> bool {
        match forge.push_tree(&s.dir, remote, &s.branch, &s.digest) {
            Ok(o) => println!("  site      pushed {} files to {}", o.tags, s.branch),
            Err(e) => {
                eprintln!("bower: {e}");
                return false;
            }
        }
        // Only when the plan found Pages needing it: a branch this run created, or
        // one whose Pages never took. Otherwise Pages is already listening, and
        // the push itself triggers the build.
        if s.pages.is_some() {
            match forge.enable_pages(remote, &s.branch) {
                Ok(a) => println!("  pages     {}", Self::describe_pages(&a, &s.branch)),
                Err(e) => {
                    eprintln!("bower: {e}");
                    return false;
                }
            }
        }
        true
    }

    /// One line naming a planned release's tag and its assets, for the push report.
    fn describe_release(r: &ReleasePush) -> String {
        format!(
            "{} — {} file(s): {}",
            r.tag,
            r.assets.len(),
            r.assets
                .iter()
                .filter_map(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join(", ")
        )
    }

    /// One line saying what the Pages step did, for the push report.
    fn describe_pages(action: &PagesAction, branch: &str) -> String {
        match action {
            PagesAction::Create => format!("enabled, serving `{branch}`; first build requested"),
            PagesAction::Repoint => {
                format!("repointed at `{branch}` — it had never served a page; build requested")
            }
            PagesAction::BuildOnly => format!("already serving `{branch}`; build requested"),
            PagesAction::LeaveAlone { serving } => {
                format!("left alone — this repository already serves {serving}")
            }
        }
    }

    /// One line saying what the Pages step will do, for the dry run.
    fn describe_planned_pages(action: &PagesAction, branch: &str) -> String {
        match action {
            PagesAction::Create => {
                format!("will enable GitHub Pages on `{branch}` and build it once")
            }
            PagesAction::Repoint => format!(
                "will repoint GitHub Pages at `{branch}` — it has never served a page — \
                 and build it once"
            ),
            PagesAction::BuildOnly => format!("already serving `{branch}`; will request one build"),
            PagesAction::LeaveAlone { serving } => {
                format!("will be left alone — this repository already serves {serving}")
            }
        }
    }

    fn report_push(
        forge: &dyn Forge,
        plan: PushPlan,
        dir: &Path,
        book_root: &Path,
        execute: bool,
        blocked: &mut bool,
    ) -> bool {
        match plan {
            PushPlan::NotConfigured { repo } => {
                println!("{repo}: no `github` key — this book does not publish it");
            }
            PushPlan::Blocked { repo, reason } => {
                *blocked = true;
                println!("{repo}: REFUSED");
                println!("  {reason}");
            }
            PushPlan::Ready {
                repo,
                remote,
                branch,
                tags,
                schedule,
                remote_heads,
                create,
                site,
                release,
            } => {
                println!("{repo} → {remote}");
                println!("  branch    {branch}");
                // Only when there are branches: a straight line's report is
                // unchanged (Decision 13).
                for line in PushPlan::schedule_lines(&schedule) {
                    println!("{line}");
                }
                println!("  tags      {tags}");
                if create {
                    println!("  create    the remote does not exist yet");
                }
                match &site {
                    Some(s) => println!(
                        "  site      {} — {} files{}",
                        s.branch,
                        s.files,
                        if s.create { " (branch is new)" } else { "" }
                    ),
                    None => println!("  site      no `site_branch` — skipped"),
                }
                if let Some(s) = &site
                    && let Some(a) = &s.pages
                {
                    println!("  pages     {}", Self::describe_planned_pages(a, &s.branch));
                }
                match &release {
                    Some(r) => println!("  release   {}", Self::describe_release(r)),
                    None => println!("  release   no `version` or `assets` — skipped"),
                }
                if !execute {
                    println!("  dry run   nothing was sent; pass --execute to publish");
                    return true;
                }
                if create {
                    let desc =
                        format!("Generated from the book `{repo}`. Do not open pull requests.");
                    if let Err(e) = forge.create(&remote, &desc) {
                        eprintln!("bower: {e}");
                        return false;
                    }
                }
                // Fully qualified: this function's own `execute: bool` parameter
                // shadows the plain name `push::PushPlan::execute`.
                match bower::push::PushPlan::execute(forge, dir, &remote, &schedule, &remote_heads)
                {
                    Ok(done) => {
                        for line in done {
                            println!("  pushed    {line}");
                        }
                    }
                    Err(e) => {
                        eprintln!("bower: {e}");
                        return false;
                    }
                }
                if let Some(s) = site
                    && !Self::publish_site(forge, &remote, &s)
                {
                    return false;
                }
                // Last, and only after the repository is really there: a release
                // pointing at a tag nobody can fetch is worse than no release.
                if let Some(r) = release
                    && !Self::publish_release(forge, &remote, &r, book_root)
                {
                    return false;
                }
            }
        }
        true
    }

    /// Publish the release, last, and only after the repository is really
    /// there. Uploaded from private copies, each re-checked now: the files
    /// were listed before the push ([`bower::push::ReleasePush::stage`]).
    fn publish_release(
        forge: &dyn Forge,
        remote: &str,
        r: &bower::push::ReleasePush,
        book_root: &Path,
    ) -> bool {
        let staged = bower::scratch::Scratch::new("bower-release-").and_then(|s| {
            let assets = r.stage(book_root, s.path())?;
            Ok((s, assets))
        });
        let (_staging, assets) = match staged {
            Ok(pair) => pair,
            Err(e) => {
                eprintln!("bower: cannot stage the release assets: {e}");
                return false;
            }
        };
        let payload = Release {
            tag: r.tag.clone(),
            title: r.title.clone(),
            notes: r.notes.clone(),
            assets,
        };
        match forge.publish_release(remote, &payload) {
            Ok(()) => {
                println!(
                    "  release   {} published with {} file(s)",
                    r.tag,
                    r.assets.len()
                );
                true
            }
            Err(e) => {
                eprintln!("bower: {e}");
                false
            }
        }
    }

    /// Where a render records its site's seal: this user's seals when the
    /// HTML is for a book that ships a site, so `bower push` can tell the site
    /// was not changed since (EPIC-29 Phase 6), and nowhere for any other
    /// render. `Err` after saying why the seals cannot be opened.
    fn render_seal(cfg: &BookConfig, target: Target) -> Result<Option<bower::seal::SiteSeal>, ()> {
        if !matches!(target, Target::Html) || !cfg.repos.values().any(|r| r.site_branch.is_some()) {
            return Ok(None);
        }
        Self::site_seal().map(Some).ok_or(())
    }

    /// This user's site seals (EPIC-29 Phase 6) — or `None` after saying why
    /// not.
    fn site_seal() -> Option<bower::seal::SiteSeal> {
        match bower::seal::SiteSeal::user() {
            Ok(seal) => Some(seal),
            Err(e) => {
                eprintln!("bower: cannot open the site seals in the user cache: {e}");
                None
            }
        }
    }

    /// The book and its assets, read for the site fingerprint — or `None` after
    /// saying why not.
    fn site_inputs(book_root: &Path) -> Option<(BookSource, Vec<bower::publish::AssetBytes>)> {
        let book = BookLoader::new(book_root)
            .load()
            .map_err(|e| eprintln!("bower: {e}"))
            .ok()?;
        let assets = Self::site_assets(book_root, &book)?;
        Some((book, assets))
    }

    /// The book's assets, read for the site fingerprint — or `None` after saying
    /// why not. A figure that cannot be read is a site nobody can render.
    fn site_assets(book_root: &Path, book: &BookSource) -> Option<Vec<bower::publish::AssetBytes>> {
        bower::publish::Publish::site_assets(book_root, &book.media)
            .map_err(|e| eprintln!("bower: {e}"))
            .ok()
    }
}
