//! FIX seed-visible (design/FIX_seed_visible.md), Brian 2026-12-09: "A user
//! must be able to see a seed they type anywhere and everywhere. Otherwise
//! they will make a mistake." Every field where a holder types a seed (BIP-39
//! words, ms1 or a share, entropy hex, a hashlock phrase or preimage, a pasted
//! xprv) shows the typed text on load: its AccessKit role is a plain text
//! input (never `PasswordInput`) and its value is the typed text. Passphrase
//! fields stay masked (pins SV-P1..SV-P3). SV-13..SV-16: coordinator rulings
//! S1 (WIF, minikey, BIP-38, `--secret` shown), S2 (mt stdin shown), S3 (no eye
//! on seed fields).
//!
//! Test vectors are public: the BIP-39 all-`abandon` vector, the BIP-93
//! ms1 entropy vector, the BIP-32 test-vector-1 master xprv, passphrase
//! "TREZOR" (the BIP-39 vectors' passphrase).

use eframe::egui;
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::card_intake::INTAKE_KEY;
use mnemonic_gui::form::conditional::STDIN_FIELD_KEY;
use mnemonic_gui::form::secret_widget::{SecretLineEdit, REVEAL_EYE_GLYPH};
use mnemonic_gui::form::slot_editor::{self, SlotRow, SlotState, SlotSubkey};
use mnemonic_gui::form::tree_model::{TreeNode, TreeState};
use mnemonic_gui::form::{card_intake_widget, stdin_field, tree_form, widget};
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::schema::{self, FlagKind, FlagSchema, FlagValue, FormState, Schema, SubcommandSchema};

const PHRASE: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const HEX: &str = "00000000000000000000000000000000";
const XPRV: &str = "xprv9s21ZrQH143K3QTDL4LXw2F7HEK3wJUD2nW2nRk4stbPy6cq3jPPqjiChkVvvNKmPGJxWUtg6LNnd5vjUBGRTb5rYs2PwEAaRS9CBYg5ZEDc";
const PASSPHRASE: &str = "TREZOR";
// SeedQR digits and the Electrum phrase are the toolkit's own test vectors:
// `DIGITS_12` / `PHRASE_12` in crates/mnemonic-toolkit/tests/cli_seedqr.rs and
// `STANDARD_PHRASE` in crates/mnemonic-toolkit/tests/cli_convert_electrum.rs.
const SEEDQR_DIGITS: &str = "000000000000000000000000000000000000000000000003";
const ELECTRUM_PHRASE: &str =
    "cram swing cover prefer miss modify ritual silly deliver chunk behind inform able";
// S1 vectors (public): testnet WIF of private key 1 (compressed), the Casascius
// published minikey test vector, the BIP-38 spec's no-EC-multiply vector.
const WIF: &str = "cMahea7zqjxrtgAbB7LSGbcQUr1uX1ojuat9jZodMN87JcbXMTcA";
const MINIKEY: &str = "S6c56bnXQiBjk9mqSYE7ykVQ7NzrRy";
const BIP38: &str = "6PRVWUbkzzsbcVac2qwfssoUJAN1Xhrg6bNk8J7Nzm5H7kxEbn2Nh2ZoGg";
// S2: any bearer text typed into the mt stdin field (a transaction hex prefix).
const MT_TEXT: &str = "0200000001abcdef";

