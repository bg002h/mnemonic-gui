//! Promise hunt 2026-12-24, F2: a row that holds nothing stops the run and is
//! named, the form states the number of keys, and a draft keeps the rows whose
//! values it may not save.
#![cfg(target_os = "linux")]

mod hunt_common;

use egui_kittest::kittest::Queryable;
use hunt_common::{
    a_value, blocked, off, pick, says, schemas, slots, sub_of, text, window, with_form, A, ABANDON,
    B, LEGAL,
};
use mnemonic_gui::form::channels::copy::{copy_commands, CopyState};
use mnemonic_gui::form::conditional::keys_not_sent;
use mnemonic_gui::form::invocation::{assemble_argv, is_gui_managed_flag};
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::form::slot_editor::SlotSubkey;
use mnemonic_gui::persistence::{self, PersistedState};
use mnemonic_gui::schema::{self, FlagKind, FlagValue, FormState, SeatValue, SubcommandSchema};
use mnemonic_gui::secrets::flag_is_secret;

const SIZE: [f32; 2] = [1600.0, 3000.0];

/// Save the form as closing the program does, and load it as starting does.
fn restarted(key: &str, form: FormState) -> PersistedState {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("state.json");
    persistence::save(&with_form(key, form), &path).unwrap();
    let file = std::fs::read_to_string(&path).unwrap();
    assert!(!file.contains("abandon"), "a seed in the draft: {file}");
    persistence::load(&path).unwrap()
}

/// A row of the kind that holds nothing.
fn nothing(kind: &FlagKind) -> FlagValue {
    match kind {
        FlagKind::Text => text(""),
        FlagKind::Dropdown(_) => pick(""),
        FlagKind::Path { .. } => FlagValue::Path(String::new()),
        FlagKind::NodeValueComposite(o) => {
            FlagValue::NodeValueComposite { node: o[0].into(), value: String::new() }
        }
        FlagKind::SeatRow(SeatValue::None) => {
            FlagValue::NodeValueComposite { node: String::new(), value: String::new() }
        }
        // The seat stands, its value does not.
        FlagKind::SeatRow(_) => {
            FlagValue::NodeValueComposite { node: "3".into(), value: String::new() }
        }
        _ => FlagValue::Unset,
    }
}

/// A form with every question answered that Run asks before it looks at rows.
fn answered(sub: &SubcommandSchema, scheme: Option<&str>) -> FormState {
    let mut st = FormState::default();
    for f in sub.flags.iter().filter(|f| !f.repeating) {
        if let (FlagKind::Dropdown(_), Some((v, _))) = (f.kind, a_value(f)) {
            let v = scheme.filter(|_| f.name == "--scheme").map_or(v, pick);
            st.values.push((f.name.into(), v));
        }
    }
    if sub.flags.iter().any(|f| f.name == "--tie") {
        st.values.push(("--tie".into(), text("5436d724")));
    }
    if sub.allows_slots {
        st.values.push(("--threshold".into(), FlagValue::Number(2)));
    }
    st
}

