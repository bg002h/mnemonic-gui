//! Subprocess runner — `wait_with_output` contract per SPEC §B.7.
//!
//! Spawns the CLI binary with the assembled argv, drains stdout + stderr
//! in parallel (stdlib `wait_with_output` does this for us so we don't
//! deadlock on >1MB outputs), and returns a `RunResult` with exit code
//! and both byte streams. OS-level spawn failures bubble as `Err`; CLI
//! non-zero exits return `Ok(RunResult)` with `exit_code: Some(n)` so the
//! GUI can render stderr to the user.

use std::ffi::OsStr;
use std::io;
use std::process::{Command, Stdio};

use tracing::{debug, warn};
use zeroize::Zeroize;

/// Capture from one subprocess run.
pub struct RunResult {
    /// The exact argv passed to spawn (including `argv[0]` = binary name).
    pub argv: Vec<String>,
    /// v0.39.0 — display secret-mask parallel to `argv` (`mask[i] == true` iff
    /// `argv[i]` is a secret value token). The runner layer is mask-oblivious:
    /// `run_with_stdin` initialises this `Vec::new()` and the GUI's
    /// `spawn_and_capture` overwrites it with the mask computed at assembly
    /// time before storing the result. Used only to mask the last-run `argv:`
    /// display; never affects what is spawned.
    pub mask: Vec<bool>,
    /// `Some(n)` for normal exit; `None` if killed by signal / no code.
    pub exit_code: Option<i32>,
    /// The signal that killed the child (Unix), when `exit_code` is `None`.
    /// Exit-code spec R12: a GUI shows "killed by signal N" from the
    /// platform's status, since such a child has no exit code.
    pub signal: Option<i32>,
    /// How `exit_code` may be read (exit-code spec §7j). [`run_plan_decoded`]
    /// sets it from the binary's `--help`; the other entry points leave it
    /// undecoded.
    pub exit_scheme: crate::exit_badge::CodeScheme,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    /// What the window itself has to say about this run, shown under the
    /// exit line. It never holds a secret. No note is no proof that the
    /// program read all of its input: a short text fits in the pipe.
    pub notes: Vec<String>,
}

/// The capture holds argv, stdout and stderr, any of which may carry a
/// secret: Debug prints the exit status only (codex-gui-child-argv-env).
impl std::fmt::Debug for RunResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RunResult")
            .field("exit_code", &self.exit_code)
            .field("signal", &self.signal)
            .finish_non_exhaustive()
    }
}

// cycle-15 Lane G (slug `gui-last-run-result-argv-stdout-not-zeroized`):
// `last_run` is an app-level holder OUTSIDE `FormState`, so the on-exit
// `zeroize_form_state` sweep never reaches it. Scrub the WHOLE holder on drop
// (D1/D2 — fail-closed; the `mask` is a display hint, not a security boundary,
// so it could drift — zeroize it too to stay uniform). `exit_code` is
// non-secret and untouched. `Vec<String>: Zeroize` scrubs each `String`'s
// bytes then clears the outer Vec; `Vec<u8>: Zeroize` clears the bytes.
//
// E0509-clean: `last_run` is read by-ref only and its one clear
// (`MnemonicGuiApp::clear_result`) is a plain assignment whose old value
// drops IN PLACE — nothing moves a field out of `last_run`, so `impl Drop`
// compiles. DO NOT delete this `Drop` to silence a borrow error — that defeats
// the scrub (guarded by `tests/run_holder_zeroize.rs` + a compile-green build).
impl Zeroize for RunResult {
    fn zeroize(&mut self) {
        self.argv.zeroize();
        self.mask.zeroize();
        self.stdout.zeroize();
        self.stderr.zeroize();
    }
}

impl Drop for RunResult {
    fn drop(&mut self) {
        self.zeroize();
    }
}

/// Pending run-confirm modal payload: the planned invocation (DESIGN §A4.2)
/// — argv, display mask, env, stdin and pipe payloads, and the per-binding
/// provenance the dialog shows.
///
/// cycle-15 Lane G (slug `gui-pending-confirm-argv-not-zeroized`): a struct
/// with `Zeroize + Drop` so the app-level holder scrubs whole on drop.
/// The consumer MUST bind the WHOLE struct (single-name bind is legal for a
/// `Drop` type) — a field-destructure of a `Drop` type is E0509.
///
/// `Clone` is required for the per-frame `.clone()` at the consume site: the
/// cloned transient is exactly the residence `Drop` scrubs.
#[derive(Debug, Clone)]
pub struct PendingConfirm {
    pub plan: crate::form::channels::RunPlan,
}

