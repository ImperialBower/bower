//! `bower.toml` — the replay layer's configuration.
//!
//! Everything the kernel deliberately refuses to know lives here: where to push,
//! which template seeds step 0, what command verifies a step, and the epoch that
//! makes commit SHAs reproducible. Only the region-marker settings cross back
//! into the kernel — [`BookConfig::catalog`] projects `keep_region_markers` and
//! `show_region_markers` into a [`RepoCatalog`] and drops the rest. Adding a key to this file must never
//! require touching `bower-core`.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use bower_core::follow::{HandsOnSpec, RepoHeader};
use bower_core::prelude::{RepoCatalog, RepoName, RepoSpec};
use serde::Deserialize;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

/// The verifier's default commands, and what the exercise box prints when a
/// repo declares neither. One definition, so the box never names a command
/// `bower verify` would not run.
pub const DEFAULT_CHECK: &str = "cargo check";
pub const DEFAULT_VERIFY: &str = "cargo test";

/// What a hands-on reader is handed when `[repos.X.follow]` declares no
/// `given` (EPIC-14 Decision 6): the build files, the test directories, and
/// the region named `tests`. A `region:` entry names a region; anything else
/// is a path — `dir/`, exact, or `*.ext`.
pub const DEFAULT_GIVEN: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "tests/",
    "benches/",
    "region:tests",
];

/// Where rustc explains an error code. The `links.error_code` a repo gets when
/// its `check` command is cargo and `[links]` declares none — derived the way
/// `fork` is derived from `github`.
pub const RUSTC_ERROR_CODES: &str = "https://doc.rust-lang.org/error_codes/{code}.html";

/// Where clippy explains a lint. The `links.lint` a cargo repo gets when
/// `[links]` declares none, as with [`RUSTC_ERROR_CODES`] (EPIC-12). `{lint}`
/// is the name without its `clippy::` tool prefix.
pub const CLIPPY_LINTS: &str = "https://rust-lang.github.io/rust-clippy/master/index.html#{lint}";

/// The parsed `bower.toml`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BookConfig {
    /// Timestamp base for deterministic commits: step `n` commits at
    /// `epoch + n` minutes. Replay never reads a clock.
    pub epoch: OffsetDateTime,
    /// Public site the rendered book lives at, for `Book-Url` trailers.
    pub site: Option<String>,
    /// The book's edition, as the author declares it — `"0.1.0"`, `"2e"`,
    /// whatever means an edition to this book. Absent means the book publishes
    /// no releases, which is a normal book.
    ///
    /// Deliberately a free string and not `semver`: an edition of a book is not
    /// an edition of a library, and the tool has no business insisting.
    pub version: Option<String>,
    pub identity: Identity,
    pub repos: BTreeMap<String, RepoConfig>,
}

/// The fixed author and committer of every generated commit. Fixed, because a
/// per-machine identity would change every SHA.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Identity {
    pub name: String,
    pub email: String,
}

/// One target repository's settings.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RepoConfig {
    /// `owner/name`; enables push. Absent means local-only.
    pub github: Option<String>,
    /// The branch that serves the rendered book — `gh-pages`, typically.
    /// Absent means this book ships no site, which is a normal book.
    pub site_branch: Option<String>,
    /// Book-relative directory holding the artifacts to attach to a release —
    /// every `.pdf` and `.epub` directly inside it. Absent means this book
    /// publishes no releases, which is a normal book.
    ///
    /// Book-relative, like `template`, and for the same reason the rendered
    /// site already lives inside the book: an artifact of a book belongs to
    /// that book, not to whatever directory someone happened to run from.
    pub assets: Option<PathBuf>,
    /// Book-relative directory applied as step 0 scaffolding.
    pub template: Option<PathBuf>,
    /// Command that must *compile* a step's tree. Distinguishing "fails to
    /// compile" from "compiles, tests fail" needs two commands, not one
    /// (spec § 6). Defaults live in the verifier, not here.
    pub check: Option<String>,
    /// Command that must *test* a step's tree.
    pub verify: Option<String>,
    /// The rustup toolchain a step's commands run on when the step's tree
    /// pins none. A tree's own `rust-toolchain.toml` always wins: it is what a
    /// reader who checks the step out gets (EPIC-11 Decision 10).
    pub toolchain: Option<String>,
    /// How long one `check` or `verify` command may run before `bower verify`
    /// kills it and calls the step broken. `timeout = <seconds>` in
    /// `bower.toml`; the verifier's default applies when absent.
    pub timeout: Option<Duration>,
    /// The command that builds a step's tree to the wasm module a REPL control
    /// loads in the HTML book (EPIC-25), with `{out}` for the directory it
    /// must write. Run in the step's tree like `check`. Absent means the
    /// repo's REPL blocks render as their transcripts only.
    pub repl_build: Option<String>,
    /// Whether the repo's files keep their region markers.
    pub keep_region_markers: bool,
    /// Whether the rendered book shows region markers. Follows
    /// `keep_region_markers` unless `bower.toml` sets it.
    pub show_region_markers: bool,
    pub links: LinkTemplates,
    /// What `bower-follow next --hands-on` hands the reader:
    /// `[repos.X.follow] given`, else [`DEFAULT_GIVEN`].
    pub given: HandsOnSpec,
    /// `env = ["DATABASE_URL"]`: the names of the operator's environment
    /// variables a step's commands may see, beyond
    /// [`crate::child_env::ChildEnv::KEEP`] (EPIC-29 Q3). Names, never values:
    /// the operator's shell supplies them, so a book never carries a secret.
    pub env: Vec<String>,
}