/// In every form: of three rows the middle one holds nothing. It is sent as an
/// empty value, or the run is stopped and the row is named.
#[test]
fn hunt_f2_no_form_drops_an_empty_row_in_silence() {
    let mut checked = 0;
    let mut bad = Vec::new();
    for (_, sch) in schemas() {
        for sub in sch.subcommands {
            let schemes: Vec<Option<&str>> = if sub.name == "build-descriptor" {
                schema::archetypes::ARCHETYPE_SPECS.iter().map(|a| Some(a.id)).chain([Some("")]).collect()
            } else {
                vec![None]
            };
            for scheme in schemes {
                for flag in sub.flags.iter().filter(|f| f.repeating) {
                    if is_gui_managed_flag(flag.name) || (flag.name == "--slot" && sub.allows_slots) {
                        continue;
                    }
                    let mut st = answered(sub, scheme);
                    st.values.retain(|(k, _)| k != flag.name);
                    let (value, _) = a_value(flag).expect("a value for every repeating flag");
                    if flag_is_secret(flag) && matches!(flag.kind, FlagKind::Text) {
                        st.secret_widgets.insert(
                            flag.name.into(),
                            ["a", "", "b"].map(SecretLineEdit::from_text).into(),
                        );
                    } else {
                        for v in [value.clone(), nothing(&flag.kind), value] {
                            st.values.push((flag.name.into(), v));
                        }
                    }
                    if off(sub, &st, flag.name) {
                        continue;
                    }
                    checked += 1;
                    let argv = assemble_argv(sch, sub, &st);
                    let why = blocked(sch, sub, &st);
                    if !says(&argv, flag.name, Some(""))
                        && !why.contains(&format!("Row 2 of {}", flag.name))
                    {
                        bad.push(format!("{} {} {scheme:?} {}: {why:?}", sch.cli_name, sub.name, flag.name));
                    }
                }
            }
            for pos in sub.positional_args.iter().filter(|p| p.repeating) {
                let mut st = answered(sub, None);
                if pos.secret {
                    st.secret_widgets.insert(
                        format!("positional:{}", pos.name),
                        ["a", "", "b"].map(SecretLineEdit::from_text).into(),
                    );
                } else {
                    st.positionals = ["a", "", "b"].map(String::from).into();
                }
                checked += 1;
                let why = blocked(sch, sub, &st);
                if !why.contains(&format!("Row 2 of {}", pos.name)) {
                    bad.push(format!("{} {} <{}>: {why:?}", sch.cli_name, sub.name, pos.name));
                }
            }
            if sub.allows_slots {
                for key in SlotSubkey::ALL {
                    let st = answered(sub, Some("wsh-sortedmulti")).with_slots(slots(&[
                        (0, SlotSubkey::Xpub, A),
                        (1, SlotSubkey::Xpub, B),
                        (2, *key, ""),
                    ]));
                    checked += 1;
                    let why = blocked(sch, sub, &st);
                    if !why.contains(&format!("Slot @2.{} is empty", key.as_str())) {
                        bad.push(format!("{} {} slot {}: {why:?}", sch.cli_name, sub.name, key.as_str()));
                    }
                }
            }
        }
    }
    assert!(checked > 150, "checked {checked}");
    assert!(bad.is_empty(), "{} of {checked}:\n{}", bad.len(), bad.join("\n"));
}

/// A repeating field's untouched first row, which the form puts there itself,
/// stops nothing: the tool says what it needs.
#[test]
fn hunt_f2_an_untouched_first_row_stops_nothing() {
    let mut st = FormState::default();
    st.secret_widgets.insert("--share".into(), vec![SecretLineEdit::new()]);
    assert_eq!(blocked(&schema::mnemonic::SCHEMA, sub_of("slip39-combine"), &st), "");
    let md = &schema::md::SCHEMA;
    let inspect = md.subcommands.iter().find(|s| s.name == "inspect").unwrap();
    assert_eq!(blocked(md, inspect, &FormState::default().with_positionals([""])), "");
}

/// A fresh Bundle form has one empty `@0.xpub` row. It stops nothing beside a
/// descriptor or an envelope, which brings the keys; every other row does.
#[test]
fn hunt_f2_the_forms_own_slot_stops_no_descriptor_bundle() {
    let sch = &schema::mnemonic::SCHEMA;
    let own = (0, SlotSubkey::Xpub, "");
    for source in ["--descriptor-file", "--import-json"] {
        let form = |rows: &[(u8, SlotSubkey, &str)]| {
            FormState::from_pairs(vec![
                ("--network", pick("signet")),
                (source, FlagValue::Path("/tmp/x".into())),
            ])
            .with_slots(slots(rows))
        };
        assert_eq!(blocked(sch, sub_of("bundle"), &form(&[own])), "", "{source}");
        for rows in [
            &[(0, SlotSubkey::Phrase, "")][..],
            &[(1, SlotSubkey::Xpub, "")],
            &[own, (1, SlotSubkey::Xpub, A)],
        ] {
            let why = blocked(sch, sub_of("bundle"), &form(rows));
            assert!(why.contains(" is empty: fill it in or remove it."), "{source}: {why:?}");
        }
    }
    let scheme = FormState::from_pairs(vec![("--network", pick("signet")), ("--scheme", pick("bip84"))]);
    let why = blocked(sch, sub_of("bundle"), &scheme.with_slots(slots(&[own])));
    assert!(why.contains("Slot @0.xpub is empty"), "{why:?}");
}

