//! The REPL control (EPIC-25): a `repl="…"` block's transcript, in the page.
//!
//! The kernel binds each block to a step (`ReplCell`), and `bower verify`
//! feeds its inputs to the step's own program and judges the replies. This
//! module does the other two jobs: it renders the transcript — a live prompt
//! in HTML, text on paper — and it builds the wasm module the prompt loads,
//! with the repo's `repl_build` command, in the bound step's tree.
//!
//! Bower writes no binding code. The `Session` the module exports, its
//! `#[wasm_bindgen]` lines, and the command that builds it are all book
//! content (spec § 15.2).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use bower_core::prelude::{BookPlan, Capture, CapturedOutput, PlannedStep, ReplCell};

use crate::config::{BookConfig, LinkTemplates};
use crate::materialize::{Blobs, Materialize};
use crate::publish::{AssetSource, RenderAsset, Target};
use crate::render::StepText;
use crate::verify::{DEFAULT_TIMEOUT, TOOLCHAIN_PROBE, Verifier};

/// The REPL control's render and build.
pub struct Repl;

impl Repl {
    /// Where everything the control loads lands in the HTML book.
    pub const DIR: &str = "repl";
    /// The script every page with a control loads, written beside the modules.
    pub const SCRIPT: &str = include_str!("repl.js");
    /// The name every module's entry point is published under, whatever the
    /// build called it.
    pub const ENTRY: &str = "session.js";
    /// What a module must export, as wasm-bindgen writes it in the JS glue.
    const EXPORT: &str = "class Session";

    /// `repl/<repo>/<seq>`: the bound step's module directory. The step's seq,
    /// not its id, so a book cannot name a path with a step id.
    #[must_use]
    pub fn module_dir(repo: &str, step: &PlannedStep) -> String {
        format!("{}/{repo}/{:03}", Self::DIR, step.seq)
    }

    /// The block in place of its fence, for `target`: in HTML, the control
    /// and (when `with_script`) its script; on paper, the transcript as text.
    /// Both carry the caption an `output="run"` block gets.
    #[must_use]
    pub fn render(
        chapter: &str,
        repo: &str,
        step: &PlannedStep,
        cell: &ReplCell,
        links: Option<&LinkTemplates>,
        target: Target,
        with_script: bool,
    ) -> Vec<String> {
        let caption = StepText::output_caption(
            step,
            &CapturedOutput {
                loc: cell.loc.clone(),
                capture: Capture::Run,
                run: Some(cell.command.clone()),
                info: cell.info.clone(),
                lines: Vec::new(),
            },
            links,
        );
        let mut out = vec![caption, String::new()];
        match target {
            Target::Html => {
                let up = "../".repeat(Self::depth(chapter));
                let module = format!("{up}{}/{}", Self::module_dir(repo, step), Self::ENTRY);
                let log: Vec<String> = cell.lines.iter().map(|l| Self::escape(l)).collect();
                // No blank line inside: `CommonMark` ends an HTML block at one.
                out.push(format!(
                    r#"<div class="bower-repl" data-module="{}" data-prompt="{}">"#,
                    Self::escape(&module),
                    Self::escape(&cell.prompt)
                ));
                out.push(format!(
                    r#"<pre class="bower-repl-log">{}</pre>"#,
                    log.join("\n")
                ));
                out.push("</div>".to_string());
                if with_script {
                    out.push(format!(
                        r#"<script type="module" src="{up}{}/repl.js"></script>"#,
                        Self::DIR
                    ));
                }
            }
            Target::Epub | Target::Pdf => {
                out.push("```text".to_string());
                out.extend(cell.lines.iter().cloned());
                out.push("```".to_string());
            }
        }
        out
    }

    /// The modules a `target` render needs: [`Repl::build`]'s, under the
    /// book's directory in the per-user cache ([`crate::scratch::UserCache`]),
    /// for HTML; none for paper, which prints the transcripts. Not a fixed
    /// path in the shared temp directory, where another local user could
    /// plant the modules that get published (Aikido 1156678504).
    ///
    /// # Errors
    ///
    /// As [`Repl::build`].
    pub fn modules_for(
        target: Target,
        plan: &BookPlan,
        config: &BookConfig,
        book_root: &Path,
    ) -> Result<Vec<RenderAsset>, String> {
        match target {
            Target::Html => {
                use crate::scratch::UserCache;
                let work = UserCache::dir(&["repl", &UserCache::book_key(book_root)])
                    .map_err(|e| format!("cannot use the cache directory: {e}"))?;
                Self::build(plan, config, book_root, &work)
            }
            Target::Epub | Target::Pdf => Ok(Vec::new()),
        }
    }

