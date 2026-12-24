//! `mdbook-bower` — the mdBook preprocessor (spec § 5.4).
//!
//! mdBook speaks to a preprocessor over stdin and stdout in JSON. Two calls:
//!
//! * `mdbook-bower supports <renderer>` — exit `0` if this renderer is
//!   supported, non-zero otherwise. mdBook drops the preprocessor for renderers
//!   that say no.
//! * `mdbook-bower` with no arguments — read `[context, book]` from stdin,
//!   write the transformed book to stdout.
//!
//! As of EPIC-03 Phase 2 the chapters are rewritten: directives are stripped,
//! display markers applied, and a `#step-<id>` anchor injected before each
//! block. Annotation rot fails `mdbook build` rather than reaching a reader.

#![warn(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)]

use std::io::{Read, Write};
use std::process::ExitCode;

use bower::backmatter::Indices;
use bower::config::BookConfig;
use bower::home::Home;
use bower::loader::BookLoader;
use bower::mdbook;
use bower::media::Media;
use bower::publish::BookMeta;
use bower::publish::Target;
use bower::tables::Tables;
use bower_core::prelude::{BookPlan, MediaPlan};

/// The renderers this preprocessor knows how to rewrite for. HTML only: the
/// elision rendering spec § 3.4 describes for epub is a different shape, and
/// claiming support for a renderer we do not handle would silently produce
/// wrong pages.
const SUPPORTED: &[&str] = &["html"];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    // A binary that cannot answer `--version` looks uninstalled to anything
    // that probes for it — which is exactly how `bower publish --target html`
    // reported this one missing while it sat on PATH.
    if matches!(args.first().map(String::as_str), Some("--version" | "-V")) {
        println!("mdbook-bower {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    if args.first().map(String::as_str) == Some("supports") {
        let renderer = args.get(1).map(String::as_str).unwrap_or_default();
        return if SUPPORTED.contains(&renderer) {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }

    match Preprocessor::run() {
        Ok(out) => {
            let mut stdout = std::io::stdout();
            if let Err(e) = stdout.write_all(out.as_bytes()) {
                eprintln!("mdbook-bower: cannot write output: {e}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("mdbook-bower: {e}");
            ExitCode::FAILURE
        }
    }
}

/// One `mdbook build` run's work, between reading stdin and writing stdout.
struct Preprocessor;

impl Preprocessor {
    /// Read the `[context, book]` envelope, resolve the book through the kernel,
    /// and return the book to hand back.
    fn run() -> Result<String, String> {
        let mut input = String::new();
        std::io::stdin()
            .read_to_string(&mut input)
            .map_err(|e| format!("cannot read stdin: {e}"))?;

        let envelope: serde_json::Value =
            serde_json::from_str(&input).map_err(|e| format!("stdin is not valid JSON: {e}"))?;

        let (context, book) = mdbook::MdBook::split(envelope)?;

        let config = BookConfig::load(&context.root)
            .map_err(|e| format!("cannot load {}/bower.toml: {e}", context.root.display()))?;

        // Resolving is not optional even though nothing is rewritten yet: a book
        // that does not plan is a book with broken annotations, and publishing it
        // would hand a reader links to states that were never computed.
        // mdBook hands over chapters, not the book's other files: the files an
        // `op="copy"` names are read here, as `bower` reads them at load.
        let source = BookLoader::new(&context.root)
            .with_assets(mdbook::MdBook::book_source(&book))
            .map_err(|e| e.to_string())?;
        let resolved = BookPlan::resolve(&source, &config.catalog())
            .map_err(|errs| format!("the book does not resolve:\n{errs}"))?;

        // A sheet's marks are checked here too (EPIC-26): a button for a section
        // that is not there fails the build, at the sheet's line.
        let media = MediaPlan::resolve(&source, &resolved)
            .map_err(|errs| format!("the media sheets do not fit the book:\n{errs}"))?;

        // Every ```bowery block is checked before any chapter is rewritten
        // (EPIC-21): a false table fails `mdbook build` with its chapter and line.
        let tables = Tables::check(&mdbook::MdBook::book_source(&book), &context.root)?;

        let mut book = book;
        let links: std::collections::BTreeMap<_, _> = config
            .repos
            .iter()
            .map(|(name, r)| (name.clone(), r.links.clone()))
            .collect();

        // The home page's blocks (EPIC-28), from the same `book.toml` and
        // `bower.toml` `bower publish` reads.
        let meta = BookMeta::load(&context.root).map_err(|e| e.to_string())?;
        let mut renders = tables.renders(Target::Html, config.site.as_deref());
        renders.extend(Home::new(meta, &config).renders(&source, &resolved, &media));
        renders.extend(Media::renders(
            &media,
            &resolved,
            Target::Html,
            config.site.as_deref(),
        ));
        // Back matter (EPIC-12), through the same seam.
        renders.extend(Indices::renders(&source, &resolved, &links, Target::Html));
        mdbook::MdBook::map_chapters(&mut book, |path, text| {
            renders.chapter(text, path, &resolved, &links, Target::Html)
        });

        serde_json::to_string(&book).map_err(|e| format!("cannot serialize the book: {e}"))
    }
}
