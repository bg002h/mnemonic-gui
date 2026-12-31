//! Runtime version gate for every Run (bug hunt 2026-11-25, G1).
//!
//! The secret-channel planner (`form::channels`) sends a secret as
//! `--passphrase @env:MNEMONIC_GUI_S<i>`, as `@fd:N`, as `-` / `--X-stdin`, or as
//! `/dev/fd/N`. That table was measured against the PINNED binaries
//! (`Schema::pinned_version`). The binary actually spawned is whatever
//! `mnemonic` / `md` / `ms` / `mk` comes first on `$PATH`, and an older CLI
//! can read such a reference as the secret itself — for example an ms-cli
//! before the argv guard takes `@env:MNEMONIC_GUI_S0` literally as the BIP-39
//! passphrase and exits 0 with a different wallet.
//!
//! So before any Run, the GUI asks the binary for `--version` and refuses the
//! run unless the binary names itself as the expected CLI at a version at
//! least the pinned one. The gate never changes the plan: a run it admits is
//! byte-identical to a run without it.

use crate::exit_badge::CodeScheme;
use crate::form::channels::RunPlan;

/// The numeric core, retained for callers that display a version.
/// Use `check_reported` for ordering, including pre-release precedence.
pub type Version = (u64, u64, u64);

struct Parsed<'a> {
    token: &'a str,
    version: semver::Version,
}

fn parse_token(token: &str) -> Option<Parsed<'_>> {
    let token = token.trim();
    let version = token.strip_prefix('v').unwrap_or(token).parse().ok()?;
    Some(Parsed { token, version })
}

fn numeric_core(v: &semver::Version) -> Version {
    (v.major, v.minor, v.patch)
}

fn parsed_line(text: &str) -> Option<(&str, Parsed<'_>)> {
    let line = text.lines().map(str::trim).find(|l| !l.is_empty())?;
    let mut toks = line.split_whitespace();
    Some((toks.next()?, parse_token(toks.next()?)?))
}

/// Validate a version token (optional `v`) and return its numeric core.
pub fn parse_version(token: &str) -> Option<Version> {
    Some(numeric_core(&parse_token(token)?.version))
}

/// Return the program name and numeric core from the first non-empty line.
pub fn parse_version_line(text: &str) -> Option<(&str, Version)> {
    let (name, version) = parsed_line(text)?;
    Some((name, numeric_core(&version.version)))
}

/// The pinned `--version` string for one of the seven CLIs
/// (`Schema::pinned_version`), or `None` for an unknown name.
pub fn pinned_version_for(cli_name: &str) -> Option<&'static str> {
    use crate::schema;
    let s: &schema::Schema = match cli_name {
        "mnemonic" => &schema::mnemonic::SCHEMA,
        "md" => &schema::md::SCHEMA,
        "ms" => &schema::ms::SCHEMA,
        "mk" => &schema::mk::SCHEMA,
        "mr" => &schema::mr::SCHEMA,
        "mt" => &schema::mt::SCHEMA,
        "me" => &schema::me::SCHEMA,
        _ => return None,
    };
    Some(s.pinned_version)
}

/// Judge a binary's `--version` output against the pinned string. `Ok(())`
/// iff the output names the same program as `pinned` at a version `>=` the
/// pinned one; otherwise `Err` with the short reason (the gate adds the
/// platform-accurate context, [`refusal_text`]).
pub fn check_reported(pinned: &str, reported: &str) -> Result<(), String> {
    let (want_name, want) = parsed_line(pinned)
        .ok_or_else(|| format!("internal error: unparseable pinned version {pinned:?}"))?;
    let Some((got_name, got)) = parsed_line(reported) else {
        let first = reported.lines().next().unwrap_or("").trim();
        return Err(format!(
            "`{want_name} --version` printed {first:?}, not a version this GUI recognises"
        ));
    };
    if got_name != want_name {
        return Err(format!(
            "the `{want_name}` this GUI runs reports itself as `{got_name}`, not `{want_name}`"
        ));
    }
    if got.version.cmp_precedence(&want.version).is_lt() {
        return Err(format!(
            "the `{want_name}` this GUI runs is version {}, older than the pinned {pinned}",
            got.token
        ));
    }
    Ok(())
}

/// What stands under the result of a program newer than the pinned one: the
/// forms leave out a value that equals the pinned program's default. None for a
/// `-dev` build of the pinned number: it sorts after `-alpha`, but was before it.
pub fn newer_note(pinned: &str, reported: &str) -> Option<String> {
    let (name, want) = parsed_line(pinned)?;
    let (got_name, got) = parsed_line(reported)?;
    let early = got.version.pre.as_str() == "dev"
        && numeric_core(&got.version) == numeric_core(&want.version);
    let newer = got.version.cmp_precedence(&want.version).is_gt() && !early;
    (got_name == name && newer).then(|| {
        format!(
            "This `{name}` is version {}, newer than the {} that this window was made for. \
             Where the two differ, the result can be another one than the form shows. \
             Check it. If there is a newer mnemonic-gui, install it.",
            got.token, want.token
        )
    })
}

