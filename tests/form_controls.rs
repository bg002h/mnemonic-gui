mod hunt_common;

use egui_kittest::kittest::Queryable;
use hunt_common::{window, with_form};
use mnemonic_gui::app::CliTab;

fn address() -> hunt_common::Window {
    let mut h = window("verify-bundle", Default::default(), [1400., 1200.]);
    h.state_mut().app_state.active_tab = CliTab::Md;
    h.state_mut()
        .active_subcommand
        .insert(CliTab::Md, "address".into());
    h.run();
    h
}

#[test]
fn field_help_is_available_without_a_browser() {
    let mut h = address();
    h.get_by_label("Field help").click();
    h.run();
    h.get_by_label_contains("Mutually exclusive with --template.");
}

#[test]
fn address_names_the_policy_card() {
    address().get_by_label_contains("md1 policy cards");
}

#[test]
fn clear_form_requires_consent_and_updates_only_this_draft() {
    use mnemonic_gui::form::{secret_widget::SecretLineEdit, slot_editor::SlotSubkey};
    use mnemonic_gui::persistence;
    use mnemonic_gui::schema::{FlagValue, FormState};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    let key = "mnemonic:verify-bundle";
    let mut loaded = with_form(
        key,
        FormState::from_pairs([("--bundle-json", FlagValue::Path("sample.json".into()))]),
    );
    loaded.form_state_per_subcommand.insert(
        "md:address".into(),
        FormState::from_pairs([("--network", FlagValue::Dropdown("signet".into()))]),
    );
    persistence::save(&loaded, &path).unwrap();
    let draft = || std::fs::read_to_string(&path).unwrap();
    assert!(draft().contains("sample.json") && draft().contains("signet"));
    let mut h =
        hunt_common::window_with_path("verify-bundle", loaded, [1400., 1200.], Some(path.clone()));
    let state = h.state_mut().form_state.get_mut(key).unwrap();
    state.secret_widgets.insert(
        "--ms1".into(),
        vec![SecretLineEdit::from_text("ms1example")],
    );
    state.slots = hunt_common::slots(&[(0, SlotSubkey::Phrase, hunt_common::ABANDON)]);
    h.run();
    h.get_by_label("Clear form").click();
    h.run();
    h.get_by_label("Keep entries").click();
    h.run();
    let retained = &h.state().form_state[key];
    assert!(!retained.secret_widgets["--ms1"][0].is_empty());
    assert_eq!(retained.slots.rows[0].value, hunt_common::ABANDON);
    assert!(draft().contains("sample.json"));
    h.get_by_label("Clear form").click();
    h.run();
    h.get_by_label("Clear entries").click();
    h.run();
    let cleared = &h.state().form_state[key];
    assert!(cleared
        .secret_widgets
        .values()
        .flatten()
        .all(|w| w.is_empty()));
    assert!(cleared.slots.rows.iter().all(|r| r.value.is_empty()));
    assert!(!draft().contains("sample.json"));
    assert!(draft().contains("signet"));
    assert!(!persistence::load(&path)
        .unwrap()
        .form_state_per_subcommand
        .contains_key(key));
}

#[test]
fn clear_form_reports_a_failed_draft_write() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    let mut h = hunt_common::window_with_path(
        "verify-bundle",
        with_form("mnemonic:verify-bundle", Default::default()),
        [1400., 1200.],
        Some(path.clone()),
    );
    std::fs::create_dir(&path).unwrap();
    h.get_by_label("Clear form").click();
    h.run();
    h.get_by_label("Clear entries").click();
    h.run();
    h.get_by_label_contains("The saved draft could not be updated");
    assert!(path.is_dir());
}