/// A path field that does not take `-` says so; the value was left out of the
/// command.
#[test]
fn hunt_f2_a_dash_in_a_file_field_is_not_dropped_in_silence() {
    let mut checked = 0;
    for (_, sch) in schemas() {
        for sub in sch.subcommands {
            for flag in sub.flags {
                let FlagKind::Path { stdio_sentinel: false, .. } = flag.kind else { continue };
                let mut st = answered(sub, None);
                st.values.retain(|(k, _)| k != flag.name);
                st.values.push((flag.name.into(), FlagValue::Path("-".into())));
                if off(sub, &st, flag.name) {
                    continue;
                }
                checked += 1;
                let why = blocked(sch, sub, &st);
                assert!(why.contains(flag.name), "{} {} {}: {why:?}", sch.cli_name, sub.name, flag.name);
            }
        }
    }
    assert!(checked > 5, "checked {checked}");
}

fn two_of_three(third: (SlotSubkey, &str)) -> FormState {
    FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--scheme", pick("wsh-sortedmulti")),
        ("--multisig-path-family", pick("bip48")),
        ("--threshold", FlagValue::Number(2)),
    ])
    .with_slots(slots(&[
        (0, SlotSubkey::Xpub, A),
        (0, SlotSubkey::Fingerprint, "73c5da0a"),
        (1, SlotSubkey::Xpub, B),
        (1, SlotSubkey::Fingerprint, "b8688df1"),
        (2, third.0, third.1),
    ]))
}

/// The program is closed and started again on a 2-of-3 whose third key is a
/// secret. The slot is still there, marked, and Run is off until it is filled.
#[test]
fn hunt_f2_a_seed_slot_is_still_there_after_a_restart() {
    for key in SlotSubkey::ALL.iter().filter(|k| k.is_secret_bearing()) {
        let loaded = restarted("mnemonic:bundle", two_of_three((*key, ABANDON)));
        let mut h = window("bundle", loaded, SIZE);
        let rows = &h.state().form_state["mnemonic:bundle"].slots.rows;
        assert_eq!(rows.len(), 5, "{}", key.as_str());
        assert!(rows[4].index == 2 && rows[4].subkey == *key && rows[4].value.is_empty());
        assert!(h.query_by_label("Keys: 3 (@0, @1, @2)").is_some(), "the number of keys");
        assert!(h.query_by_label_contains("enter again").is_some(), "the mark");
        assert!(h.get_by_label("Run").is_disabled());
        assert!(h.query_by_label_contains(&format!("Slot @2.{}", key.as_str())).is_some());
        if *key == SlotSubkey::Phrase {
            let form = h.state_mut().form_state.get_mut("mnemonic:bundle").unwrap();
            form.slots.rows[4].value = LEGAL.into();
            h.run();
            assert!(!h.get_by_label("Run").is_disabled());
            assert!(h.query_by_label_contains("enter again").is_none());
        }
    }
}

/// A public slot value that may not be saved leaves its slot as well.
#[test]
fn hunt_f2_an_unsaved_public_slot_stops_the_run() {
    let loaded = restarted("mnemonic:bundle", two_of_three((SlotSubkey::Xpub, ABANDON)));
    let h = window("bundle", loaded, SIZE);
    assert_eq!(h.state().form_state["mnemonic:bundle"].slots.rows.len(), 5);
    assert!(h.query_by_label_contains("Slot @2.xpub is empty").is_some());
    assert!(h.get_by_label("Run").is_disabled());
}

/// A slot the holder has just added is not one that was lost.
#[test]
fn hunt_f2_a_new_slot_is_not_marked_enter_again() {
    let form = two_of_three((SlotSubkey::Phrase, ""));
    let h = window("bundle", with_form("mnemonic:bundle", form), SIZE);
    assert!(h.query_by_label_contains("enter again").is_none());
    assert!(h.get_by_label("Run").is_disabled());
}

/// The number of keys on the screen is compared with the keys in the command.
#[test]
fn hunt_f2_the_stated_keys_are_compared_with_the_command() {
    let st = two_of_three((SlotSubkey::Phrase, LEGAL));
    let argv = assemble_argv(&schema::mnemonic::SCHEMA, sub_of("bundle"), &st);
    assert_eq!(keys_not_sent(sub_of("bundle"), &st, &argv), None);
    let short: Vec<String> = argv.into_iter().filter(|t| !t.starts_with("@2.")).collect();
    let why = keys_not_sent(sub_of("bundle"), &st, &short).expect("a key is missing");
    assert!(why.contains("3 keys") && why.contains("@2"), "{why}");
    // Copy stops where Run stops. No form of the program leaves a filled slot
    // out, so this one is `bundle` without its `--slot` flag.
    let real = sub_of("bundle");
    let flags: Vec<_> = real.flags.iter().filter(|f| f.name != "--slot").cloned().collect();
    let dropping = SubcommandSchema {
        name: real.name,
        human_name: real.human_name,
        flags: flags.leak(),
        positional_args: real.positional_args,
        allows_slots: real.allows_slots,
        stdin_secret: real.stdin_secret,
        secret_output: real.secret_output,
        conditional: real.conditional,
    };
    let said = "Copy disabled — The form has 3 keys, but the command leaves out @0, @1, @2.";
    let (posix, windows) = copy_commands(&schema::mnemonic::SCHEMA, &dropping, &st, &|_| None);
    assert_eq!(posix, CopyState::Disabled(said.into()));
    assert_eq!(windows, CopyState::Disabled(said.into()));
}

