//! Journey 2026-12-23 c1: a bare seed in a field that takes `kind=value`
//! (`restore --from` and every field like it) is a secret, wherever it would
//! otherwise have gone: the preview, the argv echo, a copied command, the
//! child's command line, state.json and the confirm window.

use std::path::PathBuf;

use egui_kittest::kittest::{By, Queryable};
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::channels::{copy::copy_commands, plan};
use mnemonic_gui::form::invocation::{
    assemble_argv_with_secret_mask, render_copy_command_masked, ShellFlavor,
};
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::{self, PersistedState};
use mnemonic_gui::schema::{self, FlagKind, FlagValue, FormState, Schema, SubcommandSchema};

const PHRASE: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const XPRV: &str = "xprv9s21ZrQH143K3GJpoapnV8SFfukcVBSfeCficPSGfubmSFDxo1kuHnLisriDvSnRRuL2Qrg5ggqHKNVpxR86QEC8w35uxmGoggxtQTPvfUu";
const WIF: &str = "KwDiBf89QgGbjEhKnhXJuH7LrciVrZi3qYjgd9M7rFU73sVHnoWn";
const XPUB: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";

const ASK_SEED: &str =
    "Write the kind in lower case with no space before it: phrase= for seed words, ms1= for a seed card.";
const ASK_ADDRESSES: &str =
    "Write what this is in front of the value: phrase= for seed words, xpub= for an account key.";
const ASK_DESCRIPTOR: &str =
    "Write what this is in front of the value: md1= for a descriptor card, literal= for a descriptor.";
const ASK_MD1: &str = "Write what this is in front of the value: md1= for a descriptor card.";

/// Every Text field whose value is `kind=value`: (schema subcommand, flag, the
/// sentence that asks for the kind).
const FIELDS: &[(&str, &str, &str)] = &[
    ("restore", "--from", ASK_SEED),
    ("verify-bundle", "--from", ASK_SEED),
    ("verify-nonce", "--from", ASK_SEED),
    ("addresses", "--from", ASK_ADDRESSES),
    ("xpub-search-account-of-descriptor", "--descriptor-from", ASK_DESCRIPTOR),
    ("xpub-search-address-of-seed", "--descriptor-from", ASK_MD1),
];

const NOTICE: &str = "An earlier version may have saved a seed in this program's settings file. It has been removed from the file. Old copies may still be on the disk or in backups.";

fn none(_: &str) -> Option<String> {
    None
}

fn toolkit() -> &'static Schema {
    &schema::mnemonic::SCHEMA
}

