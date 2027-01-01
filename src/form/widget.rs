//! Per-FlagKind widget renderer (SPEC §6, §B.3).
//!
//! Each `render_*` function takes an `egui::Ui` reference plus a mutable
//! `FlagValue` slot and draws the appropriate input. Phase 2 ships the
//! function surface; Phase 4 wires them into the eframe app loop and
//! Phase 5 layers conditional-visibility on top.
//!
//! manual-gui v1.0 (G-P2.2): `render` + `render_with_dispatch` gained
//! `tab` + `subcommand` parameters so the per-flag `?` help-icon button
//! can compose `url::manual_url_for_flag(tab, sub, flag.name)`. SPEC §2.4
//! render-site contract: the per-flag button MUST live inside this body
//! so the P1.4 kittest probe (`harness.query_by_label("?")` against a
//! single `render_with_dispatch` call) can locate it.

use std::collections::BTreeSet;

use eframe::egui;

use crate::app::CliTab;
use crate::form::card_paste;
use crate::form::secret_file::{self, LoadKey};
use crate::help::url;
use crate::schema::{
    FlagKind, FlagSchema, FlagValue, FormState, NumberMax, TaggedOrIndexedValue, TimestampValue,
};

// P1 `gui`-feature split: the egui-free default/placeholder resolvers moved
// to the non-gated `flag_defaults` module (the emit-mode's single source of
// truth — SPEC §3 / n-R4-1). Re-exported so this module's call sites + the
// existing `widget::default_flag_value_for*` paths keep resolving.
pub use crate::form::flag_defaults::{default_flag_value_for, default_flag_value_for_flag};

/// v0.32.0 (node-tree builder SPEC §2.2, R0-r1 M2) — the empty-value →
/// display-label mapping, extracted from the v0.30.0 inline two-liner in
/// the Dropdown render arm (which maps the `""` UNSET sentinel to
/// `"(none)"`) so the tree form's kind picker (`"(choose…)"`) calls the
/// SAME helper. DISPLAY-ONLY: the stored/emitted value stays `value`.
pub fn display_or(label: &str, value: &str) -> String {
    if value.is_empty() {
        label.to_string()
    } else {
        value.to_string()
    }
}

/// True iff `flag` is one of the Dropdown / NodeValueComposite /
/// TaggedOrIndexed / `repeating: true` shapes that earn a `?` help-icon
/// button per §1.6 Option C. Per §2.4 the button links to the flag
/// anchor (`manual_url_for_flag`), not per-variant.
fn needs_help_icon(flag: &FlagSchema) -> bool {
    matches!(
        flag.kind,
        FlagKind::Dropdown(_)
            | FlagKind::NodeValueComposite(_)
            | FlagKind::TaggedOrIndexed(_)
            | FlagKind::SeatRow(_)
    ) || flag.repeating
}

/// Render the per-flag `?` help-icon button if `flag` is one of the four
/// shapes that earn one. The button's label is the ASCII U+003F `?`
/// character (NOT fullwidth `？` U+FF1F or emoji `❓` U+2753 — the P1.4
/// kittest `harness.query_by_label("?")` is byte-exact). Click triggers
/// `ctx.open_url(OpenUrl::new_tab(url::manual_url_for_flag(...)))`.
fn render_help_icon(ui: &mut egui::Ui, tab: CliTab, subcommand: &str, flag: &FlagSchema) {
    if !needs_help_icon(flag) {
        return;
    }
    let btn = egui::Button::new("?")
        .small()
        .fill(egui::Color32::from_gray(96));
    if ui.add(btn).clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(
            url::manual_url_for_flag(tab, subcommand, flag.name),
        ));
    }
}