/// Forge URL templates, and the reader commands derived from them. Keeping the
/// URLs as templates is what lets a book point at Codeberg or a self-hosted
/// forge without a code change.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LinkTemplates {
    /// The exact lines shown: `https://…/blob/{tag}/{path}#L{start}-L{end}`
    pub blob: Option<String>,
    /// The whole repository at this step: `https://…/tree/{tag}`
    pub tree: Option<String>,
    /// The diff this step introduced: `https://…/commit/{tag}`
    pub commit: Option<String>,
    /// The command that puts a clone at this step: `git checkout {tag}`.
    /// Derived from `github`, not read from the file — a book with no remote
    /// has no repository a reader could check out.
    pub checkout: Option<String>,
    /// Where a reader forks the repository. Declarable in `[links]`; derived
    /// from `github` when absent.
    pub fork: Option<String>,
    /// The command that clones the upstream repository. Derived from
    /// `github`; the reader's own fork is theirs to substitute. A field, not
    /// the `Clone` method: `links.clone` is this command, `links.clone()` is
    /// a copy of the struct.
    pub clone: Option<String>,
    /// The repo's check command with the verifier's default applied: what the
    /// exercise box tells a reader to run after a `compile_fail` step.
    pub check: Option<String>,
    /// The repo's verify command, default applied: the command after every
    /// other kind of step.
    pub verify: Option<String>,
    /// Where an error code in a recorded output links:
    /// `https://…/{code}.html`. Declarable in `[links]`; derived from a cargo
    /// `check` command when absent (EPIC-11).
    pub error_code: Option<String>,
    /// Where a `clippy::` lint in the failure index links:
    /// `https://…#{lint}`. Declarable in `[links]`; derived from a cargo
    /// `check` command when absent (EPIC-12). Rustc's own lints get no link.
    pub lint: Option<String>,
    /// What a merged branch did since its fork:
    /// `https://…/compare/{from}...{to}`. Declarable in `[links]`; derived from
    /// `github` when absent (EPIC-09).
    pub compare: Option<String>,
    /// A branch as a whole: `https://…/tree/{branch}`. Declarable in
    /// `[links]`; derived from `github` when absent.
    pub branch: Option<String>,
}

/// Why a configuration could not be loaded. Every variant names the file, so a
/// reader is never left guessing which `bower.toml` is wrong.
#[derive(Debug)]
pub enum ConfigError {
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
    Epoch {
        value: String,
        reason: String,
    },
    /// A `[repos.<name>]` key that is not one plain path component.
    RepoName {
        name: String,
    },
    /// An `env` entry that cannot name an environment variable: empty, or
    /// holding `=` or a NUL.
    EnvName {
        repo: String,
        name: String,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => {
                write!(f, "cannot read {}: {source}", path.display())
            }
            Self::Parse { path, source } => {
                write!(f, "cannot parse {}: {source}", path.display())
            }
            Self::Epoch { value, reason } => {
                write!(f, "book epoch `{value}` is not a valid instant: {reason}")
            }
            Self::RepoName { name } => write!(
                f,
                "repo name {name:?} must start with a letter or digit and hold only \
                 letters, digits, `-`, `_` and `.`"
            ),
            Self::EnvName { repo, name } => write!(
                f,
                "[repos.{repo}] env: {name:?} is not a variable name \
                 (empty, or holding `=` or a NUL)"
            ),
        }
    }
}

impl std::error::Error for ConfigError {}

