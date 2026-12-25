//! "Load from file…" beside every secret field
//! (`design/SPEC_gui_secret_from_file.md`).
//!
//! The control asks the installed [`PathPicker`](crate::form::path_picker)
//! for a file; the reply MOVES the path into a `mnemonic-gui-secret-read`
//! thread, which calls the installed reader (default
//! [`read_secret_file`]) and stores the raw bytes in the field's pending slot.
//! The slot never holds the path. The field's own render polls the slot,
//! applies [`validate_loaded`], and applies the value only if the field still
//! matches the fingerprint taken at the click (§3.7).
//!
//! Every site calls three functions around its field: [`poll`] BEFORE it
//! draws the field (an applied value shows the same frame), [`button`] in the
//! field's row after it, and [`note`] under the row.
//!
//! While a load is pending on a form ([`pending_on_form`]), the form's row
//! "+ add"/✖, the slot editor's ✖ / "+ Add slot" / `@N`, the intake's Sort,
//! Run and both Copy buttons are disabled (§3.2, §3.6).

use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};

use eframe::egui;
use zeroize::Zeroizing;

use crate::form::path_picker::{self, PickPurpose, PickRequest};
use crate::form::secret_file_read::{
    read_secret_file, validate_loaded, LoadError, ValidatedSecret,
};
use crate::form::secret_widget::{clear_revealed_field, revealed_field};
use crate::schema::PathDialog;

/// The control's label (U+2026). Tests query it by this exact label.
pub const LOAD_LABEL: &str = "Load from file…";
/// The control's label while a load is pending.
pub const LOADING_LABEL: &str = "Loading…";
/// The button that cancels a pending load.
pub const CANCEL_LABEL: &str = "Cancel load";
/// Why Run and Copy are disabled while a load is pending (§3.6).
pub const PENDING_BLOCK: &str = "a secret is still loading from a file; wait, or cancel it";
/// The button beside a pending-load block that cancels every load on the form.
pub const CANCEL_ALL_LABEL: &str = "Cancel loading";
/// At most this many parked readers (cancelled, not yet returned) per form;
/// past it every Load on the form waits (§3.2, R2). A removed row's parked
/// reader still counts, so repeating load, Cancel, ✖ on a stalled mount
/// cannot pile up threads.
pub const PARKED_CAP: usize = 3;
/// The hover on a Load button while [`PARKED_CAP`] reads on its form have
/// not returned.
pub const PARKED_CAP_HOVER: &str =
    "earlier reads on this form have not returned yet; wait for them before loading again";
/// The line on a form whose run confirmation a load closed (§3.6).
pub const CONFIRM_CLOSED_NOTE: &str =
    "The run confirmation closed: a secret was loading from a file. Press Run again.";
/// The hover on a Load button whose cancelled read has not returned (§3.2).
pub const PARKED_HOVER: &str = "an earlier read of this field has not returned yet";
/// The transient line after a load (§3.8).
pub const LOADED_NOTE: &str =
    "Loaded. The file is still on disk, and your system may list it under recent files.";
/// The note when an answer arrived for a field that changed (§3.7).
pub const STALE_NOTE: &str = "the field changed while the file was loading; load it again";

/// The raw-bytes reader behind the control (tests install a fake).
pub type SecretReader = Arc<dyn Fn(PathBuf) -> Result<Zeroizing<Vec<u8>>, LoadError> + Send + Sync>;

/// One load site: tab, subcommand, field (a flag name, `positional:<name>`,
/// `intake:cards`, `slot`, or a composite flag name) and row (0 for a scalar).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LoadKey {
    pub bin: String,
    pub sub: String,
    pub field: String,
    pub row: usize,
}

impl LoadKey {
    pub fn new(bin: &str, sub: &str, field: &str, row: usize) -> Self {
        Self {
            bin: bin.to_string(),
            sub: sub.to_string(),
            field: field.to_string(),
            row,
        }
    }

    /// The field's explicit egui `Id` (its `TextEdit` and reveal latch).
    pub fn field_id(&self) -> egui::Id {
        egui::Id::new(("secret_load_field", self))
    }

