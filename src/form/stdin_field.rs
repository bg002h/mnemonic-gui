//! A `stdin_secret` verb's one multi-line secret field (SPEC_gui_mr_mt_me_tabs
//! §4.1, Decision B1): the verb's input is typed here, shown as typed (no eye),
//! never persisted (it lives in `FormState.secret_widgets["stdin"]`), and
//! sent on the child's stdin. Off Linux there is no private channel, so the
//! field is disabled and names `--in`. There is no "Load from file..." on it:
//! the one-line loader refuses multi-line text, and `--in` is the file route.

#[cfg(feature = "gui")]
use crate::form::conditional::STDIN_FIELD_KEY;
#[cfg(feature = "gui")]
use crate::schema::{FormState, SubcommandSchema};

/// B1's text, with `<flag>` = `--in` (mt, me).
pub const OFF_LINUX_TEXT: &str = "secret input over a private channel is Linux-only in this \
release; on this system, give the file in --in instead";

/// B1's text for any secret field (codex-gui-child-argv-env, policy P3, Brian
/// Q1 2026-12-03): with the field's sibling file flag when it has one ("give
/// the file in <flag> instead", B1's own wording), else "use the CLI directly".
pub fn off_linux_text(file_flag: Option<&str>) -> String {
    const LEAD: &str =
        "secret input over a private channel is Linux-only in this release; on this system, ";
    match file_flag {
        Some(flag) => format!("{LEAD}give the file in {flag} instead"),
        None => format!("{LEAD}use the CLI directly"),
    }
}

/// The field's label.
pub const LABEL: &str = "Input (typed here, sent on stdin)";

/// Whether the field accepts typing on `os` (an OS in `private_channels_on`).
pub fn enabled_on(os: &str) -> bool {
    crate::form::channels::policy()
        .private_channels_on
        .iter()
        .any(|o| o == os)
}

/// Draw the field for `sub` (nothing when the verb has none).
#[cfg(feature = "gui")]
pub fn render(ui: &mut egui::Ui, bin: &str, sub: &SubcommandSchema, state: &mut FormState) {
    if !sub.stdin_secret {
        return;
    }
    let os = crate::form::channels::current_os();
    let on = enabled_on(os);
    let id = egui::Id::new(("stdin_secret_field", bin, sub.name));
    let rows = state
        .secret_widgets
        .entry(STDIN_FIELD_KEY.to_string())
        .or_insert_with(|| vec![crate::form::secret_widget::SecretLineEdit::new()]);
    if rows.is_empty() {
        rows.push(crate::form::secret_widget::SecretLineEdit::new());
    }
    if !on {
        // Nothing typed before can ride along: the planner refuses it too.
        rows[0] = crate::form::secret_widget::SecretLineEdit::new();
    }
    rows[0].show_multiline_with_id(
        ui,
        LABEL,
        "The verb reads this from stdin when no --in file is named. It shows what you type, is \
         never saved, and is never on the command line.",
        id,
        on,
        false,
    );
    if !on {
        ui.weak(OFF_LINUX_TEXT);
    }
}