impl RepoConfig {
    /// `[repos.X.follow] given`, else [`DEFAULT_GIVEN`], split.
    fn given_from(follow: Option<WireFollow>) -> HandsOnSpec {
        Self::hands_on_spec(
            follow
                .and_then(|f| f.given)
                .unwrap_or_else(|| DEFAULT_GIVEN.iter().map(ToString::to_string).collect()),
        )
    }

    /// `given` entries, split: `region:<name>` is a region, anything else a
    /// path pattern.
    #[must_use]
    pub fn hands_on_spec(entries: Vec<String>) -> HandsOnSpec {
        let mut spec = HandsOnSpec::default();
        for e in entries {
            match e.strip_prefix("region:") {
                Some(r) => spec.regions.push(r.to_string()),
                None => spec.files.push(e),
            }
        }
        spec
    }
}

impl BookConfig {
    /// Read and parse `<book_root>/bower.toml`.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] if the file cannot be read, is not valid TOML,
    /// carries an unknown key, or declares an epoch that is not an instant.
    pub fn load(book_root: &Path) -> Result<Self, ConfigError> {
        let path = book_root.join("bower.toml");
        let text = std::fs::read_to_string(&path).map_err(|source| ConfigError::Read {
            path: path.clone(),
            source,
        })?;
        Self::parse(&text).map_err(|e| match e {
            ConfigError::Parse { source, .. } => ConfigError::Parse { path, source },
            other => other,
        })
    }

    /// Whether `name` can safely become one directory under a build's output
    /// root: a letter or digit, then letters, digits, `-`, `_` or `.`.
    ///
    /// A multi-repo build replays each repo into `out.join(name)` after a
    /// `remove_dir_all` of it, and a book is untrusted input. An allowlist
    /// rules out every shape that leaves `out` (`..`, `/…`, `a/b`, `a\b`, `C:`)
    /// along with `.`, `.git` and a leading `-` that a later `git` argument
    /// could read as a flag, without a list of what to refuse.
    #[must_use]
    pub fn is_plain_repo_name(name: &str) -> bool {
        let mut chars = name.chars();
        chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
            && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    }

    /// Whether `name` can name an environment variable: not empty, and
    /// holding neither `=` nor a NUL, which `Command::env` cannot pass.
    #[must_use]
    pub fn is_env_name(name: &str) -> bool {
        !name.is_empty() && !name.contains(['=', '\0'])
    }

    /// `wire`, once every `[repos.<name>]` key is a
    /// [plain repo name](Self::is_plain_repo_name) and every `env` entry an
    /// [env name](Self::is_env_name).
    fn checked(wire: Wire) -> Result<Wire, ConfigError> {
        if let Some(name) = wire.repos.keys().find(|n| !Self::is_plain_repo_name(n)) {
            return Err(ConfigError::RepoName { name: name.clone() });
        }
        for (repo, r) in &wire.repos {
            if let Some(name) = r.env.iter().find(|n| !Self::is_env_name(n)) {
                return Err(ConfigError::EnvName {
                    repo: repo.clone(),
                    name: name.clone(),
                });
            }
        }
        Ok(wire)
    }

    /// Parse configuration text. Split out from [`Self::load`] so the rules can
    /// be tested without touching a filesystem.
    ///
    /// # Errors
    ///
    /// As [`Self::load`], minus the read failure.
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        let wire = Self::checked(toml::from_str(text).map_err(|source| ConfigError::Parse {
            path: PathBuf::from("bower.toml"),
            source,
        })?)?;

        let raw = wire.book.epoch.to_string();
        let epoch = OffsetDateTime::parse(&raw, &Rfc3339).map_err(|e| ConfigError::Epoch {
            value: raw,
            reason: e.to_string(),
        })?;

