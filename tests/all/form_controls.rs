use crate::hunt_common;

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
    // The next good write takes the warning away.
    std::fs::remove_dir(&path).unwrap();
    h.get_by_label("Clear form").click();
    h.run();
    h.get_by_label("Clear entries").click();
    h.run();
    assert!(path.is_file());
    assert!(h.query_by_label_contains("The saved draft could not be updated").is_none());
}

#[test]
fn clear_form_takes_the_sort_refusal_away() {
    use mnemonic_gui::form::{card_intake::INTAKE_KEY, secret_widget::SecretLineEdit};
    let form = mnemonic_gui::schema::FormState::default();
    let mut h = window("verify-bundle", with_form("mnemonic:verify-bundle", form), [1400., 1200.]);
    let state = h.state_mut().form_state.get_mut("mnemonic:verify-bundle").unwrap();
    state.secret_widgets.insert(INTAKE_KEY.into(), vec![SecretLineEdit::from_text("nonsense")]);
    h.run();
    h.get_by_label("Sort into fields").click();
    h.run();
    h.get_by_label_contains("Sort refused");
    h.get_by_label("Clear form").click();
    h.run();
    h.get_by_label("Clear entries").click();
    h.run();
    assert!(h.query_by_label_contains("Sort refused").is_none());
}

#[test]
fn clear_form_promises_nothing_about_a_draft_it_does_not_write() {
    let mut h = window("verify-bundle", Default::default(), [1400., 1200.]);
    h.get_by_label("Clear form").click();
    h.run();
    h.get_by_label_contains("a draft file from before stays as it is");
    assert!(h.query_by_label_contains("in the saved draft").is_none());
}

/// Types `text` in the text box `id`, and waits until it can be undone.
fn type_in(h: &mut hunt_common::Window, id: egui::Id, text: &str) {
    h.ctx.memory_mut(|m| m.request_focus(id));
    h.run_steps(1);
    h.input_mut().events.push(egui::Event::Text(text.into()));
    h.run_steps(8);
}

fn undo_in(h: &mut hunt_common::Window, id: egui::Id) {
    h.ctx.memory_mut(|m| m.request_focus(id));
    h.run_steps(1);
    h.press_key_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
    h.run_steps(2);
}

fn clear(h: &mut hunt_common::Window) {
    h.get_by_label("Clear form").click();
    h.run();
    h.get_by_label("Clear entries").click();
    h.run();
}

#[test]
fn clear_form_leaves_no_result_and_nothing_to_undo() {
    use mnemonic_gui::form::widget::text_box_id;
    let mut h = window("verify-bundle", Default::default(), [1400., 1200.]);
    let id = text_box_id("mnemonic", "verify-bundle", "--bundle-json", None);
    type_in(&mut h, id, "sample.json");
    let held = |h: &hunt_common::Window| {
        format!("{:?}", h.state().form_state["mnemonic:verify-bundle"].values).contains("sample.json")
    };
    assert!(held(&h));
    h.state_mut().set_last_run(mnemonic_gui::runner::RunResult {
        argv: vec!["mnemonic".into()],
        mask: vec![false],
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: b"result".to_vec(),
        stderr: Vec::new(),
        notes: Vec::new(),
    });
    clear(&mut h);
    assert!(h.state().last_run.is_none());
    undo_in(&mut h, id);
    assert!(!held(&h));
}

#[test]
fn clear_form_forgets_the_branches_removed_from_the_tree() {
    use mnemonic_gui::form::tree_model::{TreeNode, TreeState};
    let key = "mnemonic:build-descriptor";
    let mut h = window("build-descriptor", Default::default(), [1600., 3000.]);
    let set = |h: &mut hunt_common::Window, branches: u64| {
        let mut t = TreeState::fresh();
        t.enabled = true;
        t.root.kind = "and_v".into();
        t.root.children = (1..=branches)
            .map(|i| TreeNode { kind: "pk".into(), ..TreeNode::new_unset(i) })
            .collect();
        h.state_mut().form_state.get_mut(key).unwrap().tree = Some(t);
        h.run_steps(3);
    };
    let id = egui::Id::new(("tree_key", 2u64));
    set(&mut h, 2);
    type_in(&mut h, id, "removed-key");
    let held = |h: &hunt_common::Window| {
        h.state().form_state[key].tree.as_ref().unwrap().root.children[1].key.clone()
    };
    assert_eq!(held(&h), "removed-key");
    set(&mut h, 1);
    clear(&mut h);
    set(&mut h, 2);
    undo_in(&mut h, id);
    assert_eq!(held(&h), "");
}
