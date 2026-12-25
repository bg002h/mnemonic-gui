//! SlotEditor composite widget for the `--slot @N.<subkey>=<value>`
//! repeating grammar (SPEC §B.4).
//!
//! P1 `gui`-feature split: the egui-FREE data model (`SlotSubkey` /
//! `SlotRow` / `SlotState` + the `remove_row` / `detect_slot_index_gaps`
//! helpers) lives in the non-gated [`crate::form::slot_model`] so the form
//! model + headless emit-mode build without egui; this gated module owns
//! only the `render(&mut egui::Ui, …)` widget. The model types are
//! re-exported below so existing `slot_editor::SlotState` etc. paths
//! continue to resolve under the `gui` feature.

use eframe::egui;

pub use crate::form::slot_model::{
    detect_slot_index_gaps, remove_row, SlotRow, SlotState, SlotSubkey,
};

/// Render the SlotEditor inside a vertical scroll area (SPEC §B.4 R1 L-2:
/// row-height ~32px, no virtualization in v0.1 — N ≤ 16 cosigners bounds
/// the row count below the threshold where virtualization matters).
///
/// **v0.8.1 F3 — `path_hint`:** when Some, the per-row text-edit widget
/// renders the hint string as a placeholder (`egui::TextEdit::hint_text`)
/// whenever `row.subkey == SlotSubkey::Path` AND `row.value.is_empty()`.
/// Pass None to preserve pre-v0.8.1 rendering. Main.rs computes the hint
/// from `descriptor_non_canonical_default_path_notice`'s underlying
/// machinery and threads it through here.
pub fn render(ui: &mut egui::Ui, state: &mut SlotState, path_hint: Option<&str>) {
    render_inner(ui, state, path_hint, None, false);
}

/// [`render`] on form `bin sub`, with a "Load from file…" control on every
/// secret-bearing row (`SPEC_gui_secret_from_file` §3.2). While a load is
/// pending on the form, ✖, "+ Add slot" and the `@N` value are disabled.
pub fn render_keyed(
    ui: &mut egui::Ui,
    state: &mut SlotState,
    path_hint: Option<&str>,
    bin: &str,
    sub: &str,
) {
    render_inner(ui, state, path_hint, Some((bin, sub)), false);
}

/// [`render_keyed`] on a form that came back from the draft
/// (`FormState::restored`): an empty seed or key row is marked.
pub fn render_restored(
    ui: &mut egui::Ui,
    state: &mut SlotState,
    path_hint: Option<&str>,
    bin: &str,
    sub: &str,
) {
    render_inner(ui, state, path_hint, Some((bin, sub)), true);
}

/// Beside an empty seed or key row after a restart.
pub const ENTER_AGAIN: &str = "enter again: seeds and private keys are not saved";

/// The number of keys the form holds, and their places.
fn keys_line(state: &SlotState) -> String {
    let places = state.key_places();
    let named: Vec<String> = places.iter().map(|i| format!("@{i}")).collect();
    format!("Keys: {} ({})", places.len(), named.join(", "))
}

/// The fingerprint extra of a slot row: its `@N` and subkey (§3.7).
fn slot_extra(row: &SlotRow) -> String {
    format!("@{}.{}", row.index, row.subkey.as_str())
}