fn sub(s: &'static Schema, name: &str) -> &'static SubcommandSchema {
    s.subcommands
        .iter()
        .find(|x| x.name == name)
        .unwrap_or_else(|| panic!("subcommand {name}"))
}

fn flag(s: &'static Schema, sub_name: &str, flag_name: &str) -> &'static FlagSchema {
    sub(s, sub_name)
        .flags
        .iter()
        .find(|f| f.name == flag_name)
        .unwrap_or_else(|| panic!("{sub_name} {flag_name}"))
}

/// (masked field count, the values of every plain text input).
fn census<S>(h: &Harness<'static, S>) -> (usize, Vec<String>) {
    let masked = h.query_all_by_role(Role::PasswordInput).count();
    let mut shown: Vec<String> = h
        .query_all_by_role(Role::TextInput)
        .chain(h.query_all_by_role(Role::MultilineTextInput))
        .map(|n| n.value().unwrap_or_default())
        .collect();
    shown.sort();
    (masked, shown)
}

/// The row's verdict, printed so the RED output names what it saw.
fn assert_shown<S>(h: &Harness<'static, S>, what: &str, typed: &str) {
    let (masked, shown) = census(h);
    println!("{what}: masked={masked} shown={shown:?}");
    assert_eq!(masked, 0, "{what}: a seed field is masked on load");
    assert!(
        shown.iter().any(|v| v == typed),
        "{what}: the typed text is not shown"
    );
}

fn assert_masked<S>(h: &Harness<'static, S>, what: &str, typed: &str) {
    let (masked, shown) = census(h);
    println!("{what}: masked={masked} shown={shown:?}");
    assert_eq!(masked, 1, "{what}: a passphrase field must stay masked");
    assert!(
        !shown.iter().any(|v| v == typed),
        "{what}: the passphrase is shown"
    );
}

fn secret_flag_harness(
    tab: CliTab,
    s: &'static Schema,
    sub_name: &'static str,
    flag_name: &'static str,
    rows: &[&str],
) -> Harness<'static, FormState> {
    let f = flag(s, sub_name, flag_name);
    assert!(matches!(f.kind, FlagKind::Text), "{sub_name} {flag_name} is Text");
    let mut st = FormState::default();
    st.secret_widgets.insert(
        flag_name.to_string(),
        rows.iter().map(|r| SecretLineEdit::from_text(r)).collect(),
    );
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1200.0, 600.0))
        .build_ui_state(
            move |ui, st: &mut FormState| {
                widget::render_with_dispatch(ui, tab, sub_name, f, st, &[]);
            },
            st,
        );
    h.run();
    h
}

#[test]
fn sv_1_secret_flag_phrase_shows_typed_text() {
    let h = secret_flag_harness(CliTab::Ms, &schema::ms::SCHEMA, "encode", "--phrase", &[PHRASE]);
    assert_shown(&h, "ms encode --phrase", PHRASE);
}

#[test]
fn sv_2_repeating_ms1_rows_show_typed_text() {
    let h = secret_flag_harness(
        CliTab::Mnemonic,
        &schema::mnemonic::SCHEMA,
        "verify-bundle",
        "--ms1",
        &[MS1, MS1],
    );
    assert_shown(&h, "mnemonic verify-bundle --ms1 (2 rows)", MS1);
}

#[test]
fn sv_3_secret_positional_shows_typed_text() {
    let s = sub(&schema::ms::SCHEMA, "decode");
    let pos = s.positional_args.iter().find(|p| p.secret).expect("ms decode secret positional");
    let mut st = FormState::default();
    st.secret_widgets
        .insert(format!("positional:{}", pos.name), vec![SecretLineEdit::from_text(MS1)]);
    let mut h = Harness::new_ui_state(
        move |ui, st: &mut FormState| {
            widget::render_secret_positional(ui, "ms", "decode", pos, pos.name, st);
        },
        st,
    );
    h.run();
    assert_shown(&h, "ms decode positional ms1", MS1);
}

#[test]
fn sv_4_me_stdin_field_shows_typed_text() {
    let s = sub(&schema::me::SCHEMA, "seal");
    let mut st = FormState::default();
    st.secret_widgets
        .insert(STDIN_FIELD_KEY.to_string(), vec![SecretLineEdit::from_text(MS1)]);
    let mut h = Harness::new_ui_state(
        move |ui, st: &mut FormState| stdin_field::render(ui, "me", s, st),
        st,
    );
    h.run();
    assert_shown(&h, "me seal stdin field", MS1);
}

#[test]
fn sv_5_card_intake_row_shows_typed_text() {
    let s = sub(&schema::mnemonic::SCHEMA, "inspect");
    let mut st = FormState::default();
    st.secret_widgets
        .insert(INTAKE_KEY.to_string(), vec![SecretLineEdit::from_text(MS1)]);
    let mut h = Harness::new_ui_state(
        move |ui, st: &mut FormState| card_intake_widget::render(ui, "mnemonic", s, st),
        st,
    );
    h.run();
    assert_shown(&h, "mnemonic inspect card intake row", MS1);
}

#[test]
fn sv_6_slot_seed_values_show_typed_text() {
    for (subkey, typed) in [
        (SlotSubkey::Phrase, PHRASE),
        (SlotSubkey::Ms1, MS1),
        (SlotSubkey::Entropy, HEX),
        (SlotSubkey::Xprv, XPRV),
        (SlotSubkey::Seedqr, SEEDQR_DIGITS),
    ] {
        let state = SlotState {
            rows: vec![SlotRow { index: 0, subkey, value: typed.to_string() }],
        };
        let mut h =
            Harness::new_ui_state(|ui, s: &mut SlotState| slot_editor::render(ui, s, None), state);
        h.run();
        assert_shown(&h, &format!("slot @0.{}", subkey.as_str()), typed);
    }
}