impl Zeroize for PendingConfirm {
    fn zeroize(&mut self) {
        self.plan.zeroize();
    }
}

impl Drop for PendingConfirm {
    fn drop(&mut self) {
        self.zeroize();
    }
}

/// The runner's scheme before the GUI's version gate has said otherwise.
fn unchecked_scheme() -> crate::exit_badge::CodeScheme {
    crate::exit_badge::CodeScheme::Undecoded("the binary's exit codes were not checked".to_string())
}

/// The signal that ended the child, if any (Unix only).
fn signal_of(status: &std::process::ExitStatus) -> Option<i32> {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        status.signal()
    }
    #[cfg(not(unix))]
    {
        let _ = status;
        None
    }
}

/// Spawn `argv[0]` with `argv[1..]` as args; pipe stdout + stderr; wait
/// for exit. SPEC §B.7 invariants:
///
/// - First argv element is the binary name (no absolute path). The OS
///   resolves it via `$PATH`. Caller is responsible for `path_detect`
///   on the GUI side so we can render a friendly "binary missing"
///   message before reaching this function.
/// - Stdout + stderr drained in parallel by stdlib `wait_with_output`,
///   so subprocesses emitting >1MB of either pipe do not deadlock.
/// - Non-zero exit → `Ok(RunResult)` with the code; the GUI surfaces
///   stderr verbatim in the output pane.
/// - OS spawn failure (`Err`) → caller renders error class 1 from
///   SPEC §8 ("Binary missing from $PATH" / permission denied).
///
/// # mnemonic-gui v0.9.0 D23 — spawn-time `MNEMONIC_FORCE_TTY=1`
///
/// The toolkit's auto-repair UX (introduced in `mnemonic-toolkit-v0.22.1`)
/// gates auto-fire emission of BCH repair reports on
/// `std::io::stdout().is_terminal() && !no_auto_repair`. GUI subprocesses
/// are spawned with `stdout(Stdio::piped())` (so the GUI can capture and
/// render the bytes), which means `is_terminal()` returns `false` — without
/// an override, GUI users would NEVER see the auto-fire short-circuit
/// behavior that terminal users get for free.
///
/// Toolkit v0.22.1 exposes `MNEMONIC_FORCE_TTY=1` as the "force-TTY-positive"
/// path: when set, the toolkit treats stdout as a terminal for auto-fire
/// gating purposes regardless of `is_terminal()`. This env-var is currently
/// classified as test-only in toolkit's `verify_bundle::run` doc-comment
/// (introduced for `cli_auto_repair.rs` test harnessing); GUI consumption
/// in production is a deliberate trade-off accepted per D23 user-lock.
///
/// FOLLOWUP `toolkit-mnemonic-force-tty-promote-from-test-only` (filed at
/// Phase A.4) tracks promoting this env-var to a first-class public
/// contract in a future toolkit minor release, with a companion mirror
/// entry GUI-side per CLAUDE.md mirror invariant.
///
/// # `--no-auto-repair` propagation (v0.10.0 B.3 / D33)
///
/// Pre-v0.10.0 the GUI carried an action-bar `--no-auto-repair` checkbox +
/// `prepend_no_auto_repair` helper as the load-bearing R7 fallback for
/// the v4 schema's missing global-flag emission. Toolkit v5 schema now
/// emits `--no-auto-repair` as a per-subcommand flag with `global: true`;
/// the GUI mirrors this via standard FlagSchema entries in each
/// subcommand. Users see the flag in the standard form widget per
/// subcommand and toggle it like any other Boolean. The MNEMONIC_FORCE_TTY=1
/// env-var still forces auto-fire ON by default for the GUI's piped-stdout
/// invocations.
pub fn run<I, S>(argv: I) -> io::Result<RunResult>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    // v0.32.0 (node-tree builder SPEC §2.1): `run` delegates with
    // `stdin: None` — byte-identical behavior (Stdio::null stdin,
    // MNEMONIC_FORCE_TTY spawn env, wait_with_output drain).
    run_with_stdin(argv, None)
}