/// The user-facing refusal: `reason` plus how this GUI sends a secret (the
/// private channels of Linux, the only OS that runs a secret, policy P1/P3), a
/// warning that the Copy command is not safe with this binary either (it
/// always uses the private-channel spelling), and the remedy.
pub fn refusal_text(reason: &str, pinned: &str) -> String {
    let cli = pinned.split_whitespace().next().unwrap_or(pinned);
    let how = format!(
        "This GUI sends secrets to `{cli}` over private channels (@env:, @fd:, stdin or \
         a pipe) checked against {pinned}; an older or different binary can read \
         a reference such as @env:MNEMONIC_GUI_S0 as the secret itself and derive \
         the wrong wallet."
    );
    format!(
        "{reason}. {how} The copied command (Copy buttons) is not safe with this \
         binary either: an older `{cli}` can take its @env: or stdin references \
         literally as the secret. Install {pinned} or newer (README, \"Install\") so \
         that it is the `{cli}` found first on the search path, then retry."
    )
}

/// Ask `bin` for its version: stdout of `<bin> --version` on exit 0.
/// Bounded by [`PROBE_TIMEOUT`] (review M2): a `--version` that hangs refuses
/// the run instead of freezing the window.
pub fn probe(bin: &str) -> Result<String, String> {
    run_probe(bin, "--version", PROBE_TIMEOUT)
        .map_err(|e| format!("{e}; cannot confirm the binary's version"))
}

/// The refusal of a run that carries no secret.
pub fn public_refusal_text(reason: &str, pinned: &str) -> String {
    let cli = pinned.split_whitespace().next().unwrap_or(pinned);
    format!(
        "{reason}. This GUI's forms are made for {pinned}; an older or different \
         program can give other results. Install {pinned} or newer (README, \
         \"Install\") so that it is the `{cli}` found first on the search path, \
         then retry."
    )
}

/// The gate: a plan passes only if `probe(argv[0])` reports a version accepted
/// by [`check_reported`], with or without a secret (an old CLI also makes
/// cards that the current releases do not read). `probe` is injectable for
/// tests; production passes [`probe`].
pub fn gate_run(
    plan: &RunPlan,
    probe: impl FnOnce(&str) -> Result<String, String>,
) -> Result<(), String> {
    let bin = plan.argv.first().map(String::as_str).unwrap_or("");
    let pinned = pinned_version_for(bin)
        .ok_or_else(|| format!("refusing a run of unknown binary `{bin}`"))?;
    let text = if plan.has_secrets() {
        refusal_text
    } else {
        public_refusal_text
    };
    let reported = probe(bin).map_err(|e| text(&e, pinned))?;
    check_reported(pinned, &reported).map_err(|e| text(&e, pinned))
}

/// How long a probe of a CLI (`--version`, `--help`) may take before the GUI
/// gives up on it (review M2): the probes run in the Run-click frame.
pub const PROBE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

/// The command of a probe. It takes no user input, including environment-backed
/// secrets (codex-gui-child-argv-env): the program, not yet checked, gets only
/// what finding its own files needs (the search path; on Windows also the
/// system root).
pub(crate) fn probe_command(bin: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    let mut cmd = std::process::Command::new(bin);
    cmd.env_clear();
    for k in ["PATH", "SystemRoot", "PATHEXT"] {
        if let Some(v) = std::env::var_os(k) {
            cmd.env(k, v);
        }
    }
    cmd
}

/// Run `<bin> <arg>` with no stdin and return its stdout if it exits 0 within
/// `timeout`. A probe that runs over is killed and is an error; it never
/// blocks longer than `timeout` (a grandchild that keeps the pipe open is left
/// to its reader thread).
pub fn run_probe(bin: &str, arg: &str, timeout: std::time::Duration) -> Result<String, String> {
    use std::io::Read;
    use std::process::Stdio;
    let mut child = probe_command(bin)
        .arg(arg)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("`{bin} {arg}` could not run: {e}"))?;
    let mut out = child.stdout.take().expect("stdout was requested piped");
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = out.read_to_end(&mut buf);
        let _ = tx.send(buf);
    });
    let deadline = std::time::Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if std::time::Instant::now() < deadline => {
                std::thread::sleep(std::time::Duration::from_millis(5))
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "`{bin} {arg}` did not finish within {}s",
                    timeout.as_secs_f32()
                ));
            }
            Err(e) => return Err(format!("`{bin} {arg}` could not be waited for: {e}")),
        }
    };
    let stdout = rx
        .recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()))
        .map_err(|_| {
            format!(
                "`{bin} {arg}` did not finish within {}s",
                timeout.as_secs_f32()
            )
        })?;
    if status.code() == Some(0) {
        Ok(String::from_utf8_lossy(&stdout).into_owned())
    } else {
        Err(format!("`{bin} {arg}` failed (exit {:?})", status.code()))
    }
}