        Ok(Self {
            epoch,
            site: wire.book.site,
            version: wire.book.version,
            identity: Identity {
                name: wire.identity.name,
                email: wire.identity.email,
            },
            repos: wire
                .repos
                .into_iter()
                .map(|(name, r)| {
                    // Derived, not declared: the commands are the same
                    // everywhere git is, and only offerable once a remote
                    // exists. `fork` alone may be declared, for forges whose
                    // fork URL is not GitHub's.
                    let checkout = r.github.as_ref().map(|_| "git checkout {tag}".to_string());
                    let fork = r.links.fork.clone().or_else(|| {
                        r.github
                            .as_ref()
                            .map(|g| format!("https://github.com/{g}/fork"))
                    });
                    let clone = r
                        .github
                        .as_ref()
                        .map(|g| format!("git clone https://github.com/{g}.git"));
                    let check = Some(r.check.clone().unwrap_or_else(|| DEFAULT_CHECK.to_string()));
                    let verify = Some(
                        r.verify
                            .clone()
                            .unwrap_or_else(|| DEFAULT_VERIFY.to_string()),
                    );
                    let cargo = check
                        .as_deref()
                        .is_some_and(|c| c.split_whitespace().next() == Some("cargo"));
                    let error_code = r
                        .links
                        .error_code
                        .clone()
                        .or_else(|| cargo.then(|| RUSTC_ERROR_CODES.to_string()));
                    let lint = r
                        .links
                        .lint
                        .clone()
                        .or_else(|| cargo.then(|| CLIPPY_LINTS.to_string()));
                    // GitHub's shapes, and the ones `DESIGN_Forges.md` § 6.1
                    // proposes for every forge; a book on another forge
                    // declares its own.
                    let compare = r.links.compare.clone().or_else(|| {
                        r.github
                            .as_ref()
                            .map(|g| format!("https://github.com/{g}/compare/{{from}}...{{to}}"))
                    });
                    let branch = r.links.branch.clone().or_else(|| {
                        r.github
                            .as_ref()
                            .map(|g| format!("https://github.com/{g}/tree/{{branch}}"))
                    });
                    (
                        name,
                        RepoConfig {
                            github: r.github,
                            site_branch: r.site_branch,
                            assets: r.assets,
                            template: r.template,
                            check: r.check,
                            verify: r.verify,
                            toolchain: r.toolchain,
                            timeout: r.timeout.map(Duration::from_secs),
                            repl_build: r.repl_build,
                            env: r.env,
                            keep_region_markers: r.keep_region_markers,
                            show_region_markers: r
                                .show_region_markers
                                .unwrap_or(r.keep_region_markers),
                            given: RepoConfig::given_from(r.follow),
                            links: LinkTemplates {
                                blob: r.links.blob,
                                tree: r.links.tree,
                                commit: r.links.commit,
                                checkout,
                                fork,
                                clone,
                                check,
                                verify,
                                error_code,
                                lint,
                                compare,
                                branch,
                            },
                        },
                    )
                })
                .collect(),
        })
    }

    /// The repo-wide lines of `.bower/steps` (EPIC-14): the commands with the
    /// verifier's defaults applied — what `bower verify` runs, so what
    /// `bower-follow check` runs — and the hands-on patterns.
    #[must_use]
    pub fn manifest_header(&self, repo: &str, book_name: &str, scaffolding: bool) -> RepoHeader {
        let cfg = self.repos.get(repo);
        RepoHeader {
            book: book_name.to_string(),
            repo: repo.to_string(),
            site: self.site.clone(),
            check: cfg
                .and_then(|c| c.check.clone())
                .unwrap_or_else(|| DEFAULT_CHECK.to_string()),
            verify: cfg
                .and_then(|c| c.verify.clone())
                .unwrap_or_else(|| DEFAULT_VERIFY.to_string()),
            given: self.given_for(repo),
            scaffolding,
        }
    }

    /// What a hands-on reader of `repo` is handed: `[repos.X.follow] given`,
    /// else [`DEFAULT_GIVEN`].
    #[must_use]
    pub fn given_for(&self, repo: &str) -> HandsOnSpec {
        self.repos.get(repo).map_or_else(
            || RepoConfig::hands_on_spec(DEFAULT_GIVEN.iter().map(ToString::to_string).collect()),
            |c| c.given.clone(),
        )
    }

    /// The narrow projection the kernel accepts: repo names plus the two
    /// settings that change pure computation (the tree, and the page). Everything else stays here.
    #[must_use]
    pub fn catalog(&self) -> RepoCatalog {
        RepoCatalog(
            self.repos
                .iter()
                .map(|(name, cfg)| {
                    (
                        RepoName::new(name),
                        RepoSpec {
                            keep_region_markers: cfg.keep_region_markers,
                            show_region_markers: cfg.show_region_markers,
                        },
                    )
                })
                .collect(),
        )
    }
}

