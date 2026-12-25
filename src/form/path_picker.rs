//! The "Browse…" button beside every `FlagKind::Path` field (FOLLOWUP
//! `gui-path-flag-no-file-picker`).
//!
//! The button asks a [`PathPicker`] for a path and writes the answer into the
//! same (still editable) field. It never opens, reads or creates the file: the
//! CLI does that when the form runs. Which dialog it asks for is the flag's
//! declared [`PathDialog`] (open / save / folder), never a guess from its name.
//!
//! **Seam.** The picker lives in the egui `Context` ([`install_path_picker`]),
//! so a kittest harness injects a stub and drives the button headlessly. With
//! nothing installed the button uses [`SystemPicker`], the native dialogs
//! through `rfd` (the xdg-desktop portal on Linux, as refugium-wallet's mr-gui
//! uses it).
//!
//! **Never on the UI thread.** [`PathPicker::pick`] returns at once; the answer
//! arrives through its reply, from any thread, and lands in a per-field slot
//! the button polls on later frames (the reply requests a repaint). While a
//! dialog is open the button is disabled, so one field never opens two, and a
//! repeating flag's "+ add" and ✖ are disabled too, so no row moves under a
//! pending answer (see [`flag_has_waiting_dialog`]). The sync
//! `rfd::FileDialog` runs on its own thread, as mr-gui runs it. On Linux (the
//! portal, or rfd's `zenity` fallback) and Windows it blocks only that thread
//! and egui keeps repainting. On macOS rfd dispatches the panel onto the main
//! thread, where it runs app-modal: the window does not repaint until it
//! closes.
//!
//! **An answer applies only to the field as it was asked.** The slot records
//! the field's text at the click; if the text changed meanwhile, or the field
//! is disabled when the answer arrives, the answer is dropped.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use eframe::egui;

use crate::schema::PathDialog;

/// The button's label (with U+2026, which egui's default fonts carry). Tests
/// query the button by this exact label.
pub const BROWSE_LABEL: &str = "Browse…";

/// The chooser's answer: the path picked, `None` when cancelled. Called once.
pub type PickReply = Box<dyn FnOnce(Option<PathBuf>) + Send + 'static>;

/// What the Browse button asks of a picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickRequest {
    /// The dialog the flag declares.
    pub dialog: PathDialog,
    /// The flag the path is for (the dialog's title names it).
    pub flag: &'static str,
    /// The folder to open the dialog in, from the field's current value.
    pub start_dir: Option<PathBuf>,
    /// For a save dialog, the file name already in the field.
    pub file_name: Option<String>,
    /// Who asks: Browse… (only a path is filled in) or a secret field's
    /// "Load from file…" (`SPEC_gui_secret_from_file` §3.3: the file is read,
    /// and `start_dir` / `file_name` are always `None`).
    pub purpose: PickPurpose,
}

/// Who asks for a path: the dialog's title says what the file is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickPurpose {
    /// The Browse… button beside a Path field.
    Browse,
    /// A secret field's "Load from file…" control.
    SecretLoad,
}

/// The OS dialogs behind a small trait, so tests give a stub.
pub trait PathPicker: Send + Sync {
    /// Open the dialog `req` describes. Returns at once; `reply` gets the
    /// answer later, from any thread (a stub may answer inside `pick`).
    fn pick(&self, req: PickRequest, reply: PickReply);
}

/// The native dialogs (`rfd`), each run on its own thread.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemPicker;

impl PathPicker for SystemPicker {
    fn pick(&self, req: PickRequest, reply: PickReply) {
        on_thread(move || system_dialog(&req), reply);
    }
}

fn system_dialog(req: &PickRequest) -> Option<PathBuf> {
    let mut d = rfd::FileDialog::new().set_title(dialog_title(req));
    if let Some(dir) = &req.start_dir {
        d = d.set_directory(dir);
    }
    match req.dialog {
        PathDialog::Open => d.pick_file(),
        PathDialog::Save => {
            if let Some(name) = &req.file_name {
                d = d.set_file_name(name);
            }
            d.save_file()
        }
        PathDialog::Directory => d.pick_folder(),
    }
}

/// The dialog's title.
pub fn dialog_title(req: &PickRequest) -> String {
    if req.purpose == PickPurpose::SecretLoad {
        return format!("Choose the file holding {}", req.flag);
    }
    let what = match req.dialog {
        PathDialog::Open => "Choose the file to read",
        PathDialog::Save => "Choose where to write",
        PathDialog::Directory => "Choose the folder",
    };
    format!("{what} ({})", req.flag)
}