#[test]
fn sv_7_composite_seed_nodes_show_typed_text() {
    let f = flag(&schema::mnemonic::SCHEMA, "convert", "--from");
    for (node, typed) in [
        ("phrase", PHRASE),
        ("ms1", MS1),
        ("entropy", HEX),
        ("xprv", XPRV),
        ("seedqr", SEEDQR_DIGITS),
        ("electrum-phrase", ELECTRUM_PHRASE),
    ] {
        let initial = FlagValue::NodeValueComposite { node: node.into(), value: typed.into() };
        let mut h = Harness::new_ui_state(
            move |ui, value: &mut FlagValue| {
                let state = FormState::default();
                widget::render(ui, CliTab::Mnemonic, "convert", f, value, &state, &[]);
            },
            initial,
        );
        h.run();
        assert_shown(&h, &format!("convert --from {node}="), typed);
    }
}

#[test]
fn sv_8_text_flag_seed_content_shows_typed_text() {
    for (s, tab, sub_name, flag_name, typed) in [
        (&schema::mnemonic::SCHEMA, CliTab::Mnemonic, "restore", "--from", format!("ms1={MS1}")),
        (&schema::md::SCHEMA, CliTab::Md, "descriptor", "--key", format!("@0={XPRV}")),
    ] {
        let f = flag(s, sub_name, flag_name);
        assert!(matches!(f.kind, FlagKind::Text), "{sub_name} {flag_name} is Text");
        let initial = FlagValue::Text(typed.clone());
        let mut h = Harness::new_ui_state(
            move |ui, value: &mut FlagValue| {
                let state = FormState::default();
                widget::render(ui, tab, sub_name, f, value, &state, &[]);
            },
            initial,
        );
        h.run();
        assert_shown(&h, &format!("{sub_name} {flag_name}"), &typed);
    }
}

fn found() -> AppState {
    let f = |p: &str| Detected::Found(std::path::PathBuf::from(p));
    AppState {
        mnemonic_detect: f("/nonexistent-op/mnemonic"),
        md_detect: f("/nonexistent-op/md"),
        ms_detect: f("/nonexistent-op/ms"),
        mk_detect: f("/nonexistent-op/mk"),
        mr_detect: f("/nonexistent-op/mr"),
        mt_detect: f("/nonexistent-op/mt"),
        me_detect: f("/nonexistent-op/me"),
        active_tab: CliTab::Md,
    }
}

fn md_decompose_census(typed: &str) -> (usize, Vec<String>) {
    let mut app = MnemonicGuiApp::new_headless(found(), None, None);
    app.app_state.active_tab = CliTab::Md;
    app.active_subcommand.insert(CliTab::Md, "decompose".to_string());
    app.form_state.insert(
        "md:decompose".to_string(),
        FormState::default().with_positionals([typed.to_string()]),
    );
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    census(&h)
}

#[test]
fn sv_9_md_positional_pasted_xprv_shows_typed_text() {
    let typed = format!("wpkh({XPRV}/<0;1>/*)");
    let (masked, shown) = md_decompose_census(&typed);
    println!("md decompose positional: masked={masked} shown_has_typed={}", shown.contains(&typed));
    assert_eq!(masked, 0, "md decompose positional: a pasted xprv is masked");
    assert!(shown.contains(&typed), "md decompose positional: the typed text is not shown");
}

#[test]
fn sv_10_tree_key_pasted_xprv_shows_typed_text() {
    let st = FormState {
        tree: Some(TreeState {
            enabled: true,
            root: TreeNode { kind: "pk".into(), key: XPRV.into(), ..TreeNode::default() },
            ..TreeState::default()
        }),
        ..FormState::default()
    };
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1200.0, 800.0))
        .build_ui_state(|ui, st: &mut FormState| tree_form::render(ui, st, "mnemonic"), st);
    h.run();
    assert_shown(&h, "tree pk key", XPRV);
}