/// v0.32.0 (node-tree builder SPEC §2.1 / §0 stdin discipline) — spawn
/// `argv[0]` with optional bytes piped to the child's stdin.
///
/// - `stdin: None` → `Stdio::null()` (the pre-v0.32.0 `run` behavior,
///   byte-identical; [`run`] delegates here).
/// - `stdin: Some(bytes)` → `Stdio::piped()`; the discipline is
///   `write_all` → explicitly DROP the `ChildStdin` (the toolkit reads to
///   EOF — an undropped handle deadlocks every run) → `wait_with_output`.
/// - A failed write (the child exited pre-EOF, e.g. a clap error →
///   `BrokenPipe`) DEGRADES to collect-output: never an error return for
///   that case — the child's stdout/stderr are still drained and surfaced.
/// - Unthreaded-writer license (SPEC §0): specs are ≤ ~2 KB ≪ the
///   64 KiB/4 KiB pipe buffers, so a synchronous `write_all` before the
///   output drain cannot deadlock on a child that reads to EOF.
pub fn run_with_stdin<I, S>(argv: I, stdin: Option<Vec<u8>>) -> io::Result<RunResult>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let argv: Vec<String> = argv.into_iter().map(Into::into).collect();
    if argv.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "runner::run: argv must contain at least the binary name",
        ));
    }

    // cycle-3 H2: NEVER Debug-format the cleartext argv — secret tokens
    // (BIP-39 phrase / entropy / WIF / minikey) are assembled INTO argv and
    // `--debug`/`RUST_LOG` would print them to stderr. Log only non-secret
    // shape fields. `argv[0]` is the resolved binary path/name (never secret).
    debug!(
        target: "mnemonic_gui::runner",
        program = %argv[0],
        argv_len = argv.len(),
        stdin = stdin.is_some(),
        "subprocess spawn",
    );

    let mut cmd = Command::new(OsStr::new(&argv[0]));
    die_with_the_window(&mut cmd);
    let mut child = cmd
        // mnemonic-gui v0.9.0 D23: see module-level doc above run().
        .env("MNEMONIC_FORCE_TTY", "1")
        .args(&argv[1..])
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    if let Some(bytes) = stdin {
        // SPEC §2.1: write_all → drop ChildStdin → wait_with_output. The
        // explicit scope-drop closes the pipe so the child sees EOF.
        let mut handle = child.stdin.take().expect("stdin was requested piped");
        if let Err(e) = std::io::Write::write_all(&mut handle, &bytes) {
            // BrokenPipe (child exited pre-EOF, e.g. a clap error) degrades
            // to collect-output — NEVER an error return for that case. Any
            // other write-error kind is equally non-fatal to output
            // collection; log + degrade the same way.
            warn!(
                target: "mnemonic_gui::runner",
                error = %e,
                "stdin write failed; degrading to collect-output"
            );
        }
        drop(handle); // EOF for the child.
    }

    let output = child.wait_with_output()?;

    let exit_code = output.status.code();
    let result = RunResult {
        argv,
        // v0.39.0: runner stays mask-oblivious; the GUI caller
        // (`spawn_and_capture`) overwrites this with the assembly-time mask.
        mask: Vec::new(),
        exit_code,
        signal: signal_of(&output.status),
        exit_scheme: unchecked_scheme(),
        stdout: output.stdout,
        stderr: output.stderr,
        notes: Vec::new(),
    };

    match exit_code {
        Some(0) => debug!(target: "mnemonic_gui::runner", "subprocess exit 0"),
        Some(n) => warn!(target: "mnemonic_gui::runner", exit_code = n, "subprocess non-zero exit"),
        None => warn!(target: "mnemonic_gui::runner", "subprocess killed by signal or no exit code"),
    }

    Ok(result)
}

