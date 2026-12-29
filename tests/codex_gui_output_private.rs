//! codex-gui-output-private (Codex/Astra register, graded Important, SECRET):
//! the old tabs' private output must not show in clear on the first frame, and
//! the holder must be able to clear the captured result.
//!
//! Master's per-verb masking (`output_secrecy`, SPEC_gui_mr_mt_me_tabs §4.2)
//! is kept; this adds the `secret_output` rows for the mnemonic and ms verbs
//! and a "Clear result" button. Astra's blanket hide of every run is dropped.

use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::invocation::subcommand_tokens;
use mnemonic_gui::output_secrecy::classify;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::PersistedState;
use mnemonic_gui::runner::RunResult;

fn found() -> AppState {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    AppState {
        mnemonic_detect: f("/nonexistent-op/mnemonic"),
        md_detect: f("/nonexistent-op/md"),
        ms_detect: f("/nonexistent-op/ms"),
        mk_detect: f("/nonexistent-op/mk"),
        mr_detect: f("/nonexistent-op/mr"),
        mt_detect: f("/nonexistent-op/mt"),
        me_detect: f("/nonexistent-op/me"),
        active_tab: CliTab::Ms,
    }
}

fn result(argv: &[&str], out: &str, err: &str) -> RunResult {
    RunResult {
        argv: argv.iter().map(|s| s.to_string()).collect(),
        mask: vec![false; argv.len()],
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: out.as_bytes().to_vec(),
        stderr: err.as_bytes().to_vec(),
        notes: Vec::new(),
    }
}

fn pane(tab: CliTab, sub: &str, r: RunResult) -> Harness<'static, MnemonicGuiApp> {
    let st = PersistedState { show_stdout: true, show_stderr: true, ..PersistedState::default() };
    let mut app = MnemonicGuiApp::new_headless(found(), Some(st), None);
    app.app_state.active_tab = tab;
    app.active_subcommand.insert(tab, sub.to_string());
    app.set_last_run(r);
    Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app)
}

fn argv_of(bin: &str, sub: &str) -> Vec<String> {
    let mut v = vec![bin.to_string()];
    v.extend(subcommand_tokens(sub).iter().map(|s| s.to_string()));
    v
}

/// Verbs whose stdout is private on every run.
const MNEMONIC_PRIVATE: &[&str] = &[
    "bundle", "derive-child", "electrum-decrypt", "nostr", "silent-payment", "final-word",
    "seed-xor-split", "seed-xor-combine", "seedqr-encode", "seedqr-decode", "slip39-split",
    "slip39-combine", "ms-shares-split", "ms-shares-combine",
];
/// Verbs private only with one of these tokens in the argv.
const MNEMONIC_CONDITIONAL: &[(&str, &str)] = &[
    ("inspect", "--ms1"),
    ("repair", "--ms1"),
    ("import-wallet", "--ms1"),
    ("import-wallet", "--slot"),
    ("verify-nonce", "--show-nonce"),
];
/// Verbs whose stdout carries no private material (public keys, verdicts,
/// descriptors, addresses, the manual).
const MNEMONIC_PUBLIC: &[&str] = &[
    "addresses", "verify-bundle", "export-wallet", "build-descriptor", "restore", "decode-address",
    "verify-message", "xpub-search-path-of-xpub", "xpub-search-account-of-descriptor",
    "xpub-search-address-of-xpub", "xpub-search-passphrase-of-xpub",
    "xpub-search-address-of-seed", "compare-cost", "gen-man", "word-card",
];
const MS_PRIVATE: &[&str] = &["encode", "decode", "inspect", "repair", "split", "combine", "hashlock"];
const MS_PUBLIC: &[&str] = &["verify", "vectors", "derive", "gen-man"];

