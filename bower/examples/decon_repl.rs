//! Golden-vector dumper for the REPL regeneration pack
//! (`docs/deconstruct/repl/`, DECON-01..05).
//!
//! Runs bower's own code, through its public API only, and writes what it
//! observes as JSON under `docs/deconstruct/repl/vectors/`. Never edit a vector by
//! hand: change the code, then rerun
//!
//! ```text
//! cargo run -p bower --example decon_repl [-- <vectors-dir>]
//! ```
//!
//! The page control's client vectors come from `bower/examples/decon_repl_client.mjs`,
//! run under Node.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use bower::config::BookConfig;
use bower::loader::BookLoader;
use bower::publish::Target;
use bower::render;
use bower::repl::Repl;
use bower::verify::{OutputResult, Verifier};
use bower_core::prelude::{BookPlan, ReplCell, RepoCatalog};
use bower_core::source::{BookSource, Chapter};
use serde_json::{Value, json};

type Out = Result<(), String>;
/// One epic's dumper: (repo root, its vectors dir, its scratch dir).
type Job = fn(&Path, &Path, &Path) -> Out;

fn main() -> ExitCode {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let vectors = std::env::args()
        .nth(1)
        .map_or_else(|| root.join("docs/deconstruct/repl/vectors"), PathBuf::from);
    // A fresh private directory, not a fixed name in the shared temp
    // directory that another local user could create first (Aikido
    // 1156678504). Removed when `owned` drops.
    let owned = match bower::scratch::Scratch::new("bower-decon-repl-") {
        Ok(s) => s,
        Err(e) => {
            eprintln!("decon_repl: cannot create a scratch directory: {e}");
            return ExitCode::FAILURE;
        }
    };
    let scratch = owned.path().to_path_buf();
    let jobs: [(&str, Job); 5] = [
        ("session-seam", Decon::session_seam),
        ("transcript-block", Decon::transcript_block),
        ("transcript-verification", Decon::transcript_verification),
        ("module-build", Decon::module_build),
        ("page-control", Decon::page_control),
    ];
    for (slug, job) in jobs {
        let dir = vectors.join(slug);
        if let Err(e) = std::fs::create_dir_all(&dir)
            .map_err(|e| e.to_string())
            .and_then(|()| job(&root, &dir, &scratch.join(slug)))
        {
            eprintln!("decon_repl: {slug}: {e}");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

// ---------------------------------------------------------------- helpers

const CFG_HEAD: &str = concat!(
    "[book]\nepoch = 2026-09-01T00:00:00Z\n\n",
    "[identity]\nname = \"N\"\nemail = \"e@example.invalid\"\n\n",
);

// ---------------------------------------------------- DECON-01 session seam

// ------------------------------------------------ DECON-02 transcript block

const STEP: &str = "<!-- bower repo=\"r\" step=\"one\" file=\"a.txt\" -->\n```text\nx\n```\n";

// ---------------------------------------- DECON-03 transcript verification

/// A shell greeter: one reply per input line; a blank line greets the world.
const GREETER: &str =
    "while IFS= read -r l; do if [ -z \"$l\" ]; then l=world; fi; echo \"Hello, $l!\"; done\n";

// ---------------------------------------------------- DECON-04 module build

// --------------------------------------------------- DECON-05 page control

struct Decon;

impl Decon {
    fn write(dir: &Path, epic: &str, behavior: &str, data: Value) -> Out {
        let doc = json!({ "epic": epic, "behavior": behavior, "data": data });
        let mut text = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())?;
        text.push('\n');
        let path = dir.join(format!("{behavior}.json"));
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("wrote {}", path.display());
        Ok(())
    }

    fn book(chapters: &[(&str, &str)]) -> BookSource {
        BookSource::from_chapters(chapters.iter().map(|&(p, t)| Chapter::new(p, t)).collect())
    }

    /// Plan a book; the refusals as their messages, in order, on failure.
    fn planned(chapters: &[(&str, &str)], repos: &[&str]) -> Result<BookPlan, Vec<String>> {
        BookPlan::resolve(&Self::book(chapters), &RepoCatalog::from_names(repos))
            .map_err(|errs| errs.0.iter().map(ToString::to_string).collect())
    }

    fn cell_json(c: &ReplCell) -> Value {
        json!({
            "at": c.loc.to_string(),
            "command": c.command,
            "prompt": c.prompt,
            "exchanges": c.exchanges().iter().map(|e| json!({"input": e.input, "reply": e.reply})).collect::<Vec<_>>(),
            "stdin": c.stdin(),
            "expected_output": c.expected(),
        })
    }

    fn config(repo_body: &str) -> Result<BookConfig, String> {
        BookConfig::parse(&format!("{CFG_HEAD}[repos.r]\n{repo_body}")).map_err(|e| e.to_string())
    }

    /// The checked transcripts the two sample books ship: the seam's contract,
    /// seen from the outside.
    fn session_seam(root: &Path, dir: &Path, _: &Path) -> Out {
        let mut books = Vec::new();
        for name in ["hello-playbook", "rust4failures"] {
            let book_root = root.join("books").join(name);
            let cfg = BookConfig::load(&book_root).map_err(|e| e.to_string())?;
            let source = BookLoader::new(&book_root)
                .load()
                .map_err(|e| e.to_string())?;
            let p = BookPlan::resolve(&source, &cfg.catalog()).map_err(|e| e.to_string())?;
            let mut cells = Vec::new();
            for repo in &p.repos {
                for step in &repo.steps {
                    for c in &step.repls {
                        let mut v = Self::cell_json(c);
                        v["repo"] = json!(repo.repo.0);
                        v["step"] = json!(step.id.0);
                        cells.push(v);
                    }
                }
            }
            books.push(json!({ "book": name, "transcripts": cells }));
        }
        Self::write(dir, "DECON-01", "sample-transcripts", json!(books))
    }

    fn transcript_block(_: &Path, dir: &Path, _: &Path) -> Out {
        // Input marking: which fence lines are inputs, for a prompt.
        let mut marking = Vec::new();
        for (prompt, lines) in [
            (
                None,
                vec![
                    ">",
                    "> ",
                    "> Ada",
                    ">Ada",
                    ">  two spaces",
                    " > indented",
                    "Hello",
                    "> > nested",
                    "",
                ],
            ),
            (
                Some("hand>"),
                vec![
                    "hand>",
                    "hand> AS KD",
                    "hand>AS",
                    "> AS",
                    "hand>  AS",
                    "hand",
                ],
            ),
            (Some("$"), vec!["$ ls", "$", "$$ x"]),
        ] {
            let directive = match prompt {
                Some(p) => format!("<!-- bower repo=\"r\" repl=\"r\" prompt=\"{p}\" -->\n"),
                None => "<!-- bower repo=\"r\" repl=\"r\" -->\n".to_string(),
            };
            let first = prompt.unwrap_or(">");
            let text = format!("{STEP}{directive}```text\n{first}\n```\n");
            let p = Self::planned(&[("ch.md", &text)], &["r"]).map_err(|e| e.join("; "))?;
            let cell = &p.repos[0].steps[0].repls[0];
            let cases: Vec<Value> = lines
                .iter()
                .map(|l| json!({ "line": l, "input": cell.input_of(l) }))
                .collect();
            marking.push(json!({ "prompt": cell.prompt, "cases": cases }));
        }
        Self::write(dir, "DECON-02", "input-marking", json!(marking))?;

        // Exchanges: a fence body as (input, reply) pairs, and what it implies.
        let mut exchanges = Vec::new();
        for (name, directive_extra, body) in [
            ("one-exchange", "", "> Ada\nHello, Ada!\n"),
            ("blank-input", "", "> Ada\nHello, Ada!\n>\nHello, world!\n"),
            (
                "multi-line-reply",
                "",
                "> help\ngreet <name>\ncount\nhelp\n> count\n1\n",
            ),
            ("input-without-reply", "", "> quietly\n> Ada\nHello, Ada!\n"),
            ("empty-fence", "", ""),
            (
                "custom-prompt",
                " prompt=\"hand>\"",
                "hand> AS KD\nYour cards: AS KD\n",
            ),
            (
                "custom-prompt-trailing-space",
                " prompt=\"hand> \"",
                "hand> AS\nYour cards: AS\n",
            ),
            (
                "default-marker-is-reply-under-custom-prompt",
                " prompt=\"hand>\"",
                "hand> AS\n> not an input\n",
            ),
            ("elision-line-in-reply", "", "> list\nfirst\n[...]\nlast\n"),
            ("blank-line-in-reply", "", "> two\nline one\n\nline three\n"),
            ("command-whitespace-normalized", "", "> a\nb\n"),
        ] {
            let command = if name == "command-whitespace-normalized" {
                "cargo   run  -q\t--example repl"
            } else {
                "cargo run -q --example repl"
            };
            let text = format!(
                "{STEP}<!-- bower repo=\"r\" repl=\"{command}\"{directive_extra} -->\n```text\n{body}```\n"
            );
            let p = Self::planned(&[("ch.md", &text)], &["r"]).map_err(|e| e.join("; "))?;
            let cell = &p.repos[0].steps[0].repls[0];
            let mut v = Self::cell_json(cell);
            v["name"] = json!(name);
            v["fence"] = json!(body);
            v["directive"] = json!(format!("repl=\"{command}\"{directive_extra}"));
            exchanges.push(v);
        }
        Self::write(dir, "DECON-02", "exchanges", json!(exchanges))?;

        // Binding and refusals.
        let mut binding = Vec::new();
        let two_steps = concat!(
            "<!-- bower repo=\"r\" step=\"one\" file=\"a.txt\" -->\n```text\nx\n```\n",
            "<!-- bower repo=\"r\" step=\"two\" file=\"b.txt\" -->\n```text\ny\n```\n",
        );
        let cases: Vec<(&str, String, Vec<&str>)> = vec![
            ("nearest-preceding-step", format!("{two_steps}<!-- bower repo=\"r\" repl=\"r\" -->\n```text\n> a\n```\n"), vec!["r"]),
            ("explicit-step", format!("{two_steps}<!-- bower repo=\"r\" repl=\"r\" step=\"one\" -->\n```text\n> a\n```\n"), vec!["r"]),
            ("nearest-step-of-its-own-repo", format!("{STEP}<!-- bower repo=\"q\" step=\"other\" file=\"c.txt\" -->\n```text\nz\n```\n<!-- bower repo=\"r\" repl=\"r\" -->\n```text\n> a\n```\n"), vec!["r", "q"]),
            ("two-blocks-one-step-document-order", format!("{STEP}<!-- bower repo=\"r\" repl=\"first\" -->\n```text\n> a\n```\n<!-- bower repo=\"r\" repl=\"second\" -->\n```text\n> b\n```\n"), vec!["r"]),
            ("before-any-step", format!("<!-- bower repo=\"r\" repl=\"r\" -->\n```text\n> a\n```\n{STEP}"), vec!["r"]),
            ("unknown-step", format!("{STEP}<!-- bower repo=\"r\" repl=\"r\" step=\"ghost\" -->\n```text\n> a\n```\n"), vec!["r"]),
            ("tree-key", format!("{STEP}<!-- bower repo=\"r\" repl=\"r\" file=\"a.rs\" -->\n```text\n> a\n```\n"), vec!["r"]),
            ("output-key", format!("{STEP}<!-- bower repo=\"r\" repl=\"r\" output=\"run\" run=\"x\" -->\n```text\n> a\n```\n"), vec!["r"]),
            ("expect-key", format!("{STEP}<!-- bower repo=\"r\" repl=\"r\" expect=\"pass\" -->\n```text\n> a\n```\n"), vec!["r"]),
            ("exercise-key", format!("{STEP}<!-- bower repo=\"r\" repl=\"r\" exercise=\"x\" -->\n```text\n> a\n```\n"), vec!["r"]),
            ("step-claims-compile-fail", "<!-- bower repo=\"r\" step=\"broken\" file=\"a.txt\" expect=\"compile_fail\" -->\n```text\nx\n```\n<!-- bower repo=\"r\" repl=\"r\" -->\n```text\n> a\n```\n".to_string(), vec!["r"]),
            ("step-claims-test-fail", "<!-- bower repo=\"r\" step=\"red\" file=\"a.txt\" expect=\"test_fail\" -->\n```text\nx\n```\n<!-- bower repo=\"r\" repl=\"r\" -->\n```text\n> a\n```\n".to_string(), vec!["r"]),
            ("step-claims-none", "<!-- bower repo=\"r\" step=\"idle\" file=\"a.txt\" expect=\"none\" -->\n```text\nx\n```\n<!-- bower repo=\"r\" repl=\"r\" -->\n```text\n> a\n```\n".to_string(), vec!["r"]),
            ("reply-before-first-input", format!("{STEP}<!-- bower repo=\"r\" repl=\"r\" -->\n```text\nhello\n> a\n```\n"), vec!["r"]),
            ("default-marker-under-custom-prompt", format!("{STEP}<!-- bower repo=\"r\" repl=\"r\" prompt=\"hand>\" -->\n```text\n> a\n```\n"), vec!["r"]),
            ("prompt-without-repl", format!("{STEP}<!-- bower repo=\"r\" prompt=\"hand>\" -->\n```text\n> a\n```\n"), vec!["r"]),
            ("blank-repl", format!("{STEP}<!-- bower repo=\"r\" repl=\" \" -->\n```text\n> a\n```\n"), vec!["r"]),
            ("blank-prompt", format!("{STEP}<!-- bower repo=\"r\" repl=\"r\" prompt=\" \" -->\n```text\n> a\n```\n"), vec!["r"]),
            ("no-fence", format!("{STEP}<!-- bower repo=\"r\" repl=\"r\" -->\n\nprose\n"), vec!["r"]),
        ];
        for (name, text, repos) in cases {
            let result = match Self::planned(&[("ch.md", &text)], &repos) {
                Ok(p) => {
                    let mut bound = Vec::new();
                    for repo in &p.repos {
                        for s in &repo.steps {
                            for c in &s.repls {
                                bound.push(json!({ "repo": repo.repo.0, "step": s.id.0, "seq": s.seq, "at": c.loc.to_string(), "command": c.command }));
                            }
                        }
                    }
                    json!({ "bound": bound })
                }
                Err(errors) => json!({ "refused": errors }),
            };
            binding
                .push(json!({ "name": name, "chapter": text, "repos": repos, "result": result }));
        }
        Self::write(dir, "DECON-02", "binding", json!(binding))?;

        // The lock records each transcript, line by line, and nothing else moves.
        let with = format!(
            "{STEP}<!-- bower repo=\"r\" repl=\"cargo  run -q\" prompt=\"hand>\" -->\n```text\nhand> AS\nYour cards: AS\n\n```\n"
        );
        let without = STEP.to_string();
        let empty =
            format!("{STEP}<!-- bower repo=\"r\" repl=\"cargo run -q\" -->\n```text\n```\n");
        let lock = |t: &str| -> Result<String, String> {
            Self::planned(&[("ch.md", t)], &["r"])
                .map(|p| p.lock_text())
                .map_err(|e| e.join("; "))
        };
        Self::write(
            dir,
            "DECON-02",
            "lock",
            json!([
                { "name": "with-transcript", "chapter": with, "lock": lock(&with)? },
                { "name": "empty-transcript", "chapter": empty, "lock": lock(&empty)? },
                { "name": "without-transcript", "chapter": without, "lock": lock(&without)? },
            ]),
        )
    }

    fn transcript_verification(_: &Path, dir: &Path, scratch: &Path) -> Out {
        let script_block = |name: &str, body: &str, expect: &str| {
            format!(
                "<!-- bower repo=\"r\" step=\"s\" file=\"{name}\"{expect} -->\n```sh\n{body}```\n"
            )
        };
        let repl = |cmd: &str, body: &str| {
            format!("<!-- bower repo=\"r\" repl=\"{cmd}\" -->\n```text\n{body}```\n")
        };
        let printf_two = "printf 'one\\ntwo\\n'\n";
        let cases: Vec<(&str, String, &str)> = vec![
            (
                "matches",
                format!(
                    "{}{}",
                    script_block("g.sh", GREETER, ""),
                    repl("sh g.sh", "> Ada\nHello, Ada!\n>\nHello, world!\n")
                ),
                "",
            ),
            (
                "reply-drifts",
                format!(
                    "{}{}",
                    script_block("g.sh", GREETER, ""),
                    repl("sh g.sh", "> Ada\nHello, Ada!\n> Grace\nHi, Grace!\n")
                ),
                "",
            ),
            (
                "missing-reply",
                format!(
                    "{}{}",
                    script_block("g.sh", GREETER, ""),
                    repl("sh g.sh", "> Ada\nHello, Ada!\n> Grace\n")
                ),
                "",
            ),
            (
                "extra-reply-line",
                format!(
                    "{}{}",
                    script_block("g.sh", GREETER, ""),
                    repl("sh g.sh", "> Ada\nHello, Ada!\nand more\n")
                ),
                "",
            ),
            (
                "elision-in-transcript",
                format!(
                    "{}{}",
                    script_block(
                        "p.sh",
                        "cat > /dev/null\nprintf 'one\\ntwo\\nthree\\n'\n",
                        ""
                    ),
                    repl("sh p.sh", "> go\none\n[...]\nthree\n")
                ),
                "",
            ),
            (
                "program-ignores-stdin",
                format!(
                    "{}{}",
                    script_block("p.sh", printf_two, ""),
                    repl("sh p.sh", "> anything\none\ntwo\n")
                ),
                "",
            ),
            (
                "trailing-whitespace-and-ansi",
                format!(
                    "{}{}",
                    script_block(
                        "p.sh",
                        "cat > /dev/null\nprintf 'one   \\n\\033[1mtwo\\033[0m\\n'\n",
                        ""
                    ),
                    repl("sh p.sh", "> go\none\ntwo\n")
                ),
                "",
            ),
            (
                "stderr-interleaved",
                format!(
                    "{}{}",
                    script_block(
                        "p.sh",
                        "while IFS= read -r l; do echo \"out $l\"; echo \"err $l\" >&2; done\n",
                        ""
                    ),
                    repl("sh p.sh", "> a\nout a\nerr a\n> b\nout b\nerr b\n")
                ),
                "",
            ),
            (
                "empty-transcript-not-run",
                format!(
                    "{}{}",
                    script_block("g.sh", GREETER, ""),
                    repl("sh g.sh", "")
                ),
                "",
            ),
            (
                "inputs-without-replies",
                format!(
                    "{}{}",
                    script_block("g.sh", GREETER, ""),
                    repl("sh g.sh", "> Ada\n")
                ),
                "",
            ),
            (
                "program-missing",
                format!(
                    "{}{}",
                    script_block("g.sh", GREETER, ""),
                    repl("no-such-program-for-decon", "> Ada\nHello, Ada!\n")
                ),
                "",
            ),
            (
                "step-claim-broken",
                format!(
                    "{}{}",
                    script_block("g.sh", GREETER, ""),
                    repl("sh g.sh", "> Ada\nHello, Ada!\n")
                ),
                "check = \"false\"\n",
            ),
            (
                "timeout",
                format!(
                    "{}{}",
                    script_block("slow.sh", "sleep 5\n", ""),
                    repl("sh slow.sh", "> Ada\nHello, Ada!\n")
                ),
                "timeout = 1\n",
            ),
        ];
        let mut out = Vec::new();
        for (name, text, extra) in cases {
            let p = Self::planned(&[("ch.md", &text)], &["r"])
                .map_err(|e| format!("{name}: {}", e.join("; ")))?;
            let check = if extra.contains("check") {
                ""
            } else {
                "check = \"true\"\n"
            };
            let cfg = Self::config(&format!("{check}verify = \"true\"\n{extra}"))?;
            let work = scratch.join(name);
            std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
            let report = Verifier {
                config: &cfg,
                book_root: &work,
                work_dir: &work,
                cache_dir: &work,
                jobs: 1,
                runner: &bower::runner::HostRunner,
            }
            .run(&p.repos[0], None, None)
            .map_err(|e| format!("{name}: {e}"))?;
            let step = &report.verdicts[0];
            let judged: Vec<Value> = step
                .outputs
                .iter()
                .filter(|o| o.repl)
                .map(|o| {
                    let result = match &o.result {
                        OutputResult::Matches => json!({ "kind": "matches" }),
                        OutputResult::NotRecorded => json!({ "kind": "not-recorded" }),
                        OutputResult::Drifted(d) => json!({ "kind": "drifted", "reply_line": d.line, "recorded": d.recorded, "live": d.live }),
                        OutputResult::Unjudged => json!({ "kind": "unjudged" }),
                        OutputResult::TimedOut => json!({ "kind": "timed-out" }),
                        OutputResult::CouldNotRun(_) => json!({ "kind": "could-not-run" }),
                    };
                    json!({ "at": o.loc.to_string(), "live": o.live, "result": result })
                })
                .collect();
            let claim = match &step.verdict {
                bower::verify::Verdict::Upheld => "upheld",
                bower::verify::Verdict::Broken { .. } => "broken",
                bower::verify::Verdict::Skipped => "skipped",
            };
            out.push(json!({
                "name": name,
                "chapter": text,
                "repo_config": format!("{check}verify = \"true\"\n{extra}"),
                "step_claim": claim,
                "transcripts": judged,
            }));
        }
        Self::write(dir, "DECON-03", "judging", json!(out))
    }

    fn module_build(_: &Path, dir: &Path, scratch: &Path) -> Out {
        let repl = "<!-- bower repo=\"r\" repl=\"sh x\" -->\n```text\n> a\n```\n";
        let builder = |body: &str| {
            format!("<!-- bower repo=\"r\" step=\"s\" file=\"build.sh\" -->\n```sh\n{body}```\n")
        };
        let writes_session = "printf 'export class Session {}' > \"$1/m.js\"\nprintf 'wasm' > \"$1/m_bg.wasm\"\nprintf 'x' > \"$1/m_bg.js\"\nprintf '*' > \"$1/.gitignore\"\n";
        let later = "<!-- bower repo=\"r\" step=\"t\" file=\"note.txt\" -->\n```text\nn\n```\n<!-- bower repo=\"r\" step=\"u\" file=\"note2.txt\" -->\n```text\nn\n```\n";
        let cases: Vec<(&str, String, Option<&str>)> = vec![
            (
                "one-step",
                format!("{}{repl}", builder(writes_session)),
                Some("sh build.sh {out}"),
            ),
            (
                "two-blocks-one-step",
                format!("{}{repl}{repl}", builder(writes_session)),
                Some("sh build.sh {out}"),
            ),
            (
                "two-bound-steps",
                format!("{}{repl}{later}{repl}", builder(writes_session)),
                Some("sh build.sh {out}"),
            ),
            (
                "no-repl-build",
                format!("{}{repl}", builder(writes_session)),
                None,
            ),
            (
                "no-repl-block",
                builder(writes_session),
                Some("sh build.sh {out}"),
            ),
            (
                "build-fails",
                format!("{}{repl}", builder("echo cannot build >&2\nexit 3\n")),
                Some("sh build.sh {out}"),
            ),
            (
                "no-js-module",
                format!("{}{repl}", builder("printf 'wasm' > \"$1/m_bg.wasm\"\n")),
                Some("sh build.sh {out}"),
            ),
            (
                "no-session-export",
                format!(
                    "{}{repl}",
                    builder("printf 'export class Other {}' > \"$1/m.js\"\n")
                ),
                Some("sh build.sh {out}"),
            ),
        ];
        let mut out = Vec::new();
        for (name, text, cmd) in cases {
            let p = Self::planned(&[("src/ch.md", &text)], &["r"]).map_err(|e| e.join("; "))?;
            let body = cmd.map_or_else(String::new, |c| format!("repl_build = \"{c}\"\n"));
            let cfg = Self::config(&body)?;
            let work = scratch.join(name);
            std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
            let result = match Repl::build(&p, &cfg, &work, &work) {
                Ok(assets) => {
                    let published: BTreeMap<String, String> = assets
                        .iter()
                        .map(|a| {
                            let bytes = match &a.from {
                                bower::publish::AssetSource::Bytes(_) => {
                                    "<the shipped client script>".to_string()
                                }
                                bower::publish::AssetSource::File(p) => {
                                    std::fs::read_to_string(p).unwrap_or_default()
                                }
                            };
                            (a.rel.clone(), bytes)
                        })
                        .collect();
                    let order: Vec<&str> = assets.iter().map(|a| a.rel.as_str()).collect();
                    json!({ "published": published, "order": order })
                }
                Err(e) => json!({ "refused": e.replace(&work.display().to_string(), "<work>") }),
            };
            let module_dirs: Vec<Value> = p.repos[0]
                .steps
                .iter()
                .filter(|s| !s.repls.is_empty())
                .map(|s| json!({ "step": s.id.0, "seq": s.seq, "dir": Repl::module_dir("r", s) }))
                .collect();
            out.push(json!({ "name": name, "chapter": text, "repo_config": body, "module_dirs": module_dirs, "result": result }));
        }
        Self::write(dir, "DECON-04", "build", json!(out))
    }

    fn page_control(_: &Path, dir: &Path, _: &Path) -> Out {
        let step = "<!-- bower repo=\"r\" step=\"s\" file=\"a.rs\" -->\n```rust\nx\n```\n";
        let chapters: Vec<(&str, &str, String)> = vec![
            (
                "one-control-top-level",
                "src/ch.md",
                format!(
                    "{step}<!-- bower repo=\"r\" repl=\"cargo run -q --example repl\" -->\n\n```text\n> Ada\nHello, Ada!\n```\n\nAfter.\n"
                ),
            ),
            (
                "nested-chapter-escapes",
                "src/part/ch.md",
                format!(
                    "{step}<!-- bower repo=\"r\" repl=\"cargo run -q --example repl\" -->\n```text\n> <Ada> & \"Bob\"\nHello, <Ada> & \"Bob\"!\n```\n"
                ),
            ),
            (
                "custom-prompt-empty-transcript",
                "src/1stPerspective/ch01a.md",
                format!(
                    "{step}<!-- bower repo=\"r\" repl=\"cargo run -q --example pkio\" prompt=\"hand>\" -->\n\n```text\n```\n"
                ),
            ),
            (
                "two-controls-script-once",
                "src/ch.md",
                format!(
                    "{step}<!-- bower repo=\"r\" repl=\"sh a\" -->\n```text\n> a\nA\n```\n\nBetween.\n\n<!-- bower repo=\"r\" repl=\"sh b\" -->\n````text\n> b\n```\nB\n````\n"
                ),
            ),
            (
                "checkout-in-caption",
                "src/ch.md",
                format!(
                    "{step}<!-- bower repo=\"r\" repl=\"cargo run -q --example repl\" -->\n```text\n> Ada\nHello, Ada!\n```\n"
                ),
            ),
        ];
        let mut out = Vec::new();
        for (name, path, text) in &chapters {
            // One case gives the repo a checkout template, as a book with a
            // remote has: the caption then leads with the checkout.
            let mut forge: BTreeMap<String, bower::config::LinkTemplates> = BTreeMap::new();
            let mut repo_config = Value::Null;
            if *name == "checkout-in-caption" {
                forge.insert(
                    "r".to_string(),
                    bower::config::LinkTemplates {
                        checkout: Some("git checkout {tag}".to_string()),
                        ..bower::config::LinkTemplates::default()
                    },
                );
                repo_config = json!({ "checkout": "git checkout {tag}" });
            }
            let p = Self::planned(&[(path, text)], &["r"]).map_err(|e| e.join("; "))?;
            let mut targets = BTreeMap::new();
            for (t, label) in [
                (Target::Html, "html"),
                (Target::Epub, "epub"),
                (Target::Pdf, "pdf"),
            ] {
                targets.insert(
                    label,
                    render::Renders::default().chapter(text, path, &p, &forge, t),
                );
            }
            out.push(
                json!({ "name": name, "chapter_path": path, "chapter": text, "links": repo_config, "rendered": targets }),
            );
        }
        Self::write(dir, "DECON-05", "render", json!(out))
    }
}