/// Which exit codes a CLI speaks, read from its root `--help` (spec R11;
/// final review I4), three-way on content:
/// - its last paragraph is exactly the R11 legend
///   ([`crate::exit_code::HELP_LEGEND`], whitespace-normalised because clap
///   may re-wrap it): [`CodeScheme::Bits`];
/// - no paragraph begins `Exit status:`: [`CodeScheme::Legacy`] (no CLI
///   printed one before the renumber);
/// - a paragraph begins `Exit status:` but the last paragraph is not the
///   exact legend (a drifted copy, or text after it):
///   [`CodeScheme::Undecoded`]. Reading such a CLI as Legacy would be the more
///   reassuring misreading (old 5 green, new 1/2/8 uncoloured).
pub fn scheme_from_help(help: &str) -> CodeScheme {
    let norm = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut paragraphs: Vec<String> = Vec::new();
    let mut current = String::new();
    for line in help.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                paragraphs.push(norm(&current));
                current.clear();
            }
        } else {
            current.push_str(line);
            current.push('\n');
        }
    }
    if !current.is_empty() {
        paragraphs.push(norm(&current));
    }
    let legend = norm(crate::exit_code::HELP_LEGEND);
    if paragraphs.last() == Some(&legend) {
        return CodeScheme::Bits;
    }
    if paragraphs.iter().any(|p| p.starts_with("Exit status:")) {
        return CodeScheme::Undecoded(
            "its `--help` has an `Exit status:` paragraph that is not the exact \
             exit-code legend at its end"
                .to_string(),
        );
    }
    CodeScheme::Legacy
}

/// Ask `bin --help` (within `timeout`) which exit codes it speaks
/// ([`scheme_from_help`]); [`CodeScheme::Undecoded`] if it could not be asked.
pub fn probe_scheme(bin: &str, timeout: std::time::Duration) -> CodeScheme {
    match run_probe(bin, "--help", timeout) {
        Ok(help) => scheme_from_help(&help),
        Err(e) => CodeScheme::Undecoded(e),
    }
}

/// The file a run of `bin` executes: `bin` itself when it names a path,
/// otherwise its `$PATH` match.
fn resolve(bin: &str) -> Option<std::path::PathBuf> {
    let p = std::path::Path::new(bin);
    if p.components().count() > 1 {
        return Some(p.to_path_buf());
    }
    match crate::path_detect::detect(bin) {
        crate::path_detect::Detected::Found(found) => Some(found),
        crate::path_detect::Detected::NotFound | crate::path_detect::Detected::Rejected(_) => None,
    }
}

type SchemeKey = (std::path::PathBuf, Option<std::time::SystemTime>, u64);

fn scheme_cache() -> &'static std::sync::Mutex<std::collections::HashMap<SchemeKey, CodeScheme>> {
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<SchemeKey, CodeScheme>>,
    > = std::sync::OnceLock::new();
    CACHE.get_or_init(Default::default)
}