    /// Build every module the book's REPL controls load: one per step that
    /// has a `repl` block, in each repo that sets `repl_build`. Each step's
    /// tree is written under `work` and the command run there, with the
    /// step's toolchain, as `bower verify` runs `check`. Returns the files to
    /// publish under [`Repl::DIR`], the script included; empty for a book
    /// with no module to build.
    ///
    /// # Errors
    ///
    /// The first build that fails, writes no JS module, or writes one that
    /// does not export `Session`, with the block that needed it.
    pub fn build(
        plan: &BookPlan,
        config: &BookConfig,
        book_root: &Path,
        work: &Path,
    ) -> Result<Vec<RenderAsset>, String> {
        let mut out = Vec::new();
        for repo in &plan.repos {
            let name = &repo.repo.0;
            let Some(cfg) = config.repos.get(name) else {
                continue;
            };
            let Some(command) = cfg.repl_build.as_deref() else {
                continue;
            };
            let steps: Vec<&PlannedStep> =
                repo.steps.iter().filter(|s| !s.repls.is_empty()).collect();
            if steps.is_empty() {
                continue;
            }
            Materialize::check_path(name).map_err(|e| e.to_string())?;
            let scaffolding = match &cfg.template {
                Some(dir) => Materialize::template(book_root, dir)
                    .map_err(|e| format!("cannot read {}: {e}", dir.display()))?,
                None => Blobs::new(),
            };
            for step in steps {
                let mut blobs = scaffolding.clone();
                blobs.extend(Materialize::blobs_of(&step.tree));
                let dir = Self::module_dir(name, step);
                let built = Self::build_one(command, &blobs, cfg, work, &dir)
                    .map_err(|why| format!("{}: {why}", step.repls[0].loc))?;
                out.extend(built);
            }
        }
        if !out.is_empty() {
            out.push(RenderAsset {
                rel: format!("{}/repl.js", Self::DIR),
                from: AssetSource::Bytes(Self::SCRIPT.as_bytes().to_vec()),
            });
        }
        Ok(out)
    }

    /// One step's module: the tree written fresh, the command run, the
    /// output checked and listed under `dir`.
    fn build_one(
        command: &str,
        blobs: &Blobs,
        cfg: &crate::config::RepoConfig,
        work: &Path,
        dir: &str,
    ) -> Result<Vec<RenderAsset>, String> {
        let tree = work.join("tree").join(dir);
        let built = work.join("out").join(dir);
        for d in [&tree, &built] {
            if d.exists() {
                std::fs::remove_dir_all(d)
                    .map_err(|e| format!("cannot clear {}: {e}", d.display()))?;
            }
        }
        Materialize::write_tree_to_disk(&tree, blobs)
            .map_err(|e| format!("cannot write the tree: {e}"))?;
        std::fs::create_dir_all(&built)
            .map_err(|e| format!("cannot create {}: {e}", built.display()))?;
        let cmd = command.replace("{out}", &built.display().to_string());
        // The book's own command: it goes through the runner seam (EPIC-29
        // Phase 5), on this machine until EPIC-30.
        let ran = Verifier::run_tree(
            &crate::runner::HostRunner,
            &tree,
            &work.join("target"),
            blobs,
            &cmd,
            None,
            cfg.toolchain.as_deref(),
            TOOLCHAIN_PROBE,
            false,
            cfg.timeout.unwrap_or(DEFAULT_TIMEOUT),
            &cfg.env,
        )
        .map_err(|e| e.to_string())?;
        if !ran.check.success {
            let tail: Vec<&str> = ran.check.output.lines().rev().take(12).collect();
            let tail: Vec<&str> = tail.into_iter().rev().collect();
            return Err(format!(
                "repl_build `{cmd}` failed in the bound step's tree:\n    {}",
                tail.join("\n    ")
            ));
        }
        Self::collect(&built, dir)
    }