/// The program must not live on without the window, with the secrets it was
/// given: Linux kills it when the thread that started it ends. That is the
/// window's own thread, which waits for it. (No secret is run elsewhere.)
pub(crate) fn die_with_the_window(cmd: &mut Command) {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        let window = std::process::id();
        // SAFETY: between fork and exec only prctl and getppid are called,
        // both async-signal-safe, and nothing is allocated.
        unsafe {
            cmd.pre_exec(move || {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 {
                    return Err(io::Error::last_os_error());
                }
                // The window went before the line above: do not start.
                if libc::getppid() as u32 != window {
                    return Err(io::Error::from_raw_os_error(libc::ESRCH));
                }
                Ok(())
            });
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = cmd;
}

/// DESIGN §A4.4 / §A6 — run a private-channel plan.
///
/// - **Env hygiene (§A4.4):** every inherited `MNEMONIC_GUI_*` variable is
///   removed, then exactly the plan's variables are set.
/// - **stdin:** the stdin-bound binding's target + terminator, written then
///   closed (EOF); `Stdio::null()` when nothing is stdin-bound.
/// - **Fds (§A6, Linux):** each payload is written to a fresh socket pair
///   ([`socket_pair`]) where argv names it `@fd:<n>`, else to a
///   `pipe2(O_CLOEXEC)` pipe, and OUR END IS CLOSED BEFORE SPAWN (a leaked one would hang a
///   child reading to EOF — T7's timeout catches it); the other end is mapped
///   to the planned child fd with `command-fds`.
///   Payloads are ≤ `pipe_payload_max` (4096) — far under either buffer, so
///   the pre-spawn write cannot block.
///
/// A pipe or socket that cannot be created is an error whose message starts with
/// `pipe-failed` (§A8); nothing is spawned.
pub fn run_plan(plan: &crate::form::channels::RunPlan) -> io::Result<RunResult> {
    run_plan_with_env_prefix(plan, &crate::form::channels::policy().reserved_env_prefix)
}

/// [`run_plan`] with an explicit reserved prefix (tests).
pub fn run_plan_with_env_prefix(
    plan: &crate::form::channels::RunPlan,
    reserved_prefix: &str,
) -> io::Result<RunResult> {
    match plan.argv.first() {
        Some(bin) => run_plan_program(plan, OsStr::new(bin), reserved_prefix),
        None => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "runner::run_plan: argv must contain at least the binary name",
        )),
    }
}

#[cfg(unix)]
fn pipe_failed(e: io::Error) -> io::Error {
    io::Error::new(e.kind(), format!("pipe-failed: {e}"))
}

/// What a secret goes to the child through: one end for us, one for the child.
#[cfg(unix)]
fn socket_pair() -> io::Result<(
    std::os::unix::net::UnixStream,
    std::os::unix::net::UnixStream,
)> {
    std::os::unix::net::UnixStream::pair().map_err(pipe_failed)
}