    fn slot_id(&self) -> egui::Id {
        egui::Id::new(("secret_load", self))
    }

    fn note_id(&self) -> egui::Id {
        egui::Id::new(("secret_load_note", self))
    }
}

/// What a pending slot holds. Never the path.
enum State {
    Waiting,
    Read(Result<Zeroizing<Vec<u8>>, LoadError>),
    Done,
}

struct Inner {
    bin: String,
    sub: String,
    state: Mutex<State>,
    cancelled: AtomicBool,
    /// The dialog or the reader thread has not returned yet.
    live: AtomicBool,
}

impl Inner {
    fn is_pending(&self) -> bool {
        !self.cancelled.load(Ordering::SeqCst)
            && self
                .state
                .lock()
                .map(|g| matches!(*g, State::Waiting | State::Read(_)))
                .unwrap_or(false)
    }

    /// Set `cancelled` and drop (zeroize) any answer already read.
    fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        if let Ok(mut g) = self.state.lock() {
            *g = State::Done;
        }
    }
}

/// Recorded at the click: the value's length and a keyed hash of the site's
/// extra (the slot's `@N` and subkey, or the composite's node) and the value.
/// No copy of the value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fingerprint {
    len: usize,
    hash: u64,
}

/// The pending slot in ctx data.
#[derive(Clone)]
struct SecretLoad {
    inner: Arc<Inner>,
    asked: Fingerprint,
}

/// Every pending load the app started, so Run can ask whether one is pending
/// on a form and `on_exit` (which has no ctx) can drain them (§3.1). Also
/// holds the per-process fingerprint key.
#[derive(Clone)]
pub struct LoadRegistry {
    loads: Arc<Mutex<Vec<Weak<Inner>>>>,
    /// Per form: how many loads started or applied there ([`Self::activity`]).
    activity: Arc<Mutex<HashMap<(String, String), u64>>>,
    key: RandomState,
}

impl Default for LoadRegistry {
    fn default() -> Self {
        Self {
            loads: Arc::new(Mutex::new(Vec::new())),
            activity: Arc::new(Mutex::new(HashMap::new())),
            key: RandomState::new(),
        }
    }
}

impl std::fmt::Debug for LoadRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoadRegistry").finish_non_exhaustive()
    }
}

