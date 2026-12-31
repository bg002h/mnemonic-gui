//! The "window waits while this runs" note (SPEC_gui_mr_mt_me_tabs §7). Runs
//! block the GUI thread (a worker thread for runs is a separate follow-up), so
//! a form whose run waits on a node or on `me-preview` says so before Run.

/// The note's text.
pub const WAIT_NOTE: &str =
    "The window waits while this runs (it asks a node or the preview helper) and cannot be \
     used until it finishes.";

/// Whether the planned `argv` (binary first) waits on a node or `me-preview`.
pub fn waits_while_running(argv: &[String]) -> bool {
    let has = |f: &str| argv.iter().any(|a| a == f);
    match (argv.first().map(String::as_str), argv.get(1).map(String::as_str)) {
        (Some("mt"), Some("encode" | "decode" | "inspect" | "verify")) => !has("--offline"),
        (Some("me"), Some("bundle")) => has("--preview"),
        _ => false,
    }
}
