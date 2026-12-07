//! `mda start [path]` — spawn the daemon for a root and confirm it is up.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

use anyhow::Context;
use mda_core::config::STATE_DIR;
use mda_core::daemon::{DaemonInfo, is_running};
use mda_core::pipeline::Engine;
use mda_core::worker::backend_for;

use crate::output::{self, Style};

/// Arguments for `mda start`.
#[derive(Debug, clap::Args)]
pub struct Args {
    /// Folder to watch. Defaults to the nearest indexed ancestor, else the current directory.
    pub path: Option<PathBuf>,
    /// Same as `path`, for symmetry with the other commands.
    #[arg(long, conflicts_with = "path")]
    pub root: Option<PathBuf>,
    /// Run in this terminal instead of the background (logs to stderr; Ctrl-C stops).
    #[arg(long)]
    pub foreground: bool,
    /// On a first run, do not wait for the first cards to show an example query. The
    /// `SessionStart` hook passes this; interactive users get the example.
    #[arg(long)]
    pub no_example: bool,
    /// How long a first run may wait for the first cards before giving up on the example.
    #[arg(long, default_value_t = 60, hide = true, value_parser = clap::value_parser!(u64).range(0..=3600))]
    pub example_timeout: u64,
}

/// A first index is never started on the home folder or the filesystem root by default: that
/// is the folder a shell happens to be in, not a project someone chose. "First" is about the
/// index file: a state folder holding only a configuration (`mda nudge off`) does not count.
fn refuse_too_broad(root: &Path, explicit: bool) -> anyhow::Result<()> {
    if !explicit
        && !root.join(STATE_DIR).join(mda_core::pipeline::INDEX_FILE).is_file()
        && let Some(what) = too_broad(root)
    {
        anyhow::bail!(
            "not indexing {} ({what}) by default: run `mda start` inside a project, or name the folder with `mda start <path>`",
            root.display()
        );
    }
    Ok(())
}

/// Why `root` is too broad to index without being named: the home folder, or the top of the
/// filesystem.
fn too_broad(root: &Path) -> Option<&'static str> {
    if root.parent().is_none() {
        return Some("the top of the filesystem");
    }
    let home = std::env::home_dir().and_then(|h| h.canonicalize().ok());
    (home.as_deref() == Some(root)).then_some("your home folder")
}

/// How long `start` waits for the daemon to answer its socket.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(8);
/// Cards to wait for before running the example query (or every section when fewer).
const EXAMPLE_CARDS: u64 = 10;