impl LoadRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    fn register(&self, inner: &Arc<Inner>) {
        if let Ok(mut v) = self.loads.lock() {
            v.retain(|w| w.strong_count() > 0);
            v.push(Arc::downgrade(inner));
        }
        self.bump(&inner.bin, &inner.sub);
    }

    fn bump(&self, bin: &str, sub: &str) {
        if let Ok(mut m) = self.activity.lock() {
            *m.entry((bin.to_string(), sub.to_string())).or_insert(0) += 1;
        }
    }

    /// How many loads started or applied on `bin sub` so far. A Run confirm
    /// taken before a change in it is stale (whole-diff review I1).
    pub fn activity(&self, bin: &str, sub: &str) -> u64 {
        self.activity
            .lock()
            .ok()
            .and_then(|m| m.get(&(bin.to_string(), sub.to_string())).copied())
            .unwrap_or(0)
    }

    /// How many cancelled reads on `bin sub` have not returned yet (parked).
    pub fn parked_on_form(&self, bin: &str, sub: &str) -> usize {
        self.loads.lock().map_or(0, |v| {
            v.iter()
                .filter_map(Weak::upgrade)
                .filter(|i| {
                    i.bin == bin
                        && i.sub == sub
                        && i.cancelled.load(Ordering::SeqCst)
                        && i.live.load(Ordering::SeqCst)
                })
                .count()
        })
    }

    /// Cancel every load on `bin sub` (the Cancel beside a pending-load
    /// block, §3.6).
    pub fn cancel_on_form(&self, bin: &str, sub: &str) {
        if let Ok(v) = self.loads.lock() {
            for i in v.iter().filter_map(Weak::upgrade) {
                if i.bin == bin && i.sub == sub {
                    i.cancel();
                }
            }
        }
    }

    /// A pending load on `bin sub` that no field owns, until the hold is
    /// dropped (test hook: a load pending on a form that is not drawn).
    #[cfg(feature = "test-hooks")]
    #[doc(hidden)]
    pub fn hold_pending(&self, bin: &str, sub: &str) -> PendingHold {
        let inner = Arc::new(Inner {
            bin: bin.to_string(),
            sub: sub.to_string(),
            state: Mutex::new(State::Waiting),
            cancelled: AtomicBool::new(false),
            live: AtomicBool::new(true),
        });
        if let Ok(mut v) = self.loads.lock() {
            v.push(Arc::downgrade(&inner));
        }
        PendingHold(inner)
    }

    fn fingerprint(&self, extra: &str, value: &[u8]) -> Fingerprint {
        let mut h = self.key.build_hasher();
        h.write(extra.as_bytes());
        h.write_u8(0xff);
        h.write(value);
        Fingerprint {
            len: value.len(),
            hash: h.finish(),
        }
    }

    /// True while a load on `bin sub` is pending: not cancelled, and waiting
    /// or read but not yet applied or dropped (§3.2, N1).
    pub fn pending_on_form(&self, bin: &str, sub: &str) -> bool {
        self.loads.lock().is_ok_and(|v| {
            v.iter()
                .filter_map(Weak::upgrade)
                .any(|i| i.bin == bin && i.sub == sub && i.is_pending())
        })
    }

    /// True while an answer on `bin sub` has been read but not yet applied
    /// or dropped (test oracle for N1 and §4.7).
    #[doc(hidden)]
    pub fn has_unapplied_answer(&self, bin: &str, sub: &str) -> bool {
        self.loads.lock().is_ok_and(|v| {
            v.iter().filter_map(Weak::upgrade).any(|i| {
                i.bin == bin
                    && i.sub == sub
                    && !i.cancelled.load(Ordering::SeqCst)
                    && i.state.lock().is_ok_and(|g| matches!(*g, State::Read(_)))
            })
        })
    }

    /// Cancel every load and zeroize every answer not yet applied (§4.7).
    pub fn drain(&self) {
        if let Ok(mut v) = self.loads.lock() {
            for i in v.iter().filter_map(Weak::upgrade) {
                i.cancel();
            }
            v.clear();
        }
    }
}

/// See [`LoadRegistry::hold_pending`].
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub struct PendingHold(Arc<Inner>);

#[cfg(feature = "test-hooks")]
impl Drop for PendingHold {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

fn registry_id() -> egui::Id {
    egui::Id::new("mnemonic_gui_secret_load_registry")
}

/// Share the app's registry through `ctx` (the app calls this each frame).
pub fn install_load_registry(ctx: &egui::Context, reg: LoadRegistry) {
    ctx.data_mut(|d| d.insert_temp(registry_id(), reg));
}

/// The registry in `ctx`, created on first use when none was installed (a
/// widget harness without the app).
pub fn registry(ctx: &egui::Context) -> LoadRegistry {
    if let Some(r) = ctx.data(|d| d.get_temp::<LoadRegistry>(registry_id())) {
        return r;
    }
    let r = LoadRegistry::new();
    install_load_registry(ctx, r.clone());
    r
}

/// True while any load on form `bin sub` is pending (§3.2).
pub fn pending_on_form(ctx: &egui::Context, bin: &str, sub: &str) -> bool {
    registry(ctx).pending_on_form(bin, sub)
}

/// The Run/Copy block reason while a load is pending on `bin sub` (§3.6).
pub fn pending_load_block(ctx: &egui::Context, bin: &str, sub: &str) -> Option<&'static str> {
    pending_on_form(ctx, bin, sub).then_some(PENDING_BLOCK)
}

/// Cancel every load pending on `bin sub`.
pub fn cancel_on_form(ctx: &egui::Context, bin: &str, sub: &str) {
    registry(ctx).cancel_on_form(bin, sub);
}

#[derive(Clone)]
struct InstalledReader(SecretReader);

fn reader_id() -> egui::Id {
    egui::Id::new("mnemonic_gui_secret_reader")
}