fn sub(schema: &'static Schema, name: &str) -> &'static SubcommandSchema {
    schema.subcommands.iter().find(|s| s.name == name).unwrap()
}

fn text(flag: &str, v: &str) -> FormState {
    FormState::from_pairs(vec![(flag, FlagValue::Text(v.to_string()))])
}

/// Bare or mislabelled secrets, and a value nobody can name.
fn unnamed() -> Vec<String> {
    vec![
        PHRASE.to_string(),
        PHRASE.replace("about", "abuot"),
        "abandon abandon abandon".to_string(),
        "legal".to_string(),
        MS1.to_string(),
        MS1.to_ascii_uppercase(),
        format!("  {MS1}"),
        XPRV.to_string(),
        WIF.to_string(),
        "00000000000000000000000000000000".to_string(),
        "000000000000000000000000000000000000000000000003".to_string(),
        format!("Phrase={PHRASE}"),
        format!(" phrase={PHRASE}"),
        format!("phrase ={PHRASE}"),
        format!("MS1={MS1}"),
        format!("seed={PHRASE}"),
    ]
}

fn saved_json(key: &str, form: FormState) -> String {
    let mut st = PersistedState::default();
    st.form_state_per_subcommand.insert(key.to_string(), form);
    serde_json::to_string(&persistence::redact_persisted_state(&st)).unwrap()
}

/// No whitespace-separated word of `v`'s value may appear in `out`.
fn assert_absent(out: &str, v: &str, what: &str) {
    let core = v.rsplit('=').next().unwrap_or(v).trim();
    assert!(!out.contains(core), "{what} holds the typed value: {out}");
}

#[test]
fn c1_census_of_kind_value_text_fields() {
    let mut found = Vec::new();
    for s in toolkit().subcommands {
        for f in s.flags {
            let takes_kind = matches!(f.name, "--from" | "--descriptor-from");
            // word-card --from takes a bare mk1/md1 card, no kind in front.
            if takes_kind && matches!(f.kind, FlagKind::Text) && s.name != "word-card" {
                found.push((s.name, f.name));
            }
        }
    }
    found.sort_unstable();
    let mut want: Vec<_> = FIELDS.iter().map(|(s, f, _)| (*s, *f)).collect();
    want.sort_unstable();
    assert_eq!(found, want);
}

#[test]
fn c1_unnamed_value_never_leaves_the_form() {
    for (name, flag, ask) in FIELDS {
        let s = sub(toolkit(), name);
        for v in unnamed() {
            let st = text(flag, &v);
            let at = format!("{name} {flag} {v:?}");
            for os in ["linux", "macos", "windows"] {
                let r = plan(toolkit(), s, &st, &none, os).expect_err(&at);
                assert_eq!(r.why, *ask, "{at}");
            }
            let (a, b) = copy_commands(toolkit(), s, &st, &none);
            assert!(a.text().is_none() && b.text().is_none(), "{at}: Copy is on");
            let (argv, mask) = assemble_argv_with_secret_mask(toolkit(), s, &st);
            let shown = render_copy_command_masked(&argv, &mask, ShellFlavor::Posix);
            assert_absent(&shown, &v, &at);
            assert_absent(&saved_json(&format!("mnemonic:{name}"), st), &v, &at);
        }
    }
}

#[test]
fn c1_a_public_kind_over_a_secret_is_a_secret() {
    for (name, flag, kinds) in [
        ("addresses", "--from", &["xpub"][..]),
        ("xpub-search-account-of-descriptor", "--descriptor-from", &["md1", "literal", "bip388", "MD1"][..]),
        ("xpub-search-address-of-seed", "--descriptor-from", &["md1"][..]),
    ] {
        let s = sub(toolkit(), name);
        for kind in kinds {
            for secret in [PHRASE, "abandon abandon abandon", MS1, XPRV, WIF] {
                let v = format!("{kind}={secret}");
                let st = text(flag, &v);
                assert!(plan(toolkit(), s, &st, &none, "linux").is_err(), "{name} {v}");
                let (a, b) = copy_commands(toolkit(), s, &st, &none);
                assert!(a.text().is_none() && b.text().is_none(), "{name} {v}: Copy is on");
                let (argv, mask) = assemble_argv_with_secret_mask(toolkit(), s, &st);
                let shown = render_copy_command_masked(&argv, &mask, ShellFlavor::Posix);
                assert_absent(&shown, &v, name);
                assert_absent(&saved_json(&format!("mnemonic:{name}"), st), &v, name);
            }
        }
    }
}

#[test]
fn c1_a_named_secret_keeps_its_private_route() {
    for name in ["restore", "verify-nonce"] {
        let s = sub(toolkit(), name);
        for (kind, v) in [("phrase", PHRASE), ("ms1", MS1)] {
            let st = text("--from", &format!("{kind}={v}"));
            let p = plan(toolkit(), s, &st, &none, "linux").unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(p.has_secrets(), "{name} {kind}");
            assert!(!p.argv.iter().any(|t| t.contains(v)), "{name} {kind}");
            assert_absent(&saved_json(&format!("mnemonic:{name}"), st), v, name);
        }
    }
}

#[test]
fn c1_a_named_public_value_stays_public() {
    for (name, flag, v) in [
        ("addresses", "--from", format!("xpub={XPUB}")),
        ("xpub-search-address-of-seed", "--descriptor-from", "md1=md1qqqsyqcyq5rqwzqf".to_string()),
        ("xpub-search-account-of-descriptor", "--descriptor-from", format!("literal=wpkh([00000000/84'/0'/0']{XPUB}/<0;1>/*)")),
    ] {
        let s = sub(toolkit(), name);
        let st = text(flag, &v);
        let p = plan(toolkit(), s, &st, &none, "linux").unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(p.argv.contains(&v), "{name}");
        assert!(p.mask.iter().all(|m| !m), "{name}");
        let core = v.split_once('=').unwrap().1;
        assert!(saved_json(&format!("mnemonic:{name}"), st).contains(core), "{name}");
    }
}

/// The open line gui-phrase-in-public-text-field: a seed typed into ANY public
/// text field of any tab does not run, is not copied and is not saved.
#[test]
fn c1_a_seed_in_any_public_text_field_never_leaves_the_form() {
    let mut fields = 0;
    let mut bad = Vec::new();
    for sch in [
        &schema::mnemonic::SCHEMA,
        &schema::md::SCHEMA,
        &schema::ms::SCHEMA,
        &schema::mk::SCHEMA,
        &schema::mr::SCHEMA,
        &schema::mt::SCHEMA,
        &schema::me::SCHEMA,
    ] {
        for s in sch.subcommands {
            let key = format!("{}:{}", sch.cli_name, s.name);
            let mut check = |what: String, st: FormState, v: &str| {
                fields += 1;
                if plan(sch, s, &st, &none, "linux").is_ok() {
                    bad.push(format!("{key} {what}: runs"));
                }
                let (a, b) = copy_commands(sch, s, &st, &none);
                if a.text().is_some() || b.text().is_some() {
                    bad.push(format!("{key} {what}: copies"));
                }
                if saved_json(&key, st).contains(v) {
                    bad.push(format!("{key} {what}: saved"));
                }
            };
            // The last one is a card as `ms encode` groups it.
            for v in [PHRASE, MS1, XPRV, "ms10e ntrsq qqqqq qqqqq qqqqq qqqqq qqqqq qcj9s xraq3 4v7f"] {
                for f in s.flags {
                    if mnemonic_gui::secrets::flag_is_secret(f) || f.name == "--slot" {
                        continue;
                    }
                    match f.kind {
                        FlagKind::Text => check(f.name.into(), text(f.name, v), v),
                        FlagKind::Path { .. } => check(
                            f.name.into(),
                            FormState::from_pairs(vec![(f.name, FlagValue::Path(v.into()))]),
                            v,
                        ),
                        _ => {}
                    }
                }
                if s.positional_args.iter().any(|p| !p.secret) {
                    check("positional".into(), FormState::default().with_positionals([v.to_string()]), v);
                }
            }
        }
    }
    assert!(fields > 300, "walked {fields}");
    assert!(bad.is_empty(), "{} of {fields}:\n{}", bad.len(), bad.join("\n"));
}

/// Paths and labels that only look a little like a card keep working.
#[test]
fn c1_ordinary_paths_and_labels_are_not_secrets() {
    let s = sub(toolkit(), "restore");
    for p in ["/home/u/ms1-card.txt", "ms1.txt", "xprv-notes/out.json", "cards/ms1backup"] {
        let st = FormState::from_pairs(vec![("--out", FlagValue::Path(p.into()))]);
        assert!(plan(toolkit(), s, &st, &none, "linux").is_ok(), "{p}");
        assert!(saved_json("mnemonic:restore", st).contains(p), "{p}");
    }
}

// ── the window ────────────────────────────────────────────────────────────

fn found() -> AppState {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/pinned/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: f("/pinned/mr"),
        mt_detect: f("/pinned/mt"),
        me_detect: f("/pinned/me"),
        active_tab: CliTab::Mnemonic,
    }
}