/// Run the command.
pub fn run(args: &Args, json: bool) -> anyhow::Result<ExitCode> {
    let root = super::resolve_root(args.path.as_deref().or(args.root.as_deref()))?;
    let root = root.canonicalize().with_context(|| format!("resolving {}", root.display()))?;
    let st = Style::auto();
    let explicit = args.path.is_some() || args.root.is_some();
    if !json && let Some(note) = super::ancestor_note(&root, explicit) {
        println!("{} using {} — {note}", st.dim("note:"), root.display());
    }

    refuse_too_broad(&root, explicit)?;

    if super::block_on(is_running(&root))? {
        return report_already_running(&root, json, &st);
    }

    // Creates .markdownattractor/ and the database if this is the first run.
    let engine = Engine::open(&root)?;
    let cfg = engine.config().clone();
    let files = mda_core::walk::discover(&root, &cfg)?.len();
    let carded_before = engine.store().counts()?.summarized;
    drop(engine);
    let backend_warning = backend_for(&cfg).err().map(|e| e.to_string());

    if args.foreground {
        if !json {
            println!(
                "{} watching {} · {files} markdown files · Ctrl-C stops",
                st.ok("mda"),
                st.dim(&root.display().to_string())
            );
            if let Some(w) = &backend_warning {
                print_cards_off(&cfg, w, &st);
            }
        }
        let d = super::daemon::Args { root, log_dir: None, debounce_ms: 1000 };
        return super::daemon::run(&d, json);
    }

    let (pid, log_dir) = launch(&root)?;
    let info = DaemonInfo::read(&root)?;
    let pid = info.as_ref().map_or(pid, |i| i.pid);

    // First run: show one real hit before the user walks away (plan §9.5).
    let (example, example_skipped) =
        first_run_example(args, &root, backend_warning.as_deref(), carded_before, files);

    if json {
        output::json(&serde_json::json!({
            "started": true,
            "running": true,
            "pid": pid,
            "root": root,
            "files": files,
            "log_dir": log_dir,
            "backend_warning": backend_warning,
            "info": info,
            "example": example,
            "example_skipped": example_skipped,
        }));
    } else {
        println!(
            "{} started · pid {pid} · watching {} · {files} markdown file{} · logs in {}",
            st.ok("mda"),
            st.dim(&root.display().to_string()),
            if files == 1 { "" } else { "s" },
            st.dim(&log_dir.display().to_string()),
        );
        if let Some(w) = &backend_warning {
            print_cards_off(&cfg, w, &st);
        } else {
            println!(
                "  {} raw search is live as files are parsed; cards follow within seconds",
                st.dim("hint:")
            );
        }
        match (&example, &example_skipped) {
            (Some(ex), _) => print_example(ex, &st),
            (None, Some(reason)) if !args.no_example && backend_warning.is_none() => {
                println!("  {} example query skipped: {reason}", st.dim("note:"));
            }
            _ => {}
        }
        println!("  {} mda status · mda watch · mda search \"…\"", st.dim("next:"));
        let _ = std::io::stdout().flush();
    }
    Ok(ExitCode::SUCCESS)
}

/// Whether the only thing missing is the API key of the default backend: the ordinary first
/// run, which is not an error.
pub(super) fn api_key_missing(cfg: &mda_core::config::Config) -> bool {
    cfg.backend == mda_core::config::Backend::Api
        && !std::env::var(&cfg.api_key_env).is_ok_and(|v| !v.trim().is_empty())
}

/// Two lines for a start without a summarization backend: what works now, and the upgrade.
pub(super) fn print_cards_off(cfg: &mda_core::config::Config, why: &str, st: &Style) {
    if api_key_missing(cfg) {
        println!(
            "  {} search works now on the raw text; cards (summaries) are off: no API key set",
            st.dim("note:")
        );
        println!(
            "  {} export {}=… or `mda backend local` (a free local model), then `mda restart`",
            st.dim("cards:"),
            cfg.api_key_env
        );
    } else {
        println!("  {} search works now on the raw text; cards are off: {why}", st.dim("note:"));
        println!("  {} `mda doctor` shows the fix; then `mda restart`", st.dim("cards:"));
    }
}

/// Decide whether this start gets an example query and, if so, wait for it. Returns the
/// example or the reason it was skipped.
fn first_run_example(
    args: &Args,
    root: &Path,
    backend_warning: Option<&str>,
    carded_before: u64,
    files: usize,
) -> (Option<mda_core::pipeline::Example>, Option<String>) {
    let skip = if args.no_example {
        Some("--no-example")
    } else if backend_warning.is_some() {
        Some("cards are off (no summarization backend)")
    } else if carded_before > 0 {
        Some("this root already had cards")
    } else if files == 0 {
        Some("no markdown files")
    } else {
        None
    };
    if let Some(reason) = skip {
        return (None, Some(reason.to_owned()));
    }
    match wait_for_example(root, Duration::from_secs(args.example_timeout)) {
        Ok(Some(ex)) => (Some(ex), None),
        Ok(None) => (None, Some("no card carries a question yet".to_owned())),
        Err(reason) => (None, Some(reason)),
    }
}