/// Install the reader every Load control in `ctx` uses (tests install a fake;
/// the default is [`read_secret_file`]). It returns RAW bytes; the value rules
/// run after it.
pub fn install_secret_reader(ctx: &egui::Context, reader: SecretReader) {
    ctx.data_mut(|d| d.insert_temp(reader_id(), InstalledReader(reader)));
}

/// Run at the start of each reader thread, before its `cancelled` check
/// (test hook: a cancel that lands after the dialog answered).
#[doc(hidden)]
pub type ReaderStartHook = Arc<dyn Fn() + Send + Sync>;

#[cfg(feature = "test-hooks")]
#[derive(Clone)]
struct InstalledHook(ReaderStartHook);

#[cfg(feature = "test-hooks")]
fn hook_id() -> egui::Id {
    egui::Id::new("mnemonic_gui_secret_reader_start_hook")
}

/// See [`ReaderStartHook`].
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn install_reader_start_hook(ctx: &egui::Context, hook: ReaderStartHook) {
    ctx.data_mut(|d| d.insert_temp(hook_id(), InstalledHook(hook)));
}

#[cfg(feature = "test-hooks")]
fn installed_hook(ctx: &egui::Context) -> Option<ReaderStartHook> {
    ctx.data(|d| d.get_temp::<InstalledHook>(hook_id()))
        .map(|h| h.0)
}

/// No hook outside the `test-hooks` feature.
#[cfg(not(feature = "test-hooks"))]
fn installed_hook(_ctx: &egui::Context) -> Option<ReaderStartHook> {
    None
}

fn reader_for(ctx: &egui::Context) -> SecretReader {
    ctx.data(|d| d.get_temp::<InstalledReader>(reader_id()))
        .map(|r| r.0)
        .unwrap_or_else(|| Arc::new(|p: PathBuf| read_secret_file(&p)))
}

/// A note under a field, shown while the field still holds what it held when
/// the note was set.
#[derive(Clone, Copy, Debug)]
enum Note {
    Loaded,
    Stale,
    Failed(LoadError),
}

#[derive(Clone, Copy)]
struct ShownNote {
    note: Note,
    at: Fingerprint,
    /// The form epoch it was set in ([`note_form`]).
    epoch: u64,
}

fn epoch_id() -> egui::Id {
    egui::Id::new("mnemonic_gui_secret_load_note_epoch")
}

fn form_epoch(ctx: &egui::Context) -> u64 {
    ctx.data(|d| d.get_temp::<(String, u64)>(epoch_id()))
        .map_or(0, |(_, e)| e)
}

/// Call once per frame with the active form's key: leaving a form ends every
/// note set on it (§3.8, "until the field is next edited or the form is
/// left").
pub fn note_form(ctx: &egui::Context, form_key: &str) {
    let cur = ctx.data(|d| d.get_temp::<(String, u64)>(epoch_id()));
    match cur {
        Some((k, _)) if k == form_key => {}
        Some((_, e)) => ctx.data_mut(|d| d.insert_temp(epoch_id(), (form_key.to_string(), e + 1))),
        None => ctx.data_mut(|d| d.insert_temp(epoch_id(), (form_key.to_string(), 0u64))),
    }
}

fn slot_of(ctx: &egui::Context, key: &LoadKey) -> Option<SecretLoad> {
    ctx.data(|d| d.get_temp::<SecretLoad>(key.slot_id()))
}

fn remove_slot(ctx: &egui::Context, key: &LoadKey) {
    ctx.data_mut(|d| d.remove::<SecretLoad>(key.slot_id()));
}

fn set_note(ctx: &egui::Context, key: &LoadKey, note: Note, at: Fingerprint) {
    let epoch = form_epoch(ctx);
    ctx.data_mut(|d| d.insert_temp(key.note_id(), ShownNote { note, at, epoch }));
}

/// True while `key`'s load is pending (test oracle).
pub fn is_pending(ctx: &egui::Context, key: &LoadKey) -> bool {
    slot_of(ctx, key).is_some_and(|s| s.inner.is_pending())
}