#[test]
fn codex_gui_output_private_every_old_tab_verb_has_a_decided_class() {
    // Exhaustive over the mirror: a new verb fails here until it is classified.
    for (tab, bin, private, public, cond) in [
        (CliTab::Mnemonic, "mnemonic", MNEMONIC_PRIVATE, MNEMONIC_PUBLIC, true),
        (CliTab::Ms, "ms", MS_PRIVATE, MS_PUBLIC, false),
    ] {
        let sch = mnemonic_gui::form::render_emit::schema_for(tab);
        for s in sch.subcommands {
            let in_cond = cond && MNEMONIC_CONDITIONAL.iter().any(|(n, _)| *n == s.name)
                || s.name == "convert";
            let known = private.contains(&s.name) || public.contains(&s.name) || in_cond;
            assert!(known, "{bin} {}: no decided output class", s.name);
            let o = classify(&argv_of(bin, s.name));
            if private.contains(&s.name) {
                assert!(o.mask_stdout, "{bin} {}: private stdout not masked", s.name);
            } else if public.contains(&s.name) {
                assert!(!o.mask_stdout && !o.mask_stderr, "{bin} {}: public verb masked", s.name);
            }
        }
    }
}

#[test]
fn codex_gui_output_private_conditional_verbs_mask_on_their_flag_only() {
    for (sub, flag) in MNEMONIC_CONDITIONAL {
        let mut with = argv_of("mnemonic", sub);
        with.push((*flag).to_string());
        assert!(classify(&with).mask_stdout, "{sub} {flag}");
        assert!(!classify(&argv_of("mnemonic", sub)).mask_stdout, "{sub} bare");
    }
}

#[test]
fn codex_gui_output_private_convert_masks_secret_targets_only() {
    let a = |s: &str| s.split_whitespace().map(String::from).collect::<Vec<_>>();
    for to in ["phrase", "entropy", "xprv", "wif", "ms1", "bip38", "electrum-phrase", "minikey"] {
        let v = a(&format!("mnemonic convert --from phrase --to {to}"));
        assert!(classify(&v).mask_stdout, "--to {to}");
        let v = a(&format!("mnemonic convert --from phrase --to={to}"));
        assert!(classify(&v).mask_stdout, "--to={to}");
    }
    // repeating --to: any secret target masks the whole stdout
    assert!(classify(&a("mnemonic convert --from phrase --to xpub --to wif")).mask_stdout);
    for to in ["xpub", "fingerprint", "path", "address"] {
        let v = a(&format!("mnemonic convert --from phrase --to {to}"));
        assert!(!classify(&v).mask_stdout, "--to {to} is public");
    }
    // a secret FROM node with a public target is not masked
    assert!(!classify(&a("mnemonic convert --from phrase --to xpub --scheme bip84")).mask_stdout);
}

#[test]
fn codex_gui_output_private_old_tab_result_is_masked_until_reveal() {
    let mut h = pane(CliTab::Ms, "decode", result(&["ms", "decode"], "NEEDLE-ENTROPY-0123", ""));
    h.run();
    assert!(h.query_by_label_contains("NEEDLE-ENTROPY-0123").is_none(), "plaintext on frame 1");
    assert!(h.query_by_label_contains("•••").is_some(), "mask missing");
    h.get_by_label("reveal").click();
    h.run();
    assert!(h.query_by_label_contains("NEEDLE-ENTROPY-0123").is_some(), "reveal shows it");
}

#[test]
fn codex_gui_output_private_public_verbs_keep_showing_and_have_no_reveal() {
    // Astra's blanket hide is dropped: a public verb's output shows at once.
    let mut h = pane(CliTab::Ms, "verify", result(&["ms", "verify"], "OK: valid", ""));
    h.run();
    assert!(h.query_by_label_contains("OK: valid").is_some());
    assert!(h.query_by_label("reveal").is_none());
}

#[test]
fn codex_gui_output_private_clear_result_drops_the_capture_and_resets_reveal() {
    let mut h = pane(CliTab::Ms, "decode", result(&["ms", "decode"], "NEEDLE-ENTROPY-0123", "NEEDLE-ERR"));
    h.run();
    h.get_by_label("reveal").click();
    h.run();
    assert!(h.state().output_revealed());
    h.get_by_label("Clear result").click();
    h.run();
    assert!(h.state().last_run.is_none(), "capture still held");
    assert!(!h.state().output_revealed(), "reveal not reset");
    assert!(!h.state().copy_warn_pending());
    assert!(h.query_by_label_contains("NEEDLE-ENTROPY-0123").is_none());
    assert!(h.query_by_label("Clear result").is_none(), "button shows with no result");
}