/// [`run_plan_with_env_prefix`], executing `program` in place of the lookup
/// of `plan.argv[0]` (whose text is kept for display).
fn run_plan_program(
    plan: &crate::form::channels::RunPlan,
    program: &OsStr,
    reserved_prefix: &str,
) -> io::Result<RunResult> {
    let argv = &plan.argv;
    if argv.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "runner::run_plan: argv must contain at least the binary name",
        ));
    }
    // Policy P1: no secret value rides a child's argv, on any OS. A masked token
    // here is a planner bug; refuse, never spawn (the message names no token).
    if plan.mask.iter().any(|m| *m) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "runner::run_plan: refused, a secret-masked token is on the command line",
        ));
    }
    debug!(
        target: "mnemonic_gui::runner",
        program = %argv[0],
        argv_len = argv.len(),
        stdin = plan.stdin.is_some(),
        env = plan.env.len(),
        fds = plan.fds.len(),
        "subprocess spawn (planned channels)",
    );
    let mut cmd = Command::new(program);
    die_with_the_window(&mut cmd);
    cmd.env("MNEMONIC_FORCE_TTY", "1").args(&argv[1..]);
    for (k, _) in std::env::vars_os() {
        if k.as_encoded_bytes().starts_with(reserved_prefix.as_bytes()) {
            cmd.env_remove(&k);
        }
    }
    // A variable the user pointed an `@env:NAME` reference at is read by the
    // GUI and delivered on a channel; the child does not inherit it too.
    for b in &plan.bindings {
        for p in &b.provenance {
            if let crate::form::channels::Provenance::Env(name) = p {
                cmd.env_remove(name);
            }
        }
    }
    for (k, v) in &plan.env {
        cmd.env(k, v.as_str());
    }
    let mut to_child: Option<Box<dyn io::Write>> = None;
    cmd.stdin(if plan.stdin.is_some() {
        #[cfg(unix)]
        {
            let (ours, theirs) = socket_pair()?;
            to_child = Some(Box::new(ours));
            Stdio::from(std::os::fd::OwnedFd::from(theirs))
        }
        #[cfg(not(unix))]
        Stdio::piped()
    } else {
        Stdio::null()
    })
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    #[cfg(unix)]
    {
        use command_fds::{CommandFdExt, FdMapping};
        let mut mappings = Vec::with_capacity(plan.fds.len());
        for (child_fd, payload) in &plan.fds {
            // A socket for `@fd:<n>`. Any other spelling is a path, which the
            // child has to open: a pipe. Our end is closed BEFORE spawn.
            let by_number = format!("@fd:{child_fd}");
            let parent_fd = if argv.iter().any(|a| a.ends_with(&by_number)) {
                let (mut ours, theirs) = socket_pair()?;
                std::io::Write::write_all(&mut ours, payload).map_err(pipe_failed)?;
                theirs.into()
            } else {
                let (reader, mut writer) = std::io::pipe().map_err(pipe_failed)?;
                std::io::Write::write_all(&mut writer, payload).map_err(pipe_failed)?;
                reader.into()
            };
            mappings.push(FdMapping {
                parent_fd,
                child_fd: *child_fd,
            });
        }
        if !mappings.is_empty() {
            cmd.fd_mappings(mappings).map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidInput, "pipe-failed: child fd collision")
            })?;
        }
    }
    #[cfg(not(unix))]
    if !plan.fds.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "pipe-failed: pipe fds are not supported on this platform",
        ));
    }

    let mut child = cmd.spawn()?;
    // The child's ends were moved into `cmd`; drop it so the parent holds no
    // copy of any of them while the child runs.
    drop(cmd);
    let mut notes = Vec::new();
    if let Some(bytes) = &plan.stdin {
        let mut handle = to_child
            .take()
            .unwrap_or_else(|| Box::new(child.stdin.take().expect("stdin was requested piped")));
        if let Err(e) = handle.write_all(bytes) {
            warn!(
                target: "mnemonic_gui::runner",
                error = %e,
                "stdin write failed; degrading to collect-output"
            );
            notes.push(format!(
                "`{}` stopped reading before this window had sent everything ({e}). \
                 If it gave a result, do not use it.",
                argv[0]
            ));
        }
        drop(handle);
    }
    let output = child.wait_with_output()?;
    let exit_code = output.status.code();
    match exit_code {
        Some(0) => debug!(target: "mnemonic_gui::runner", "subprocess exit 0"),
        Some(n) => warn!(target: "mnemonic_gui::runner", exit_code = n, "subprocess non-zero exit"),
        None => warn!(target: "mnemonic_gui::runner", "subprocess killed by signal or no exit code"),
    }
    Ok(RunResult {
        argv: argv.clone(),
        mask: plan.mask.clone(),
        exit_code,
        signal: signal_of(&output.status),
        exit_scheme: unchecked_scheme(),
        stdout: output.stdout,
        stderr: output.stderr,
        notes,
    })
}