/// The note under `key`'s field, as shown (test oracle; never field text).
pub fn shown_note(ctx: &egui::Context, key: &LoadKey) -> Option<String> {
    ctx.data(|d| d.get_temp::<ShownNote>(key.note_id()))
        .map(|n| note_text(n.note))
}

fn note_text(n: Note) -> String {
    match n {
        Note::Loaded => LOADED_NOTE.to_string(),
        Note::Stale => STALE_NOTE.to_string(),
        Note::Failed(e) => format!("Not loaded: {e}"),
    }
}

/// Cancel `key`'s load and drop its slot and note: the row it was for was
/// removed, or moved (§3.2). A parked read (cancelled, still live) leaves the
/// key too, so the row that inherits the index is free at once; the reader
/// thread keeps its own handle and its late answer is dropped (whole-diff
/// review M5).
pub fn forget(ctx: &egui::Context, key: &LoadKey) {
    if let Some(s) = slot_of(ctx, key) {
        s.inner.cancel();
        remove_slot(ctx, key);
    }
    ctx.data_mut(|d| d.remove::<ShownNote>(key.note_id()));
}

/// Poll `key`'s slot BEFORE the field is drawn. Returns the loaded value to
/// apply when an answer arrived, passed the value rules, and the field is
/// as it was at the click (`extra` + `value` fingerprint), enabled, and
/// `secret_bearing`. Otherwise the answer is dropped (zeroized) with a note.
/// On an applied value the field's `TextEditState` and this field's reveal
/// latch are cleared; the caller moves the value in.
pub fn poll(
    ui: &egui::Ui,
    key: &LoadKey,
    extra: &str,
    value: &[u8],
    secret_bearing: bool,
) -> Option<ValidatedSecret> {
    let ctx = ui.ctx().clone();
    let slot = slot_of(&ctx, key)?;
    if slot.inner.cancelled.load(Ordering::SeqCst) {
        if !slot.inner.live.load(Ordering::SeqCst) {
            remove_slot(&ctx, key);
        }
        return None;
    }
    let answer = match slot.inner.state.lock() {
        Ok(mut g) => match std::mem::replace(&mut *g, State::Done) {
            State::Waiting => {
                *g = State::Waiting;
                return None;
            }
            State::Done => None,
            State::Read(r) => Some(r),
        },
        Err(_) => Some(Err(LoadError::ReadFailed(io::ErrorKind::Other))),
    };
    remove_slot(&ctx, key);
    let answer = answer?;
    let reg = registry(&ctx);
    let now = reg.fingerprint(extra, value);
    match answer.and_then(validate_loaded) {
        Err(e) => {
            set_note(&ctx, key, Note::Failed(e), now);
            None
        }
        Ok(v) if now == slot.asked && ui.is_enabled() && secret_bearing => {
            let loaded = reg.fingerprint(extra, v.as_str().as_bytes());
            set_note(&ctx, key, Note::Loaded, loaded);
            reg.bump(&key.bin, &key.sub);
            let field = key.field_id();
            ctx.data_mut(|d| d.remove::<egui::text_edit::TextEditState>(field));
            if revealed_field(&ctx) == Some(field) {
                clear_revealed_field(&ctx);
            }
            // Polled before the field draws, so the value shows this frame.
            Some(v)
        }
        Ok(v) => {
            drop(v);
            set_note(&ctx, key, Note::Stale, now);
            None
        }
    }
}

/// [`poll`] for a `SecretLineEdit` site: moves an applied value into `w`.
/// Returns whether it did.
pub fn poll_into_line(
    ui: &egui::Ui,
    key: &LoadKey,
    w: &mut crate::form::secret_model::SecretLineEdit,
) -> bool {
    match poll(ui, key, "", w.bytes(), true) {
        Some(v) => {
            w.replace_with(v.into_bytes());
            true
        }
        None => false,
    }
}

/// [`poll`] for a `String` site (slot value, composite value): zeroizes the
/// old value, then moves the loaded `String` in.
pub fn poll_into_string(
    ui: &egui::Ui,
    key: &LoadKey,
    extra: &str,
    value: &mut String,
    secret_bearing: bool,
) -> bool {
    match poll(ui, key, extra, value.as_bytes(), secret_bearing) {
        Some(v) => {
            zeroize::Zeroize::zeroize(value);
            *value = v.into_string();
            true
        }
        None => false,
    }
}