#[test]
fn codex_gui_output_private_replacement_and_exit_reset_reveal() {
    use eframe::App;
    let mut h = pane(CliTab::Ms, "decode", result(&["ms", "decode"], "FIRST-NEEDLE", ""));
    h.run();
    h.get_by_label("reveal").click();
    h.run();
    assert!(h.state().output_revealed());
    h.state_mut().set_last_run(result(&["ms", "decode"], "SECOND-NEEDLE", ""));
    h.run();
    assert!(!h.state().output_revealed(), "a replacement opened already revealed");
    assert!(h.query_by_label_contains("SECOND-NEEDLE").is_none());
    h.get_by_label("reveal").click();
    h.run();
    assert!(h.state().output_revealed());
    h.state_mut().on_exit();
    assert!(h.state().last_run.is_none());
    assert!(!h.state().output_revealed(), "exit left reveal ticked");
}

#[test]
fn codex_gui_output_private_one_time_passphrase_stderr_is_unchanged() {
    // me seal: the generated passphrase stays forced-visible (masked) once.
    let mut h = pane(CliTab::Me, "seal", result(&["me", "seal", "--out", "f.uf2"], "", "PASS-NEEDLE"));
    h.run();
    assert!(h.query_by_label_contains(mnemonic_gui::output_secrecy::WRITE_IT_DOWN_NOTE).is_some());
    assert!(h.query_by_label_contains("PASS-NEEDLE").is_none());
}

#[test]
fn codex_gui_output_private_ms_hashlock_masks_stdout_and_stderr() {
    // gui92-s1 F3: the preimage card is on stderr in text mode and the preimage
    // is in the JSON on stdout under --json: both streams are masked.
    let o = classify(&argv_of("ms", "hashlock"));
    assert!(o.mask_stdout && o.mask_stderr, "{o:?}");
    let mut h = pane(
        CliTab::Ms,
        "hashlock",
        result(&["ms", "hashlock"], "STDOUT-NEEDLE-HL", "THIS CARD CARRIES THE PREIMAGE STDERR-NEEDLE-HL"),
    );
    h.run();
    assert!(h.query_by_label_contains("STDOUT-NEEDLE-HL").is_none(), "stdout in clear on frame 1");
    assert!(h.query_by_label_contains("STDERR-NEEDLE-HL").is_none(), "stderr in clear on frame 1");
    h.get_by_label("reveal").click();
    h.run();
    assert!(h.query_by_label_contains("STDOUT-NEEDLE-HL").is_some(), "reveal shows stdout");
    assert!(h.query_by_label_contains("STDERR-NEEDLE-HL").is_some(), "reveal shows stderr");
}

#[test]
fn codex_gui_output_private_clear_result_drops_pending_copy_buffer() {
    // gui92-s2 I1: a Copy click stages the bearer text in `copy_warn`; Clear
    // result must drop it, or the warning bar comes back with the next result
    // and "Copy anyway" writes the OLD secret.
    let mut h = pane(CliTab::Ms, "decode", result(&["ms", "decode"], "NEEDLE-ENTROPY-0123", ""));
    h.run();
    h.get_by_label("Copy stdout").click();
    h.run();
    assert!(h.state().copy_warn_pending(), "precondition: the Copy click staged a buffer");
    h.get_by_label("Clear result").click();
    h.run();
    assert!(!h.state().copy_warn_pending(), "Clear result left the staged copy buffer");
}

#[test]
fn codex_gui_output_private_replacement_drops_pending_copy_buffer() {
    // gui92-s2 I1, the set_last_run half: a new result drops the staged buffer.
    let mut h = pane(CliTab::Ms, "decode", result(&["ms", "decode"], "NEEDLE-ENTROPY-0123", ""));
    h.run();
    h.get_by_label("Copy stdout").click();
    h.run();
    assert!(h.state().copy_warn_pending(), "precondition: the Copy click staged a buffer");
    h.state_mut().set_last_run(result(&["ms", "decode"], "SECOND-NEEDLE", ""));
    h.run();
    assert!(!h.state().copy_warn_pending(), "a replacement kept the staged copy buffer");
}

