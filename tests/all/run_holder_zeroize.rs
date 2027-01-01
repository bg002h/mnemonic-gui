//! cycle-15 Lane G — run-holder secret-residue scrub (slugs 1 & 2).
//!
//! The app-level run holders (`last_run: RunResult`, `pending_confirm_argv:
//! PendingConfirm`) carry the secret as a cleartext token inside a larger
//! `Vec<String>` / `Vec<u8>`, OUTSIDE `FormState`, so the on-exit
//! `zeroize_form_state` sweep never reaches them. This cycle scrubs them
//! whole-holder on drop (zeroize-on-drop) + covers them in the exit sweep.
//!
//! - T1 (pure logic): `RunResult::zeroize` empties argv/mask/stdout/stderr.
//! - T3 (pure logic): `PendingConfirm::zeroize` empties argv/mask/stdin.
//! - T4 (exit sweep): closing drops both holders (their `Drop` scrubs).
//!
//! Seam discipline (D7): `main.rs` app-state fields are private to
//! integration tests (documented in `tests/all/widget_secret.rs`); each scrub is
//! a PUBLIC lib-crate seam the test asserts directly. `RunResult` +
//! `PendingConfirm` live in the public `runner` module.

use zeroize::Zeroize;

use mnemonic_gui::runner::{PendingConfirm, RunResult};

fn secret_run_result() -> RunResult {
    RunResult {
        argv: vec![
            "mnemonic".into(),
            "--passphrase".into(),
            "abandon abandon abandon ... art".into(),
        ],
        mask: vec![false, false, true],
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: b"secret-stdout".to_vec(),
        stderr: b"secret-stderr".to_vec(),
        notes: Vec::new(),
    }
}

fn secret_pending() -> PendingConfirm {
    let mut plan = mnemonic_gui::form::channels::RunPlan::plain(vec![
        "mnemonic".into(),
        "--passphrase".into(),
        "abandon abandon abandon ... art".into(),
    ]);
    plan.mask = vec![false, false, true];
    plan.stdin = Some(zeroize::Zeroizing::new(b"secret-stdin-bytes".to_vec()));
    plan.env = vec![("MNEMONIC_GUI_S0".into(), zeroize::Zeroizing::new("secret-env".into()))];
    plan.fds = vec![(3, zeroize::Zeroizing::new(b"secret-fd".to_vec()))];
    PendingConfirm { plan }
}

// ── T1 — RunResult whole-holder scrub ────────────────────────────────────────

#[test]
fn t1_run_result_zeroize_empties_all_secret_bearing_fields() {
    let mut result = secret_run_result();
    result.zeroize();
    assert!(result.argv.is_empty(), "argv must be cleared; got {:?}", result.argv);
    assert!(result.mask.is_empty(), "mask must be cleared; got {:?}", result.mask);
    assert!(result.stdout.is_empty(), "stdout must be cleared; got {:?}", result.stdout);
    assert!(result.stderr.is_empty(), "stderr must be cleared; got {:?}", result.stderr);
}

// ── T3 — PendingConfirm whole-holder scrub ───────────────────────────────────

#[test]
fn t3_pending_confirm_zeroize_empties_argv_mask_stdin() {
    let mut pending = secret_pending();
    pending.zeroize();
    let p = &pending.plan;
    assert!(p.argv.is_empty(), "argv must be cleared; got {:?}", p.argv);
    assert!(p.mask.is_empty(), "mask must be cleared; got {:?}", p.mask);
    assert!(
        p.stdin.is_none() || p.stdin.as_ref().is_some_and(|b| b.is_empty()),
        "stdin bytes must be cleared; got {:?}",
        p.stdin
    );
    // DESIGN secret channels §A4.2: the planned env and pipe payloads carry
    // secrets too, and scrub with the holder.
    assert!(p.env.is_empty(), "env must be cleared");
    assert!(p.fds.is_empty(), "fd payloads must be cleared");
}

// ── T4 — the exit sweep ──────────────────────────────────────────────────────

#[test]
fn t4_closing_drops_the_result_and_the_pending_confirm() {
    // One function drops a result (journey i6); closing calls it and drops the
    // pending confirm beside it. Behaviour: tests/all/journey_i6_result_gone.rs.
    let src = include_str!("../../src/app_window.rs");
    let exit = &src[src.find("fn on_exit(").expect("on_exit")..];
    let exit = &exit[..exit.find("\n    }\n").expect("its end")];
    assert!(exit.contains("self.clear_result();"));
    assert!(exit.contains("self.pending_confirm_argv = None;"));
}