/// Run `ask` on a thread, then `reply` with its answer. A panic in `ask`, or an
/// OS that refuses a thread, answers `None`, so a field never stays waiting.
fn on_thread(ask: impl FnOnce() -> Option<PathBuf> + Send + 'static, reply: PickReply) {
    let slot: Arc<Mutex<Option<PickReply>>> = Arc::new(Mutex::new(Some(reply)));
    let theirs = slot.clone();
    let started = std::thread::Builder::new()
        .name("mnemonic-gui-file-dialog".into())
        .spawn(move || {
            let answer = std::panic::catch_unwind(std::panic::AssertUnwindSafe(ask))
                .ok()
                .flatten();
            if let Some(reply) = theirs.lock().ok().and_then(|mut g| g.take()) {
                reply(answer);
            }
        });
    if started.is_err() {
        if let Some(reply) = slot.lock().ok().and_then(|mut g| g.take()) {
            reply(None);
        }
    }
}

/// The installed picker, as egui Context data (`Clone + Send + Sync`).
#[derive(Clone)]
struct InstalledPicker(Arc<dyn PathPicker>);

fn picker_id() -> egui::Id {
    egui::Id::new("mnemonic_gui_path_picker")
}

/// Install `picker` for every Browse button drawn in `ctx` (tests install a
/// stub; the app needs nothing, [`SystemPicker`] is the default).
pub fn install_path_picker(ctx: &egui::Context, picker: Arc<dyn PathPicker>) {
    ctx.data_mut(|d| d.insert_temp(picker_id(), InstalledPicker(picker)));
}

pub(crate) fn picker_for(ctx: &egui::Context) -> Arc<dyn PathPicker> {
    ctx.data(|d| d.get_temp::<InstalledPicker>(picker_id()))
        .map(|p| p.0)
        .unwrap_or_else(|| Arc::new(SystemPicker))
}

/// One field's dialog: open, or answered and not yet written into the field.
#[derive(Debug)]
enum Pick {
    Waiting,
    Answered(Option<PathBuf>),
}

/// The per-field slot the reply writes and the button polls, with the
/// field's text at the click.
#[derive(Clone)]
struct PickSlot {
    pick: Arc<Mutex<Pick>>,
    asked_with: Arc<String>,
}

/// The id of one Path field's Browse state: tab, subcommand, flag, and the
/// row's position for a repeating flag (`None` for a scalar flag).
pub fn field_id(bin: &str, subcommand: &str, flag: &str, row: Option<usize>) -> egui::Id {
    egui::Id::new(("path_browse", bin, subcommand, flag, row))
}

fn slot_id(field: egui::Id) -> egui::Id {
    field.with("path_browse_slot")
}

fn note_id(field: egui::Id) -> egui::Id {
    field.with("path_browse_note")
}

/// True while the field's dialog is open (asked, not yet answered).
pub fn is_waiting(ctx: &egui::Context, field: egui::Id) -> bool {
    ctx.data(|d| d.get_temp::<PickSlot>(slot_id(field)))
        .is_some_and(|slot| matches!(slot.pick.lock().as_deref(), Ok(Pick::Waiting)))
}

/// True while any of a repeating flag's first `rows` rows has an open dialog.
/// The repeating widget disables "+ add" and ✖ then, so a pending answer can
/// never land in a row that moved.
pub fn flag_has_waiting_dialog(
    ctx: &egui::Context,
    bin: &str,
    subcommand: &str,
    flag: &str,
    rows: usize,
) -> bool {
    (0..rows).any(|r| is_waiting(ctx, field_id(bin, subcommand, flag, Some(r))))
}

/// Drop a field's pending answer and note (a repeating row was removed or
/// added, so the position no longer names the row that asked).
pub fn forget(ctx: &egui::Context, field: egui::Id) {
    ctx.data_mut(|d| {
        d.remove::<PickSlot>(slot_id(field));
        d.remove::<String>(note_id(field));
    });
}

/// Where the dialog opens and, for a save dialog, the name it proposes, from
/// the field's current value. Pure string work: nothing on disk is consulted.
fn start_from(dialog: PathDialog, value: &str) -> (Option<PathBuf>, Option<String>) {
    if value.is_empty() || value == "-" {
        return (None, None);
    }
    let p = Path::new(value);
    match dialog {
        PathDialog::Directory => (Some(p.to_path_buf()), None),
        PathDialog::Open | PathDialog::Save => {
            let dir = p
                .parent()
                .filter(|d| !d.as_os_str().is_empty())
                .map(Path::to_path_buf);
            let name = match dialog {
                PathDialog::Save => p.file_name().and_then(|n| n.to_str()).map(str::to_string),
                _ => None,
            };
            (dir, name)
        }
    }
}