    /// The files a build wrote, as assets under `dir`, plus its JS entry
    /// point again as [`Repl::ENTRY`].
    fn collect(built: &Path, dir: &str) -> Result<Vec<RenderAsset>, String> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(built)
            .map_err(|e| format!("cannot read {}: {e}", built.display()))?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .collect();
        files.sort();
        let entry = files
            .iter()
            .find(|p| {
                p.extension().is_some_and(|x| x == "js") && !p.to_string_lossy().ends_with("_bg.js")
            })
            .ok_or("repl_build wrote no JS module into {out}")?
            .clone();
        let glue = std::fs::read_to_string(&entry)
            .map_err(|e| format!("cannot read {}: {e}", entry.display()))?;
        if !glue.contains(Self::EXPORT) {
            return Err(format!(
                "the module repl_build wrote ({}) does not export `Session`",
                entry.display()
            ));
        }
        let mut out: Vec<RenderAsset> = files
            .iter()
            .filter_map(|p| {
                let file = p.file_name()?.to_str()?;
                (!file.starts_with('.')).then(|| RenderAsset {
                    rel: format!("{dir}/{file}"),
                    from: AssetSource::File(p.clone()),
                })
            })
            .collect();
        out.push(RenderAsset {
            rel: format!("{dir}/{}", Self::ENTRY),
            from: AssetSource::File(entry),
        });
        Ok(out)
    }

    /// Every REPL block in `chapter`, by its directive's line, with its repo
    /// and step.
    #[must_use]
    pub fn by_line<'a>(
        plan: &'a BookPlan,
        chapter: &str,
    ) -> BTreeMap<usize, (String, &'a PlannedStep, &'a ReplCell)> {
        let mut out = BTreeMap::new();
        for repo in &plan.repos {
            for step in &repo.steps {
                for cell in step.repls.iter().filter(|c| c.loc.chapter == chapter) {
                    out.insert(cell.loc.line, (repo.repo.0.clone(), step, cell));
                }
            }
        }
        out
    }

    /// How many directories below `src/` a chapter sits.
    fn depth(chapter: &str) -> usize {
        chapter
            .strip_prefix("src/")
            .unwrap_or(chapter)
            .matches('/')
            .count()
    }

    /// Text safe inside an HTML element or a quoted attribute.
    fn escape(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod repl_tests {
    use super::*;
    use bower_core::prelude::{BookPlan, Location, RepoCatalog};
    use bower_core::source::{BookSource, Chapter};

    struct Fx;

    impl Fx {
        fn planned() -> BookPlan {
            let book = BookSource::from_chapters(vec![Chapter::new("src/sub/ch.md", CH)]);
            BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"])).unwrap()
        }

        fn rendered(target: Target, with_script: bool) -> String {
            let p = Self::planned();
            let step = &p.repos[0].steps[0];
            Repl::render(
                "src/sub/ch.md",
                "r",
                step,
                &step.repls[0],
                None,
                target,
                with_script,
            )
            .join("\n")
        }

        fn scratch(case: &str) -> PathBuf {
            let dir = std::env::temp_dir()
                .join("bower-repl-tests")
                .join(case)
                .join(std::process::id().to_string());
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            dir
        }
    }

    const CH: &str = concat!(
        "<!-- bower repo=\"r\" step=\"s\" file=\"a.rs\" -->\n```rust\nx\n```\n",
        "<!-- bower repo=\"r\" repl=\"cargo run -q --example repl\" -->\n",
        "```text\n> <Ada>\nHello, <Ada>!\n```\n",
    );

    #[test]
    fn render__html_is_a_control_over_the_escaped_transcript() {
        let html = Fx::rendered(Target::Html, true);
        assert!(
            html.contains(r#"<div class="bower-repl" data-module="../repl/r/001/session.js" data-prompt="&gt;">"#),
            "{html}"
        );
        assert!(
            html.contains(
                "<pre class=\"bower-repl-log\">&gt; &lt;Ada&gt;\nHello, &lt;Ada&gt;!</pre>"
            ),
            "{html}"
        );
        assert!(
            html.contains(r#"<script type="module" src="../repl/repl.js"></script>"#),
            "{html}"
        );
        assert!(html.contains("$> `cargo run -q --example repl`"), "{html}");
        assert!(!html.lines().skip(2).any(str::is_empty), "{html}");
    }

    #[test]
    fn render__html_carries_the_prompt() {
        let html = Fx::rendered(Target::Html, true);
        assert!(html.contains(r#" data-prompt="&gt;">"#), "{html}");
    }

    #[test]
    fn render__the_script_loads_once() {
        assert!(!Fx::rendered(Target::Html, false).contains("<script"));
    }

    #[test]
    fn render__paper_is_the_transcript_as_text() {
        let epub = Fx::rendered(Target::Epub, true);
        assert!(
            epub.ends_with("```text\n> <Ada>\nHello, <Ada>!\n```"),
            "{epub}"
        );
        assert!(!epub.contains("bower-repl"), "{epub}");
    }

    #[test]
    fn collect__publishes_every_file_and_the_entry_as_session_js() {
        let dir = Fx::scratch("collect");
        std::fs::write(dir.join("hello.js"), "export class Session {}").unwrap();
        std::fs::write(dir.join("hello_bg.wasm"), b"\0asm").unwrap();
        std::fs::write(dir.join(".gitignore"), "*").unwrap();
        let assets = Repl::collect(&dir, "repl/r/001").unwrap();
        let rels: Vec<&str> = assets.iter().map(|a| a.rel.as_str()).collect();
        assert_eq!(
            rels,
            [
                "repl/r/001/hello.js",
                "repl/r/001/hello_bg.wasm",
                "repl/r/001/session.js"
            ]
        );
    }

    #[test]
    fn collect__a_module_without_session_is_refused() {
        let dir = Fx::scratch("no-session");
        std::fs::write(dir.join("hello.js"), "export class Other {}").unwrap();
        let err = Repl::collect(&dir, "repl/r/001").unwrap_err();
        assert!(err.contains("does not export `Session`"), "{err}");
    }

    #[test]
    fn collect__no_module_is_refused() {
        let dir = Fx::scratch("empty");
        assert!(Repl::collect(&dir, "repl/r/001").is_err());
    }

    #[test]
    fn build__a_book_without_repl_build_builds_nothing() {
        let cfg = BookConfig::parse(concat!(
            "[book]\nepoch = 2026-09-01T00:00:00Z\n\n",
            "[identity]\nname = \"N\"\nemail = \"e@example.invalid\"\n\n",
            "[repos.r]\n",
        ))
        .unwrap();
        let work = Fx::scratch("no-build");
        let assets = Repl::build(&Fx::planned(), &cfg, &work, &work).unwrap();
        assert_eq!(assets.len(), 0);
    }

    #[test]
    fn build__runs_the_command_in_the_bound_tree() {
        // A stand-in for wasm-pack: a script in the tree that writes a module
        // into `{out}`, proving the command ran there and got the directory.
        let book = BookSource::from_chapters(vec![Chapter::new(
            "src/ch.md",
            concat!(
                "<!-- bower repo=\"r\" step=\"s\" file=\"build.sh\" -->\n",
                "```sh\nprintf 'export class Session {}' > \"$1/m.js\"\n```\n",
                "<!-- bower repo=\"r\" repl=\"sh x\" -->\n```text\n> a\n```\n",
            ),
        )]);
        let p = BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"])).unwrap();
        let cfg = BookConfig::parse(concat!(
            "[book]\nepoch = 2026-09-01T00:00:00Z\n\n",
            "[identity]\nname = \"N\"\nemail = \"e@example.invalid\"\n\n",
            "[repos.r]\nrepl_build = \"sh build.sh {out}\"\n",
        ))
        .unwrap();
        let work = Fx::scratch("build");
        let assets = Repl::build(&p, &cfg, &work, &work).unwrap();
        let rels: Vec<&str> = assets.iter().map(|a| a.rel.as_str()).collect();
        assert_eq!(
            rels,
            ["repl/r/001/m.js", "repl/r/001/session.js", "repl/repl.js"]
        );
        let loc = Location::new("src/ch.md", 5);
        assert_eq!(p.repos[0].steps[0].repls[0].loc, loc);
    }

    #[test]
    fn build__a_failing_build_names_the_block() {
        let book = BookSource::from_chapters(vec![Chapter::new(
            "src/ch.md",
            concat!(
                "<!-- bower repo=\"r\" step=\"s\" file=\"a.txt\" -->\n```text\nx\n```\n",
                "<!-- bower repo=\"r\" repl=\"sh x\" -->\n```text\n> a\n```\n",
            ),
        )]);
        let p = BookPlan::resolve(&book, &RepoCatalog::from_names(&["r"])).unwrap();
        let cfg = BookConfig::parse(concat!(
            "[book]\nepoch = 2026-09-01T00:00:00Z\n\n",
            "[identity]\nname = \"N\"\nemail = \"e@example.invalid\"\n\n",
            "[repos.r]\nrepl_build = \"false\"\n",
        ))
        .unwrap();
        let work = Fx::scratch("fail");
        let err = Repl::build(&p, &cfg, &work, &work).unwrap_err();
        assert!(
            err.starts_with("src/ch.md:5: repl_build `false` failed"),
            "{err}"
        );
    }
}
