//! The egui rows of the "Cards (any kind)" intake
//! (`design/SPEC_gui_positional_intake.md` §2, §4). The model and the sort
//! are egui-free, in [`crate::form::card_intake`].
//!
//! Every row uses a seed-visible [`SecretLineEdit`] even before a card prefix
//! is complete. These fields use secret handling regardless of prefix, with
//! an explicit per-(form, row) Id so that on Sort and on ✖ this module can drop
//! egui's `TextEditState` for those Ids. That state's undo ring holds `String`
//! snapshots of what was typed; dropping it stops a later row at the same
//! index from Ctrl+Z-ing old text back. The freed snapshots are not scrubbed
//! (FOLLOWUPS `gui-secret-buffer-allocator-residue`).

use eframe::egui;

use crate::form::card_intake::{self, INTAKE_KEY};
use crate::form::card_paste;
use crate::form::secret_file::{self, LoadKey};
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

/// The "Load from file…" key of intake row `row` on form `cli:sub`.
pub fn load_key(cli: &str, sub: &str, row: usize) -> LoadKey {
    LoadKey::new(cli, sub, INTAKE_KEY, row)
}

/// Drop egui's `TextEditState` (cursor + undo ring) and any pending load for
/// rows `from..to`.
fn forget_rows(ctx: &egui::Context, cli: &str, sub: &str, from: usize, to: usize) {
    ctx.data_mut(|d| {
        for i in from..to {
            d.remove::<egui::text_edit::TextEditState>(row_id(cli, sub, i));
        }
    });
    for i in from..to {
        card_paste::forget(ctx, row_id(cli, sub, i));
        secret_file::forget(ctx, &load_key(cli, sub, i));
    }
}

/// Forget the first `rows` rows and the sort refusal (the form was cleared).
pub fn forget(ctx: &egui::Context, cli: &str, sub: &str, rows: usize) {
    forget_rows(ctx, cli, sub, 0, rows);
    ctx.data_mut(|d| d.remove::<String>(refusal_id(cli, sub)));
}

/// Render the intake on `cli sub`, if that form has one.
pub fn render(ui: &mut egui::Ui, cli: &str, sub: &SubcommandSchema, state: &mut FormState) {
    if card_intake::targets_for(cli, sub.name).is_none() {
        return;
    }
    let ctx = ui.ctx().clone();
    let sub_name = sub.name;
    // SPEC_gui_secret_from_file §3.2: while a load is pending on the form,
    // "+ add", ✖ and Sort are disabled.
    let load_busy = secret_file::pending_on_form(&ctx, cli, sub_name);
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
        if ui.add_enabled(!load_busy, egui::Button::new("+ add")).clicked() {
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
    let mut loaded = false;
    let mut pasted = None;
    for (i, row) in rows.iter_mut().enumerate() {
        let lk = load_key(cli, sub_name, i);
        if secret_file::poll_into_line(ui, &lk, row) {
            // The row renders under `row_id`, not the load key's Id: drop that
            // Id's edit state and latch too (§3.7).
            let id = row_id(cli, sub_name, i);
            ctx.data_mut(|d| d.remove::<egui::text_edit::TextEditState>(id));
            if crate::form::secret_widget::revealed_field(&ctx) == Some(id) {
                clear_revealed_field(&ctx);
            }
            loaded = true;
        }
        let id = row_id(cli, sub_name, i);
        if !load_busy {
            let more = card_paste::take(ui, id, row.is_empty(), card_paste::INTAKE);
            if !more.is_empty() {
                pasted = Some((i, more));
            }
        }
        ui.horizontal(|ui| {
            edited |= row.show_with_id(ui, ROW_LABEL, HELP, row_id(cli, sub_name, i), false);
            secret_file::button(ui, &lk, ROW_LABEL, "", row.bytes());
            if n > 1 && ui.add_enabled(!load_busy, egui::Button::new("✖")).clicked() {
                remove = Some(i);
            }
        });
        secret_file::note(ui, &lk, "", row.bytes());
        card_paste::note(ui, id);
    }
    if let Some((i, more)) = pasted {
        for (k, v) in more.iter().enumerate() {
            rows.insert(i + 1 + k, SecretLineEdit::from_text(v));
        }
        forget_rows(&ctx, cli, sub_name, i + 1, rows.len());
        card_paste::raise_paste_notice(&ctx, &more);
        edited = true;
        ctx.request_repaint();
    } else if let Some(i) = remove {
        let mut gone = rows.remove(i);
        gone.zeroize();
        // Every row from `i` on now sits at a new Id: drop their edit state,
        // and any reveal latch, so nothing is inherited.
        forget_rows(&ctx, cli, sub_name, i, n);
        clear_revealed_field(&ctx);
    }
    // A loaded row clears the sort refusal, as an edit does.
    edited |= loaded;
    // A refusal names a row number: once the rows change it may name the
    // wrong one, so it goes (review M3).
    if add || edited || remove.is_some() {
        ctx.data_mut(|d| d.remove::<String>(refusal_id(cli, sub_name)));
    }
    if ui
        .add_enabled(!load_busy, egui::Button::new(SORT_LABEL))
        .clicked()
    {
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