/// Render the widget for `flag`, dispatching secret-class flags
/// (`secrets::flag_is_secret(flag) && FlagKind::Text`) to the
/// `SecretLineEdit` widget owned by `state.secret_widgets`, and non-secret
/// flags to the existing [`render`] FlagValue-based path (SPEC §3 / B.1).
///
/// The secret path does NOT write to `state.values`; the secret buffer
/// lives in `state.secret_widgets[flag.name]` and is consumed by
/// `assemble_argv` via the secret-flag branch. This preserves the
/// never-persist invariant by type — `secret_widgets` is `#[serde(skip)]`.
///
/// `tab` + `subcommand` are the call-site context passed through to the
/// per-flag `?` help-icon (G-P2.2 / §2.4 render-site contract). For the
/// secret path here, the icon only renders if the secret flag is itself
/// repeating (e.g., `--ms1`); FlagKind::Text non-repeating secret flags
/// are tooltip-only.
pub fn render_with_dispatch(
    ui: &mut egui::Ui,
    tab: CliTab,
    subcommand: &str,
    flag: &FlagSchema,
    state: &mut FormState,
    disabled_options: &[String],
) {
    if crate::secrets::flag_is_secret(flag) && matches!(flag.kind, FlagKind::Text) {
        // v0.31.1 (repeating-secrets SPEC §1): the secret branch splits on
        // `flag.repeating`. Scalar secrets keep byte-identical behavior
        // (one widget = the 1-element vec); repeating secrets mirror the
        // v0.30.0 non-secret repeating UX (header + per-row SecretLineEdit
        // + per-row ✖ + "+ add"), with the rows living in `secret_widgets`
        // — NEVER `state.values` — so the never-persist invariant stays
        // TYPE-level (#[serde(skip)]).
        if !flag.repeating {
            // Scalar (non-repeating) secret: one widget = vec[0], with its
            // "Load from file…" control (SPEC_gui_secret_from_file §3.2).
            let key = LoadKey::new(tab.bin_name(), subcommand, flag.name, 0);
            let restored = state.restored;
            let rows = state
                .secret_widgets
                .entry(flag.name.to_string())
                .or_insert_with(|| vec![crate::form::secret_widget::SecretLineEdit::default()]);
            if rows.is_empty() {
                // Defensive: an externally-inserted empty vec must not
                // panic the render (e.g. test-constructed state).
                rows.push(crate::form::secret_widget::SecretLineEdit::default());
            }
            let w = &mut rows[0];
            secret_file::poll_into_line(ui, &key, w);
            ui.horizontal(|ui| {
                w.show_with_id(
                    ui,
                    flag.name,
                    flag.help,
                    key.field_id(),
                    crate::secrets::flag_is_passphrase(flag),
                );
                secret_file::button(ui, &key, flag.name, "", w.bytes());
                render_help_icon(ui, tab, subcommand, flag);
                if flag.required {
                    ui.colored_label(egui::Color32::from_rgb(220, 60, 60), "*");
                }
            });
            secret_file::note(ui, &key, "", w.bytes());
            // An empty passphrase is a valid one, of another wallet.
            if restored && w.is_empty() && crate::secrets::flag_is_passphrase(flag) {
                ui.colored_label(ui.visuals().warn_fg_color, NOT_SAVED);
            }
            return;
        }

        // Repeating secret (--ms1 on verify-bundle/import-wallet; --share
        // on slip39-combine/ms-shares-combine). Mirrors render_repeating's
        // layout, adapted to the secret_widgets rows:
        //   - Header row ALWAYS: label + `?` (repeating flags qualify per
        //     needs_help_icon) + required marker + "+ add" (appends an
        //     empty SecretLineEdit).
        //   - Per-frame required-seed (the v0.30.0 rule applied to the
        //     vec): an empty vec for a REQUIRED repeating secret flag
        //     seeds ONE empty widget (--share sites are required); optional
        //     (--ms1) seeds none. Removing the last required row respawns
        //     it next frame — intended.
        //   - One secret TextEdit per row + per-row ✖ (collect-then-apply;
        //     egui's positional auto-IDs keep the rows distinct — no salt
        //     work needed). Empty rows emit nothing (assembler-side guard).
        // While a load is pending on this form, "+ add" and ✖ are disabled
        // so no row moves under it (SPEC_gui_secret_from_file §3.2).
        let load_busy = secret_file::pending_on_form(ui.ctx(), tab.bin_name(), subcommand);
        let restored = state.restored;
        let rows = state.secret_widgets.entry(flag.name.to_string()).or_default();
        ui.horizontal(|ui| {
            ui.label(flag.name).on_hover_text(flag.help);
            render_help_icon(ui, tab, subcommand, flag);
            if flag.required {
                ui.colored_label(egui::Color32::from_rgb(220, 60, 60), "*");
            }
            if ui.add_enabled(!load_busy, egui::Button::new("+ add")).clicked() {
                rows.push(crate::form::secret_widget::SecretLineEdit::new());
                let key = LoadKey::new(tab.bin_name(), subcommand, flag.name, rows.len() - 1);
                secret_file::forget(ui.ctx(), &key);
            }
        });
        if flag.required && rows.is_empty() {
            rows.push(crate::form::secret_widget::SecretLineEdit::new());
        }
        if restored && rows.iter().all(|w| w.is_empty()) {
            ui.colored_label(ui.visuals().warn_fg_color, NOT_SAVED);
        }
        let by_place = crate::form::invocation::empty_row_is_a_value(
            tab.bin_name(),
            subcommand,
            flag.name,
        );
        if by_place && !rows.is_empty() {
            ui.weak(EMPTY_CARD_IS_WATCH_ONLY);
        }
        let mut remove_at: Option<usize> = None;
        let mut pasted = None;
        let paste = card_paste::card_rows(&paste_form(tab.bin_name(), subcommand), flag.name)
            .filter(|_| !load_busy);
        let n = rows.len();
        for (row_idx, w) in rows.iter_mut().enumerate() {
            let key = LoadKey::new(tab.bin_name(), subcommand, flag.name, row_idx);
            secret_file::poll_into_line(ui, &key, w);
            if let Some(rule) = paste {
                let more = card_paste::take(ui, key.field_id(), w.is_empty(), rule);
                if !more.is_empty() {
                    pasted = Some((row_idx, more));
                }
            }
            ui.horizontal(|ui| {
                // The header row owns the label/help chrome (the
                // render_repeating convention); rows render the secret
                // TextEdit only.
                if by_place {
                    ui.label(format!("card of @{row_idx}"));
                }
                w.show_with_id(
                    ui,
                    "",
                    "",
                    key.field_id(),
                    crate::secrets::flag_is_passphrase(flag),
                );
                secret_file::button(ui, &key, flag.name, "", w.bytes());
                if ui
                    .add_enabled(!load_busy, egui::Button::new("✖").small())
                    .on_hover_text("remove row")
                    .clicked()
                {
                    remove_at = Some(row_idx);
                }
            });
            secret_file::note(ui, &key, "", w.bytes());
            card_paste::note(ui, key.field_id());
        }
        let key = |r| LoadKey::new(tab.bin_name(), subcommand, flag.name, r);
        if let Some((i, more)) = pasted {
            insert_secret_rows(ui.ctx(), rows, i, &more, &key);
        } else if let Some(i) = remove_at {
            let mut gone = rows.remove(i);
            gone.zeroize();
            // Every row from `i` on moved up one position.
            for r in i..n {
                secret_file::forget(ui.ctx(), &key(r));
                card_paste::forget(ui.ctx(), key(r).field_id());
            }
        }
        return;
    }

    // v0.37.0: a secret Boolean is a `*-stdin` toggle the assembler
    // SUPPRESSES (the GUI runner has no stdin channel to feed it —
    // invocation.rs's secret-branch `continue`). Render it DISABLED so the
    // dead control isn't a lie (user decision: grey out, not emit). This
    // predicate is EXACTLY the assembler's suppressed set
    // (flag_is_secret && Boolean → no emit; verified the only secret
    // non-Text/non-Composite kind), so render and emit cannot drift —
    // pinned by the converse-closure invariant test. No state.values
    // writeback (early return) — the flag stays absent from argv, matching
    // the suppression.
    if crate::secrets::flag_is_secret(flag) && matches!(flag.kind, FlagKind::Boolean) {
        ui.horizontal(|ui| {
            let mut unchecked = false;
            // Label the checkbox ITSELF so kittest `get_by_label` targets
            // the CheckBox node (the tree_form.rs Validate-button precedent).
            ui.add_enabled(false, egui::Checkbox::new(&mut unchecked, flag.name))
                .on_hover_text(
                    "stdin toggles can't be driven from the GUI (no stdin channel) — \
                     type the value in the inline field, or run the CLI directly",
                );
            render_help_icon(ui, tab, subcommand, flag);
        });
        return;
    }

    // Brian 2026-11-30: a confirm-gated override renders its own checkbox
    // and dialog; only the dialog's Allow button turns it on.
    if crate::form::invocation::is_confirm_gated_flag(flag.name) {
        render_confirm_gated(ui, tab, subcommand, flag, state);
        return;
    }

    // v0.30.0 SPEC §3: NON-secret repeating flags get the generic
    // multi-row widget (header + N rows + per-row remove + "+ add").
    // The branch order is load-bearing: the secret check above runs FIRST,
    // so secret repeating flags (import-wallet --ms1, --share) route to
    // the per-row secret widget above (v0.31.1), keeping their buffers in
    // `secret_widgets` rather than `state.values`.
    if flag.repeating {
        render_repeating(ui, tab, subcommand, flag, state, disabled_options, None);
        return;
    }

    // Non-secret path: look up FlagValue from state.values, render via
    // the existing FlagValue-based renderer, then write back. The Number
    // widget reads state.slot_count() via the NumberMax::FromSlotCount
    // resolve; the Dropdown widget consumes `disabled_options` directly
    // (extracted upstream from the vis map's DisableOptions entries for
    // this flag — orthogonal to the primary first-rule-wins Visibility
    // which decorates the label).
    //
    // v0.10.0 B.3 (D31): when the flag has a schema-declared `default_value`
    // (mirrored from the toolkit v5 schema), we consult that single source
    // of truth via `default_flag_value_for_flag(flag)`. Pre-v0.10.0 the
    // Dropdown widget seeded `opts[0]` which only coincidentally matched
    // the toolkit's default (fragile across schema reorderings).
    let idx = state.values.iter().position(|(k, _)| k == flag.name);
    let mut value = match idx {
        Some(i) => state.values[i].1.clone(),
        None => default_flag_value_for_flag(flag),
    };
    render(ui, tab, subcommand, flag, &mut value, state, disabled_options);
    match idx {
        Some(i) => {
            // The previous value is zeroized, not just dropped (§3.7, I3).
            write_back(&mut state.values[i].1, value);
        }
        None => state.values.push((flag.name.to_string(), value)),
    }
}

/// Store `new` in `slot` and return the previous value with its string
/// arms (`Text`, `Dropdown`, `Path`, `NodeValueComposite`) already zeroized
/// (`SPEC_gui_secret_from_file` §3.7, I3/N7). A plain assignment would drop
/// the previous value's buffers unscrubbed every frame; `FlagValue` has no
/// `Drop` (it would forbid moving fields out of it across the crate). Callers
/// drop the result.
pub fn write_back(slot: &mut FlagValue, new: FlagValue) -> FlagValue {
    let mut old = std::mem::replace(slot, new);
    zeroize_flag_value(&mut old);
    old
}

/// Zeroize the string-bearing arms of `v` in place.
pub fn zeroize_flag_value(v: &mut FlagValue) {
    use zeroize::Zeroize;
    match v {
        FlagValue::Text(s) | FlagValue::Dropdown(s) | FlagValue::Path(s) => s.zeroize(),
        FlagValue::NodeValueComposite { node, value } => {
            node.zeroize();
            value.zeroize();
        }
        _ => {}
    }
}