/// Draw the control in the field's row, after the field: "Load from file…",
/// or "Loading…" with a Cancel button while pending. `flag` names the field
/// in the dialog's title.
pub fn button(ui: &mut egui::Ui, key: &LoadKey, flag: &'static str, extra: &str, value: &[u8]) {
    let ctx = ui.ctx().clone();
    match slot_of(&ctx, key) {
        Some(s) if !s.inner.cancelled.load(Ordering::SeqCst) => {
            ui.add_enabled(false, egui::Button::new(LOADING_LABEL).small());
            if ui
                .add(egui::Button::new(CANCEL_LABEL).small())
                .on_hover_text("Stop loading. Nothing read after this is used.")
                .clicked()
            {
                s.inner.cancel();
                if !s.inner.live.load(Ordering::SeqCst) {
                    remove_slot(&ctx, key);
                }
                ctx.request_repaint();
            }
        }
        Some(_) => {
            ui.add_enabled(false, egui::Button::new(LOAD_LABEL).small())
                .on_disabled_hover_text(PARKED_HOVER);
        }
        None if registry(&ctx).parked_on_form(&key.bin, &key.sub) >= PARKED_CAP => {
            ui.add_enabled(false, egui::Button::new(LOAD_LABEL).small())
                .on_disabled_hover_text(PARKED_CAP_HOVER);
        }
        None if !secrets_enabled(&ctx) => {
            ui.add_enabled(false, egui::Button::new(LOAD_LABEL).small())
                .on_disabled_hover_text(off_linux_line(key));
        }
        None => {
            let resp = ui.add(egui::Button::new(LOAD_LABEL).small()).on_hover_text(
                "Read this field's value from a file. The file holds the value on one \
                     line; one trailing line end is removed.",
            );
            if resp.clicked() && ui.is_enabled() {
                let asked = registry(&ctx).fingerprint(extra, value);
                start(&ctx, key, flag, asked);
            }
        }
    }
}

/// Draw the note under the field's row: the post-load line, a refusal or a
/// stale-answer note, while the field still holds what it held then; and, on
/// an OS without private channels, the visible argv line (§4.9).
pub fn note(ui: &mut egui::Ui, key: &LoadKey, extra: &str, value: &[u8]) {
    let ctx = ui.ctx().clone();
    if let Some(n) = ctx.data(|d| d.get_temp::<ShownNote>(key.note_id())) {
        if n.at == registry(&ctx).fingerprint(extra, value) && n.epoch == form_epoch(&ctx) {
            let text = note_text(n.note);
            match n.note {
                Note::Loaded => {
                    ui.weak(text);
                }
                Note::Stale | Note::Failed(_) => {
                    ui.colored_label(egui::Color32::from_rgb(220, 60, 60), text);
                }
            }
        } else {
            ctx.data_mut(|d| d.remove::<ShownNote>(key.note_id()));
        }
    }
    if !secrets_enabled(&ctx) {
        ui.weak(off_linux_line(key));
    }
}

#[cfg(feature = "test-hooks")]
#[derive(Clone, Copy)]
struct OsOverride(&'static str);

#[cfg(feature = "test-hooks")]
fn os_override_id() -> egui::Id {
    egui::Id::new("mnemonic_gui_secret_load_os_override")
}

/// Make [`note`] in `ctx` act as on `os` (test hook: the §4.9 line is
/// compiled out of reach on Linux, where `current_os()` is a constant).
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn install_os_override(ctx: &egui::Context, os: &'static str) {
    ctx.data_mut(|d| d.insert_temp(os_override_id(), OsOverride(os)));
}

#[cfg(feature = "test-hooks")]
fn note_os(ctx: &egui::Context) -> &'static str {
    ctx.data(|d| d.get_temp::<OsOverride>(os_override_id()))
        .map_or_else(crate::form::channels::current_os, |o| o.0)
}