#[test]
fn shutdown_drops_a_staged_copy_before_the_app_is_destroyed() {
    let mut h = pane(CliTab::Ms, "decode", result(&["ms", "decode"], "STAGED-COPY", ""));
    h.run();
    h.get_by_label("Copy stdout").click();
    h.run();
    assert!(h.state().copy_warn_pending());
    eframe::App::on_exit(h.state_mut());
    assert!(!h.state().copy_warn_pending());
}

#[test]
fn incompatible_draft_disables_session_writes_and_warns_without_echo() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    std::fs::write(&path, "{broken PRIVATE-DRAFT").unwrap();
    let loaded = mnemonic_gui::persistence::load(&path);
    let app = MnemonicGuiApp::new_headless(found(), loaded, Some(path.clone()));
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    let want = format!(
        "Draft saving is off: this version of mnemonic-gui cannot read {}, and it never overwrites that file. Earlier versions saved some secret values in drafts, so it may hold a seed: keep the file private. To save drafts again, delete it or move it out of that folder, then restart mnemonic-gui.",
        path.display()
    );
    assert!(h.query_by_label(&want).is_some());
    assert!(h.query_by_label_contains("PRIVATE-DRAFT").is_none());
    eframe::App::on_exit(h.state_mut());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{broken PRIVATE-DRAFT");
    assert!(!path.with_extension("json.bak").exists());
}

#[test]
fn existing_backup_warns_but_does_not_block_a_fresh_draft() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    let bak = path.with_extension("json.bak");
    std::fs::write(&bak, "OLD-BACKUP").unwrap();
    let app = MnemonicGuiApp::new_headless(found(), None, Some(path.clone()));
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    let want = format!(
        "{} was left by an earlier version of mnemonic-gui. Earlier versions saved some secret values in drafts, so it may hold a seed: keep it private, and delete it once you no longer need it. This line goes away when the file is gone.",
        bak.display()
    );
    assert!(h.query_by_label(&want).is_some());
    assert!(h.query_by_label_contains("OLD-BACKUP").is_none());
    eframe::App::on_exit(h.state_mut());
    assert!(mnemonic_gui::persistence::load(&path).is_some());
    assert_eq!(std::fs::read_to_string(&bak).unwrap(), "OLD-BACKUP");
}

fn boot_draft(loaded: Option<PersistedState>, path: PathBuf) -> Harness<'static, MnemonicGuiApp> {
    let app = MnemonicGuiApp::new_headless(found(), loaded, Some(path));
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h
}

#[test]
fn compatible_draft_keeps_saving_and_shows_no_warning() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    mnemonic_gui::persistence::save(&PersistedState::default(), &path).unwrap();
    let loaded = mnemonic_gui::persistence::load(&path);
    assert!(loaded.is_some());
    let mut h = boot_draft(loaded, path.clone());
    assert!(h.query_by_label_contains("Draft saving is off").is_none());
    std::fs::remove_file(&path).unwrap();
    eframe::App::on_exit(h.state_mut());
    assert!(path.exists(), "a compatible draft keeps saving at shutdown");
}

#[test]
fn incompatible_draft_and_old_backup_show_both_lines() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    std::fs::write(&path, "{broken").unwrap();
    std::fs::write(path.with_extension("json.bak"), "OLD").unwrap();
    let h = boot_draft(mnemonic_gui::persistence::load(&path), path.clone());
    assert!(h.query_by_label_contains("Draft saving is off").is_some());
    assert!(h.query_by_label_contains("was left by an earlier version").is_some());
}

#[test]
fn unreachable_draft_location_pauses_saving() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("file.txt");
    std::fs::write(&file, "x").unwrap();
    let path = file.join("state.json");
    let h = boot_draft(mnemonic_gui::persistence::load(&path), path);
    assert!(h.query_by_label_contains("Draft saving is off").is_some());
}