#[test]
fn sv_11_ms_hashlock_inputs_show_typed_text() {
    let h = secret_flag_harness(
        CliTab::Ms,
        &schema::ms::SCHEMA,
        "hashlock",
        "--hashlock-phrase",
        &[PHRASE],
    );
    assert_shown(&h, "ms hashlock --hashlock-phrase", PHRASE);
    let h = secret_flag_harness(CliTab::Ms, &schema::ms::SCHEMA, "hashlock", "--hex", &[HEX]);
    assert_shown(&h, "ms hashlock --hex", HEX);
}

/// The passphrase-class flags: the ruling leaves these masked.
const PASSPHRASE_FLAGS: &[&str] = &["--passphrase", "--bip38-passphrase", "--decrypt-password"];

fn form_flag_harness(
    tab: CliTab,
    s: &'static SubcommandSchema,
    f: &'static FlagSchema,
    typed: &str,
) -> Harness<'static, FormState> {
    let mut st = FormState::default();
    st.secret_widgets
        .insert(f.name.to_string(), vec![SecretLineEdit::from_text(typed)]);
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1200.0, 600.0))
        .build_ui_state(
            move |ui, st: &mut FormState| {
                widget::render_with_dispatch(ui, tab, s.name, f, st, &[]);
            },
            st,
        );
    h.run();
    h
}

/// Every value-bearing secret flag on every tab, by class.
fn secret_text_flags(
    passphrase: bool,
) -> Vec<(CliTab, &'static SubcommandSchema, &'static FlagSchema)> {
    let mut out = Vec::new();
    for (tab, s) in mnemonic_gui::form::render_emit::all_forms() {
        for f in s.flags.iter() {
            if mnemonic_gui::secrets::flag_is_secret(f)
                && matches!(f.kind, FlagKind::Text)
                && PASSPHRASE_FLAGS.contains(&f.name) == passphrase
            {
                out.push((tab, s, f));
            }
        }
    }
    out
}

#[test]
fn sv_12_every_seed_flag_shows_typed_text() {
    let flags = secret_text_flags(false);
    println!("seed flags: {}", flags.len());
    let mut masked_rows = Vec::new();
    for (tab, s, f) in flags {
        let h = form_flag_harness(tab, s, f, PHRASE);
        let (masked, shown) = census(&h);
        if masked != 0 || !shown.iter().any(|v| v == PHRASE) {
            masked_rows.push(format!("{} {} {}", tab.bin_name(), s.name, f.name));
        }
    }
    println!("masked seed flags: {}: {masked_rows:?}", masked_rows.len());
    assert!(masked_rows.is_empty(), "seed flags masked on load: {masked_rows:?}");
}

#[test]
fn sv_p1_every_passphrase_flag_stays_masked() {
    let flags = secret_text_flags(true);
    println!("passphrase flags: {}", flags.len());
    let mut shown_rows = Vec::new();
    for (tab, s, f) in flags {
        let h = form_flag_harness(tab, s, f, PASSPHRASE);
        let (masked, shown) = census(&h);
        if masked != 1 || shown.iter().any(|v| v == PASSPHRASE) {
            shown_rows.push(format!("{} {} {}", tab.bin_name(), s.name, f.name));
        }
    }
    println!("unmasked passphrase flags: {}: {shown_rows:?}", shown_rows.len());
    assert!(shown_rows.is_empty(), "passphrase flags not masked: {shown_rows:?}");
}

#[test]
fn sv_p2_mnemonic_bundle_passphrase_stays_masked() {
    let h = secret_flag_harness(
        CliTab::Mnemonic,
        &schema::mnemonic::SCHEMA,
        "bundle",
        "--passphrase",
        &[PASSPHRASE],
    );
    assert_masked(&h, "mnemonic bundle --passphrase", PASSPHRASE);
}

#[test]
fn sv_p3_public_xpub_composite_stays_plain() {
    let f = flag(&schema::mnemonic::SCHEMA, "convert", "--from");
    let xpub = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";
    let initial = FlagValue::NodeValueComposite { node: "xpub".into(), value: xpub.into() };
    let mut h = Harness::new_ui_state(
        move |ui, value: &mut FlagValue| {
            let state = FormState::default();
            widget::render(ui, CliTab::Mnemonic, "convert", f, value, &state, &[]);
        },
        initial,
    );
    h.run();
    assert_shown(&h, "convert --from xpub=", xpub);
}

// ---- S1 (coordinator ruling 12-09): WIF, minikey, BIP-38 and `--secret` are shown ----