/// The draft side of every form: a repeating field comes back with as many
/// rows as it had, also when a row's value may not be saved.
#[test]
fn hunt_f2_a_draft_keeps_the_number_of_rows() {
    let mut checked = 0;
    let mut bad = Vec::new();
    for (tab, sch) in schemas() {
        for sub in sch.subcommands {
            let key = format!("{}:{}", tab.bin_name(), sub.name);
            for flag in sub.flags.iter().filter(|f| f.repeating) {
                let secret_text = flag_is_secret(flag) && matches!(flag.kind, FlagKind::Text);
                if secret_text || is_gui_managed_flag(flag.name) || (flag.name == "--slot" && sub.allows_slots) {
                    continue;
                }
                // A consent goes whole, with its rows: the program asks for it again.
                if mnemonic_gui::form::invocation::is_never_saved_flag(tab.bin_name(), sub.name, flag.name) {
                    continue;
                }
                let unsaved = match a_value(flag).unwrap().0 {
                    FlagValue::Text(_) => text(ABANDON),
                    FlagValue::Path(_) => FlagValue::Path(ABANDON.into()),
                    FlagValue::NodeValueComposite { node, .. } => {
                        FlagValue::NodeValueComposite { node, value: ABANDON.into() }
                    }
                    _ => continue,
                };
                let form = FormState::from_pairs((0..3).map(|_| (flag.name, unsaved.clone())));
                let loaded = restarted(&key, form);
                let rows = loaded.form_state_per_subcommand[&key]
                    .values
                    .iter()
                    .filter(|(k, _)| k == flag.name)
                    .count();
                checked += 1;
                if rows != 3 {
                    bad.push(format!("{key} {}: {rows}", flag.name));
                }
            }
        }
    }
    assert!(checked > 30, "checked {checked}");
    assert!(bad.is_empty(), "{} of {checked}:\n{}", bad.len(), bad.join("\n"));
}

/// A passphrase is never saved, and an empty box makes another wallet with no
/// word: the form that comes back says so.
#[test]
fn hunt_f2_a_restarted_form_says_that_a_passphrase_was_not_saved() {
    const NOTE: &str = "Not saved over a restart";
    let form = || FormState::from_pairs(vec![("--network", pick("signet"))]);
    let mut h = window("addresses", restarted("mnemonic:addresses", form()), SIZE);
    assert!(h.query_by_label_contains(NOTE).is_some());
    let st = h.state_mut().form_state.get_mut("mnemonic:addresses").unwrap();
    st.secret_widgets.insert("--passphrase".into(), vec![SecretLineEdit::from_text("one")]);
    h.run();
    assert!(h.query_by_label_contains(NOTE).is_none(), "it is entered");
    let h = window("addresses", with_form("mnemonic:addresses", form()), SIZE);
    assert!(h.query_by_label_contains(NOTE).is_none(), "nothing was lost here");
}

/// The archetype form states its keys, and an empty one stops the run: the
/// tool made a 2-of-2 of a 2-of-3 with exit 0.
#[test]
fn hunt_f2_the_archetype_form_states_its_keys() {
    let st = FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--scheme", pick("kofn-recovery")),
        ("--threshold", FlagValue::Number(2)),
        ("--key", text(A)),
        ("--key", text(B)),
        ("--key", text("")),
    ]);
    let h = window("build-descriptor", with_form("mnemonic:build-descriptor", st), SIZE);
    assert!(h.query_by_label("Rows of --key: 3").is_some());
    assert!(h.query_by_label_contains("Row 3 of --key is empty").is_some());
    assert!(h.get_by_label("Run").is_disabled());
}