fn window(app: MnemonicGuiApp) -> Harness<'static, MnemonicGuiApp> {
    Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app)
}

fn restore_window(v: &str) -> Harness<'static, MnemonicGuiApp> {
    let mut app = MnemonicGuiApp::new_headless(found(), None, None);
    app.active_subcommand.insert(CliTab::Mnemonic, "restore".into());
    app.form_state.insert("mnemonic:restore".into(), text("--from", v));
    window(app)
}

#[test]
fn c1_window_asks_for_the_kind_and_shows_what_is_typed() {
    for v in [PHRASE, MS1] {
        let mut h = restore_window(v);
        h.run();
        assert!(h.get_by_label("Run").is_disabled());
        assert!(h.get_by_label("Copy command (POSIX)").is_disabled());
        assert!(h.get_by_label("Copy command (Windows)").is_disabled());
        assert!(h.query_by_label(ASK_SEED).is_some(), "the sentence, alone");
        // Brian 12-09: what is typed stays visible, in its own field only.
        let field = h
            .query_all_by_role(egui::accesskit::Role::TextInput)
            .filter(|n| n.value().as_deref() == Some(v))
            .count();
        assert_eq!(field, 1, "the field shows it");
        let labels = h.query_all(By::new()).filter_map(|n| n.label()).filter(|t| t.contains(v)).count();
        assert_eq!(labels, 0, "nothing else on screen shows it");
    }
}