#[test]
fn sv_13_wif_minikey_bip38_show_typed_text() {
    let state = SlotState {
        rows: vec![SlotRow { index: 0, subkey: SlotSubkey::Wif, value: WIF.to_string() }],
    };
    let mut h =
        Harness::new_ui_state(|ui, s: &mut SlotState| slot_editor::render(ui, s, None), state);
    h.run();
    assert_shown(&h, "slot @0.wif", WIF);
    let f = flag(&schema::mnemonic::SCHEMA, "convert", "--from");
    for (node, typed) in [("wif", WIF), ("minikey", MINIKEY), ("bip38", BIP38)] {
        let initial = FlagValue::NodeValueComposite { node: node.into(), value: typed.into() };
        let mut h = Harness::new_ui_state(
            move |ui, value: &mut FlagValue| {
                let state = FormState::default();
                widget::render(ui, CliTab::Mnemonic, "convert", f, value, &state, &[]);
            },
            initial,
        );
        h.run();
        assert_shown(&h, &format!("convert --from {node}="), typed);
    }
}

#[test]
fn sv_14_secret_flag_and_wif_content_show_typed_text() {
    for sub_name in ["nostr", "silent-payment"] {
        let h = secret_flag_harness(CliTab::Mnemonic, &schema::mnemonic::SCHEMA, sub_name, "--secret", &[WIF]);
        assert_shown(&h, &format!("mnemonic {sub_name} --secret"), WIF);
    }
    let f = flag(&schema::md::SCHEMA, "descriptor", "--key");
    let typed = format!("@0={WIF}");
    let initial = FlagValue::Text(typed.clone());
    let mut h = Harness::new_ui_state(
        move |ui, value: &mut FlagValue| {
            let state = FormState::default();
            widget::render(ui, CliTab::Md, "descriptor", f, value, &state, &[]);
        },
        initial,
    );
    h.run();
    assert_shown(&h, "md descriptor --key @0=WIF", &typed);
    let typed = format!("wpkh({WIF})");
    let (masked, shown) = md_decompose_census(&typed);
    println!("md decompose positional WIF: masked={masked} shown_has_typed={}", shown.contains(&typed));
    assert_eq!(masked, 0, "md decompose positional: a pasted WIF is masked");
    assert!(shown.contains(&typed), "md decompose positional: the typed WIF is not shown");
}

// ---- S2: the mt stdin field is shown ----

#[test]
fn sv_15_mt_stdin_field_shows_typed_text() {
    let s = sub(&schema::mt::SCHEMA, "decode");
    let mut st = FormState::default();
    st.secret_widgets
        .insert(STDIN_FIELD_KEY.to_string(), vec![SecretLineEdit::from_text(MT_TEXT)]);
    let mut h = Harness::new_ui_state(
        move |ui, st: &mut FormState| stdin_field::render(ui, "mt", s, st),
        st,
    );
    h.run();
    assert_shown(&h, "mt decode stdin field", MT_TEXT);
}

// ---- S3: seed fields have no eye; passphrase fields keep it ----

fn eyes<S>(h: &Harness<'static, S>) -> usize {
    h.query_all_by_label(REVEAL_EYE_GLYPH).count()
}