/// Poll the store until the first cards land (or `timeout`), then pick a question from one
/// of them and search for it. `Err` carries the reason when nothing could be shown.
fn wait_for_example(
    root: &Path,
    timeout: Duration,
) -> std::result::Result<Option<mda_core::pipeline::Example>, String> {
    let deadline = Instant::now().checked_add(timeout).ok_or("timeout out of range")?;
    let engine = Engine::open(root).map_err(|e| e.to_string())?;
    loop {
        let counts = engine.store().counts().map_err(|e| e.to_string())?;
        // `summarized` and `pending` count distinct hashes; `sections` counts rows. Two
        // documents with the same content are one hash, so "done" is "nothing pending", and
        // the card target only shortens the wait on a large root.
        let work_done = counts.sections > 0 && counts.pending == 0;
        let enough = counts.summarized >= EXAMPLE_CARDS;
        if work_done || enough {
            // A card without a usable question (heading-only, or an empty list) is not an
            // example; keep polling while the daemon is still producing cards.
            if let Some(ex) = engine.example().map_err(|e| e.to_string())? {
                return Ok(Some(ex));
            }
            if work_done {
                return Ok(None);
            }
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "no usable card after {}s ({} carded, {} pending); `mda status` shows progress",
                timeout.as_secs(),
                counts.summarized,
                counts.pending
            ));
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn print_example(ex: &mda_core::pipeline::Example, st: &Style) {
    println!("  {} mda search {:?}", st.bold("example:"), ex.query);
    match &ex.hit {
        Some(h) => {
            let heading = if h.heading_path.is_empty() {
                "(preamble)".to_owned()
            } else {
                h.heading_path.join(" › ")
            };
            println!(
                "    {} › {}   {} · {}",
                st.bold(&h.rel_path),
                heading,
                st.accent(&format!("L{}–{}", h.line_start, h.line_end)),
                super::humanize_age(h.updated_at),
            );
            println!("    {}", h.tldr.as_deref().unwrap_or(&h.snippet));
            println!("    {}", st.dim(&format!("mda open {}", h.section_id)));
        }
        None => println!("    (no lexical hit for that question; try `mda search` with vectors)"),
    }
}

fn report_already_running(root: &Path, json: bool, st: &Style) -> anyhow::Result<ExitCode> {
    let info = DaemonInfo::read(root)?;
    // The version of the daemon that answers, not of a file that may be stale or gone.
    let live = super::live_status(root).map(|l| l.version);
    let version = live.or_else(|| info.as_ref().map(|i| i.version.clone()));
    let note = version.and_then(|v| super::daemon_version_note(&v, root));
    if json {
        output::json(&serde_json::json!({
            "started": false, "running": true, "info": info, "version_note": note,
        }));
    } else {
        let pid = info.map_or("?".to_owned(), |i| i.pid.to_string());
        println!(
            "{} already running · pid {pid} · {}",
            st.ok("mda"),
            st.dim(&root.display().to_string())
        );
        if let Some(note) = &note {
            println!("  {} {note}", st.warn("note:"));
        }
        println!("  {} mda status · mda watch · mda stop", st.dim("next:"));
    }
    Ok(ExitCode::SUCCESS)
}

/// Spawn the daemon for `root` in the background and wait until it answers its socket.
/// Returns its pid and log folder. Prints nothing: `mda mcp --start` calls this while stdout
/// is the protocol channel.
fn launch(root: &Path) -> anyhow::Result<(u32, PathBuf)> {
    // The state folder, its `logs` folder and `daemon.out` are refused when they are symlinks:
    // a checked-out repository must not steer the daemon's writes outside the folder.
    let log_dir = mda_core::config::state_dir(root)?.join("logs");
    refuse_symlink(&log_dir)?;
    std::fs::create_dir_all(&log_dir).with_context(|| format!("creating {}", log_dir.display()))?;
    refuse_symlink(&log_dir.join("daemon.out"))?;
    let pid = spawn_detached(root, &log_dir)?;

    let deadline = Instant::now() + STARTUP_TIMEOUT;
    while Instant::now() < deadline {
        if super::block_on(is_running(root))? {
            return Ok((pid, log_dir));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let tail = tail_of(&log_dir.join("daemon.out"), 8);
    anyhow::bail!(
        "daemon (pid {pid}) did not answer within {}s; last log lines:\n{tail}\n(see {})",
        STARTUP_TIMEOUT.as_secs(),
        log_dir.display()
    );
}

/// Make sure a daemon watches `root`, starting one if none answers (`mda mcp --start`, for MCP
/// clients that do not run the plugin's hooks). Same guard as `mda start`: the home folder and
/// the filesystem root are refused unless named explicitly. Prints nothing; returns whether a
/// daemon was started.
pub(super) fn ensure_running(root: &Path, explicit: bool) -> anyhow::Result<bool> {
    refuse_too_broad(root, explicit)?;
    if super::block_on(is_running(root))? {
        return Ok(false);
    }
    // The daemon creates the database under its own lock; opening it here too would race a
    // second client starting at the same moment.
    launch(root)?;
    Ok(true)
}

fn refuse_symlink(path: &Path) -> anyhow::Result<()> {
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink()) {
        anyhow::bail!("{} is a symlink; refusing to write through it", path.display());
    }
    Ok(())
}

/// Spawn `mda daemon` detached from this terminal, logging to `log_dir`.
fn spawn_detached(root: &Path, log_dir: &Path) -> anyhow::Result<u32> {
    let exe = std::env::current_exe().context("locating the mda binary")?;
    let out_path = log_dir.join("daemon.out");
    let out = std::fs::OpenOptions::new().create(true).append(true).open(&out_path)?;
    let err = out.try_clone()?;
    let mut cmd = Command::new(exe);
    cmd.arg("daemon")
        .arg("--root")
        .arg(root)
        .arg("--log-dir")
        .arg(log_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::from(out))
        .stderr(Stdio::from(err))
        .current_dir(root);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // Own process group: closing the terminal or Ctrl-C here never reaches the daemon.
        cmd.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // A hidden console of its own, not none: with `DETACHED_PROCESS` the daemon had no
        // console, so every console program it started (`claude.exe` per summary, `git`)
        // got a new, visible window. An unflagged child now inherits the hidden console by
        // default; `claude` and `git` also pass `CREATE_NO_WINDOW` themselves. Its own
        // console and process group keep Ctrl-C in this terminal from reaching it.
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(mda_core::CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP);
        make_std_handles_non_inheritable();
    }
    let child = cmd.spawn().context("spawning the daemon")?;
    Ok(child.id())
}

/// Windows spawns children with `bInheritHandles = TRUE`, so every inheritable handle of this
/// process, including the stdout pipe a shell or a test harness gave *us*, would live on in
/// the daemon even though its own stdio is redirected to files. Whoever captures `mda start`'s
/// output then never sees EOF and waits for the daemon to exit. Clearing the inherit flag on
/// our three standard handles before spawning is the fix Microsoft documents (KB 315939).
#[cfg(windows)]
fn make_std_handles_non_inheritable() {
    use windows_sys::Win32::Foundation::{
        HANDLE_FLAG_INHERIT, INVALID_HANDLE_VALUE, SetHandleInformation,
    };
    use windows_sys::Win32::System::Console::{
        GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
    };
    for id in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
        // SAFETY: both calls take plain integers and a handle this process owns; clearing the
        // inherit flag on our own standard handles cannot touch memory this program manages,
        // and a missing or invalid handle is skipped. Failure is harmless (the spawn still
        // works, only the EOF problem above remains), so the result is ignored.
        #[allow(unsafe_code)]
        unsafe {
            let h = GetStdHandle(id);
            if h.is_null() || h == INVALID_HANDLE_VALUE {
                continue;
            }
            let _ = SetHandleInformation(h, HANDLE_FLAG_INHERIT, 0);
        }
    }
}

fn tail_of(path: &Path, n: usize) -> String {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(n);
    lines[start..].join("\n")
}
