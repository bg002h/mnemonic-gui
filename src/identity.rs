//! Identity probe (SPEC_gui_mr_mt_me_tabs §7). A binary named `mt` on `$PATH`
//! may be the tape tool, `mt.exe`, or an old build with no `gui-schema`. Before
//! a tab is enabled the found binary must answer `--version` with the expected
//! name as its FIRST token (`mt 0.4.0`, not `mt-st 1.7`) and then `gui-schema`
//! with `"cli": "<expected>"`. Both probes are side-effect free; each is capped
//! at [`PROBE_TIMEOUT`] so a hung binary cannot freeze the launch.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// How long one probe may take.
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

/// Judge the two probe answers. `version_out` is `--version`'s stdout;
/// `schema` is `gui-schema`'s stdout, or why it failed.
pub fn check_identity(
    expected: &str,
    version_out: &str,
    schema: Result<String, String>,
) -> Result<(), String> {
    let first = version_out.split_whitespace().next().unwrap_or("");
    if first != expected {
        return Err(format!(
            "`--version` answers {:?}, not a first token of `{expected}`",
            version_out.lines().next().unwrap_or("")
        ));
    }
    let text = schema.map_err(|e| format!("`gui-schema` failed: {e}"))?;
    let v: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| "`gui-schema` is not a JSON document".to_string())?;
    if v["cli"] != expected {
        return Err(format!("`gui-schema` names cli {}, not \"{expected}\"", v["cli"]));
    }
    Ok(())
}

fn run_capped(path: &Path, arg: &str) -> Result<String, String> {
    let mut child = Command::new(path)
        .arg(arg)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut out = child.stdout.take().ok_or("no stdout")?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut s = String::new();
        let _ = out.read_to_string(&mut s);
        let _ = tx.send(s);
    });
    match rx.recv_timeout(PROBE_TIMEOUT) {
        Ok(s) => {
            let status = child.wait().map_err(|e| e.to_string())?;
            if status.success() {
                Ok(s)
            } else {
                Err(format!("exit {status}"))
            }
        }
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            Err("timed out".to_string())
        }
    }
}

/// Probe the binary at `path` as `expected`.
pub fn probe(expected: &str, path: &Path) -> Result<(), String> {
    // A `--version` that exits non-zero still names itself; judge its text.
    let version = run_capped(path, "--version").unwrap_or_default();
    if version.is_empty() {
        return Err("`--version` printed nothing".to_string());
    }
    if version.split_whitespace().next() != Some(expected) {
        return check_identity(expected, &version, Err(String::new()));
    }
    check_identity(expected, &version, run_capped(path, "gui-schema"))
}