/// The wire form. `deny_unknown_fields` throughout: a typo in `bower.toml` is a
/// loud error at load, not a silently ignored setting discovered at push time.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire {
    book: WireBook,
    identity: WireIdentity,
    #[serde(default)]
    repos: BTreeMap<String, WireRepo>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireBook {
    epoch: toml::value::Datetime,
    site: Option<String>,
    version: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireIdentity {
    name: String,
    email: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireRepo {
    github: Option<String>,
    site_branch: Option<String>,
    assets: Option<PathBuf>,
    template: Option<PathBuf>,
    check: Option<String>,
    verify: Option<String>,
    toolchain: Option<String>,
    timeout: Option<u64>,
    repl_build: Option<String>,
    #[serde(default)]
    env: Vec<String>,
    #[serde(default)]
    keep_region_markers: bool,
    show_region_markers: Option<bool>,
    #[serde(default)]
    links: WireLinks,
    follow: Option<WireFollow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireFollow {
    /// `None` when the table has no `given` line, so the default applies;
    /// `given = []` is an explicit "hand the reader nothing".
    given: Option<Vec<String>>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireLinks {
    blob: Option<String>,
    tree: Option<String>,
    commit: Option<String>,
    fork: Option<String>,
    error_code: Option<String>,
    lint: Option<String>,
    compare: Option<String>,
    branch: Option<String>,
}

#[cfg(test)]
#[allow(non_snake_case, clippy::unwrap_used)]
mod config_tests {
    use super::*;

    struct Fx;

    impl Fx {
        fn sample_book_root() -> PathBuf {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("books")
                .join("hello-playbook")
        }
    }

    #[test]
    fn config__loads_the_sample_book() {
        let cfg = BookConfig::load(&Fx::sample_book_root()).unwrap();

        assert_eq!(cfg.epoch.to_string(), "2026-09-01 0:00:00.0 +00:00:00");
        assert_eq!(
            cfg.site.as_deref(),
            Some("https://abstecker.github.io/hello-playbook")
        );
        assert_eq!(cfg.identity.name, "ImperialBower Bower");
        assert_eq!(cfg.identity.email, "bower@imperialbower.example");

        let repo = cfg.repos.get("hello-playbook").unwrap();
        assert_eq!(repo.template, Some(PathBuf::from("template")));
        assert!(!repo.keep_region_markers);
        // The sample book publishes to a real remote as of 2 September 2026.
        assert_eq!(repo.github.as_deref(), Some("abstecker/hello-playbook"));
        assert_eq!(repo.check.as_deref(), Some("cargo check"));
        // Assert the value, not its absence: a test that pins what a live
        // fixture does *not* declare breaks the day someone declares it. This
        // one broke twice in one evening before the lesson stuck.
        assert_eq!(repo.site_branch.as_deref(), Some("gh-pages"));
        assert_eq!(repo.verify.as_deref(), Some("cargo test"));
        assert!(repo.links.blob.as_ref().unwrap().contains("{tag}"));
        assert!(repo.links.tree.as_ref().unwrap().contains("{tag}"));
        assert!(repo.links.commit.as_ref().unwrap().contains("{tag}"));
    }

    const MINIMAL: &str = concat!(
        "[book]\n",
        "epoch = 2026-09-01T00:00:00Z\n\n",
        "[identity]\n",
        "name = \"N\"\n",
        "email = \"e@example.invalid\"\n\n",
    );

    #[test]
    fn config__a_repo_with_a_remote_gets_a_checkout_command() {
        let text = format!("{MINIMAL}[repos.r]\ngithub = \"o/r\"\n");
        let cfg = BookConfig::parse(&text).unwrap();
        assert_eq!(
            cfg.repos.get("r").unwrap().links.checkout.as_deref(),
            Some("git checkout {tag}")
        );
    }

    #[test]
    fn config__follow_given_defaults_and_region_entries() {
        let plain = BookConfig::parse(&format!("{MINIMAL}[repos.r]\n")).unwrap();
        let given = &plain.repos.get("r").unwrap().given;
        assert_eq!(
            given.files,
            ["Cargo.toml", "Cargo.lock", "tests/", "benches/"]
        );
        assert_eq!(given.regions, ["tests"]);

        let text = format!(
            "{MINIMAL}[repos.r]\n[repos.r.follow]\ngiven = [\"spec/\", \"region:checks\"]\n"
        );
        let cfg = BookConfig::parse(&text).unwrap();
        let given = &cfg.repos.get("r").unwrap().given;
        assert_eq!(given.files, ["spec/"]);
        assert_eq!(given.regions, ["checks"]);

        let header = cfg.manifest_header("r", "book", false);
        assert_eq!(header.check, DEFAULT_CHECK);
        assert_eq!(header.verify, DEFAULT_VERIFY);
        assert_eq!(&header.given, given);

        let typo = format!("{MINIMAL}[repos.r.follow]\ngiven = []\nyours = []\n");
        assert!(BookConfig::parse(&typo).is_err(), "deny_unknown_fields");
    }

    #[test]
    fn parse__a_book_cannot_choose_its_runner_or_image() {
        // EPIC-30 § Scope: the runner and the image are the operator's, a
        // flag or a variable, never `bower.toml`'s.
        for key in [
            "runner = \"host\"",
            "sandbox_image = \"x\"",
            "sandbox-image = \"x\"",
        ] {
            let in_book = MINIMAL.replace("[book]\n", &format!("[book]\n{key}\n"));
            assert!(BookConfig::parse(&in_book).is_err(), "[book] {key}");
            let in_repo = format!("{MINIMAL}[repos.r]\n{key}\n");
            assert!(BookConfig::parse(&in_repo).is_err(), "[repos.r] {key}");
        }
    }

    #[test]
    fn config__follow_table_without_given_keeps_the_default() {
        let bare = format!("{MINIMAL}[repos.r]\n[repos.r.follow]\n");
        let cfg = BookConfig::parse(&bare).unwrap();
        let given = &cfg.repos.get("r").unwrap().given;
        assert_eq!(
            given.files,
            ["Cargo.toml", "Cargo.lock", "tests/", "benches/"]
        );
        assert_eq!(given.regions, ["tests"]);

        let none = format!("{MINIMAL}[repos.r]\n[repos.r.follow]\ngiven = []\n");
        let cfg = BookConfig::parse(&none).unwrap();
        let given = &cfg.repos.get("r").unwrap().given;
        assert!(given.files.is_empty() && given.regions.is_empty());
    }

    #[test]
    fn config__repl_build_is_read() {
        let text =
            format!("{MINIMAL}[repos.r]\nrepl_build = \"wasm-pack build --out-dir {{out}}\"\n");
        let cfg = BookConfig::parse(&text).unwrap();
        assert_eq!(
            cfg.repos.get("r").unwrap().repl_build.as_deref(),
            Some("wasm-pack build --out-dir {out}")
        );
    }

    #[test]
    fn config__a_repo_without_a_remote_gets_no_checkout_command() {
        // Nobody can check out a repository that was never pushed.
        let text = format!("{MINIMAL}[repos.r]\ncheck = \"cargo check\"\n");
        let cfg = BookConfig::parse(&text).unwrap();
        assert_eq!(cfg.repos.get("r").unwrap().links.checkout, None);
    }

    #[test]
    fn config__a_repo_with_a_remote_gets_fork_and_clone() {
        let text = format!("{MINIMAL}[repos.r]\ngithub = \"o/r\"\n");
        let cfg = BookConfig::parse(&text).unwrap();
        let links = &cfg.repos.get("r").unwrap().links;
        assert_eq!(links.fork.as_deref(), Some("https://github.com/o/r/fork"));
        assert_eq!(
            links.clone.as_deref(),
            Some("git clone https://github.com/o/r.git")
        );
    }

    #[test]
    fn config__a_declared_fork_link_wins() {
        let text = format!(
            "{MINIMAL}[repos.r]\ngithub = \"o/r\"\n[repos.r.links]\nfork = \"https://forge.invalid/o/r/fork\"\n"
        );
        let cfg = BookConfig::parse(&text).unwrap();
        assert_eq!(
            cfg.repos.get("r").unwrap().links.fork.as_deref(),
            Some("https://forge.invalid/o/r/fork")
        );
    }

    #[test]
    fn config__a_repo_without_a_remote_gets_no_fork_or_clone() {
        let text = format!("{MINIMAL}[repos.r]\ncheck = \"cargo check\"\n");
        let cfg = BookConfig::parse(&text).unwrap();
        let links = &cfg.repos.get("r").unwrap().links;
        assert_eq!(links.fork, None);
        assert_eq!(links.clone, None);
    }

    #[test]
    fn config__reader_commands_carry_the_verifier_defaults() {
        // What the exercise box prints must be what `bower verify` runs.
        let text = format!("{MINIMAL}[repos.r]\ngithub = \"o/r\"\n");
        let cfg = BookConfig::parse(&text).unwrap();
        let links = &cfg.repos.get("r").unwrap().links;
        assert_eq!(links.check.as_deref(), Some(DEFAULT_CHECK));
        assert_eq!(links.verify.as_deref(), Some(DEFAULT_VERIFY));

        let text = format!("{MINIMAL}[repos.r]\ncheck = \"make check\"\nverify = \"make test\"\n");
        let cfg = BookConfig::parse(&text).unwrap();
        let links = &cfg.repos.get("r").unwrap().links;
        assert_eq!(links.check.as_deref(), Some("make check"));
        assert_eq!(links.verify.as_deref(), Some("make test"));
    }

    #[test]
    fn config__a_repo_name_that_is_not_one_plain_path_component_is_an_error() {
        // A multi-repo build replays each repo into `out.join(name)`, after a
        // `remove_dir_all` of it: `..` or an absolute name would wipe a
        // directory outside `out`.
        for bad in [
            "\"..\"",
            "\".\"",
            "\"../../victim\"",
            "\"/tmp/victim\"",
            "\"a/b\"",
            "\"a\\\\b\"",
            "\"C:x\"",
            "\".git\"",
            "\"\"",
            "\"-flag\"",
        ] {
            let text = format!("{MINIMAL}[repos.{bad}]\n");
            let err = BookConfig::parse(&text).unwrap_err();
            assert!(
                matches!(err, ConfigError::RepoName { .. }),
                "{bad}: expected a repo-name error, got {err:?}"
            );
        }
        for ok in [
            "failers",
            "hello-playbook",
            "rust4failures",
            "\"a_b.c\"",
            "X",
        ] {
            let text = format!("{MINIMAL}[repos.{ok}]\n");
            assert!(BookConfig::parse(&text).is_ok(), "{ok} should be allowed");
        }
    }

    #[test]
    fn config__missing_epoch_is_an_error() {
        let text = concat!(
            "[book]\n",
            "site = \"https://example.invalid\"\n\n",
            "[identity]\n",
            "name = \"N\"\n",
            "email = \"e@example.invalid\"\n",
        );
        let err = BookConfig::parse(text).unwrap_err();
        assert!(
            matches!(err, ConfigError::Parse { .. }),
            "expected a parse error, got {err:?}"
        );
        assert!(err.to_string().contains("epoch"), "{err}");
    }

    #[test]
    fn config__unknown_key_is_an_error() {
        let text = concat!(
            "[book]\n",
            "epoch = 2026-09-01T00:00:00Z\n",
            "sight = \"typo\"\n\n",
            "[identity]\n",
            "name = \"N\"\n",
            "email = \"e@example.invalid\"\n",
        );
        let err = BookConfig::parse(text).unwrap_err();
        assert!(err.to_string().contains("sight"), "{err}");
    }

    #[test]
    fn config__catalog_carries_only_kernel_settings() {
        let cfg = BookConfig::load(&Fx::sample_book_root()).unwrap();
        let catalog = cfg.catalog();

        assert!(catalog.contains("hello-playbook"));
        assert_eq!(catalog.0.len(), 1);
        // `RepoSpec` holds only the two region-marker settings, so this
        // equality is the proof that nothing else — github, site_branch,
        // template, check, verify, links — crossed the boundary. The sample
        // book strips markers from its repo but shows them: it teaches regions.
        assert_eq!(
            catalog.spec(&RepoName::new("hello-playbook")),
            RepoSpec {
                keep_region_markers: false,
                show_region_markers: true,
            }
        );
    }

    #[test]
    fn config__a_cargo_repo_links_error_codes_to_rustc() {
        let cfg = BookConfig::parse(&format!("{MINIMAL}[repos.r]\n")).unwrap();
        assert_eq!(
            cfg.repos.get("r").unwrap().links.error_code.as_deref(),
            Some(RUSTC_ERROR_CODES)
        );
    }

    #[test]
    fn config__a_declared_error_code_link_wins() {
        let text = format!(
            "{MINIMAL}[repos.r]\n[repos.r.links]\nerror_code = \"https://codes.invalid/{{code}}\"\n"
        );
        let cfg = BookConfig::parse(&text).unwrap();
        assert_eq!(
            cfg.repos.get("r").unwrap().links.error_code.as_deref(),
            Some("https://codes.invalid/{code}")
        );
    }

    #[test]
    fn config__a_cargo_repo_links_clippy_lints() {
        let cfg = BookConfig::parse(&format!("{MINIMAL}[repos.r]\n")).unwrap();
        assert_eq!(
            cfg.repos.get("r").unwrap().links.lint.as_deref(),
            Some(CLIPPY_LINTS)
        );
    }

    #[test]
    fn config__a_declared_lint_link_wins_and_a_non_cargo_repo_gets_none() {
        let text = format!(
            "{MINIMAL}[repos.r]\n[repos.r.links]\nlint = \"https://lints.invalid/{{lint}}\"\n"
        );
        let cfg = BookConfig::parse(&text).unwrap();
        assert_eq!(
            cfg.repos.get("r").unwrap().links.lint.as_deref(),
            Some("https://lints.invalid/{lint}")
        );
        let text = format!("{MINIMAL}[repos.r]\ncheck = \"make check\"\n");
        let cfg = BookConfig::parse(&text).unwrap();
        assert_eq!(cfg.repos.get("r").unwrap().links.lint, None);
    }

    #[test]
    fn config__a_repo_that_is_not_cargo_gets_no_error_code_link() {
        // rustc's codes mean nothing to `make check`. No link beats a wrong one.
        let text = format!("{MINIMAL}[repos.r]\ncheck = \"make check\"\n");
        let cfg = BookConfig::parse(&text).unwrap();
        assert_eq!(cfg.repos.get("r").unwrap().links.error_code, None);
    }

    #[test]
    fn config__a_github_repo_derives_compare_and_branch_links() {
        let cfg = BookConfig::parse(&format!("{MINIMAL}[repos.r]\ngithub = \"o/n\"\n")).unwrap();
        let links = &cfg.repos.get("r").unwrap().links;
        assert_eq!(
            links.compare.as_deref(),
            Some("https://github.com/o/n/compare/{from}...{to}")
        );
        assert_eq!(
            links.branch.as_deref(),
            Some("https://github.com/o/n/tree/{branch}")
        );
    }

    #[test]
    fn config__declared_compare_and_branch_links_win() {
        let cfg = BookConfig::parse(&format!(
            "{MINIMAL}[repos.r]\ngithub = \"o/n\"\n[repos.r.links]\ncompare = \"https://f.invalid/c/{{from}}..{{to}}\"\nbranch = \"https://f.invalid/b/{{branch}}\"\n"
        ))
        .unwrap();
        let links = &cfg.repos.get("r").unwrap().links;
        assert_eq!(
            links.compare.as_deref(),
            Some("https://f.invalid/c/{from}..{to}")
        );
        assert_eq!(
            links.branch.as_deref(),
            Some("https://f.invalid/b/{branch}")
        );
    }

    #[test]
    fn config__a_repo_with_no_remote_gets_no_branch_links() {
        let cfg = BookConfig::parse(&format!("{MINIMAL}[repos.r]\n")).unwrap();
        let links = &cfg.repos.get("r").unwrap().links;
        assert_eq!(links.compare, None);
        assert_eq!(links.branch, None);
    }

    #[test]
    fn config__toolchain_is_optional() {
        let bare = BookConfig::parse(&format!("{MINIMAL}[repos.r]\n")).unwrap();
        assert_eq!(bare.repos.get("r").unwrap().toolchain, None);

        let text = format!("{MINIMAL}[repos.r]\ntoolchain = \"1.98.1\"\n");
        let pinned = BookConfig::parse(&text).unwrap();
        assert_eq!(
            pinned.repos.get("r").unwrap().toolchain.as_deref(),
            Some("1.98.1")
        );
    }

    #[test]
    fn config__timeout_is_seconds_and_optional() {
        let bare = BookConfig::parse(&format!("{MINIMAL}[repos.r]\n")).unwrap();
        assert_eq!(bare.repos.get("r").unwrap().timeout, None);

        let text = format!("{MINIMAL}[repos.r]\ntimeout = 90\n");
        let set = BookConfig::parse(&text).unwrap();
        assert_eq!(
            set.repos.get("r").unwrap().timeout,
            Some(std::time::Duration::from_secs(90))
        );
    }

    #[test]
    fn config__env_is_a_list_of_names_and_empty_when_absent() {
        let bare = BookConfig::parse(&format!("{MINIMAL}[repos.r]\n")).unwrap();
        assert_eq!(bare.repos.get("r").unwrap().env, Vec::<String>::new());

        let text = format!("{MINIMAL}[repos.r]\nenv = [\"DATABASE_URL\", \"PGHOST\"]\n");
        let set = BookConfig::parse(&text).unwrap();
        assert_eq!(set.repos.get("r").unwrap().env, ["DATABASE_URL", "PGHOST"]);
    }

    #[test]
    fn config__an_env_name_holding_an_equals_sign_or_a_nul_is_an_error() {
        for bad in ["A=B", "A\\u0000B", ""] {
            let text = format!("{MINIMAL}[repos.r]\nenv = [\"{bad}\"]\n");
            let err = BookConfig::parse(&text).unwrap_err();
            assert!(
                matches!(&err, ConfigError::EnvName { repo, .. } if repo == "r"),
                "{bad:?}: {err}"
            );
        }
    }
}