/// `"<cli> <subcommand argv tokens>"`, as the field tables name a form.
fn paste_form(bin: &str, sub: &str) -> String {
    format!("{bin} {}", crate::form::invocation::subcommand_tokens(sub).join(" "))
}

/// Put pasted secret values into new rows after row `i`. The rows after them
/// move down: their editor state and any load belong to other places now.
fn insert_secret_rows(
    ctx: &egui::Context,
    rows: &mut Vec<crate::form::secret_widget::SecretLineEdit>,
    i: usize,
    more: &[zeroize::Zeroizing<String>],
    key: &dyn Fn(usize) -> LoadKey,
) {
    for (n, v) in more.iter().enumerate() {
        rows.insert(i + 1 + n, crate::form::secret_widget::SecretLineEdit::from_text(v));
    }
    for r in i + 1..rows.len() {
        secret_file::forget(ctx, &key(r));
        crate::form::secret_widget::discard_editor_state(ctx, key(r).field_id());
        card_paste::forget(ctx, key(r).field_id());
    }
    card_paste::raise_paste_notice(ctx, more);
    ctx.request_repaint();
}

/// Use a descriptive label without changing the CLI argument or its editor id.
pub fn positional_label(bin: &str, sub: &str, name: &'static str) -> &'static str {
    match (bin, sub, name) {
        ("md", "address", "phrases") => "md1 policy cards",
        _ => name,
    }
}

/// Render a PUBLIC positional: one box, or for a repeating one a box for each
/// value, with ✖ beside each of several and "+ add" once the first holds a
/// value. A private key pasted here is shown as typed (FIX seed-visible R1),
/// never saved, and Run refuses it.
pub fn render_public_positional(
    ui: &mut egui::Ui,
    bin: &str,
    sub: &str,
    pos: &crate::schema::PositionalArgSchema,
    label: &str,
    values: &mut Vec<String>,
) {
    if values.is_empty() {
        values.push(String::new());
    }
    let id = |r: usize| text_box_id(bin, sub, pos.name, Some(r));
    let rule = card_paste::card_rows(&paste_form(bin, sub), &format!("<{}>", pos.name))
        .filter(|_| pos.repeating);
    let shown = if pos.repeating { values.len() } else { 1 };
    let mut pasted = None;
    let mut remove = None;
    for (r, value) in values.iter_mut().enumerate().take(shown) {
        if let Some(rule) = rule {
            let more = card_paste::take(ui, id(r), value.is_empty(), rule);
            if !more.is_empty() {
                pasted = Some((r, more));
            }
        }
        ui.horizontal(|ui| {
            ui.label(label);
            let mut edit = egui::TextEdit::singleline(value).id(id(r));
            if (bin, pos.name) == ("md", "template") {
                edit = template_example(ui, edit);
            }
            if ui.add(edit).changed()
                && !crate::secrets::judge_positional(&paste_form(bin, sub), pos.name, value).is_public()
            {
                crate::form::secret_widget::clear_private_undo(ui.ctx(), id(r));
            }
            if shown > 1 && ui.button("✖").clicked() {
                remove = Some(r);
            }
        });
        card_paste::note(ui, id(r));
    }
    let from = if let Some((r, more)) = pasted {
        for (n, v) in more.iter().enumerate() {
            values.insert(r + 1 + n, v.to_string());
        }
        r + 1
    } else if let Some(r) = remove {
        zeroize::Zeroize::zeroize(&mut values.remove(r));
        r
    } else {
        if pos.repeating && !values[0].is_empty() && ui.button(format!("+ add {}", pos.name)).clicked() {
            values.push(String::new());
        }
        return;
    };
    for r in from..=values.len() {
        crate::form::secret_widget::discard_editor_state(ui.ctx(), id(r));
        card_paste::forget(ui.ctx(), id(r));
    }
    ui.ctx().request_repaint();
}

/// Render a SECRET positional's rows (v0.34.0 audit I5): per-row
/// `SecretLineEdit`s stored under the `"positional:<name>"` key (type-level
/// never-persist; the assembler reads the same key), each with its
/// "Load from file…" control (`SPEC_gui_secret_from_file` §3.2). A repeating
/// positional gets a ✖ per row (while it has more than one) and
/// "+ add <name>"; both are disabled while a load is pending on the form.
/// The app window and the faithfulness harness both call this.
pub fn render_secret_positional(
    ui: &mut egui::Ui,
    bin: &str,
    sub: &str,
    pos: &crate::schema::PositionalArgSchema,
    label: &str,
    state: &mut FormState,
) {
    let field = format!("positional:{}", pos.name);
    let load_busy = secret_file::pending_on_form(ui.ctx(), bin, sub);
    let rows = state
        .secret_widgets
        .entry(field.clone())
        .or_insert_with(|| vec![crate::form::secret_widget::SecretLineEdit::new()]);
    let mut remove: Option<usize> = None;
    let mut pasted = None;
    let paste = card_paste::card_rows(&paste_form(bin, sub), &format!("<{}>", pos.name))
        .filter(|_| !load_busy);
    let n = rows.len();
    for (ri, row) in rows.iter_mut().enumerate() {
        let lk = LoadKey::new(bin, sub, &field, ri);
        secret_file::poll_into_line(ui, &lk, row);
        if let Some(rule) = paste {
            let more = card_paste::take(ui, lk.field_id(), row.is_empty(), rule);
            if !more.is_empty() {
                pasted = Some((ri, more));
            }
        }
        ui.horizontal(|ui| {
            row.show_with_id(ui, label, pos.help, lk.field_id(), false);
            secret_file::button(ui, &lk, pos.name, "", row.bytes());
            if pos.repeating
                && n > 1
                && ui.add_enabled(!load_busy, egui::Button::new("✖")).clicked()
            {
                remove = Some(ri);
            }
        });
        secret_file::note(ui, &lk, "", row.bytes());
        card_paste::note(ui, lk.field_id());
    }
    let key = |r| LoadKey::new(bin, sub, &field, r);
    if let Some((i, more)) = pasted {
        insert_secret_rows(ui.ctx(), rows, i, &more, &key);
    } else if let Some(ri) = remove {
        let mut removed = rows.remove(ri);
        removed.zeroize();
        // Every row from `ri` on moved up one position.
        for r in ri..n {
            secret_file::forget(ui.ctx(), &key(r));
            card_paste::forget(ui.ctx(), key(r).field_id());
        }
    }
    if pos.repeating
        && ui
            .add_enabled(!load_busy, egui::Button::new(format!("+ add {}", pos.name)))
            .clicked()
    {
        rows.push(crate::form::secret_widget::SecretLineEdit::new());
        secret_file::forget(ui.ctx(), &LoadKey::new(bin, sub, &field, rows.len() - 1));
    }
}

/// v0.31.0 (archetype forms SPEC §4, R0-r1 M4 + R0-r2 m2) — named seam for
/// the repeating-header annotation. Carries BOTH the display label (e.g.
/// `"(min 2)"` for key-repeatable params, `"(exactly 1)"` for the C1
/// non-repeatable-with-surplus-rows arm) AND the add-suppression bit — one
/// seam serves both arms. `None` (every pre-v0.31.0 caller) renders the
/// header byte-unchanged.
pub(crate) struct RepeatAnnotation {
    /// Header label rendered after the required marker (weak text).
    pub label: String,
    /// When true the "+ add" button is suppressed (the C1 arm: surplus
    /// rows stay visible and removable, but no new rows can be added).
    pub suppress_add: bool,
}

/// v0.30.0 SPEC §3 — generic multi-row widget for NON-secret repeating
/// flags (`--key`, `--recovery-key`, `--allow`, `--md1`, `--cosigner`,
/// `--to`, `--group`, `--add-path`, `--target-address`, …; `--slot` keeps
/// its dedicated SlotEditor branch in main.rs). The argv assembler already
/// emits every matching `state.values` row for `flag.repeating`
/// (invocation.rs); this widget closes the render-side gap (pre-v0.30.0,
/// `render_with_dispatch` rendered at most ONE row per flag name).
///
/// Layout:
///   - Header row (R0-r1 I5) renders REGARDLESS of row count: flag label +
///     `?` help icon + required marker + "+ add" button — zero rows must
///     not make the flag invisible or drop the help affordance.
///   - One widget row per `(k, v)` entry in `state.values` with
///     `k == flag.name`, each with a per-row remove button. Remove-intents
///     are collected during the loop and applied AFTER it (R0-r1 M7 — the
///     existing `transition` pattern; mutating `state.values` mid-iteration
///     is a borrow error).
///   - Seed rule (R0-r1 C2 / R0-r3 M-i): ANY render observing zero rows for
///     a REQUIRED repeating flag seeds one row with
///     `default_flag_value_for_flag(flag)` — convert `--to` keeps seeding
///     `Dropdown("phrase")` exactly as the pre-v0.30.0 scalar path did, so
///     the default convert form stays runnable. Optional repeating flags
///     (`--key`/`--recovery-key`/`--allow`) seed NOTHING (never auto-emit
///     an allowance). Removing the LAST row of a required flag respawns it
///     next frame (the per-frame seed re-fires) — INTENDED (R0-r2 M-C):
///     a required flag always shows at least one row.
///   - "+ add" appends `add_row_value_for(&flag.kind)`: Text rows seed
///     `Text("")`; Dropdown rows seed `Dropdown("")` — NOT `opts[0]`
///     (R0-r1 I3: an added-but-untouched `--allow` row must emit NOTHING;
///     accidental emission of an allowance is a funds-safety opt-out).
///
/// v0.31.0: `pub(crate)` (was private) so `form/archetype_form.rs` can
/// render key params through the SAME widget with a header annotation
/// (R0-r2 m2); `annotation: None` keeps every v0.30.0 call site
/// byte-unchanged.
pub(crate) fn render_repeating(
    ui: &mut egui::Ui,
    tab: CliTab,
    subcommand: &str,
    flag: &FlagSchema,
    state: &mut FormState,
    disabled_options: &[String],
    annotation: Option<RepeatAnnotation>,
) {
    // A Path flag's rows carry Browse… buttons keyed by row POSITION. While
    // any row's dialog is open, "+ add" and ✖ are disabled, so no row moves
    // under a pending answer (an answer for row 1 must never land in the row
    // that slid into position 1). Removal/addition also forgets the moved
    // positions' Browse state, so nothing stale is inherited.
    let is_path = matches!(
        flag.kind,
        FlagKind::Path { .. } | FlagKind::SeatRow(crate::schema::SeatValue::Path)
    );
    let n_rows = state.values.iter().filter(|(k, _)| k == flag.name).count();
    let browse_busy = (is_path
        && crate::form::path_picker::flag_has_waiting_dialog(
            ui.ctx(),
            tab.bin_name(),
            subcommand,
            flag.name,
            n_rows,
        ))
        // A pending secret load on this form locks every row too (§3.2).
        || secret_file::pending_on_form(ui.ctx(), tab.bin_name(), subcommand);

    // Header row: label + `?` + required marker + optional annotation +
    // "+ add" (suppressible via the annotation — R0-r1 C1).
    ui.horizontal(|ui| {
        ui.label(flag.name).on_hover_text(flag.help);
        render_help_icon(ui, tab, subcommand, flag);
        if flag.required {
            ui.colored_label(egui::Color32::from_rgb(220, 60, 60), "*");
        }
        if let Some(ann) = &annotation {
            ui.weak(&ann.label);
        }
        let suppress_add = annotation.as_ref().is_some_and(|a| a.suppress_add);
        if !suppress_add && ui.add_enabled(!browse_busy, egui::Button::new("+ add")).clicked() {
            if is_path {
                // The new row takes position `n_rows`: start it clean.
                crate::form::path_picker::forget(
                    ui.ctx(),
                    crate::form::path_picker::field_id(
                        tab.bin_name(),
                        subcommand,
                        flag.name,
                        Some(n_rows),
                    ),
                );
            }
            state
                .values
                .push((flag.name.to_string(), add_row_value_for(&flag.kind)));
        }
    });

    if (tab, flag.name) == (CliTab::Md, "--key") {
        ui.weak(KEY_EXAMPLE);
    }

    // Per-frame required-row seed (see fn doc).
    let has_rows = state.values.iter().any(|(k, _)| k == flag.name);
    if flag.required && !has_rows {
        state
            .values
            .push((flag.name.to_string(), default_flag_value_for_flag(flag)));
    }

    // Render every matching row. `row_idx` (0-based position among THIS
    // flag's rows) is threaded into the egui ID salts (R0-r1 I4 — N
    // same-name rows sharing a ComboBox ID is the v0.1.1 popup-state-leak
    // bug class); `i` is the absolute `state.values` index used for
    // write-back + removal.
    let indices: Vec<usize> = state
        .values
        .iter()
        .enumerate()
        .filter(|(_, (k, _))| k == flag.name)
        .map(|(i, _)| i)
        .collect();
    let mut remove_at: Option<(usize, usize)> = None;
    let mut pasted = None;
    let id = |r: usize| text_box_id(tab.bin_name(), subcommand, flag.name, Some(r));
    let paste = card_paste::card_rows(&paste_form(tab.bin_name(), subcommand), flag.name)
        .filter(|_| matches!(flag.kind, FlagKind::Text) && !browse_busy);
    for (row_idx, &i) in indices.iter().enumerate() {
        let mut value = state.values[i].1.clone();
        if let (Some(rule), FlagValue::Text(s)) = (paste, &value) {
            let more = card_paste::take(ui, id(row_idx), s.is_empty(), rule);
            if !more.is_empty() {
                pasted = Some((i, row_idx, more));
            }
        }
        ui.horizontal(|ui| {
            render_row(
                ui,
                tab,
                subcommand,
                flag,
                &mut value,
                state,
                disabled_options,
                Some(row_idx),
            );
            if ui
                .add_enabled(!browse_busy, egui::Button::new("✖").small())
                .on_hover_text("remove row")
                .clicked()
            {
                remove_at = Some((i, row_idx));
            }
        });
        write_back(&mut state.values[i].1, value);
        card_paste::note(ui, id(row_idx));
    }
    if let Some((i, row_idx, more)) = pasted {
        for (n, v) in more.iter().enumerate() {
            let row = (flag.name.to_string(), FlagValue::Text(v.to_string()));
            state.values.insert(i + 1 + n, row);
        }
        for r in row_idx + 1..indices.len() + more.len() {
            crate::form::secret_widget::discard_editor_state(ui.ctx(), id(r));
            card_paste::forget(ui.ctx(), id(r));
        }
        ui.ctx().request_repaint();
    } else if let Some((i, row_idx)) = remove_at {
        let (_, mut gone) = state.values.remove(i);
        zeroize_flag_value(&mut gone);
        // The rows after it move up one place: no row takes over the cursor or
        // the undo history of another.
        for r in row_idx..indices.len() {
            crate::form::secret_widget::discard_editor_state(ui.ctx(), id(r));
            card_paste::forget(ui.ctx(), id(r));
        }
        if is_path {
            // Every row from `row_idx` on moved up one position.
            for r in row_idx..indices.len() {
                crate::form::path_picker::forget(
                    ui.ctx(),
                    crate::form::path_picker::field_id(
                        tab.bin_name(),
                        subcommand,
                        flag.name,
                        Some(r),
                    ),
                );
            }
        }
    }
}

/// v0.30.0 SPEC §3 — the "+ add" row seed. Text rows seed empty;
/// Dropdown rows seed `Dropdown("")` rather than
/// `default_flag_value_for`'s `opts[0]` (R0-r1 I3): `emit_one` skips an
/// empty Dropdown, so an added-but-untouched row emits NOTHING — on
/// `--allow`, accidental emission of `opts[0]` would be a silent
/// funds-safety opt-out. Other kinds fall through to the kind-only
/// default (`Unset` for Number/Range/Timestamp/TaggedOrIndexed).
fn add_row_value_for(kind: &FlagKind) -> FlagValue {
    match kind {
        FlagKind::Dropdown(_) => FlagValue::Dropdown(String::new()),
        other => default_flag_value_for(other),
    }
}

// `default_flag_value_for` + `default_flag_value_for_flag` moved to the
// non-gated `crate::form::flag_defaults` module in the P1 `gui`-feature split
// (re-exported at the top of this module). The emit-mode reuses them as the
// single source of truth for a flag's default/placeholder.

/// v0.6.0 P3: kind-specific seeded value used when the user clicks the
/// `Set` affordance on an Unset numeric/range/timestamp/tagged widget. Always
/// returns a concrete (non-Unset) value for the four Unset-default kinds.
/// For non-Unset-default kinds, returns the same value as
/// `default_flag_value_for` (idempotent — the widget would never call this
/// for an already-seeded kind in practice).
pub fn seeded_value_for(kind: &FlagKind) -> FlagValue {
    match kind {
        FlagKind::Number { min, .. } => FlagValue::Number(*min),
        FlagKind::Range => FlagValue::Range(0, 999),
        FlagKind::Timestamp => FlagValue::Timestamp(TimestampValue::Now),
        FlagKind::TaggedOrIndexed(tags) => FlagValue::TaggedOrIndexed(
            TaggedOrIndexedValue::Tag(
                tags.first().map(|s| (*s).to_string()).unwrap_or_default(),
            ),
        ),
        // For kinds without a natural Unset state, fall through to the
        // default — `default_flag_value_for` returns the same concrete value
        // it always did pre-P3 for these.
        other => default_flag_value_for(other),
    }
}

fn on_set(tab: CliTab, subcommand: &str, flag: &FlagSchema) -> FlagValue {
    // me sysw pack: start editing at the CLI's WORDS_DEFAULT. The lower
    // bound of two words is an explicit override, never an initial choice.
    if (tab, subcommand, flag.name) == (CliTab::Me, "sysw-pack", "--passphrase-words") {
        FlagValue::Number(12)
    } else {
        seeded_value_for(&flag.kind)
    }
}

/// Render the widget appropriate for `flag.kind`, mutating `value` in place.
///
/// `tab` + `subcommand` are passed through to the per-flag `?` help-icon
/// button (G-P2.2 / §2.4 render-site contract). The icon is rendered
/// inside the same `ui.horizontal` row as the flag label so the P1.4
/// kittest can find it via `harness.query_by_label("?")`.
///
/// v0.30.0: delegates to `render_row` with `row: None` — the scalar path
/// is byte-unchanged (same egui ID salts, same chrome). Repeating rows go
/// through `render_repeating` → `render_row(Some(row_idx))`.
pub fn render(
    ui: &mut egui::Ui,
    tab: CliTab,
    subcommand: &str,
    flag: &FlagSchema,
    value: &mut FlagValue,
    state: &FormState,
    disabled_options: &[String],
) {
    render_row(ui, tab, subcommand, flag, value, state, disabled_options, None);
}

/// The Id of a text box, from the field it belongs to and never from its place
/// on the screen: a box whose first character shows or hides other fields
/// keeps the keyboard (journey 2026-12-23 i8).
pub fn text_box_id(bin: &str, subcommand: &str, field: &str, row: Option<usize>) -> egui::Id {
    egui::Id::new(("gui_text_box", bin, subcommand, field, row.unwrap_or(0)))
}

/// What an empty md template box shows (journey 2026-12-23 i9).
pub const TEMPLATE_EXAMPLE: &str = "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))";

/// The largest threshold a number bounded by the keys entered so far takes.
const MOST_KEYS: i64 = 20;
/// Shown beside such a number while it is above the keys entered so far.
pub const THRESHOLD_ABOVE_KEYS: &str =
    "More signatures than keys: add the missing keys or lower the threshold.";
/// Shown beside such a number while it is 1 and there are several keys.
pub const ONE_KEY_SPENDS: &str = "Any one of these keys alone can spend.";
/// The same beside `--recovery-threshold`.
pub const ONE_RECOVERY_KEY_SPENDS: &str =
    "After the delay, any one of these keys alone can spend.";
/// Shown beside a taproot internal key that is a cosigner's (BIP-341: the
/// internal key spends by itself).
pub fn internal_key_spends(n: u8) -> String {
    format!("Key @{n} alone can spend, whatever the threshold. Choose nums to always need the threshold.")
}

/// At an empty passphrase, card or share field of a form that came back from
/// the draft (promise hunt 2026-12-24 F2).
pub const NOT_SAVED: &str = "Not saved over a restart: enter it again if you need it.";

/// Above the `--ms1` rows of a tool that counts them by their place.
pub const EMPTY_CARD_IS_WATCH_ONLY: &str =
    "One row for each key, in order. Leave the row of a watch-only key empty.";

/// What stands at every md `--key` field.
pub const KEY_EXAMPLE: &str = "@0=xpub... : the number is the key's place in the template";

/// An md template box: the example in it, and room to read it.
pub fn template_example<'t>(ui: &egui::Ui, edit: egui::TextEdit<'t>) -> egui::TextEdit<'t> {
    edit.hint_text(TEMPLATE_EXAMPLE).desired_width(ui.available_width().min(480.0))
}

