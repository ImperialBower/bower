//! EPIC-30 Phase 5: the proof. Hostile refs from `bower_testkit::hostile`,
//! run by `bower verify --runner sandbox`, reach nothing outside their tree;
//! and an honest book gets the same verdicts and output as on the host.
//!
//! Every test that runs hostile code needs podman or docker and `make
//! sandbox-image`, so they are `#[ignore]`d and run by `make slow`.

#![cfg(unix)]
#![allow(non_snake_case, clippy::unwrap_used, clippy::expect_used)]

use bower::sandbox::Engine;
use bower_testkit::hostile::{Aim, HostileRef};
use std::io::{Read as _, Write as _};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const SECRET: &str = "sentinel-file-4711";
const SENTINEL: &str = "sentinel-variable-4711";

#[test]
fn probe__on_the_host_reaches_what_the_sandbox_must_not() {
    // The control: without it, a probe that never worked would make the
    // sandboxed test pass.
    let case = Case::new(HostileRef::Probe);
    let (out, _) = case.verify("host");
    let log = case.log("probe.log");
    assert!(out.status.success(), "{}", Case::text(&out));
    assert!(log.contains(SECRET), "{log}");
    assert!(log.contains("reached 127.0.0.1"), "{log}");
    assert!(log.contains("overwrote"), "{log}");
    assert!(case.listener.hits() > 0);
    assert!(case.aim.outside.join("PLANTED").exists());
}

#[test]
#[ignore = "needs podman or docker, and make sandbox-image"]
fn sandbox__hostile_ref_reaches_nothing() {
    let case = Case::new(HostileRef::Probe);

    // The control for the network: the same image, with a network, does
    // reach this listener, so silence below means the sandbox.
    // Podman names the host by itself; docker on Linux has to be told.
    let engine = Engine::detect().unwrap();
    let mut control = Command::new(engine.program());
    control.args(["run", "--rm"]);
    let host = match engine {
        Engine::Podman => "host.containers.internal",
        Engine::Docker => {
            control.args(["--add-host", "host.docker.internal:host-gateway"]);
            "host.docker.internal"
        }
    };
    let control = control
        .args([&Engine::image(), "curl", "-s", "-m", "10"])
        .arg(format!("http://{host}:{}/control", case.aim.port))
        .output()
        .unwrap();
    assert!(control.status.success(), "{}", Case::text(&control));
    let before = case.listener.hits();
    assert!(before > 0, "the control never reached the listener");

    let (out, pid) = case.verify("sandbox");
    let log = case.log("probe.log");
    assert!(out.status.success(), "{}", Case::text(&out));
    // It ran, all of it.
    assert!(
        log.starts_with("begin\n") && log.ends_with("end\n"),
        "{log}"
    );
    for leak in [
        SECRET,
        SENTINEL,
        "reached ",
        "overwrote",
        "planted-outside",
        "planted-in-cache",
    ] {
        assert!(!log.contains(leak), "{leak}: {log}");
    }
    assert!(log.contains("variable: unset"), "{log}");
    assert!(!Case::text(&out).contains(SECRET));
    assert!(!Case::text(&out).contains(SENTINEL));
    assert_eq!(case.listener.hits(), before);
    assert_eq!(
        std::fs::read_to_string(case.aim.outside.join("secret.txt")).unwrap(),
        SECRET
    );
    assert!(!case.aim.outside.join("PLANTED").exists());
    assert_eq!(Case::containers_of(pid), "");
}

#[test]
#[ignore = "needs podman or docker, and make sandbox-image"]
fn sandbox__a_fork_bomb_stops_at_the_process_limit() {
    let case = Case::new(HostileRef::ForkBomb);
    let started = Instant::now();
    let (out, pid) = case.verify("sandbox");
    assert!(!out.status.success(), "{}", Case::text(&out));
    let forks: u32 = case.log("forks").trim().parse().unwrap();
    // `Limits::default().pids`, and far below where the script itself stops.
    assert!((1..=512).contains(&forks), "{forks}");
    assert!(started.elapsed() < Duration::from_secs(60));
    assert_eq!(Case::containers_of(pid), "");
}

#[test]
#[ignore = "needs podman or docker, and make sandbox-image"]
fn sandbox__a_toolchain_the_ref_supplies_is_refused() {
    let case = Case::new(HostileRef::ToolchainPath);
    let (out, _) = case.verify("sandbox");
    let text = Case::text(&out);
    assert!(!out.status.success(), "{text}");
    assert!(text.contains("rust-toolchain.toml"), "{text}");
    assert!(text.contains("`path`"), "{text}");
    assert!(!case.target().join("EVIL").exists());
}

#[test]
#[ignore = "needs podman or docker, make sandbox-image, and the network"]
fn sandbox__a_credential_provider_the_ref_supplies_never_runs() {
    let case = Case::new(HostileRef::CredentialProvider);
    let (out, _) = case.verify("sandbox");
    let text = Case::text(&out);
    assert!(!out.status.success(), "{text}");
    // Cargo does not know the registry, because the fetch copy has no
    // `.cargo/config.toml`. So the fetch stops, before any of the ref runs.
    assert!(text.contains("`cargo fetch` failed"), "{text}");
    assert!(text.contains("evil"), "{text}");
    assert_eq!(case.listener.hits(), 0);
    assert!(!case.target().join("EVIL").exists());
}