fn render_inner(
    ui: &mut egui::Ui,
    state: &mut SlotState,
    path_hint: Option<&str>,
    form: Option<(&str, &str)>,
    restored: bool,
) {
    // One empty row is what a fresh form starts with: no key yet.
    let untouched = !restored && state.rows.len() == 1 && state.rows[0].value.trim().is_empty();
    if !state.rows.is_empty() && !untouched {
        ui.label(keys_line(state));
    }
    let load_busy = form.is_some_and(|(bin, sub)| {
        crate::form::secret_file::pending_on_form(ui.ctx(), bin, sub)
    });
    egui::ScrollArea::vertical()
        .max_height(320.0) // ~10 rows at default row-height before scroll
        .show(ui, |ui| {
            let mut remove_idx: Option<usize> = None;
            let n = state.rows.len();
            // The value field's egui id of row `r`: stable per row position, so a
            // removal can find the editor state the rows after it would inherit.
            let rows_id = ui.id();
            let value_id = |r: usize| -> egui::Id {
                match form {
                    Some((bin, sub)) => {
                        crate::form::secret_file::LoadKey::new(bin, sub, "slot", r).field_id()
                    }
                    None => rows_id.with(("slot_value", r)),
                }
            };
            for (i, row) in state.rows.iter_mut().enumerate() {
                let load_key =
                    form.map(|(bin, sub)| crate::form::secret_file::LoadKey::new(bin, sub, "slot", i));
                if let Some(key) = &load_key {
                    let extra = slot_extra(row);
                    let bearing = row.subkey.is_secret_bearing();
                    crate::form::secret_file::poll_into_string(
                        ui,
                        key,
                        &extra,
                        &mut row.value,
                        bearing,
                    );
                }
                ui.horizontal(|ui| {
                    ui.label("@");
                    ui.add_enabled(
                        !load_busy,
                        egui::DragValue::new(&mut row.index).range(0u8..=15),
                    );
                    ui.label(".");
                    let field_id = value_id(i);
                    let prior = row.subkey;
                    egui::ComboBox::from_id_salt(("slot_subkey", i))
                        .selected_text(row.subkey.as_str())
                        .show_ui(ui, |ui| {
                            for opt in SlotSubkey::ALL {
                                ui.selectable_value(&mut row.subkey, *opt, opt.as_str());
                            }
                        });
                    if row.subkey != prior && (prior.is_secret_bearing() || row.subkey.is_secret_bearing()) {
                        zeroize::Zeroize::zeroize(&mut row.value);
                        crate::form::secret_widget::discard_editor_state(ui.ctx(), field_id);
                    }
                    ui.label("=");
                    // v0.38.0: mask secret-bearing slot values. Gate on
                    // is_secret_bearing() FIRST — Path is never secret, so
                    // the password edit and the (Path, hint) edit are
                    // mutually exclusive (.password never combines with
                    // hint_text).
                    if row.subkey.is_secret_bearing() {
                        // FIX seed-visible S3: a seed slot value is shown as
                        // typed and draws no reveal eye (no slot subkey is a
                        // passphrase).
                        let ctx = ui.ctx().clone();
                        // Policy P3 (B1 on every tab): off Linux the secret slot
                        // value is read-only and anything held is dropped.
                        let secret_off = !crate::form::secret_file::secrets_enabled(&ctx);
                        if secret_off {
                            zeroize::Zeroize::zeroize(&mut row.value);
                        }
                        let resp = ui.add_enabled(
                            !secret_off,
                            egui::TextEdit::singleline(&mut row.value)
                                .id(field_id),
                        );
                        crate::form::secret_widget::clear_private_undo(&ctx, field_id);
                        // gui-slot-field-paste-warn-uncovered: same trigger as
                        // SecretLineEdit::show / widget.rs — an over-threshold
                        // paste attributed to THIS field (response.changed())
                        // raises the ctx-data paste-warn bus flag.
                        let pasted_len = ui.input(|i| {
                            i.events.iter().find_map(|e| match e {
                                egui::Event::Paste(s) => Some(s.chars().count()),
                                _ => None,
                            })
                        });
                        if resp.changed() {
                            if let Some(len) = pasted_len {
                                if len >= crate::secrets::PASTE_WARN_THRESHOLD {
                                    ctx.data_mut(|d| {
                                        d.insert_temp(
                                            crate::form::secret_widget::paste_warn_id(),
                                            true,
                                        )
                                    });
                                }
                            }
                        }
                        if let Some(key) = &load_key {
                            let extra = slot_extra(row);
                            crate::form::secret_file::button(
                                ui,
                                key,
                                "--slot",
                                &extra,
                                row.value.as_bytes(),
                            );
                        }
                        if restored && row.value.is_empty() {
                            ui.colored_label(ui.visuals().warn_fg_color, ENTER_AGAIN);
                        }
                    } else {
                        match (row.subkey, path_hint) {
                            (SlotSubkey::Path, Some(hint)) if row.value.is_empty() => {
                                ui.add(
                                    egui::TextEdit::singleline(&mut row.value).id(field_id).hint_text(hint),
                                );
                            }
                            _ => {
                                ui.add(egui::TextEdit::singleline(&mut row.value).id(field_id));
                            }
                        }
                    }
                    if ui.add_enabled(!load_busy, egui::Button::new("✖")).clicked() {
                        remove_idx = Some(i);
                    }
                });
                if let (Some(key), true) = (&load_key, row.subkey.is_secret_bearing()) {
                    let extra = slot_extra(row);
                    crate::form::secret_file::note(ui, key, &extra, row.value.as_bytes());
                }
            }
            if let Some(i) = remove_idx {
                remove_row(state, i);
                // Rows from `i` on moved up one position: the editor state
                // (undo history included) at each of those ids belongs to a
                // row that is now elsewhere or gone. Drop it.
                for r in i..n {
                    crate::form::secret_widget::discard_editor_state(ui.ctx(), value_id(r));
                }
                if let Some((bin, sub)) = form {
                    // Every row from `i` on moved up one position.
                    for r in i..n {
                        crate::form::secret_file::forget(
                            ui.ctx(),
                            &crate::form::secret_file::LoadKey::new(bin, sub, "slot", r),
                        );
                    }
                }
            }
            if ui
                .add_enabled(!load_busy, egui::Button::new("+ Add slot"))
                .clicked()
            {
                state.rows.push(SlotRow::default());
                if let Some((bin, sub)) = form {
                    crate::form::secret_file::forget(
                        ui.ctx(),
                        &crate::form::secret_file::LoadKey::new(bin, sub, "slot", n),
                    );
                }
            }
            // v0.7.1 SPEC §6.6 row 8 — inline contiguity warning. Pre-checks
            // the CLI's mode-violation row 8 (`error: slot indices must be
            // contiguous starting at @0; missing @{i}`) so the user sees
            // the issue before hitting the CLI error. Renders nothing when
            // the slot set is contiguous (or empty). Option A pattern: no
            // toolkit wire-format change; the CLI is still authoritative.
            let gaps = detect_slot_index_gaps(&state.rows);
            if !gaps.is_empty() {
                let missing = gaps
                    .iter()
                    .map(|i| format!("@{i}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                ui.colored_label(
                    egui::Color32::from_rgb(220, 165, 0),
                    format!(
                        "⚠ slot indices must be contiguous starting at @0; missing {missing}"
                    ),
                );
            }
        });
}