/// Run `plan` by executing `program` (the file `plan.argv[0]` resolved to)
/// and stamp the result with the exit-code scheme that same file speaks
/// (`cli_version::exit_scheme_cached`: three-way on its root `--help`,
/// probed once per binary), so the badge decodes it correctly (exit-code
/// spec §7j, R12; final review M12: one file for probe and run). The result's
/// `argv` is the plan's. The app's single run site.
pub fn run_plan_decoded(
    plan: &crate::form::channels::RunPlan,
    program: &std::path::Path,
) -> io::Result<RunResult> {
    let scheme = crate::cli_version::exit_scheme_cached(&program.to_string_lossy());
    let mut result = run_plan_program(
        plan,
        program.as_os_str(),
        &crate::form::channels::policy().reserved_env_prefix,
    )?;
    result.exit_scheme = scheme;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    // v0.10.0 B.3 (D33): the `prepend_no_auto_repair_*` cells covering the
    // pre-v0.10.0 R7 fallback helper have been DELETED in lockstep with
    // the helper's removal. `--no-auto-repair` is now a first-class
    // FlagSchema entry per subcommand (toolkit v5 `global: true`); the
    // standard argv-assembler path carries it. The `MNEMONIC_FORCE_TTY=1`
    // spawn-env integration cell below is preserved (D23 contract).

    // ── env-var injection integration cell ───────────────────────────────

    /// D23 spawn-time env-var: spawn `/usr/bin/env` and assert the spawned
    /// child sees `MNEMONIC_FORCE_TTY=1` in its environment. This is the
    /// integration regression guard for D23 — if a future cycle removes the
    /// `.env("MNEMONIC_FORCE_TTY", "1")` call in `run()`, this cell fails.
    #[test]
    fn d23_run_injects_mnemonic_force_tty_into_subprocess_env() {
        if !std::path::Path::new("/usr/bin/env").exists() {
            eprintln!(
                "d23_run_injects_mnemonic_force_tty_into_subprocess_env: \
                 /usr/bin/env not available; skipping"
            );
            return;
        }
        let result =
            run(["/usr/bin/env".to_string()]).expect("env should spawn cleanly");
        assert_eq!(result.exit_code, Some(0));
        let stdout = String::from_utf8_lossy(&result.stdout);
        assert!(
            stdout.lines().any(|line| line == "MNEMONIC_FORCE_TTY=1"),
            "D23 regression: MNEMONIC_FORCE_TTY=1 must appear in spawned \
             subprocess environment. stdout was:\n{stdout}"
        );
    }

    // ── v0.32.0 run_with_stdin cells (SPEC §2.1) ─────────────────────────

    fn have(path: &str) -> bool {
        if std::path::Path::new(path).exists() {
            true
        } else {
            eprintln!("{path} not available; skipping run_with_stdin cell");
            false
        }
    }

    /// A child that reads stdin to EOF gets the bytes (cat echoes them).
    #[test]
    fn run_with_stdin_child_reading_to_eof_gets_the_bytes() {
        if !have("/bin/cat") {
            return;
        }
        let bytes = b"node-tree spec bytes \xf0\x9f\x8c\xb3".to_vec();
        let result = run_with_stdin(["/bin/cat".to_string()], Some(bytes.clone()))
            .expect("cat should spawn cleanly");
        assert_eq!(result.exit_code, Some(0));
        assert_eq!(result.stdout, bytes, "cat must echo the piped stdin verbatim");
    }

    /// An immediately-exiting child does not error the parent — the
    /// BrokenPipe on the write degrades to collect-output (SPEC §2.1).
    /// 1 MiB ≫ the pipe buffer so the write deterministically hits the
    /// closed pipe.
    #[test]
    fn run_with_stdin_immediately_exiting_child_degrades_not_errors() {
        if !have("/bin/true") {
            return;
        }
        let big = vec![b'x'; 1024 * 1024];
        let result = run_with_stdin(["/bin/true".to_string()], Some(big))
            .expect("BrokenPipe must degrade to collect-output, never Err");
        assert_eq!(result.exit_code, Some(0));
    }

    /// Output is still collected when the child exits non-zero before
    /// consuming stdin (the clap-error shape).
    #[test]
    fn run_with_stdin_output_collected_on_early_nonzero_exit() {
        if !have("/bin/sh") {
            return;
        }
        let result = run_with_stdin(
            [
                "/bin/sh".to_string(),
                "-c".to_string(),
                "echo out; echo err >&2; exit 3".to_string(),
            ],
            Some(vec![b'y'; 256 * 1024]),
        )
        .expect("early exit must not error the parent");
        assert_eq!(result.exit_code, Some(3));
        assert_eq!(result.stdout, b"out\n");
        assert_eq!(result.stderr, b"err\n");
    }

    /// Exit-code spec R12: a child killed by a signal has no exit code; the
    /// runner keeps the signal so the badge can say "killed by signal N".
    #[cfg(unix)]
    #[test]
    fn run_reports_the_signal_that_killed_the_child() {
        if !have("/bin/sh") {
            return;
        }
        let r = run([
            "/bin/sh".to_string(),
            "-c".to_string(),
            "kill -9 $$".to_string(),
        ])
        .expect("sh spawns");
        assert_eq!(r.exit_code, None);
        assert_eq!(r.signal, Some(9));
        let r = run([
            "/bin/sh".to_string(),
            "-c".to_string(),
            "exit 20".to_string(),
        ])
        .expect("sh spawns");
        assert_eq!((r.exit_code, r.signal), (Some(20), None));
        // The runner never claims to know how to read the code.
        assert!(matches!(
            r.exit_scheme,
            crate::exit_badge::CodeScheme::Undecoded(_)
        ));
    }

    /// `run_with_stdin(.., None)` keeps the D23 spawn env (run() delegates
    /// here, so this also pins the delegation path's env behavior).
    #[test]
    fn run_with_stdin_none_keeps_force_tty_env() {
        if !have("/usr/bin/env") {
            return;
        }
        let result = run_with_stdin(["/usr/bin/env".to_string()], None)
            .expect("env should spawn cleanly");
        let stdout = String::from_utf8_lossy(&result.stdout);
        assert!(
            stdout.lines().any(|line| line == "MNEMONIC_FORCE_TTY=1"),
            "delegation path must keep the D23 env: {stdout}"
        );
    }
}