/// [`probe_scheme`] for the binary a run of `bin` executes, probed once per
/// (resolved path, mtime, size): an upgrade in place is probed again. Only a
/// definite answer (Bits or Legacy) is cached; a failed probe or a drifted
/// legend is retried on the next run.
pub fn exit_scheme_cached(bin: &str) -> CodeScheme {
    let Some(path) = resolve(bin) else {
        return CodeScheme::Undecoded(format!("`{bin}` not found on the search path"));
    };
    let meta = std::fs::metadata(&path).ok();
    let key: SchemeKey = (
        path.clone(),
        meta.as_ref().and_then(|m| m.modified().ok()),
        meta.as_ref().map(|m| m.len()).unwrap_or(0),
    );
    if let Some(s) = scheme_cache()
        .lock()
        .ok()
        .and_then(|c| c.get(&key).cloned())
    {
        return s;
    }
    let scheme = probe_scheme(&path.to_string_lossy(), PROBE_TIMEOUT);
    if !matches!(scheme, CodeScheme::Undecoded(_)) {
        if let Ok(mut c) = scheme_cache().lock() {
            c.insert(key, scheme.clone());
        }
    }
    scheme
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_clap_version_lines() {
        assert_eq!(parse_version_line("ms 0.21.0\n"), Some(("ms", (0, 21, 0))));
        assert_eq!(
            parse_version_line("mnemonic 0.107.1-dev (abc123)\n"),
            Some(("mnemonic", (0, 107, 1)))
        );
        assert_eq!(parse_version_line("md v1.2.3"), Some(("md", (1, 2, 3))));
        assert_eq!(parse_version_line("ms"), None);
        assert_eq!(parse_version_line("ms 0.21"), None);
        assert_eq!(parse_version_line(""), None);
    }

    #[test]
    fn every_pinned_version_parses_and_names_its_cli() {
        for cli in ["mnemonic", "md", "ms", "mk", "mr", "mt", "me"] {
            let p = pinned_version_for(cli).unwrap();
            let (name, _) = parse_version_line(p).unwrap();
            assert_eq!(name, cli, "pinned_version {p:?}");
            assert_eq!(check_reported(p, p), Ok(()));
        }
    }

    #[test]
    fn older_version_is_refused_newer_accepted() {
        assert!(check_reported("ms 0.21.0", "ms 0.16.0\n").is_err());
        assert!(check_reported("ms 0.21.0", "ms 0.20.9\n").is_err());
        assert!(check_reported("mnemonic 0.107.1", "mnemonic 0.107.0\n").is_err());
        assert_eq!(check_reported("ms 0.21.0", "ms 0.21.0\n"), Ok(()));
        assert_eq!(check_reported("ms 0.21.0", "ms 0.22.0-dev\n"), Ok(()));
        assert_eq!(check_reported("ms 0.21.0", "ms 1.0.0\n"), Ok(()));
        // 0.100.0 > 0.21.0 numerically (not lexically).
        assert_eq!(check_reported("ms 0.21.0", "ms 0.100.0\n"), Ok(()));
    }

    #[test]
    fn check_reported_orders_prereleases_and_ignores_build_metadata() {
        let pin = "mr 0.1.0-alpha.3";
        let why = check_reported(pin, "mr 0.1.0-alpha.1").unwrap_err();
        assert!(why.contains("0.1.0-alpha.1") && why.contains(pin));
        assert!(check_reported(pin, "mr 0.1.0-alpha").is_err());
        for got in ["alpha.3+001", "alpha.3.1", "alpha.10", "alpha.next", "beta"] {
            assert_eq!(check_reported(pin, &format!("mr 0.1.0-{got}")), Ok(()));
        }
        assert_eq!(check_reported(pin, "mr v0.1.0 (abc123)"), Ok(()));
        assert!(check_reported("ms 0.24.0", "ms 0.24.0-rc.1+build").is_err());
        assert_eq!(check_reported("ms 0.24.0", "ms 0.24.0+build"), Ok(()));
    }

    #[test]
    fn malformed_tokens_cannot_meet_the_floor() {
        for got in [
            "1.0.0-",
            "1.0.0-a..x",
            "1.0.0-a.01",
            "1.0.0+",
            "1.0.0+a+b",
            "01.0.0",
        ] {
            assert!(check_reported("mr 0.1.0-alpha.3", &format!("mr {got}")).is_err());
        }
    }

    #[test]
    fn wrong_program_or_garbage_is_refused() {
        let e = check_reported("md 0.21.0", "md 9.9.9-other-tool\n");
        assert_eq!(e, Ok(()), "same name, newer version passes");
        assert!(check_reported("md 0.21.0", "markdown 3.0.0\n").is_err());
        assert!(check_reported("md 0.21.0", "usage: md [options]\n").is_err());
        assert!(check_reported("md 0.21.0", "").is_err());
    }

    #[test]
    fn refusal_text_names_the_private_channels_and_warns_about_copy() {
        let t = refusal_text("r", "ms 0.21.0");
        assert!(t.contains("over private channels (@env:"), "{t}");
        assert!(!t.contains("--allow-argv-secret"), "{t}");
        assert!(t.starts_with("r. "), "{t}");
        assert!(
            t.contains("The copied command (Copy buttons) is not safe with this binary either"),
            "{t}"
        );
        assert!(t.contains("Install ms 0.21.0 or newer"), "{t}");
        assert!(!t.contains("$PATH"), "{t}");
    }

    #[test]
    fn plan_without_secrets_is_probed_too() {
        let p = RunPlan::plain(vec!["ms".into(), "decode".into()]);
        let t = gate_run(&p, |_| Ok("ms 0.0.1\n".into())).unwrap_err();
        assert!(t.contains("older than the pinned ms "), "{t}");
        assert!(!t.contains("secret"), "{t}");
    }

    #[cfg(unix)]
    #[test]
    fn probe_reads_a_real_binary() {
        // `true` exits 0 with empty stdout → probe Ok(""), which check_reported refuses.
        let out = probe("true").unwrap();
        assert!(check_reported("ms 0.21.0", &out).is_err());
        assert!(probe("definitely-not-a-binary-mnemonic-gui").is_err());
    }
}