#[test]
fn sv_16_seed_fields_have_no_eye_passphrase_keeps_it() {
    let h = secret_flag_harness(CliTab::Ms, &schema::ms::SCHEMA, "encode", "--phrase", &[PHRASE]);
    println!("ms encode --phrase: eyes={}", eyes(&h));
    assert_eq!(eyes(&h), 0, "a seed flag carries an eye");
    let h = secret_flag_harness(CliTab::Mnemonic, &schema::mnemonic::SCHEMA, "nostr", "--secret", &[WIF]);
    println!("mnemonic nostr --secret: eyes={}", eyes(&h));
    assert_eq!(eyes(&h), 0, "--secret carries an eye");
    let state = SlotState {
        rows: vec![SlotRow { index: 0, subkey: SlotSubkey::Phrase, value: PHRASE.to_string() }],
    };
    let mut h =
        Harness::new_ui_state(|ui, s: &mut SlotState| slot_editor::render(ui, s, None), state);
    h.run();
    println!("slot @0.phrase: eyes={}", eyes(&h));
    assert_eq!(eyes(&h), 0, "a seed slot value carries an eye");
    let f = flag(&schema::mnemonic::SCHEMA, "convert", "--from");
    let initial = FlagValue::NodeValueComposite { node: "phrase".into(), value: PHRASE.into() };
    let mut h = Harness::new_ui_state(
        move |ui, value: &mut FlagValue| {
            let state = FormState::default();
            widget::render(ui, CliTab::Mnemonic, "convert", f, value, &state, &[]);
        },
        initial,
    );
    h.run();
    println!("convert --from phrase=: eyes={}", eyes(&h));
    assert_eq!(eyes(&h), 0, "a seed composite value carries an eye");
    // Five eyes=0 cases (design section 6, review I1), each copied from its template row.
    let h = secret_flag_harness(CliTab::Mnemonic, &schema::mnemonic::SCHEMA, "verify-bundle", "--ms1", &[MS1, MS1]);
    println!("mnemonic verify-bundle --ms1 (2 rows): eyes={}", eyes(&h));
    assert_eq!(eyes(&h), 0, "a repeating seed row carries an eye");
    let s3 = sub(&schema::ms::SCHEMA, "decode");
    let pos = s3.positional_args.iter().find(|p| p.secret).expect("ms decode secret positional");
    let mut st = FormState::default();
    st.secret_widgets
        .insert(format!("positional:{}", pos.name), vec![SecretLineEdit::from_text(MS1)]);
    let mut h = Harness::new_ui_state(
        move |ui, st: &mut FormState| {
            widget::render_secret_positional(ui, "ms", "decode", pos, pos.name, st);
        },
        st,
    );
    h.run();
    println!("ms decode positional ms1: eyes={}", eyes(&h));
    assert_eq!(eyes(&h), 0, "the secret positional carries an eye");
    let s4 = sub(&schema::me::SCHEMA, "seal");
    let mut st = FormState::default();
    st.secret_widgets
        .insert(STDIN_FIELD_KEY.to_string(), vec![SecretLineEdit::from_text(MS1)]);
    let mut h = Harness::new_ui_state(
        move |ui, st: &mut FormState| stdin_field::render(ui, "me", s4, st),
        st,
    );
    h.run();
    println!("me seal stdin field: eyes={}", eyes(&h));
    assert_eq!(eyes(&h), 0, "the me stdin field carries an eye");
    let s5 = sub(&schema::mnemonic::SCHEMA, "inspect");
    let mut st = FormState::default();
    st.secret_widgets
        .insert(INTAKE_KEY.to_string(), vec![SecretLineEdit::from_text(MS1)]);
    let mut h = Harness::new_ui_state(
        move |ui, st: &mut FormState| card_intake_widget::render(ui, "mnemonic", s5, st),
        st,
    );
    h.run();
    println!("mnemonic inspect card intake row: eyes={}", eyes(&h));
    assert_eq!(eyes(&h), 0, "a card-intake row carries an eye");
    let f8 = flag(&schema::mnemonic::SCHEMA, "restore", "--from");
    let initial = FlagValue::Text(format!("ms1={MS1}"));
    let mut h = Harness::new_ui_state(
        move |ui, value: &mut FlagValue| {
            let state = FormState::default();
            widget::render(ui, CliTab::Mnemonic, "restore", f8, value, &state, &[]);
        },
        initial,
    );
    h.run();
    println!("restore --from ms1=: eyes={}", eyes(&h));
    assert_eq!(eyes(&h), 0, "a Text-by-content seed field carries an eye");
    let h = secret_flag_harness(
        CliTab::Mnemonic,
        &schema::mnemonic::SCHEMA,
        "bundle",
        "--passphrase",
        &[PASSPHRASE],
    );
    println!("mnemonic bundle --passphrase: eyes={}", eyes(&h));
    assert_eq!(eyes(&h), 1, "a passphrase field must keep its eye");
}

#[cfg(feature = "test-hooks")]
#[test]
fn b15_off_linux_input_names_file() {
    for os in ["macos", "windows","linux"] {
        let s = sub(&schema::me::SCHEMA, "seal");
        let mut h = Harness::new_ui_state(
            move |ui, st: &mut FormState| {
                mnemonic_gui::form::secret_file::install_os_override(ui.ctx(),os);
                stdin_field::render(ui, "me", s, st);
            }, FormState::default());
        h.run();
        let input=h.query_all_by_role(Role::MultilineTextInput).chain(h.query_all_by_role(Role::TextInput)).next().unwrap();
        assert_eq!(input.is_disabled(), os!="linux");
        assert_eq!(h.query_by_label(stdin_field::OFF_LINUX_TEXT).is_some(),os!="linux");
    }
}
