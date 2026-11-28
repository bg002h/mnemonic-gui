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
//! dialog is open the button is disabled, so one field never opens two. The
//! sync `rfd::FileDialog` runs on its own thread, as mr-gui runs it: on macOS
//! rfd hops to the main thread itself while the app's run loop is live, and on
//! Linux the portal call blocks only that thread. egui keeps repainting.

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

fn dialog_title(req: &PickRequest) -> String {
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

fn picker_for(ctx: &egui::Context) -> Arc<dyn PathPicker> {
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

/// The per-field slot the reply writes and the button polls.
#[derive(Clone)]
struct PickSlot(Arc<Mutex<Pick>>);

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

/// Draw the "Browse…" button for the Path field holding `value`. `field` keys
/// the field (tab, subcommand, flag, row), so an answer lands in the field
/// that asked. A chosen path REPLACES the field's text; a cancelled dialog
/// leaves it as it was. A path that is not valid UTF-8 cannot travel in argv
/// as typed text, so it is refused with a note and the field is unchanged.
pub fn browse_button(
    ui: &mut egui::Ui,
    field: egui::Id,
    flag: &'static str,
    dialog: PathDialog,
    value: &mut String,
) {
    let ctx = ui.ctx().clone();
    let slot_id = field.with("path_browse_slot");
    let note_id = field.with("path_browse_note");

    let mut waiting = false;
    if let Some(PickSlot(slot)) = ctx.data(|d| d.get_temp::<PickSlot>(slot_id)) {
        let answered = match slot.lock() {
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
                if let Some(path) = answer {
                    match path.into_os_string().into_string() {
                        Ok(s) => {
                            *value = s;
                            ctx.data_mut(|d| d.remove::<bool>(note_id));
                        }
                        Err(_) => ctx.data_mut(|d| d.insert_temp(note_id, true)),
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
        .on_hover_text(hover);
    if ctx.data(|d| d.get_temp::<bool>(note_id)).unwrap_or(false) {
        ui.colored_label(
            egui::Color32::from_rgb(220, 60, 60),
            "that path is not valid UTF-8; type it instead",
        );
    }
    if resp.clicked() && !waiting {
        let (start_dir, file_name) = start_from(dialog, value);
        let req = PickRequest {
            dialog,
            flag,
            start_dir,
            file_name,
        };
        let slot = Arc::new(Mutex::new(Pick::Waiting));
        ctx.data_mut(|d| d.insert_temp(slot_id, PickSlot(slot.clone())));
        let repaint = ctx.clone();
        picker_for(&ctx).pick(
            req,
            Box::new(move |answer| {
                if let Ok(mut g) = slot.lock() {
                    *g = Pick::Answered(answer);
                }
                repaint.request_repaint();
            }),
        );
    }
}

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