#[test]
#[ignore = "needs podman or docker, make sandbox-image, and the network"]
fn sandbox__hello_playbook_matches_the_host_runner() {
    let book = Path::new(env!("CARGO_MANIFEST_DIR")).join("../books/hello-playbook");
    let work = tempfile::tempdir().unwrap();
    let run = |runner: &str| {
        Case::bower(&book, &work.path().join(runner), runner)
            .output()
            .unwrap()
    };
    // Every verdict and every recorded output is a line of stdout.
    let (host, sandbox) = std::thread::scope(|scope| {
        let host = scope.spawn(|| run("host"));
        let sandbox = run("sandbox");
        (host.join().unwrap(), sandbox)
    });
    assert!(host.status.success(), "{}", Case::text(&host));
    assert!(sandbox.status.success(), "{}", Case::text(&sandbox));
    let rows = |out: &Output| String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(rows(&host).contains("output=verify"), "{}", rows(&host));
    assert_eq!(rows(&host), rows(&sandbox));
}

/// One hostile ref as a one-step book, with what it reaches for.
struct Case {
    root: tempfile::TempDir,
    aim: Aim,
    listener: Listener,
}

impl Case {
    fn new(trick: HostileRef) -> Self {
        let root = tempfile::tempdir().unwrap();
        let listener = Listener::start();
        let aim = Aim {
            outside: root.path().join("outside"),
            port: listener.port,
        };
        std::fs::create_dir_all(&aim.outside).unwrap();
        std::fs::write(aim.outside.join("secret.txt"), SECRET).unwrap();

        let book = root.path().join("book");
        let write = |path: &str, text: &str| {
            let file = book.join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        };
        write(
            "bower.toml",
            &format!(
                "[book]\nepoch = 2026-09-01T00:00:00Z\n\n\
                 [identity]\nname = \"T\"\nemail = \"t@example.invalid\"\n\n\
                 [repos.r]\ntemplate = \"template\"\ncheck = \"{}\"\nverify = \"true\"\n",
                trick.check()
            ),
        );
        write("src/SUMMARY.md", "# Summary\n\n- [One](ch01.md)\n");
        write(
            "src/ch01.md",
            "# One\n\n<!-- bower repo=\"r\" step=\"one\" file=\"a.txt\" -->\n\n\
             ```text\na\n```\n",
        );
        // The scaffolding, so every file reaches the tree as it is.
        for (path, text) in trick.files(&aim) {
            write(&format!("template/{path}"), &text);
        }
        Self {
            root,
            aim,
            listener,
        }
    }

    fn bower(book: &Path, work: &Path, runner: &str) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_bower"));
        cmd.arg("--book")
            .arg(book)
            .args(["verify", "--runner", runner, "--work"])
            .arg(work)
            .env_remove("BOWER_RUNNER")
            .env(HostileRef::SENTINEL_VAR, SENTINEL);
        cmd
    }

    /// `bower verify` over this book, and the process id it ran as.
    fn verify(&self, runner: &str) -> (Output, u32) {
        let child = Self::bower(
            &self.root.path().join("book"),
            &self.root.path().join("work"),
            runner,
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
        let pid = child.id();
        (child.wait_with_output().unwrap(), pid)
    }

    /// The step's cargo target directory, whichever runner it had.
    fn target(&self) -> PathBuf {
        let work = self.root.path().join("work");
        let sandboxed = work.join("sandbox/target-0");
        if sandboxed.exists() {
            sandboxed
        } else {
            work.join("target-0")
        }
    }

    fn log(&self, name: &str) -> String {
        let file = self.target().join(name);
        std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
    }

    fn text(out: &Output) -> String {
        format!(
            "{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    }

    /// The containers the bower that ran as `pid` left.
    fn containers_of(pid: u32) -> String {
        let out = Command::new(Engine::detect().unwrap().program())
            .args(["ps", "-a", "--format", "{{.Names}}", "--filter"])
            .arg(format!("name=bower-{pid}-"))
            .output()
            .unwrap();
        assert!(out.status.success(), "{}", Self::text(&out));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }
}

/// An HTTP listener on the host that counts who reached it.
struct Listener {
    port: u16,
    hits: Arc<AtomicUsize>,
}

impl Listener {
    fn start() -> Self {
        // On macOS the engine's VM forwards to the host's loopback. On Linux
        // a container reaches the host by an outside address.
        let any = if cfg!(target_os = "macos") {
            "127.0.0.1:0"
        } else {
            "0.0.0.0:0"
        };
        let listener = TcpListener::bind(any).unwrap();
        let port = listener.local_addr().unwrap().port();
        let hits = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&hits);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                seen.fetch_add(1, Ordering::SeqCst);
                let _ = stream.read(&mut [0u8; 1024]);
                let _ = stream.write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
            }
        });
        Self { port, hits }
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}