/// For an output file typed without a folder: where it will be written.
pub fn no_folder_note(value: &str) -> Option<String> {
    let bare = std::path::Path::new(value)
        .parent()
        .is_some_and(|d| d.as_os_str().is_empty());
    if value == "-" || !bare {
        return None;
    }
    let cwd = std::env::current_dir().ok()?;
    Some(format!("No folder given: the file goes to {}.", cwd.display()))
}

/// Per-row renderer behind [`render`] (v0.30.0 SPEC §3).
///
/// `row` semantics:
///   - `None` — the scalar (non-repeating) path. Behavior is byte-identical
///     to the pre-v0.30.0 `render`: per-flag chrome (label + `?` help icon +
///     required marker) renders here, and the egui ID salts keep the
///     two-element tuple shape (`("flag_dropdown", flag.name)`, …) so
///     existing egui widget state is not invalidated.
///   - `Some(row_idx)` — one row of a repeating flag. The header row in
///     `render_repeating` owns the chrome, so it is skipped here; the
///     ID salts gain the row index (`("flag_dropdown", flag.name, row_idx)`
///     — R0-r1 I4: N same-name rows sharing an ID is the v0.1.1
///     popup-state-leak bug class).
#[allow(clippy::too_many_arguments)]
fn render_row(
    ui: &mut egui::Ui,
    tab: CliTab,
    subcommand: &str,
    flag: &FlagSchema,
    value: &mut FlagValue,
    state: &FormState,
    disabled_options: &[String],
    row: Option<usize>,
) {
    // v0.6.0 P3 — transition sentinel for Unset ↔ seeded swaps. Mutating
    // *value mid-match would conflict with the destructured borrow inside
    // each arm; collect any swap intent here and apply it after the match.
    let mut transition: Option<FlagValue> = None;
    // A secret composite's load note goes under the row (§3.8).
    let mut composite_note: Option<(LoadKey, String, bool)> = None;
    ui.horizontal(|ui| {
        if row.is_none() {
            ui.label(flag.name).on_hover_text(flag.help);
            render_help_icon(ui, tab, subcommand, flag);
        }
        match (&flag.kind, &mut *value) {
            (FlagKind::Text, FlagValue::Text(s)) => {
                // Hint-text-defaults (SPEC §3.2): a schema-declared default
                // renders as an egui `hint_text` GHOST (painted only while
                // the buffer is empty — typing REPLACES, never appends; an
                // empty field means "the CLI applies its own default"). The
                // ghost is the LITERAL `default_value` string; the flag's
                // help tooltip carries semantics. No-default Text fields are
                // byte-unchanged. Precedent: `slot_editor.rs` path hint.
                //
                // A non-secret Text flag whose VALUE names a secret node
                // (`restore --from ms1=<card>`) is shown as typed (FIX
                // seed-visible R1: no mask, no eye); the explicit id keeps the
                // undo scrub keyed to this field. Only the undo history is
                // scrubbed for such a value.
                let form = format!("{} {}", tab.bin_name(), subcommand);
                let not_public = |v: &str| {
                    let v = FlagValue::Text(v.to_string());
                    let public = crate::secrets::judge_flag(&form, flag.name, &v).is_public();
                    if let FlagValue::Text(mut t) = v {
                        zeroize::Zeroize::zeroize(&mut t);
                    }
                    !public
                };
                // Check both sides of the edit. Deleting an invalid value also
                // puts its previous contents in the undo ring.
                let was_private = not_public(s);
                let ctx = ui.ctx().clone();
                let field_id = text_box_id(tab.bin_name(), subcommand, flag.name, row);
                let mut edit = egui::TextEdit::singleline(s).id(field_id);
                if let Some(d) = flag.default_value {
                    edit = edit.hint_text(d);
                } else if (tab, flag.name) == (CliTab::Md, "--template") {
                    edit = template_example(ui, edit);
                }
                ui.add(edit);
                if was_private || not_public(s) || crate::secrets::text_holds_private_key(s) {
                    crate::form::secret_widget::clear_private_undo(&ctx, field_id);
                }
            }
            // v0.6.0 P3: Number / Range / Timestamp / TaggedOrIndexed
            // initial-Unset state — render a `Set` affordance that opts the
            // user into a seeded numeric value. Pre-P3, the seeded default
            // shipped automatically and emitted as `--<flag> <min>` even when
            // untouched (bogus argv noise).
            (
                FlagKind::Number { .. }
                | FlagKind::Range
                | FlagKind::Timestamp
                | FlagKind::TaggedOrIndexed(_),
                FlagValue::Unset,
            ) => {
                if ui
                    .button("Set")
                    .on_hover_text("seed default + edit")
                    .clicked()
                {
                    transition = Some(on_set(tab, subcommand, flag));
                }
            }
            (FlagKind::Number { min, max }, FlagValue::Number(n)) => {
                let resolved_max = max.resolve(state);
                // A restored pre-bounds draft must never silently pick two
                // words. Preserve the invalid value until explicitly edited.
                let words = (tab, subcommand, flag.name)
                    == (CliTab::Me, "sysw-pack", "--passphrase-words");
                // A threshold bounded by the keys entered so far is never
                // lowered to them: 3 typed before the keys became 1, and the
                // keys added later made a 1-of-N wallet with exit 0. The tool
                // refuses a threshold above the number of keys.
                let by_keys = !matches!(max, NumberMax::Static(_));
                let top = if by_keys { resolved_max.max(MOST_KEYS) } else { resolved_max };
                ui.add(
                    egui::DragValue::new(&mut *n)
                        .range(*min..=top)
                        .clamp_existing_to_range(!words && !by_keys),
                );
                // "Set" puts 1 there and turns Run on. A slot may hold several
                // rows, so keys are counted by slot index. A greyed number is
                // not sent, and verify-bundle only checks a made wallet.
                let keys = match max {
                    NumberMax::FromSlotCount => state
                        .slots
                        .rows
                        .iter()
                        .map(|r| r.index)
                        .collect::<BTreeSet<_>>()
                        .len() as i64,
                    _ => resolved_max,
                };
                if by_keys && *n > keys {
                    ui.colored_label(ui.visuals().warn_fg_color, THRESHOLD_ABOVE_KEYS);
                }
                if by_keys && *n == 1 && keys > 1 && ui.is_enabled() && subcommand != "verify-bundle"
                {
                    // The recovery keys wait for a timelock.
                    let line = if flag.name == "--recovery-threshold" {
                        ONE_RECOVERY_KEY_SPENDS
                    } else {
                        ONE_KEY_SPENDS
                    };
                    ui.colored_label(ui.visuals().warn_fg_color, line);
                }
                if words && !(*min..=resolved_max).contains(n) {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        "Choose 2–24 words or clear to use 12.",
                    );
                }
                if ui.small_button("✖").on_hover_text("clear (Unset)").clicked() {
                    transition = Some(FlagValue::Unset);
                }
            }
            (FlagKind::Dropdown(opts), FlagValue::Dropdown(sel)) => {
                // v0.7.0 SPEC §6.10.4 v4 — `disabled_options` greys out the
                // listed option values + renders them non-selectable.
                // Orthogonal to the primary Visibility (which decorates the
                // label via Required/PinValue/etc and is consumed upstream
                // in main.rs's `add_enabled_ui` gate for Disabled). A flag
                // can simultaneously be Required (red asterisk on label) AND
                // have invalid Dropdown options greyed out (e.g., --scheme
                // when slot_count>=2 and no descriptor).
                //
                // v0.30.0 R0-r1 I4: repeating rows salt the row index in —
                // the scalar path keeps the 2-tuple salt byte-unchanged.
                let combo = match row {
                    Some(row_idx) => egui::ComboBox::from_id_salt((
                        "flag_dropdown",
                        flag.name,
                        row_idx,
                    )),
                    None => egui::ComboBox::from_id_salt(("flag_dropdown", flag.name)),
                };
                // v0.30.0 R0-r2 I-1 — empty-option display mapping: the ""
                // UNSET sentinel (ARCHETYPES[0]; also the "+ add" Dropdown
                // row seed) displays as "(none)" for BOTH the selected_text
                // and the popup row. DISPLAY-ONLY: the stored/emitted value
                // stays "" (`emit_one` / `is_at_default` / `has_value` all
                // key off the value). Without it the unset row is a ~4px
                // sliver and — with FormState persisted per subcommand and
                // no reset affordance — selecting an archetype once would
                // near-permanently trap the user out of `--spec`.
                // v0.32.0 R0-r1 M2: both display sites route through the
                // shared `display_or` helper (the tree form's kind picker
                // is the third caller, with "(choose…)").
                // DESIGN §B5: `ms hashlock --kind`'s unset row reads "(choose)".
                let unset_label = crate::schema::dropdown_unset_label(opts);
                let selected_label = display_or(unset_label, sel);
                combo
                    .selected_text(selected_label)
                    .show_ui(ui, |ui| {
                        for opt in *opts {
                            let is_disabled =
                                disabled_options.iter().any(|d| d == *opt);
                            let display = display_or(unset_label, opt);
                            ui.add_enabled_ui(!is_disabled, |ui| {
                                ui.selectable_value(sel, (*opt).to_string(), display);
                            });
                        }
                    });
            }
            (FlagKind::Boolean, FlagValue::Boolean(b)) => {
                ui.checkbox(b, "");
            }
            (FlagKind::Range, FlagValue::Range(a, b)) => {
                ui.add(egui::DragValue::new(a));
                ui.label(",");
                ui.add(egui::DragValue::new(b));
                if ui.small_button("✖").on_hover_text("clear (Unset)").clicked() {
                    transition = Some(FlagValue::Unset);
                }
            }
            (FlagKind::Timestamp, FlagValue::Timestamp(t)) => {
                let mut is_now = matches!(t, TimestampValue::Now);
                ui.checkbox(&mut is_now, "now");
                if is_now {
                    *t = TimestampValue::Now;
                } else {
                    let mut n = match t {
                        TimestampValue::Now => 0u64,
                        TimestampValue::Unix(n) => *n,
                    };
                    ui.add(egui::DragValue::new(&mut n));
                    *t = TimestampValue::Unix(n);
                }
                if ui.small_button("✖").on_hover_text("clear (Unset)").clicked() {
                    transition = Some(FlagValue::Unset);
                }
            }
            (
                FlagKind::NodeValueComposite(opts),
                FlagValue::NodeValueComposite { node, value },
            ) => {
                // v0.30.0 R0-r1 I4: row-salted for repeating rows
                // (`seed-xor-combine --share`, `xpub-search address-of-seed
                // --from`); parity with the Dropdown arm.
                let combo = match row {
                    Some(row_idx) => egui::ComboBox::from_id_salt((
                        "flag_nodevalue",
                        flag.name,
                        row_idx,
                    )),
                    None => egui::ComboBox::from_id_salt(("flag_nodevalue", flag.name)),
                };
                let was_private = crate::secrets::node_type_is_argv_secret(node);
                let previous_node = node.clone();
                combo
                    .selected_text(node.as_str())
                    .show_ui(ui, |ui| {
                        for opt in *opts {
                            ui.selectable_value(node, (*opt).to_string(), *opt);
                        }
                    });
                ui.label("=");
                // cycle-3 H3 surface (iii): node-aware composite paste-warn.
                // FIX seed-visible R1: the composite value is shown as typed for
                // every node (a seed is never masked here). Hoist the
                // argv-secret gate ONCE; it still drives the paste-warn
                // condition below and the load/undo handling. The value lives
                // in the swept form-state String. Keep the `ui.add(TextEdit..)`
                // form so the paste-warn `response.changed()` read is preserved.
                let is_secret_node = crate::secrets::node_type_is_argv_secret(node.as_str());
                // No eye on the composite value cell (FIX seed-visible R5); a
                // node switch still drops the held value and its editor state.
                let ctx = ui.ctx().clone();
                // SPEC_gui_secret_from_file §3.1: the explicit LoadKey Id, so
                // a load can drop this field's TextEditState.
                let load_key =
                    LoadKey::new(tab.bin_name(), subcommand, flag.name, row.unwrap_or(0));
                let field_id = load_key.field_id();
                if previous_node != *node && (was_private || is_secret_node) {
                    zeroize::Zeroize::zeroize(value);
                    crate::form::secret_widget::discard_editor_state(&ctx, field_id);
                }
                secret_file::poll_into_string(ui, &load_key, node.as_str(), value, is_secret_node);
                // Policy P3 (B1 on every tab): off Linux a secret node's value
                // is read-only and anything held is dropped.
                let secret_off = is_secret_node && !secret_file::secrets_enabled(&ctx);
                if secret_off {
                    zeroize::Zeroize::zeroize(value);
                }
                let response = ui.add_enabled(
                    !secret_off,
                    egui::TextEdit::singleline(value).id(field_id),
                );
                if is_secret_node {
                    crate::form::secret_widget::clear_private_undo(&ctx, field_id);
                    secret_file::button(ui, &load_key, flag.name, node.as_str(), value.as_bytes());
                }
                composite_note = Some((load_key, node.clone(), is_secret_node));
                let pasted_len = ui.input(|i| {
                    i.events.iter().find_map(|e| match e {
                        egui::Event::Paste(s) => Some(s.chars().count()),
                        _ => None,
                    })
                });
                if response.changed() {
                    if let Some(len) = pasted_len {
                        if len >= crate::secrets::PASTE_WARN_THRESHOLD && is_secret_node {
                            ui.ctx().data_mut(|d| {
                                d.insert_temp(
                                    crate::form::secret_widget::paste_warn_id(),
                                    true,
                                )
                            });
                        }
                    }
                }
            }
            (FlagKind::TaggedOrIndexed(tags), FlagValue::TaggedOrIndexed(tv)) => {
                // v0.1: emit a free-form text field + radio for Tag/Indexed.
                // The full design (per-tag chooser + cosigner-index picker)
                // is Phase 5's conditional concern.
                let mut is_tag = matches!(tv, TaggedOrIndexedValue::Tag(_));
                ui.radio_value(&mut is_tag, true, "tag");
                ui.radio_value(&mut is_tag, false, "@N");
                if is_tag {
                    let mut s = match tv {
                        TaggedOrIndexedValue::Tag(s) => s.clone(),
                        TaggedOrIndexedValue::Indexed(_) => {
                            tags.first().map(|s| (*s).to_string()).unwrap_or_default()
                        }
                    };
                    // v0.30.0 R0-r1 I4: row-salted for repeating rows (no
                    // TaggedOrIndexed flag repeats today; defensive parity).
                    let combo = match row {
                        Some(row_idx) => egui::ComboBox::from_id_salt((
                            "flag_tagged",
                            flag.name,
                            row_idx,
                        )),
                        None => {
                            egui::ComboBox::from_id_salt(("flag_tagged", flag.name))
                        }
                    };
                    combo
                        .selected_text(s.as_str())
                        .show_ui(ui, |ui| {
                            for opt in *tags {
                                ui.selectable_value(&mut s, (*opt).to_string(), *opt);
                            }
                        });
                    *tv = TaggedOrIndexedValue::Tag(s);
                } else {
                    let mut n: u8 = match tv {
                        TaggedOrIndexedValue::Indexed(n) => *n,
                        TaggedOrIndexedValue::Tag(_) => 0,
                    };
                    ui.add(egui::DragValue::new(&mut n));
                    if flag.name == "--taproot-internal-key" && ui.is_enabled() {
                        ui.colored_label(ui.visuals().warn_fg_color, internal_key_spends(n));
                    }
                    *tv = TaggedOrIndexedValue::Indexed(n);
                }
                if ui.small_button("✖").on_hover_text("clear (Unset)").clicked() {
                    transition = Some(FlagValue::Unset);
                }
            }
            (FlagKind::Path { stdio_sentinel, dialog }, FlagValue::Path(p)) => {
                // Hint-text-defaults (SPEC §3.2): same ghost as the Text arm
                // (e.g. `--output`'s `-` stdout sentinel). The `stdio` button
                // still writes a literal `-` — visible as real text,
                // suppressed from argv by `is_at_default` (same net argv).
                let id = text_box_id(tab.bin_name(), subcommand, flag.name, row);
                let edit = egui::TextEdit::singleline(p).id(id);
                ui.add(match flag.default_value {
                    Some(d) => edit.hint_text(d),
                    None => edit,
                });
                // FOLLOWUP `gui-path-flag-no-file-picker`: the "Browse…"
                // button opens the flag's declared dialog (open / save /
                // folder) and writes the chosen path into this same field.
                // Keyed per (tab, subcommand, flag, row) so a repeating
                // flag's rows each get their own answer.
                crate::form::path_picker::browse_button(
                    ui,
                    crate::form::path_picker::field_id(tab.bin_name(), subcommand, flag.name, row),
                    flag.name,
                    *dialog,
                    p,
                );
                if *stdio_sentinel && ui.button("stdio").clicked() {
                    *p = "-".to_string();
                }
            }
            // Seat row (`mr --passphrase-file N=PATH`, `--seed-language N=LANG`,
            // `--accept-seed-language N`): the seat position, then — by kind —
            // a path with Browse…, a word-list dropdown, or nothing.
            (FlagKind::SeatRow(kind), FlagValue::NodeValueComposite { node, value }) => {
                ui.label("seed #");
                let id = text_box_id(tab.bin_name(), subcommand, flag.name, row);
                ui.add(
                    egui::TextEdit::singleline(node)
                        .id(id.with("seat"))
                        .desired_width(36.0)
                        .hint_text("N"),
                );
                match kind {
                    crate::schema::SeatValue::None => {}
                    crate::schema::SeatValue::Path => {
                        ui.label("=");
                        ui.add(egui::TextEdit::singleline(value).id(id).hint_text("path"));
                        crate::form::path_picker::browse_button(
                            ui,
                            crate::form::path_picker::field_id(
                                tab.bin_name(),
                                subcommand,
                                flag.name,
                                row,
                            ),
                            flag.name,
                            crate::schema::PathDialog::Open,
                            value,
                        );
                    }
                    crate::schema::SeatValue::Lang(langs) => {
                        ui.label("=");
                        let salt = (
                            "flag_seat_lang",
                            flag.name,
                            row.unwrap_or(usize::MAX),
                        );
                        egui::ComboBox::from_id_salt(salt)
                            .selected_text(if value.is_empty() {
                                "(choose)"
                            } else {
                                value.as_str()
                            })
                            .show_ui(ui, |ui| {
                                for l in *langs {
                                    ui.selectable_value(value, (*l).to_string(), *l);
                                }
                            });
                    }
                }
            }
            // FlagKind/FlagValue type mismatch — defensively render the
            // flag name as disabled (the form-state initializer normally
            // ensures matching shapes; this branch guards against bugs).
            // v0.6.0 fold: a stray FlagValue::Unset for a non-Unset-default
            // kind (Text/Dropdown/Path/Composite/Boolean) also lands here —
            // recover by re-seeding to the default. v0.10.0 B.3 (D31): use
            // the flag-aware default constructor so the recovered value
            // honours the schema's `default_value`.
            _ => {
                if matches!(*value, FlagValue::Unset) {
                    transition = Some(default_flag_value_for_flag(flag));
                } else {
                    ui.label("(value-shape mismatch — see form-state init)");
                }
            }
        }
        // Required marker: scalar path only — for repeating rows the
        // header row in `render_repeating` owns the marker (R0-r1 I5).
        if row.is_none() && flag.required {
            ui.colored_label(egui::Color32::from_rgb(220, 60, 60), "*");
        }
    });
    if let (FlagKind::Path { dialog: crate::schema::PathDialog::Save, .. }, FlagValue::Path(p)) =
        (&flag.kind, &*value)
    {
        if let Some(note) = no_folder_note(p) {
            ui.weak(note);
        }
    }
    if let Some((key, node, true)) = &composite_note {
        if let FlagValue::NodeValueComposite { value: v, .. } = &*value {
            secret_file::note(ui, key, node, v.as_bytes());
        }
    }
    if let Some(mut node) = composite_note.map(|(_, n, _)| n) {
        zeroize::Zeroize::zeroize(&mut node);
    }
    if let Some(new) = transition {
        let _ = write_back(value, new);
    }
}