// ── what an earlier version saved ─────────────────────────────────────────

/// A state.json as v0.72.0 wrote it: the bare value in `form`'s `flag`.
fn old_file(dir: &std::path::Path, form: &str, flag: &str, v: &str) -> PathBuf {
    let mut st = PersistedState { schema_version: persistence::SCHEMA_VERSION, ..Default::default() };
    let mut f = text(flag, v);
    f.values.push(("--json".into(), FlagValue::Boolean(true)));
    st.form_state_per_subcommand.insert(form.into(), f);
    let path = dir.join("state.json");
    std::fs::write(&path, serde_json::to_vec(&st).unwrap()).unwrap();
    path
}

#[test]
fn c1_a_saved_seed_is_taken_out_of_the_file_and_said() {
    for (name, flag, _) in FIELDS {
        for v in [PHRASE.to_string(), MS1.to_string(), format!("ms1={MS1}"), format!("Phrase={PHRASE}")] {
            let dir = tempfile::tempdir().unwrap();
            let key = format!("mnemonic:{name}");
            let path = old_file(dir.path(), &key, flag, &v);
            let loaded = persistence::load(&path).expect("loads");
            let form = &loaded.form_state_per_subcommand[&key];
            // A repeating field keeps its row, empty (promise hunt F2).
            let seed = |f: &FlagValue| match f {
                FlagValue::Text(s) | FlagValue::Path(s) => !s.is_empty(),
                FlagValue::NodeValueComposite { value, .. } => !value.is_empty(),
                _ => true,
            };
            assert!(!form.values.iter().any(|(k, f)| k == flag && seed(f)), "{key}: in the form");
            assert!(form.values.iter().any(|(k, _)| k == "--json"), "{key}: the rest stays");
            // At once, not at the next autosave.
            assert_absent(&std::fs::read_to_string(&path).unwrap(), &v, &key);
            let mut h = window(MnemonicGuiApp::new_headless(found(), Some(loaded), Some(path)));
            h.run();
            assert!(h.query_by_label(NOTICE).is_some(), "{key} {v}: no notice");
            h.get_by_label("Close this message").click();
            h.run();
            assert!(h.query_by_label(NOTICE).is_none(), "closed");
        }
    }
}

#[test]
fn c1_a_clean_file_says_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = old_file(dir.path(), "mnemonic:addresses", "--from", &format!("xpub={XPUB}"));
    let loaded = persistence::load(&path).expect("loads");
    let mut h = window(MnemonicGuiApp::new_headless(found(), Some(loaded), Some(path)));
    h.run();
    assert!(h.query_by_label(NOTICE).is_none());
}

/// The program never reads a state.json.bak; it names one and leaves it alone.
#[test]
fn c1_a_backup_file_is_named_and_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = old_file(dir.path(), "mnemonic:restore", "--from", PHRASE);
    let bak = dir.path().join("state.json.bak");
    std::fs::copy(&path, &bak).unwrap();
    let before = std::fs::read(&bak).unwrap();
    let loaded = persistence::load(&path);
    let mut h = window(MnemonicGuiApp::new_headless(found(), loaded, Some(path)));
    h.run();
    let line = h
        .query_all(By::new())
        .filter_map(|n| n.value().or_else(|| n.label()))
        .find(|t| t.contains(&bak.display().to_string()))
        .expect("the backup is named");
    // v0.72.0 still saved a bare seed, so the line may not say "before 0.68.0".
    assert!(!line.contains("0.68.0"), "{line}");
    assert!(line.contains("may hold a seed"), "{line}");
    assert_eq!(std::fs::read(&bak).unwrap(), before, "untouched");
    std::fs::remove_file(&bak).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1050));
    h.run();
    assert!(!h.query_all(By::new()).filter_map(|n| n.value().or_else(|| n.label())).any(|t| t.contains(&bak.display().to_string())));
}