#[cfg(not(feature = "test-hooks"))]
fn note_os(_ctx: &egui::Context) -> &'static str {
    crate::form::channels::current_os()
}

/// The §4.9 line for `key` on an OS without private channels: B1's text,
/// naming its sibling file flag when it has one (policy P3).
pub fn off_linux_line(key: &LoadKey) -> String {
    if key.field == crate::form::card_intake::INTAKE_KEY
        && crate::form::card_intake::targets_for(&key.bin, &key.sub).is_some()
    {
        return "Use --mk1 and --md1 for public cards. For secret cards on this system, use the CLI directly.".into();
    }
    crate::form::stdin_field::off_linux_text(crate::form::secret_file_read::sibling_file_flag(
        &key.bin, &key.sub, &key.field,
    ))
}

/// Whether secret fields accept input on this (or the overridden) OS: an OS in
/// `private_channels_on`. Off it every secret field is disabled with its Load
/// control, as B1 does for the stdin field (policy P3).
pub fn secrets_enabled(ctx: &egui::Context) -> bool {
    crate::form::stdin_field::enabled_on(note_os(ctx))
}

fn start(ctx: &egui::Context, key: &LoadKey, flag: &'static str, asked: Fingerprint) {
    let inner = Arc::new(Inner {
        bin: key.bin.clone(),
        sub: key.sub.clone(),
        state: Mutex::new(State::Waiting),
        cancelled: AtomicBool::new(false),
        live: AtomicBool::new(true),
    });
    registry(ctx).register(&inner);
    ctx.data_mut(|d| {
        d.insert_temp(
            key.slot_id(),
            SecretLoad {
                inner: inner.clone(),
                asked,
            },
        );
        d.remove::<ShownNote>(key.note_id());
    });
    let req = PickRequest {
        dialog: PathDialog::Open,
        flag,
        start_dir: None,
        file_name: None,
        purpose: PickPurpose::SecretLoad,
    };
    let reader = reader_for(ctx);
    let hook = installed_hook(ctx);
    let repaint = ctx.clone();
    path_picker::picker_for(ctx).pick(
        req,
        Box::new(move |answer| on_answer(inner, reader, hook, answer, repaint)),
    );
}

/// The picker's reply: check `cancelled`, then MOVE the path into a reader
/// thread (§3.3). A failed spawn answers `ReadFailed`.
fn on_answer(
    inner: Arc<Inner>,
    reader: SecretReader,
    hook: Option<ReaderStartHook>,
    answer: Option<PathBuf>,
    repaint: egui::Context,
) {
    let finish = |inner: &Inner, repaint: &egui::Context| {
        inner.live.store(false, Ordering::SeqCst);
        repaint.request_repaint();
    };
    let Some(path) = answer else {
        if let Ok(mut g) = inner.state.lock() {
            *g = State::Done;
        }
        finish(&inner, &repaint);
        return;
    };
    if inner.cancelled.load(Ordering::SeqCst) {
        drop(path);
        finish(&inner, &repaint);
        return;
    }
    let theirs = inner.clone();
    let their_repaint = repaint.clone();
    let spawned = std::thread::Builder::new()
        .name("mnemonic-gui-secret-read".into())
        .spawn(move || {
            if let Some(h) = &hook {
                h();
            }
            if !theirs.cancelled.load(Ordering::SeqCst) {
                let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| reader(path)))
                    .unwrap_or(Err(LoadError::ReadFailed(io::ErrorKind::Other)));
                if let Ok(mut g) = theirs.state.lock() {
                    // Checked under the lock: a Cancel either came first (the
                    // answer is dropped here) or replaces it after.
                    if !theirs.cancelled.load(Ordering::SeqCst) && matches!(*g, State::Waiting) {
                        *g = State::Read(read);
                    }
                }
            }
            theirs.live.store(false, Ordering::SeqCst);
            their_repaint.request_repaint();
        });
    if let Err(e) = spawned {
        if let Ok(mut g) = inner.state.lock() {
            if matches!(*g, State::Waiting) {
                *g = State::Read(Err(LoadError::ReadFailed(e.kind())));
            }
        }
        finish(&inner, &repaint);
    }
}