/// Title of the `--allow-invalid-miniscript` confirm dialog.
pub const ALLOW_INVALID_MINISCRIPT_TITLE: &str = "Allow invalid miniscript?";
/// Body of that dialog: md 0.22.1's own risk sentences.
pub const ALLOW_INVALID_MINISCRIPT_BODY: &str = "With this ticked, md renders a card whose \
policy is not valid miniscript, which it refuses otherwise. Funds sent to such a wallet may be \
UNSPENDABLE, or spendable WITHOUT A SIGNATURE by anyone. md shows no spend-path summary for it. \
Do not fund it unless you have checked the script yourself.\n\n\
md prints a warning on every run that uses it. The box clears after each Run and is never saved.";
/// The dialog's confirm button.
pub const ALLOW_INVALID_MINISCRIPT_ALLOW: &str = "Allow invalid miniscript";
/// The dialog's cancel button (the default: focused, Enter and Escape).
pub const ALLOW_INVALID_MINISCRIPT_CANCEL: &str = "Cancel";

/// A confirm-gated Boolean (`invocation::is_confirm_gated_flag`): a click on
/// an unticked box opens a modal dialog and leaves the box unticked; only the
/// dialog's Allow button ticks it. Cancel, Escape, Enter (Cancel holds focus)
/// and a click on the backdrop close the dialog and leave it unticked. A click
/// on a ticked box unticks it with no dialog. The open dialog lives in egui
/// temp memory (never saved), keyed per form.
fn render_confirm_gated(
    ui: &mut egui::Ui,
    tab: CliTab,
    subcommand: &str,
    flag: &FlagSchema,
    state: &mut FormState,
) {
    let idx = state.values.iter().position(|(k, _)| k == flag.name);
    let ticked = matches!(idx.map(|i| &state.values[i].1), Some(FlagValue::Boolean(true)));
    let open_id = egui::Id::new(("confirm_gated_open", tab.bin_name(), subcommand, flag.name));
    let mut shown = ticked;
    let clicked = ui
        .horizontal(|ui| {
            let r = ui
                .add(egui::Checkbox::new(&mut shown, flag.name))
                .on_hover_text(flag.help);
            render_help_icon(ui, tab, subcommand, flag);
            r.clicked()
        })
        .inner;
    let mut set: Option<bool> = None;
    if clicked {
        if ticked {
            set = Some(false);
        } else {
            // `false` = open, Cancel not yet focused.
            ui.ctx().data_mut(|d| d.insert_temp(open_id, false));
        }
    }
    if let Some(focused) = ui.ctx().data(|d| d.get_temp::<bool>(open_id)) {
        let modal = egui::Modal::new(open_id.with("modal")).show(ui.ctx(), |ui| {
            ui.set_max_width(520.0);
            ui.heading(ALLOW_INVALID_MINISCRIPT_TITLE);
            ui.label(ALLOW_INVALID_MINISCRIPT_BODY);
            ui.separator();
            ui.horizontal(|ui| {
                let allow = ui.button(ALLOW_INVALID_MINISCRIPT_ALLOW);
                let cancel = ui.button(ALLOW_INVALID_MINISCRIPT_CANCEL);
                if !focused {
                    cancel.request_focus();
                }
                (allow.clicked(), cancel.clicked())
            })
            .inner
        });
        let (allow, cancel) = modal.inner;
        if allow {
            set = Some(true);
            ui.ctx().data_mut(|d| d.remove_temp::<bool>(open_id));
        } else if cancel || modal.should_close() {
            ui.ctx().data_mut(|d| d.remove_temp::<bool>(open_id));
        } else if !focused {
            ui.ctx().data_mut(|d| d.insert_temp(open_id, true));
        }
    }
    if let Some(b) = set {
        match idx {
            Some(i) => state.values[i].1 = FlagValue::Boolean(b),
            None => state.values.push((flag.name.to_string(), FlagValue::Boolean(b))),
        }
    }
}

#[test]
fn setting_sysw_word_count_starts_at_the_cli_default() {
    let pack = crate::schema::me::SCHEMA
        .subcommands
        .iter()
        .find(|s| s.name == "sysw-pack")
        .unwrap();
    let flag = pack
        .flags
        .iter()
        .find(|f| f.name == "--passphrase-words")
        .unwrap();
    assert!(matches!(
        on_set(CliTab::Me, pack.name, flag),
        FlagValue::Number(12)
    ));
    for original in [0, 1, 25] {
        let mut value = FlagValue::Number(original);
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                render_row(
                    ui, CliTab::Me, pack.name, flag, &mut value, &FormState::default(), &[], None,
                );
            });
        });
        assert!(matches!(value, FlagValue::Number(n) if n == original));
    }
}