/// Draw the "Browse…" button for the Path field holding `value`. `field`
/// ([`field_id`]) keys the field, so an answer lands in the field that asked.
/// A chosen path REPLACES the field's text; a cancelled dialog leaves it as it
/// was. A path that is not valid UTF-8 cannot travel in argv as typed text, so
/// it is refused with a note and the field is unchanged; the note shows only
/// while the field still holds the text it was refused against.
pub fn browse_button(
    ui: &mut egui::Ui,
    field: egui::Id,
    flag: &'static str,
    dialog: PathDialog,
    value: &mut String,
) {
    let ctx = ui.ctx().clone();
    let slot_id = slot_id(field);
    let note_id = note_id(field);

    let mut waiting = false;
    if let Some(slot) = ctx.data(|d| d.get_temp::<PickSlot>(slot_id)) {
        let answered = match slot.pick.lock() {
            Ok(mut g) => match &mut *g {
                Pick::Waiting => None,
                Pick::Answered(a) => Some(a.take()),
            },
            // A poisoned slot answers like a cancelled dialog.
            Err(_) => Some(None),
        };
        match answered {
            None => waiting = true,
            Some(answer) => {
                ctx.data_mut(|d| d.remove::<PickSlot>(slot_id));
                // Drop an answer for a field that changed since the click, or
                // that is disabled now (its value would not reach argv).
                let still_asked = *value == *slot.asked_with && ui.is_enabled();
                if let (Some(path), true) = (answer, still_asked) {
                    match path.into_os_string().into_string() {
                        Ok(s) => {
                            *value = s;
                            // The field drew this frame with the old text.
                            ctx.request_repaint();
                        }
                        Err(_) => ctx.data_mut(|d| d.insert_temp(note_id, value.clone())),
                    }
                }
            }
        }
    }

    let hover = match dialog {
        PathDialog::Open => "Choose the file to read. Only its path is filled in.",
        PathDialog::Save => "Choose where the output is written. Only the path is filled in.",
        PathDialog::Directory => "Choose the folder. Only its path is filled in.",
    };
    let resp = ui
        .add_enabled(!waiting, egui::Button::new(BROWSE_LABEL))
        .on_hover_text(format!("{hover} If no dialog opens, type the path."));
    match ctx.data(|d| d.get_temp::<String>(note_id)) {
        Some(refused_at) if refused_at == *value => {
            ui.colored_label(
                egui::Color32::from_rgb(220, 60, 60),
                NOT_UTF8_NOTE,
            );
        }
        // The field was edited since: the note no longer applies.
        Some(_) => ctx.data_mut(|d| d.remove::<String>(note_id)),
        None => {}
    }
    if resp.clicked() && !waiting {
        ctx.data_mut(|d| d.remove::<String>(note_id));
        let (start_dir, file_name) = start_from(dialog, value);
        let req = PickRequest {
            dialog,
            flag,
            start_dir,
            file_name,
            purpose: PickPurpose::Browse,
        };
        let pick = Arc::new(Mutex::new(Pick::Waiting));
        ctx.data_mut(|d| {
            d.insert_temp(
                slot_id,
                PickSlot {
                    pick: pick.clone(),
                    asked_with: Arc::new(value.clone()),
                },
            )
        });
        let repaint = ctx.clone();
        picker_for(&ctx).pick(
            req,
            Box::new(move |answer| {
                if let Ok(mut g) = pick.lock() {
                    *g = Pick::Answered(answer);
                }
                repaint.request_repaint();
            }),
        );
    }
}

/// The note shown when a dialog answers a path that is not valid UTF-8.
pub const NOT_UTF8_NOTE: &str =
    "That path is not valid UTF-8. Please rename it or choose another path.";

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    #[test]
    fn start_from_splits_the_current_value() {
        assert_eq!(start_from(PathDialog::Open, ""), (None, None));
        assert_eq!(start_from(PathDialog::Save, "-"), (None, None));
        assert_eq!(
            start_from(PathDialog::Open, "/a/b.json"),
            (Some(PathBuf::from("/a")), None)
        );
        assert_eq!(
            start_from(PathDialog::Save, "/a/out.txt"),
            (Some(PathBuf::from("/a")), Some("out.txt".to_string()))
        );
        assert_eq!(
            start_from(PathDialog::Save, "out.txt"),
            (None, Some("out.txt".to_string()))
        );
        assert_eq!(
            start_from(PathDialog::Directory, "/a/man"),
            (Some(PathBuf::from("/a/man")), None)
        );
    }

    /// The system picker's thread returns before the chooser answers, and the
    /// answer comes from another thread.
    #[test]
    fn on_thread_returns_before_the_chooser_answers() {
        let (release_tx, release_rx) = channel::<()>();
        let (answer_tx, answer_rx) = channel();
        let caller = std::thread::current().id();
        on_thread(
            move || {
                release_rx.recv_timeout(Duration::from_secs(10)).ok()?;
                Some(PathBuf::from("/chosen"))
            },
            Box::new(move |a| {
                let _ = answer_tx.send((a, std::thread::current().id()));
            }),
        );
        assert!(answer_rx.try_recv().is_err(), "answered while still open");
        release_tx.send(()).expect("chooser thread gone");
        let (a, on) = answer_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("no answer");
        assert_eq!(a, Some(PathBuf::from("/chosen")));
        assert_ne!(on, caller);
    }

    /// A chooser that panics still answers `None`, so the field stops waiting.
    #[test]
    fn on_thread_answers_none_when_the_chooser_panics() {
        let (answer_tx, answer_rx) = channel();
        on_thread(
            || panic!("the chooser broke"),
            Box::new(move |a| {
                let _ = answer_tx.send(a);
            }),
        );
        let a = answer_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("a panicking chooser never answered");
        assert_eq!(a, None);
    }
}
