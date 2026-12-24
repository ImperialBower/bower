//! `mdbook-bower` — the preprocessor, driven the way mdBook drives it.
//!
//! These tests speak the real protocol over stdin and stdout rather than
//! calling into the crate, because the protocol is most of what can go wrong:
//! a preprocessor that mangles the JSON envelope fails in ways that look like
//! mdBook bugs rather than Bower ones.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

#[test]
fn supports_html_and_nothing_else() {
    assert!(Fx::run(&["supports", "html"], "").status.success());
    assert!(!Fx::run(&["supports", "epub"], "").status.success());
    // A renderer mdBook has not invented yet must be declined, not assumed.
    assert!(!Fx::run(&["supports", ""], "").status.success());
}

#[test]
fn passthrough_returns_the_book_unchanged() {
    let input = Fx::envelope("# One\n\nSome prose.\n");
    let out = Fx::run(&[], &input);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let sent: serde_json::Value = serde_json::from_str(&input).unwrap();
    let got: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();

    // mdBook expects the book back — the second half of the envelope, alone.
    assert_eq!(got, sent[1]);
}

#[test]
fn bad_stdin_is_an_error_not_a_panic() {
    let out = Fx::run(&[], "not json at all");
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("not valid JSON"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_bare_object_is_rejected() {
    // mdBook always sends a pair. Anything else means the protocol changed
    // under us, and guessing would corrupt someone's book.
    let out = Fx::run(&[], r#"{"sections": []}"#);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("[context, book]"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_bad_directive_fails_the_build() {
    // Annotation rot must stop `mdbook build`. Without this, every other
    // guarantee the preprocessor makes is advisory.
    let bad = concat!(
        "# One\n\n",
        "<!-- bower repo=\"no-such-repo\" file=\"src/lib.rs\" -->\n",
        "```rust\npub fn x() {}\n```\n",
    );
    let out = Fx::run(&[], &Fx::envelope(bad));

    assert!(
        !out.status.success(),
        "a book that does not resolve must fail"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("does not resolve"), "{stderr}");
    assert!(stderr.contains("no-such-repo"), "{stderr}");
    assert!(
        stderr.contains("src/ch01.md"),
        "the error must name the chapter: {stderr}"
    );
}

#[test]
fn a_resolvable_book_survives_planning() {
    // The sample book's own catalog, and a directive that uses it.
    let good = concat!(
        "# One\n\n",
        "<!-- bower repo=\"hello-playbook\" file=\"src/lib.rs\" -->\n",
        "```rust\npub fn x() {}\n```\n",
    );
    let out = Fx::run(&[], &Fx::envelope(good));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn sample_book_keeps_no_directive_lines() {
    // Prose that *quotes* a directive is content and must survive; a directive
    // line is an instruction and must not.
    for (i, chapter) in Fx::rendered_chapters().iter().enumerate() {
        for (n, line) in chapter.lines().enumerate() {
            assert!(
                !line.trim_start().starts_with("<!-- bower"),
                "chapter {i}, line {}: {line}",
                n + 1
            );
        }
    }
    // The counterweight: chapter 1 discusses directives in prose.
    assert!(
        Fx::rendered_chapters()[0].contains("`<!-- bower"),
        "prose about directives must survive"
    );
}

#[test]
fn sample_book_renders_its_repl_as_a_control() {
    // EPIC-25: the transcript becomes a prompt over the bound step's module.
    let ch08 = &Fx::rendered_chapters()[7];
    assert!(
        ch08.contains(
            "<div class=\"bower-repl\" data-module=\"repl/hello-playbook/028/session.js\" data-prompt=\"&gt;\">"
        ),
        "{ch08}"
    );
    assert!(ch08.contains("&gt; Ada\nHello, Ada!"), "{ch08}");
    assert!(!ch08.contains("```text\n> Ada"), "{ch08}");
}

#[test]
fn sample_book_binds_each_repl_to_its_own_step() {
    // Two controls in one chapter, each over the module built from the step
    // above it: the panicking one, then the one that answers.
    let ch09 = &Fx::rendered_chapters()[8];
    let panics = ch09
        .find("data-module=\"repl/hello-playbook/029/session.js\"")
        .expect("a control over step 029");
    let answers = ch09
        .find("data-module=\"repl/hello-playbook/030/session.js\"")
        .expect("a control over step 030");
    assert!(panics < answers, "{ch09}");
    assert_eq!(ch09.matches("class=\"bower-repl\"").count(), 2, "{ch09}");
}

#[test]
fn sample_book_anchors_every_step() {
    let joined = Fx::rendered_chapters().join("\n");
    for tag in bower_testkit::fixtures::HELLO_PLAYBOOK_TAGS {
        // `step-011-test-that-fails` → the anchor is the step id alone.
        let id = tag.splitn(3, '-').nth(2).unwrap();
        assert!(
            joined.contains(&format!("<a id=\"step-{id}\"></a>")),
            "no anchor for {id}"
        );
    }
}

#[test]
fn sample_book_applies_display_markers() {
    let ch04 = &Fx::rendered_chapters()[3];
    // The marked test prints; the module around it goes behind the toggle.
    assert!(
        ch04.contains("    fn greet_ignores_stray_whitespace() {"),
        "the marked test must be visible"
    );
    assert!(
        ch04.contains("# mod tests {"),
        "the unmarked module must be hidden"
    );
    // A *marker line* must not survive. Prose that names the markers must —
    // chapter 4 explains them a paragraph later, and deleting that sentence
    // would erase the lesson.
    for line in ch04.lines() {
        assert!(
            bower_core::prelude::TreeState::show_marker(line).is_none(),
            "a marker line survived: {line}"
        );
    }
    assert!(
        ch04.contains("The `bower:show` markers decide"),
        "prose about the markers must survive"
    );

    // Chapter 6 is YAML, where `# ` hides nothing — it elides with a count.
    let ch06 = &Fx::rendered_chapters()[5];
    assert!(ch06.contains("lines elided"), "{ch06}");
}

#[test]
fn sample_book_footers_link_to_the_right_lines() {
    let ch04 = &Fx::rendered_chapters()[3];
    assert!(
        ch04.contains("blob/step-011-test-that-fails/src/lib.rs#L18-L21"),
        "the line anchor is the whole point"
    );
    assert!(ch04.contains("step 011 of hello-playbook"), "{ch04}");
}

#[test]
fn sample_book_names_the_tests_to_turn_green() {
    let ch04 = &Fx::rendered_chapters()[3];
    assert!(
        ch04.contains("The tests to turn green: `greet_ignores_stray_whitespace`."),
        "{ch04}"
    );
    // Its answer is the next step, so the box still says so.
    assert!(
        ch04.contains("The answer is [the next step](#step-test-that-passes)."),
        "{ch04}"
    );
}

#[test]
fn sample_book_hides_its_never_revealed_solution() {
    let chapters = Fx::rendered_chapters();
    let ch09 = chapters
        .iter()
        .find(|c| c.contains("with no answer printed"))
        .unwrap();
    assert!(
        !ch09.contains("to_uppercase"),
        "the solution's code: {ch09}"
    );
    assert!(
        ch09.contains("id=\"step-yell-done\""),
        "the anchor stays: {ch09}"
    );
    assert!(
        ch09.contains("git diff step-031-yell step-032-yell-done   # one solution"),
        "{ch09}"
    );
    assert!(
        ch09.contains("One solution is tagged `step-032-yell-done` · [browse](https://github.com/abstecker/hello-playbook/tree/step-032-yell-done)"),
        "{ch09}"
    );
}

#[test]
fn sample_book_renders_the_exercise_and_folds_its_answer() {
    let ch04 = &Fx::rendered_chapters()[3];
    assert!(ch04.contains("<div class=\"step-exercise\">"), "{ch04}");
    assert!(ch04.contains("**Your turn: Make the test pass**"), "{ch04}");
    assert!(
        ch04.contains(
            "Fork [the repository](https://github.com/abstecker/hello-playbook/fork), then:"
        ),
        "{ch04}"
    );
    assert!(
        ch04.contains("git checkout step-011-test-that-fails\ncargo test\n```"),
        "{ch04}"
    );
    assert!(
        ch04.contains("<summary>Show the answer</summary>"),
        "{ch04}"
    );
    let fold = ch04.find("<details class=\"step-answer\">").unwrap();
    let fix = ch04.find("name.trim()").unwrap();
    assert!(fold < fix, "the fold must precede the fix: {ch04}");
}

#[test]
fn sample_book_captions_the_recorded_outputs() {
    let ch04 = &Fx::rendered_chapters()[3];
    assert!(
        ch04.contains("```text\n$> git checkout step-011-"),
        "{ch04}"
    );
    assert!(ch04.contains("\n$> cargo test\n"), "{ch04}");
    assert!(
        ch04.contains(concat!(
            "<span class=\"step-output\">Explain: ",
            "[E0308](https://doc.rust-lang.org/error_codes/E0308.html)</span>"
        )),
        "{ch04}"
    );
    assert!(ch04.contains("error[E0308]: mismatched types"), "{ch04}");
}

/// End to end through mdBook itself. Ignored: it needs `mdbook` installed and
/// `mdbook-bower` on PATH. Run with:
///
/// ```text
/// cargo build -p bower
/// PATH="$PWD/target/debug:$PATH" cargo test -p bower --test preprocessor -- --ignored
/// ```
#[test]
#[ignore = "needs mdbook installed and mdbook-bower on PATH"]
fn mdbook_build_succeeds_with_the_preprocessor() {
    let out = Command::new("mdbook")
        .arg("build")
        .arg(Fx::book_root())
        .output()
        .expect("mdbook must be installed to run this test");
    assert!(
        out.status.success(),
        "mdbook build failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );

    let html = Fx::book_root()
        .join("book")
        .join("ch04-tests-and-failing-on-purpose.html");
    let text = std::fs::read_to_string(&html).expect("chapter 4 must render");
    assert!(text.contains("greet_ignores_stray_whitespace"), "{html:?}");
    assert!(!text.contains("<!-- bower"), "a directive reached the page");
}

/// mdBook draws part titles with no help from Bower, and the preprocessor
/// still runs on every chapter under them (EPIC-17). Ignored for the same
/// reason as the build above.
#[test]
#[ignore = "needs mdbook installed and mdbook-bower on PATH"]
fn mdbook_build_shows_part_titles() {
    let root = Fx::sample_copy(
        "parts",
        concat!(
            "# Summary\n\n",
            "# Part I: The repo\n\n",
            "- [A repo that builds](ch01-a-repo-that-builds.md)\n",
            "- [The gate](ch02-the-gate.md)\n\n",
            "# Part II: The rest\n\n",
            "- [Lints and format](ch03-lints-and-format.md)\n",
            "- [Tests, and failing on purpose](ch04-tests-and-failing-on-purpose.md)\n",
        ),
    );
    let toc = Fx::mdbook_toc(&root);
    assert_eq!(toc.matches("class=\"part-title\"").count(), 2, "{toc}");
    assert!(toc.contains(">Part I: The repo</li>"), "{toc}");

    let ch01 = std::fs::read_to_string(root.join("book").join("ch01-a-repo-that-builds.html"))
        .expect("chapter 1 must render");
    assert!(ch01.contains("id=\"step-"), "the preprocessor did not run");

    // The first H1 is the summary's title whatever it says, as the loader's
    // `summary` reads it: `# Part I` with no `# Summary` above it is no part.
    let root = Fx::sample_copy(
        "parts-untitled",
        concat!(
            "# Part I: The repo\n\n",
            "- [A repo that builds](ch01-a-repo-that-builds.md)\n\n",
            "# Part II: The rest\n\n",
            "- [The gate](ch02-the-gate.md)\n",
        ),
    );
    let toc = Fx::mdbook_toc(&root);
    assert_eq!(toc.matches("class=\"part-title\"").count(), 1, "{toc}");
    assert!(toc.contains(">Part II: The rest</li>"), "{toc}");
}

/// Where a rendered site points at itself by an absolute path or URL: the
/// thing that stops it being served from anywhere but its own root (EPIC-28).
struct SelfLinks;

impl SelfLinks {
    /// What marks an absolute link to this site. `="//` is protocol-relative
    /// and names another host, so `="/` is checked as `="/` not followed by `/`.
    const ROOTED: [&'static str; 4] = ["href=\"/", "src=\"/", "action=\"/", "url(/"];

    /// Every `(file, line)` in the site under `dir` that links to the site by
    /// an absolute path, or by `site`, its published URL.
    fn find(dir: &Path, site: &str) -> Vec<(String, String)> {
        let mut out = Vec::new();
        Self::walk(dir, dir, site, &mut out);
        out.sort();
        out
    }

    fn walk(root: &Path, dir: &Path, site: &str, out: &mut Vec<(String, String)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                Self::walk(root, &path, site, out);
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if !matches!(ext, "html" | "css" | "js") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let rel = path.strip_prefix(root).unwrap().display().to_string();
            for line in text.lines() {
                let rooted = Self::ROOTED.iter().any(|m| {
                    line.match_indices(m)
                        .any(|(i, _)| !line[i + m.len()..].starts_with('/'))
                });
                if rooted || line.contains(site) {
                    out.push((rel.clone(), line.trim().to_string()));
                }
            }
        }
    }
}

/// The site works wherever it is served: at a domain's root, or under a path
/// in an imprint (EPIC-28 Decision 5). The test is what keeps every link
/// relative. Ignored for the same reason as the build above.
/// EPIC-26 Decision 5: a section's id is computed in the kernel, and is the id
/// mdBook gives the heading. Every heading of the sample book, and a page of
/// the awkward ones, through a real build.
#[test]
#[ignore = "needs mdbook installed and mdbook-bower on PATH"]
fn section_ids_are_the_ids_mdbook_gives() {
    const EDGE: &str = concat!(
        "# Hi Jeffercodians!\n\n## Hi Jeffercodians!\n\n## Hi Jeffercodians -1\n\n",
        "## Hi Jeffercodians!-1\n\n## `op=\"none\"` & friends <T>\n\n",
        "## Über_Straße 2.0 — it's *emph* and **bold**\n\n## A [link](http://x.y/z) here ##\n\n",
        "## Pinned {#my-pin}\n\n## my-pin\n\n## Classy {.foo}\n\n#NoSpace\n\n  ### two spaces\n\n",
        "    # four spaces\n\n## !!!\n\n## A  double  space\n\n## a -- b's \"quote\"...\n\n",
        "~~~\n# in tildes\n~~~\n\n```sh\n# in a fence\n```\n\n<!--\n# in a comment\n-->\n\n",
        "## snake_case_name and a\\*b &amp; c\n\n##\tTabbed\n\n##\n\n## ![alt](x.png) pic\n\n",
        "## Trailing # hash#\n\n## `--passes`: a flag\n\n## _emphasised_ word\n\n",
        "## See `a--b` & a--b\n\n## <https://x.example/a> auto\n\n## ***both*** and ~~gone~~\n\n",
        "## 2 * 3 * 4\n\n## Rock &#38; roll\n\n## a <em>tag</em> b\n\n## ``a ` b`` code\n",
    );
    let real = std::fs::read_to_string(Fx::book_root().join("src/SUMMARY.md")).unwrap();
    let dir = Fx::sample_copy("ids", &format!("{real}\n[Edge](edge.md)\n"));
    std::fs::write(dir.join("src/edge.md"), EDGE).unwrap();
    Fx::mdbook_toc(&dir);

    let book = bower::loader::BookLoader::new(&dir).load().unwrap();
    let mut seen = 0;
    for chapter in &book.chapters {
        let ours: Vec<String> = chapter.sections().into_iter().map(|s| s.id).collect();
        let page = bower_core::follow::Manifest::html_name(&chapter.path);
        let html = std::fs::read_to_string(dir.join("book").join(page)).unwrap();
        let main = html.split("<main>").nth(1).unwrap();
        let theirs: Vec<String> = main
            .split("<h")
            .skip(1)
            .filter(|h| h.starts_with(|c: char| c.is_ascii_digit()))
            .filter_map(|h| h.split_once('>')?.0.split_once(" id=\""))
            .filter_map(|(_, rest)| rest.split_once('"'))
            .map(|(id, _)| id.to_string())
            .collect();
        // The file index (EPIC-12) prints a heading per file: on the page, but
        // not in the chapter, so not sections.
        let written = if chapter.text.contains("index=\"files\"") {
            &theirs[..ours.len().min(theirs.len())]
        } else {
            &theirs[..]
        };
        assert_eq!(ours, written, "{}", chapter.path);
        seen += ours.len();
    }
    assert!(seen > 50, "only {seen} headings compared");
}

#[test]
#[ignore = "needs mdbook installed and mdbook-bower on PATH"]
fn site_has_no_absolute_self_links() {
    let summary = std::fs::read_to_string(Fx::book_root().join("src").join("SUMMARY.md")).unwrap();
    let root = Fx::sample_copy("relocatable", &summary);
    Fx::mdbook_toc(&root);
    let site = "abstecker.github.io/hello-playbook";

    // The home page is the site's front door.
    let index = std::fs::read_to_string(root.join("book").join("index.html")).unwrap();
    assert!(index.contains("class=\"bower-home-cover\""), "{index}");
    assert!(index.contains("class=\"bower-home-contents\""), "{index}");

    // mdBook's 404 page is served for any missing path, at any depth, so no
    // relative link can serve it: it carries `<base href>` from `site-url`.
    // That one line is mdBook's, and it is the only one allowed.
    let found = SelfLinks::find(&root.join("book"), site);
    assert_eq!(
        found,
        vec![("404.html".to_string(), "<base href=\"/\">".to_string())],
        "an absolute link to the site itself"
    );
}

struct Fx;

impl Fx {
    /// The sample book's root — where `bower.toml` declares the repo catalog the
    /// preprocessor resolves against.
    fn book_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("books")
            .join("hello-playbook")
    }

    /// A minimal mdBook `[context, book]` envelope with one chapter.
    /// The sample book's two configuration files and nothing else, for an
    /// envelope that is not its chapters: a media sheet in the real root would
    /// be for a chapter the envelope lacks.
    fn bare_root() -> PathBuf {
        static ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
        ROOT.get_or_init(|| {
            let dir = std::env::temp_dir()
                .join(format!("bower-preprocessor-bare-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            for name in ["bower.toml", "book.toml"] {
                std::fs::copy(Self::book_root().join(name), dir.join(name)).unwrap();
            }
            dir
        })
        .clone()
    }

    fn envelope(chapter_content: &str) -> String {
        serde_json::json!([
            {
                "root": Self::bare_root(),
                "config": {},
                "renderer": "html",
                "mdbook_version": "0.4.0"
            },
            {
                "sections": [
                    {
                        "Chapter": {
                            "name": "One",
                            "content": chapter_content,
                            "number": [1],
                            "sub_items": [],
                            "path": "ch01.md",
                            "source_path": "ch01.md",
                            "parent_names": []
                        }
                    }
                ],
                "__non_exhaustive": null
            }
        ])
        .to_string()
    }

    fn run(args: &[&str], stdin: &str) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_mdbook-bower"))
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the mdbook-bower binary must run");
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(stdin.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    /// The real numbered chapters, wrapped in an mdBook envelope.
    fn real_book_envelope() -> String {
        let src = Self::book_root().join("src");
        let order = [
            "ch01-a-repo-that-builds.md",
            "ch02-the-gate.md",
            "ch03-lints-and-format.md",
            "ch04-tests-and-failing-on-purpose.md",
            "ch05-supply-chain.md",
            "ch06-ci.md",
            "ch07-try-it-on-a-branch.md",
            "ch08-talk-to-it.md",
            "ch09-when-it-breaks.md",
        ];
        let sections: Vec<serde_json::Value> = order
            .iter()
            .map(|name| {
                let content = std::fs::read_to_string(src.join(name)).unwrap();
                serde_json::json!({
                    "Chapter": {
                        "name": name,
                        "content": content,
                        "path": name,
                        "sub_items": [],
                    }
                })
            })
            .collect();
        serde_json::json!([
            { "root": Self::book_root() },
            { "sections": sections }
        ])
        .to_string()
    }

    fn rendered_chapters() -> Vec<String> {
        let out = Self::run(&[], &Self::real_book_envelope());
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let book: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        book["sections"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["Chapter"]["content"].as_str().unwrap().to_string())
            .collect()
    }

    /// A copy of the sample book under a scratch directory, with `summary` as its
    /// `SUMMARY.md` — everything mdBook and `mdbook-bower` read, and not `book/`.
    fn sample_copy(case: &str, summary: &str) -> PathBuf {
        fn copy(from: &Path, to: &Path) {
            std::fs::create_dir_all(to).unwrap();
            for entry in std::fs::read_dir(from).unwrap() {
                let entry = entry.unwrap();
                let name = entry.file_name();
                if name == "book" || name == "published" {
                    continue;
                }
                if entry.file_type().unwrap().is_dir() {
                    copy(&entry.path(), &to.join(&name));
                } else {
                    std::fs::copy(entry.path(), to.join(&name)).unwrap();
                }
            }
        }
        let dir = std::env::temp_dir().join(format!("bower-preprocessor-{case}"));
        let _ = std::fs::remove_dir_all(&dir);
        copy(&Self::book_root(), &dir);
        std::fs::write(dir.join("src").join("SUMMARY.md"), summary).unwrap();
        dir
    }

    /// `mdbook build` on `root`, returning its `toc.html`.
    fn mdbook_toc(root: &Path) -> String {
        let out = Command::new("mdbook")
            .arg("build")
            .arg(root)
            .output()
            .expect("mdbook must be installed to run this test");
        assert!(
            out.status.success(),
            "mdbook build failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        std::fs::read_to_string(root.join("book").join("toc.html")).expect("mdbook writes toc.html")
    }
}
