//! codex-gui-conv-persist / slot-persist, undo-history half (coordinator note,
//! 2026-12-03). egui 0.31.1 clones the state but shares its undoer. Read
//! undo history back after scrubbing and after removing a slot row.

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::form::secret_file::LoadKey;
use mnemonic_gui::form::secret_widget::clear_private_undo;
use mnemonic_gui::form::slot_editor;
use mnemonic_gui::form::slot_model::{SlotRow, SlotState, SlotSubkey};

type Snap = (egui::text::CCursorRange, String);

fn snap(text: &str) -> Snap {
    (egui::text::CCursorRange::default(), text.to_string())
}

/// A state whose undo history holds `marker`.
fn state_with_undo(marker: &str) -> egui::text_edit::TextEditState {
    let mut st = egui::text_edit::TextEditState::default();
    let mut undoer = st.undoer();
    undoer.add_undo(&snap(marker));
    st.set_undoer(undoer);
    st
}

/// True when the stored state for `id` still has an undo entry.
fn has_undo(ctx: &egui::Context, id: egui::Id) -> bool {
    egui::TextEdit::load_state(ctx, id)
        .is_some_and(|st| st.undoer().has_undo(&snap("a different current text")))
}

#[test]
fn codex_gui_undo_clear_private_undo_stores_the_cleared_state() {
    let ctx = egui::Context::default();
    let id = egui::Id::new("undo-scrub-field");
    state_with_undo("synthetic private words").store(&ctx, id);
    assert!(has_undo(&ctx, id), "the seeded undo history is readable");
    clear_private_undo(&ctx, id);
    assert!(!has_undo(&ctx, id), "the undo history is gone after the scrub");
}

#[test]
fn codex_gui_undo_removed_slot_row_leaves_no_editor_state_for_shifted_rows() {
    check_removal(SlotSubkey::Phrase);
    check_removal(SlotSubkey::Xpub);
}

fn check_removal(first: SlotSubkey) {
    // Row 0 can be public or private; rows 1 and 2 are public, so no per-frame scrub covers
    // them: after the removal, the public row now at position 0 must not carry
    // row 0's undo history (Ctrl-Z would paste the phrase into a public field).
    let rows = [first, SlotSubkey::Xpub, SlotSubkey::Xpub]
        .into_iter()
        .enumerate()
        .map(|(i, subkey)| SlotRow { index: i as u8, subkey, value: String::new() })
        .collect();
    let mut h = Harness::new_ui_state(
        |ui, st: &mut SlotState| {
            slot_editor::render_keyed(ui, st, None, "mnemonic", "bundle");
        },
        SlotState { rows },
    );
    h.run();
    let ids: Vec<egui::Id> =
        (0..3).map(|r| LoadKey::new("mnemonic", "bundle", "slot", r).field_id()).collect();
    for (r, id) in ids.iter().enumerate() {
        state_with_undo(&format!("synthetic private row {r}")).store(&h.ctx, *id);
    }
    h.get_all_by_label("✖").next().unwrap().click();
    h.run();
    assert_eq!(h.state().rows.len(), 2);
    for (r, id) in ids.iter().enumerate() {
        assert!(!has_undo(&h.ctx, *id), "row {r}: no inherited undo history");
    }
}

#[test]
fn codex_gui_undo_secret_line_edit_keeps_no_undo_history_across_frames() {
    // gui92-s1 F2: every secret flag, positional and card-intake row is a
    // `SecretLineEdit`; the egui undo ring it fills while typing is cleared
    // every frame. Seed an undo entry on the field's Id, run two frames, read
    // the stored state back.
    use mnemonic_gui::form::secret_widget::SecretLineEdit;
    let id = egui::Id::new("secret-line-edit-undo-field");
    let mut h = Harness::new_ui_state(
        move |ui, w: &mut SecretLineEdit| {
            w.show_with_id(ui, "secret", "help", id, false);
        },
        SecretLineEdit::new(),
    );
    h.run();
    state_with_undo("synthetic private words").store(&h.ctx, id);
    assert!(has_undo(&h.ctx, id), "the seeded undo history is readable");
    h.run();
    h.run();
    assert!(!has_undo(&h.ctx, id), "a SecretLineEdit keeps no undo history after a frame");
}

#[test]
fn switching_a_public_slot_to_phrase_discards_the_value_and_undo() {
    let rows = vec![SlotRow { index: 0, subkey: SlotSubkey::Xpub, value: "old value".into() }];
    let mut h = Harness::new_ui_state(
        |ui, st: &mut SlotState| {
            slot_editor::render_keyed(ui, st, None, "mnemonic", "bundle");
        },
        SlotState { rows },
    );
    h.run();
    let id = LoadKey::new("mnemonic", "bundle", "slot", 0).field_id();
    state_with_undo("old value").store(&h.ctx, id);
    h.get_by_role(egui::accesskit::Role::ComboBox).click();
    h.run();
    h.get_by_label("phrase").click();
    h.run();
    assert_eq!(h.state().rows[0].subkey, SlotSubkey::Phrase);
    assert!(h.state().rows[0].value.is_empty());
    assert!(!has_undo(&h.ctx, id));
}

#[test]
fn invalid_public_descriptor_cannot_be_recalled_from_undo() {
    use mnemonic_gui::{app::CliTab, form::widget, schema::{md, FlagValue, FormState}};
    let sub = md::SCHEMA.subcommands.iter().find(|s| s.name == "shape-key").unwrap();
    let flag = sub.flags.iter().find(|f| f.name == "--descriptor").unwrap();
    let id = widget::text_box_id("md", sub.name, flag.name, None);
    let mut h = Harness::new_ui_state(
        move |ui, value| widget::render(ui, CliTab::Md, sub.name, flag, value, &FormState::default(), &[]),
        FlagValue::Text("invalid descriptor".into()),
    );
    h.run();
    state_with_undo("earlier invalid input").store(&h.ctx, id);
    assert!(has_undo(&h.ctx, id));
    h.run();
    assert!(!has_undo(&h.ctx, id));
}
