//! The egui rows of the "Cards (any kind)" intake
//! (`design/SPEC_gui_positional_intake.md` §2, §4). The model and the sort
//! are egui-free, in [`crate::form::card_intake`].
//!
//! Every row is a masked [`SecretLineEdit`] regardless of prefix (fail-closed:
//! a half-typed `ms1…` is masked before its prefix is complete), rendered with
//! an explicit per-(form, row) Id so that on Sort and on ✕ this module can drop
//! egui's `TextEditState` for those Ids. That state's undo ring holds `String`
//! snapshots of what was typed; dropping it stops a later row at the same
//! index from Ctrl+Z-ing old text back. The freed snapshots are not scrubbed
//! (FOLLOWUPS `gui-secret-buffer-allocator-residue`).

use eframe::egui;

use crate::form::card_intake::{self, INTAKE_KEY};
use crate::form::secret_widget::{clear_revealed_field, SecretLineEdit};
use crate::schema::{FormState, SubcommandSchema};

/// The intake's header label (the faithfulness gate looks for it).
pub const HEADER: &str = "Cards (any kind)";
/// The sort button's label.
pub const SORT_LABEL: &str = "Sort into fields";
/// The per-row field label.
pub const ROW_LABEL: &str = "card";

const HELP: &str = "Paste ms1, mk1 or md1 cards here, one card per row, then press \
                    \"Sort into fields\": each card goes to the end of its own \
                    --ms1/--mk1/--md1 field. The rows are never part of the \
                    command themselves, and Run waits until they are sorted.";

/// The explicit Id of intake row `row` on form `cli:sub`.
pub fn row_id(cli: &str, sub: &str, row: usize) -> egui::Id {
    egui::Id::new("card_intake_row")
        .with(cli)
        .with(sub)
        .with(row)
}

fn refusal_id(cli: &str, sub: &str) -> egui::Id {
    egui::Id::new("card_intake_refusal").with(cli).with(sub)
}

/// The refusal shown under the button, if any (test oracle; never row text).
pub fn shown_refusal(ctx: &egui::Context, cli: &str, sub: &str) -> Option<String> {
    ctx.data(|d| d.get_temp::<String>(refusal_id(cli, sub)))
}

/// Drop egui's `TextEditState` (cursor + undo ring) for rows `from..to`.
fn forget_rows(ctx: &egui::Context, cli: &str, sub: &str, from: usize, to: usize) {
    ctx.data_mut(|d| {
        for i in from..to {
            d.remove::<egui::text_edit::TextEditState>(row_id(cli, sub, i));
        }
    });
}

/// Render the intake on `cli sub`, if that form has one.
pub fn render(ui: &mut egui::Ui, cli: &str, sub: &SubcommandSchema, state: &mut FormState) {
    if card_intake::targets_for(cli, sub.name).is_none() {
        return;
    }
    let ctx = ui.ctx().clone();
    let sub_name = sub.name;
    ui.separator();
    let mut add = false;
    ui.horizontal(|ui| {
        ui.label(HEADER).on_hover_text(HELP);
        ui.add(
            egui::Button::new("?")
                .small()
                .fill(egui::Color32::from_gray(96)),
        )
        .on_hover_text(HELP);
        if ui.button("+ add").clicked() {
            add = true;
        }
    });
    let rows = state
        .secret_widgets
        .entry(INTAKE_KEY.to_string())
        .or_insert_with(|| vec![SecretLineEdit::new()]);
    if add {
        rows.push(SecretLineEdit::new());
        forget_rows(&ctx, cli, sub_name, rows.len() - 1, rows.len());
    }
    let n = rows.len();
    let mut remove: Option<usize> = None;
    let mut edited = false;
    for (i, row) in rows.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            edited |= row.show_with_id(ui, ROW_LABEL, HELP, row_id(cli, sub_name, i));
            if n > 1 && ui.button("✕").clicked() {
                remove = Some(i);
            }
        });
    }
    if let Some(i) = remove {
        let mut gone = rows.remove(i);
        gone.zeroize();
        // Every row from `i` on now sits at a new Id: drop their edit state,
        // and any reveal latch, so nothing is inherited.
        forget_rows(&ctx, cli, sub_name, i, n);
        clear_revealed_field(&ctx);
    }
    // A refusal names a row number: once the rows change it may name the
    // wrong one, so it goes (review M3).
    if add || edited || remove.is_some() {
        ctx.data_mut(|d| d.remove::<String>(refusal_id(cli, sub_name)));
    }
    if ui.button(SORT_LABEL).clicked() {
        let n = state.secret_widgets.get(INTAKE_KEY).map_or(0, Vec::len);
        match card_intake::sort_into_fields(cli, sub, state) {
            Ok(_) => {
                forget_rows(&ctx, cli, sub_name, 0, n);
                clear_revealed_field(&ctx);
                ctx.data_mut(|d| d.remove::<String>(refusal_id(cli, sub_name)));
            }
            Err(r) => {
                ctx.data_mut(|d| d.insert_temp(refusal_id(cli, sub_name), r.to_string()));
            }
        }
        ctx.request_repaint();
    }
    if let Some(r) = shown_refusal(&ctx, cli, sub_name) {
        ui.colored_label(
            egui::Color32::from_rgb(200, 60, 60),
            format!("Sort refused — {r}"),
        );
    }
}
