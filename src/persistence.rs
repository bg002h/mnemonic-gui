//! Window-state + form-state round-trip via `state.json` (SPEC §B.10).
//!
//! Persisted (SPEC §B.10):
//!   - `last_cli_tab` + `last_subcommand_per_tab`
//!   - `window_size`, `window_position`
//!   - `show_cmdline` / `show_stdout` / `show_stderr` toggles
//!   - Per-subcommand non-secret form values
//!   - Watch-only slot rows (subkey NOT in `SECRET_SLOT_SUBKEYS`)
//!
//! NEVER persisted (SPEC §10 R1 I-4; v0.4.0+ taxonomy imported from
//! `mnemonic_toolkit::secret_taxonomy`):
//!   - Any flag whose name is in `SECRET_FLAG_NAMES`
//!   - Any `values` entry whose flag name is schema-`secret: true`
//!     anywhere across the 4 CLI schemas (v0.31.1 SPEC §3 — the
//!     `secrets::schema_secret_flag_names()` name-level net)
//!   - `NodeValueComposite` entries where `node` is in `SECRET_NODE_TYPES_ARGV`
//!     (cycle-3 H3 — the wide argv/redaction set, incl. `minikey`)
//!   - The value of a slot row whose subkey is in `SECRET_SLOT_SUBKEYS`. The
//!     row itself stays, empty, as the empty row of a repeating field does:
//!     a key that went without a trace made another wallet.
//!
//! Incompatible drafts remain in place. The GUI pauses saving and warns the holder.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::app::CliTab;
use crate::form::slot_model::SlotState;
use crate::schema::{FlagKind, FlagValue, FormState};
use crate::secrets::SECRET_FLAG_NAMES;

/// Current persistence schema version. Bump when the on-disk shape
/// changes incompatibly. A mismatched draft is never restored.
pub const SCHEMA_VERSION: u32 = 1;

/// On-disk shape — what's actually written to `state.json`.
///
/// `Clone` was removed in v0.2 Phase B.1 (SPEC §3 R2 C-1 fold).
/// `BTreeMap<String, FormState>: Clone` requires `V: Clone`, and `FormState`
/// dropped its `Clone` derive when `SecretLineEdit` (which deliberately
/// does not implement `Clone`) was added. No v0.1.1 call site depended on
/// `PersistedState::clone()` (verified by source scan); `redact_for_persistence`
/// constructs the redacted value field-by-field rather than cloning.
#[derive(Default, Debug, Serialize, Deserialize)]
pub struct PersistedState {
    pub schema_version: u32,
    pub last_cli_tab: String,
    pub last_subcommand_per_tab: BTreeMap<String, String>,
    pub window_size: Option<[f32; 2]>,
    pub window_position: Option<[f32; 2]>,
    #[serde(default = "default_show_true")]
    pub show_cmdline: bool,
    #[serde(default = "default_show_true")]
    pub show_stdout: bool,
    #[serde(default = "default_show_true")]
    pub show_stderr: bool,
    /// Key form: `"<cli>:<subcommand>"`, e.g. `"mnemonic:bundle"`.
    pub form_state_per_subcommand: BTreeMap<String, FormState>,
    /// The network the holder chose for the mr tab, for all its forms; empty
    /// until there is a choice (journey 2026-12-23 i11).
    #[serde(default)]
    pub mr_network: String,
    /// False in a file of an earlier version, which saved the forms' presets
    /// as if the holder had chosen them; every save writes true.
    #[serde(default)]
    pub presets_are_choices: bool,
    /// False in a file of an earlier version, which left out every slot that
    /// held a seed or a private key; every save writes true.
    #[serde(default)]
    pub slots_are_kept: bool,
    /// What [`load`] did that the holder must read; never written.
    #[serde(skip)]
    pub load_notice: Option<String>,
}

fn default_show_true() -> bool {
    true
}

/// Filter a `FormState` to drop every entry the GUI must never persist.
/// SPEC §B.10 never-persist set:
///   - flags in `SECRET_FLAG_NAMES`
///   - any flag name declared `secret: true` ANYWHERE across the 4 CLI
///     schemas (`secrets::schema_secret_flag_names()` — v0.31.1 SPEC §3
///     belt-and-suspenders; a NAME-level net, not a guarantee that
///     secrets never enter `values`)
///   - `NodeValueComposite` whose `node` is in `SECRET_NODE_TYPES_ARGV`
///     (cycle-3 H3 — wide argv/redaction set: narrow + `minikey`)
///   - the values of slot rows whose subkey is in `SECRET_SLOT_SUBKEYS`
pub fn redact_for_persistence(state: &FormState) -> FormState {
    redact_form("", state)
}

/// May the draft of form `key` never hold `v`, the value of flag `k`? The one
/// test for saving ([`redact_form`]) and for cleaning a file on load.
fn draft_value_is_secret(key: &str, k: &str, v: &FlagValue) -> bool {
    // Drop secret-class flags.
    if SECRET_FLAG_NAMES.contains(&k) {
        return true;
    }
    // v0.31.1 (SPEC §3): drop any entry whose flag name is
    // schema-secret anywhere. Closes the FUTURE-drift class (any
    // later code path writing a secret-NAMED value is redacted at
    // persist) and incidentally closes two live plaintext leaks
    // via cross-CLI name collisions (`--phrase` on xpub-search,
    // `--ms1` on `ms repair` — see schema_secret_flag_names docs).
    if crate::secrets::schema_secret_flag_names().contains(k) {
        return true;
    }
    // Everything else is the one judge's answer (journey 2026-12-23 c1): kept
    // only when proven public for this field.
    if !crate::secrets::judge_flag(&key.replacen(':', " ", 1), k, v).is_public() {
        return true;
    }
    // DESIGN §B2–B4: a private key (xprv or WIF) pasted into a public key /
    // descriptor field never persists, wherever a field of that NAME occurs —
    // fail-closed.
    matches!(v, FlagValue::Text(s)
        if crate::secrets::PRIVATE_KEY_CONTENT_FIELDS.iter().any(|(_, f)| *f == k)
            && crate::secrets::text_holds_private_key(s))
}

/// Do the rows of flag `k` hold a secret together (one word a row)?
fn draft_rows_are_secret(key: &str, k: &str, values: &[(String, FlagValue)]) -> bool {
    crate::secrets::flag_rows_refusal(&key.replacen(':', " ", 1), k, values).is_some()
}

/// Did the holder see a SEED (or a key) in this dropped value? A public value
/// that merely does not parse (a mistyped fingerprint or descriptor) is
/// dropped too, but saying "a seed was saved" about it would be false.
fn dropped_value_may_be_a_seed(key: &str, k: &str, v: &FlagValue) -> bool {
    use crate::secrets::{PublicTextRefusal as R, Standing};
    let (text, held) = match v {
        FlagValue::NodeValueComposite { node, value } => (format!("{node} {value}"), !value.is_empty()),
        FlagValue::Text(s) | FlagValue::Path(s) => (s.clone(), !s.is_empty()),
        _ => return false,
    };
    let text = zeroize::Zeroizing::new(text);
    if !held {
        return false;
    }
    if crate::secrets::proven_public(&text) {
        return false;
    }
    match crate::secrets::judge_flag(&key.replacen(':', " ", 1), k, v) {
        // One unbroken transaction can move coins, but it holds no seed.
        Standing::Refused(R::Transaction) => {
            text.split_whitespace().count() > 1 || crate::secrets::text_holds_private_key(&text)
        }
        Standing::Refused(R::InvalidNode | R::NotItsForm) => text_may_be_a_seed(&text),
        // A public kind this field does not take (`fingerprint=5436d724`).
        Standing::Refused(R::Unnamed(_)) => {
            !crate::secrets::names_public_node(&text) || text_may_be_a_seed(&text)
        }
        // Dropped for the flag's name alone, or a secret by kind or shape.
        _ => true,
    }
}

/// Several words, or the shape of a private key.
fn text_may_be_a_seed(s: &str) -> bool {
    crate::secrets::text_holds_private_key(s)
        || crate::secrets::text_has_secret_shape(s)
        || s.split_whitespace().count() >= 4
}

/// The `--network` of an mr form.
fn is_mr_network(key: &str, flag: &str) -> bool {
    key.starts_with("mr:") && flag == "--network"
}

/// What the draft keeps of a value it may not hold (promise hunt 2026-12-24
/// F2): the empty row of a repeating field, else nothing. A key row that went
/// without a trace made a 2-of-3 form a 2-of-2.
fn empty_row(key: &str, k: &str, v: &FlagValue) -> Option<FlagValue> {
    let (tab, sub) = key.split_once(':')?;
    let flag = schema_for(CliTab::from_bin_name(tab)?)
        .subcommands
        .iter()
        .find(|s| s.name == sub)?
        .flags
        .iter()
        .find(|f| f.name == k)
        .filter(|f| f.repeating)?;
    match (&flag.kind, v) {
        // A secret text field keeps its rows in `secret_widgets`, never here.
        (FlagKind::Text, FlagValue::Text(_)) if !crate::secrets::flag_is_secret(flag) => {
            Some(FlagValue::Text(String::new()))
        }
        (FlagKind::Path { .. }, FlagValue::Path(_)) => Some(FlagValue::Path(String::new())),
        (FlagKind::NodeValueComposite(kinds), FlagValue::NodeValueComposite { node, .. }) => {
            // Only a kind of the field's own list, never typed text.
            let node = kinds.iter().find(|n| **n == node.as_str())?.to_string();
            Some(FlagValue::NodeValueComposite { node, value: String::new() })
        }
        (FlagKind::SeatRow(_), FlagValue::NodeValueComposite { .. }) => {
            Some(FlagValue::NodeValueComposite { node: String::new(), value: String::new() })
        }
        _ => None,
    }
}

/// [`crate::form::invocation::is_never_saved_flag`] for the form saved under
/// `key` (`<program>:<subcommand>`).
fn is_never_saved(key: &str, flag: &str) -> bool {
    let (cli, sub) = key.split_once(':').unwrap_or((key, ""));
    crate::form::invocation::is_never_saved_flag(cli, sub, flag)
}

pub(crate) fn redact_form(key: &str, state: &FormState) -> FormState {
    let values: Vec<(String, FlagValue)> = state
        .values
        .iter()
        // Brian 2026-11-30: a confirm-gated override is never saved.
        // Nor is the `--replace` tick.
        .filter(|(k, _)| !is_never_saved(key, k))
        // One choice for the whole tab: saved as `mr_network`.
        .filter(|(k, _)| !is_mr_network(key, k))
        .filter_map(|(k, v)| {
            let kept = if draft_value_is_secret(key, k, v)
                || draft_rows_are_secret(key, k, &state.values)
            {
                empty_row(key, k, v)?
            } else {
                v.clone()
            };
            Some((k.clone(), kept))
        })
        .collect();

    // A secret row keeps its place and its kind, never its value.
    let slot_rows = state
        .slots
        .rows
        .iter()
        .map(|r| crate::form::slot_model::SlotRow {
            index: r.index,
            subkey: r.subkey,
            // A public slot value that does not parse as its declared type may
            // be a private phrase typed under a public label: never saved.
            value: if crate::secrets::judge_slot(r).is_public() { r.value.clone() } else { String::new() },
        })
        .collect();

    FormState {
        values,
        slots: SlotState { rows: slot_rows },
        // v0.34.0 (audit I5): drop ALL positionals at persist. This layer
        // has no subcommand context, so name-aware positional redaction is
        // impossible here -- the belt is unconditional / fail-closed. Secret
        // positionals never reach state.positionals anyway (they live in
        // secret_widgets under "positional:<name>" -- type-level
        // never-persist); non-secret positionals are cheap re-pastes.
        // Serde-shape compatible: no SCHEMA_VERSION bump (no state.json
        // exists in the wild -- save/load have never had callers).
        positionals: Vec::new(),
        // SPEC §3 / v0.2 Phase B.1: secret_widgets is never persisted
        // (#[serde(skip)]) and is freshly default-constructed here so
        // the redacted FormState has the never-persist invariant
        // satisfied by type.
        secret_widgets: BTreeMap::new(),
        // v0.32.0 (node-tree builder SPEC §1.3): tree persists with every
        // node's `key`/`keys` entries BLANKED unless they have the shape of an extended public key
        // (`tree_model::is_extended_public_like`, Rules A, S and E).
        // Hashlock `hex` digests deliberately survive (public
        // commitments); diagnostics/validate_ok are absent by type.
        tree: state
            .tree
            .as_ref()
            .map(crate::form::tree_model::TreeState::redacted_for_persistence),
        // v0.32.0 P3: the "Edit as tree…" error is transient by type
        // (#[serde(skip)]) — freshly None here, same posture as
        // secret_widgets.
        edit_as_tree_error: None,
        restored: false,
    }
}

/// Apply `redact_for_persistence` to every form state in
/// `PersistedState`. Returns a new `PersistedState` with the redacted
/// entries. The original (in-memory) `PersistedState` is not mutated.
pub fn redact_persisted_state(state: &PersistedState) -> PersistedState {
    let form_state_per_subcommand: BTreeMap<String, FormState> = state
        .form_state_per_subcommand
        .iter()
        .map(|(k, v)| (k.clone(), redact_form(k, v)))
        .collect();
    PersistedState {
        schema_version: state.schema_version,
        last_cli_tab: state.last_cli_tab.clone(),
        last_subcommand_per_tab: state.last_subcommand_per_tab.clone(),
        window_size: state.window_size,
        window_position: state.window_position,
        show_cmdline: state.show_cmdline,
        show_stdout: state.show_stdout,
        show_stderr: state.show_stderr,
        form_state_per_subcommand,
        mr_network: state.mr_network.clone(),
        presets_are_choices: true,
        slots_are_kept: true,
        load_notice: None,
    }
}

/// Schema lookup by tab. Replicates the bin-private
/// `MnemonicGuiApp::schema_for` (main.rs) so the restore-validation
/// helper below is lib-side and reachable from `tests/` (v0.35.0 SPEC
/// T2 / R0-r1 M3).
fn schema_for(tab: CliTab) -> &'static crate::schema::Schema {
    match tab {
        CliTab::Mnemonic => &crate::schema::mnemonic::SCHEMA,
        CliTab::Md => &crate::schema::md::SCHEMA,
        CliTab::Ms => &crate::schema::ms::SCHEMA,
        CliTab::Mk => &crate::schema::mk::SCHEMA,
        CliTab::Mr => &crate::schema::mr::SCHEMA,
        CliTab::Mt => &crate::schema::mt::SCHEMA,
        CliTab::Me => &crate::schema::me::SCHEMA,
    }
}

/// Per-tab default subcommand — mirrors the hardcoded seed in
/// `MnemonicGuiApp::new` (`bundle` for mnemonic, `inspect` for the
/// codec tabs and `mt`, `decode` for `mr`, `ndef` for `me`).
fn default_subcommand(tab: CliTab) -> &'static str {
    match tab {
        CliTab::Mnemonic => "bundle",
        CliTab::Md | CliTab::Ms | CliTab::Mk | CliTab::Mt => "inspect",
        CliTab::Mr => "decode",
        CliTab::Me => "ndef",
    }
}

/// Validate + map the persisted tab/subcommand selections onto live app
/// selections (v0.35.0 Phase-8 wiring, SPEC Decision 2).
///
/// - `last_cli_tab` parses via [`CliTab::from_bin_name`]; unknown names
///   OR tabs whose binary is unavailable (`avail` returns `false` — the
///   caller passes `AppState::tab_available`) fall back to
///   [`CliTab::Mnemonic`].
/// - Each `last_subcommand_per_tab` entry is validated against that
///   tab's schema `subcommands`; invalid/missing entries fall back to the
///   per-tab default (`bundle`/`inspect`). Every tab gets an entry, so a
///   `PersistedState::default()` input reproduces exactly the pre-wiring
///   hardcoded selections.
pub fn restore_selections(
    state: &PersistedState,
    avail: impl Fn(CliTab) -> bool,
) -> (CliTab, BTreeMap<CliTab, String>) {
    let tab = CliTab::from_bin_name(&state.last_cli_tab)
        .filter(|t| avail(*t))
        .unwrap_or(CliTab::Mnemonic);
    let subcommands = CliTab::ALL
        .iter()
        .map(|t| {
            let restored = state
                .last_subcommand_per_tab
                .get(t.bin_name())
                .filter(|s| {
                    schema_for(*t)
                        .subcommands
                        .iter()
                        .any(|sub| sub.name == s.as_str())
                })
                .cloned()
                .unwrap_or_else(|| default_subcommand(*t).to_string());
            (*t, restored)
        })
        .collect();
    (tab, subcommands)
}

/// Redact + stamp + serialize — the single serialization used by both
/// `save` and `save_if_changed` (the content-compare debounce depends on
/// it being deterministic: the PersistedState maps are BTreeMap — do NOT
/// refactor them to HashMap, which would silently kill the skip).
///
/// R1 I-1 fold: `schema_version` is stamped to `SCHEMA_VERSION`
/// unconditionally regardless of the caller-supplied value — callers
/// cannot accidentally write a stale or zero version (which would cause
/// the next launch to refuse the draft and pause saving).
fn serialize_redacted(state: &PersistedState) -> std::io::Result<String> {
    let mut redacted = redact_persisted_state(state);
    redacted.schema_version = SCHEMA_VERSION;
    serde_json::to_string_pretty(&redacted)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

/// v0.36.0 — ATOMIC write: a per-PID sibling temp (`<file>.<pid>.tmp`,
/// file_name string append — NOT with_extension) then `fs::rename` over
/// the destination. The PID suffix is LOAD-BEARING: a shared fixed-name
/// temp lets two instances interleave writes and atomically install TORN
/// content (the rename is atomic, the bytes aren't) — per-process names
/// reduce two-instance contention to plain last-writer-wins.
/// `fs::rename` replace-on-existing is the documented std contract on
/// both Unix (rename(2)) and Windows (POSIX-semantics rename, Win10
/// 1607+) — NO remove-then-rename fallback, ever (it would recreate a
/// destination-absent window). A Windows sharing-violation failure
/// surfaces as Err with the old file intact. Power loss before the
/// rename leaves the old file intact; after, a non-ordered filesystem
/// may expose partial bytes. Invalid drafts disable GUI saves.
/// A crash between write and rename strands one inert `*.tmp` per
/// crashed PID — accepted (tiny files; no glob-clean). fsync durability
/// is a non-goal.
fn write_atomic(path: &Path, body: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let file_name = path
        .file_name()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "no file name"))?
        .to_string_lossy()
        .into_owned();
    let tmp = path.with_file_name(format!("{file_name}.{}.tmp", std::process::id()));
    // G3 (bug hunt 2026-11-25): secrets are stripped, but descriptors, xpubs,
    // fingerprints and paths stay — enough to watch the wallet. Create the
    // temp owner-only (0600) on Unix; the rename then installs that inode, so
    // an older 0644 `state.json` is replaced by a 0600 one. A stale temp of a
    // crashed process with this PID is removed first, and `create_new`
    // (O_EXCL) never follows a symlink planted at the temp path.
    let _ = fs::remove_file(&tmp);
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    opts.open(&tmp)
        .and_then(|mut f| std::io::Write::write_all(&mut f, body.as_bytes()))
        .inspect_err(|_| {
            let _ = fs::remove_file(&tmp);
        })?;
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

/// v0.36.0 — change-gated save for the autosave timer: serializes ONCE,
/// skips when the bytes equal `*last_serialized` (returns `Ok(false)` —
/// a skip touches nothing on disk), else writes atomically and returns
/// `Ok(true)`. The cache updates ONLY after the write returns Ok — a
/// failed write leaves it untouched so the next interval retries.
pub fn save_if_changed(
    state: &PersistedState,
    path: &Path,
    last_serialized: &mut Option<String>,
) -> std::io::Result<bool> {
    let body = serialize_redacted(state)?;
    if last_serialized.as_deref() == Some(body.as_str()) {
        return Ok(false);
    }
    write_atomic(path, &body)?;
    *last_serialized = Some(body);
    Ok(true)
}

/// Serialize + ATOMICALLY write the redacted state to `path` (v0.36.0:
/// per-PID temp + rename — see `write_atomic`). The on-disk JSON NEVER
/// contains secret-class entries.
pub fn save(state: &PersistedState, path: &Path) -> std::io::Result<()> {
    let body = serialize_redacted(state)?;
    write_atomic(path, &body)
}

/// Shown at the top of the window, until closed, after [`load`] took a seed
/// out of a file an earlier version wrote.
pub const SAVED_SEED_REMOVED: &str = "An earlier version may have saved a seed in this program's \
settings file. It has been removed from the file. Old copies may still be on the disk or in \
backups.";

/// Shown the same way after [`load`] read slots an earlier version saved: a
/// 2-of-3 whose third key was a seed comes back as a 2-of-2 that can run.
pub const SLOTS_MAY_BE_MISSING: &str = "An earlier version saved these forms without the slots \
that held a seed or a private key. Compare the number of keys in each form with your wallet \
before you press Run.";

/// [`SAVED_SEED_REMOVED`] when the file could not be rewritten.
fn saved_seed_not_removed(path: &Path, e: &std::io::Error) -> String {
    format!(
        "An earlier version may have saved a seed in this program's settings file, {}. It could NOT \
         be removed from the file ({e}). Delete that file yourself. Old copies may still be on \
         the disk or in backups.",
        path.display()
    )
}

/// Preserve an unreadable or incompatible draft in place. Renaming an
/// unparsed draft would keep possible secrets in an unmanaged backup and
/// could replace a previous backup. The GUI also pauses saving in this case.
pub fn load(path: &Path) -> Option<PersistedState> {
    let raw = zeroize::Zeroizing::new(fs::read_to_string(path).ok()?);
    let mut parsed: PersistedState = serde_json::from_str(&raw).ok()?;
    if parsed.schema_version != SCHEMA_VERSION {
        return None;
    }
    normalize_loaded_form_values(&mut parsed);
    // codex-gui-slot-persist: a draft written before the save-side check can
    // hold a private phrase under a public slot label. Blank it in memory and
    // rewrite the file now, so it does not wait for the next autosave.
    // Journey 2026-12-23 c1: the same for every value the save side drops now
    // (a bare seed in `restore --from`, which v0.72.0 still saved).
    let mut scrubbed = false;
    let mut seed = false;
    for (key, form) in &mut parsed.form_state_per_subcommand {
        let together: std::collections::BTreeSet<String> = form
            .values
            .iter()
            .filter(|(k, _)| draft_rows_are_secret(key, k, &form.values))
            .map(|(k, _)| k.clone())
            .collect();
        form.values.retain_mut(|(k, v)| {
            let in_rows = together.contains(k);
            if !in_rows && !draft_value_is_secret(key, k, v) {
                return true;
            }
            let empty = empty_row(key, k, v);
            if empty.as_ref() == Some(&*v) {
                return true; // the empty row the save side left
            }
            seed |= in_rows || dropped_value_may_be_a_seed(key, k, v);
            // An old draft's unticked `--passphrase-stdin` holds no text.
            scrubbed |= !matches!(v, FlagValue::Boolean(_));
            match v {
                FlagValue::Text(s) | FlagValue::Path(s) => zeroize::Zeroize::zeroize(s),
                FlagValue::NodeValueComposite { value, .. } => zeroize::Zeroize::zeroize(value),
                _ => {}
            }
            match empty {
                Some(e) => {
                    *v = e;
                    true
                }
                None => false,
            }
        });
        for row in &mut form.slots.rows {
            if !row.value.is_empty() && !crate::secrets::judge_slot(row).is_public() {
                seed |= row.subkey.is_secret_bearing() || text_may_be_a_seed(&row.value);
                scrubbed = true;
                zeroize::Zeroize::zeroize(&mut row.value);
            }
        }
        form.restored = true;
        // Positionals are never saved; a file that holds one is from an old
        // version or edited by hand.
        let form_name = key.replacen(':', " ", 1);
        form.positionals.retain_mut(|p| {
            let keep = crate::secrets::judge_positional(&form_name, "", p).is_public();
            if !keep {
                seed = true;
                scrubbed = true;
                zeroize::Zeroize::zeroize(p);
            }
            keep
        });
    }
    // Brian 2026-11-30: a confirm-gated override in a hand-edited file never
    // comes back ticked (save never writes one).
    // Nor does `--replace`.
    for (key, st) in parsed.form_state_per_subcommand.iter_mut() {
        st.values.retain(|(k, _)| !is_never_saved(key, k));
    }
    if seed {
        parsed.load_notice = Some(SAVED_SEED_REMOVED.to_string());
    }
    let slots_filled =
        |f: &FormState| f.slots.rows.iter().any(|r| !r.value.trim().is_empty());
    let slots_missing =
        !parsed.slots_are_kept && parsed.form_state_per_subcommand.values().any(slots_filled);
    if scrubbed {
        if let Err(e) = save(&parsed, path) {
            tracing::warn!("could not remove unsafe values from saved GUI state: {e}");
            if seed {
                parsed.load_notice = Some(saved_seed_not_removed(path, &e));
            }
        }
    }
    if slots_missing {
        let earlier = parsed.load_notice.take().map(|n| format!("{n}\n")).unwrap_or_default();
        parsed.load_notice = Some(format!("{earlier}{SLOTS_MAY_BE_MISSING}"));
    }
    Some(parsed)
}

/// Hint-text-defaults one-time migration (SPEC_gui_hint_text_defaults.md
/// §3.4) — LOAD-TIME ONLY (never per-frame: a per-frame clear would fight
/// the keyboard when a user types the literal default mid-session).
///
/// Pre-fix autosaves carry the seeded Text/Path schema defaults in the
/// per-subcommand `values` (e.g. `("--output", Path("-"))`); post-fix the
/// default is a `hint_text` ghost that never enters `state.values`, so a
/// stale persisted default would re-materialize as REAL editable text —
/// resurrecting the append papercut. Drop those entries on load.
///
/// Mechanics (all four spec-pinned):
///   (a) per-subcommand schema lookup keyed by the persisted `"<cli>:<sub>"`
///       map key;
///   (b) FAIL-OPEN — an unknown tab, subcommand, or flag name keeps its
///       entry verbatim (never destructive on a lookup miss);
///   (c) kind-scoped to Text/Path entries ONLY — bundle's `--account`
///       `Number(0)` hand-seed (main.rs) and every Number-kind default are
///       untouched;
///   (d) a persisted `Text("")`/`Path("")` (a legitimate post-fix autosave
///       entry) does NOT equal the default and is NOT dropped.
///
/// Semantics-preserving: argv-identical by D33 (`is_at_default` suppresses
/// both the stored-default and the absent forms) and visibility-identical
/// (no conditional rule reads any defaulted Text/Path flag — spec §2.5).
///
/// ## F6 (I-3) — the address-of-xpub inference-dropdown migration (funds-safety)
/// A SECOND, INDEPENDENT drop rule rides this load-time pass. Any user who ever
/// opened `xpub-search-address-of-xpub` on ≤ v0.57.0 has
/// `("--address-type", Dropdown("p2pkh"))` + `("--network", Dropdown("mainnet"))`
/// PERSISTED (the pre-F6 materialized `opts[0]`). The F6 consts-only fix leaves
/// those emitting, so the funds false-negative ("not my key") persists
/// post-upgrade for exactly the affected users. This migration DROPS the two
/// stale values (so a rehydrated form re-materializes the F6 inference sentinel
/// `Dropdown("")` → emits nothing → the toolkit infers). It is INDEPENDENT of
/// the `default_value else keep` gate below because BOTH flags are `None`-default
/// (they never reach that gate's Text/Path arm). It is gated on the EXACT
/// flattened persisted key so no other form's persisted dropdowns are touched, on
/// the two flag NAMES, and on the two old VALUES — a deliberately-chosen
/// non-default (e.g. `p2tr`) is PRESERVED, and it is idempotent (post-fix
/// `""` ≠ `"p2pkh"`/`"mainnet"`).
fn normalize_loaded_form_values(state: &mut PersistedState) {
    rename_legacy_flag_keys(state);
    // Earlier versions saved the preset `main` with every mr form the holder
    // opened: that was no choice (journey 2026-12-23 i11).
    if !["main", "signet", "testnet", "regtest"].contains(&state.mr_network.as_str()) {
        state.mr_network.clear();
    }
    for (key, form) in state.form_state_per_subcommand.iter_mut() {
        form.values.retain(|(k, _)| !is_mr_network(key, k));
    }
    // Journey 2026-12-24: a file of an earlier version holds the presets of
    // every form the holder opened. Those were no choices.
    let drop_presets = !state.presets_are_choices;
    for (key, form) in state.form_state_per_subcommand.iter_mut() {
        let Some((tab_name, sub_name)) = key.split_once(':') else {
            continue; // (b) malformed key → fail-open
        };
        let Some(tab) = CliTab::from_bin_name(tab_name) else {
            continue; // (b) unknown tab → fail-open
        };
        let Some(sub) = schema_for(tab)
            .subcommands
            .iter()
            .find(|s| s.name == sub_name)
        else {
            continue; // (b) unknown subcommand → fail-open
        };
        // F6 (I-3): the migration is scoped to EXACTLY this persisted key (the
        // flattened `<cli>:<sub.name>`, UNCHANGED by the F5 assembler split).
        let is_address_of_xpub = key.as_str() == "mnemonic:xpub-search-address-of-xpub";
        form.values.retain(|(name, value)| {
            let Some(flag) = sub.flags.iter().find(|f| f.name == name.as_str()) else {
                return true; // (b) unknown flag → keep
            };
            if drop_presets && is_earlier_preset(tab, sub_name, flag, value) {
                return false;
            }
            // F6 (I-3): drop the stale materialized inference-dropdown values
            // (BEFORE the default_value gate — both flags are None-default).
            if is_address_of_xpub {
                if let FlagValue::Dropdown(s) = value {
                    if (name == "--address-type" && s == "p2pkh")
                        || (name == "--network" && s == "mainnet")
                    {
                        return false; // drop → re-materializes Dropdown("") on render
                    }
                }
            }
            let Some(default_str) = flag.default_value else {
                return true; // no schema default → keep
            };
            // (c) Text/Path-scoped; (d) equality only — `""` never matches a
            // non-empty default. Any kind/value shape mismatch → keep.
            match (&flag.kind, value) {
                (FlagKind::Text, FlagValue::Text(s)) => s != default_str,
                (FlagKind::Path { .. }, FlagValue::Path(s)) => s != default_str,
                _ => true,
            }
        });
    }
}

/// A value that an earlier version's form held without the holder choosing it:
/// the main network, the first wallet scheme (and `bundle`'s bip84 seed),
/// `restore`'s first format, the first entry of the lists that now start
/// empty, and a scheme choice's `bip48` and threshold 2.
fn is_earlier_preset(
    tab: CliTab,
    sub: &str,
    flag: &crate::schema::FlagSchema,
    value: &FlagValue,
) -> bool {
    // The path family and threshold that a scheme choice used to seed.
    let multisig_form = tab == CliTab::Mnemonic
        && matches!(sub, "bundle" | "verify-bundle" | "export-wallet");
    if flag.name == "--threshold" {
        return multisig_form && matches!(value, FlagValue::Number(2));
    }
    let FlagValue::Dropdown(s) = value else {
        return false;
    };
    match flag.name {
        "--multisig-path-family" => multisig_form && s == "bip48",
        "--network" => {
            s == "mainnet"
                && matches!(flag.kind, FlagKind::Dropdown(o) if o.first() == Some(&"mainnet"))
        }
        "--scheme" => {
            tab == CliTab::Mnemonic
                && match sub {
                    "bundle" => s == "bip44" || s == "bip84",
                    "verify-bundle" | "convert" | "export-wallet" | "restore" => s == "bip44",
                    _ => false,
                }
        }
        "--format" => {
            tab == CliTab::Mnemonic
                && matches!(sub, "restore" | "import-wallet")
                && s == "bitcoin-core"
        }
        "--address-type" => tab == CliTab::Mk && sub == "address" && s == "p2pkh",
        "--script-type" => tab == CliTab::Mnemonic && sub == "convert" && s == "p2wpkh",
        "--origin-path" => tab == CliTab::Ms && sub == "derive" && s == "bip44",
        "--as" => tab == CliTab::Me && sub == "sysw-pack" && s == "descriptor",
        "--context" => tab == CliTab::Md && s == "tap",
        "--wrapper" => tab == CliTab::Md && s == "tr",
        _ => false,
    }
}

/// The 2026-11-26 flag renames, as `(persisted form key, old flag, new flag)`:
/// toolkit `--template` → `--scheme` on the five wallet-scheme verbs and
/// `build-descriptor --archetype` → `--scheme`; `md compose --preset` →
/// `--scheme`; `md compose --path` → `--spend-path` (md-cli v0.23.0);
/// `ms derive --template` → `--origin-path`; and `export-wallet` / `restore`
/// `--output` → `--out` (toolkit 0.113.0, which dropped the old spelling). A
/// consent is not here: it is never kept (`invocation::is_never_saved_flag`). The
/// other CLIs' old spellings are hidden aliases, but the GUI looks values up by the
/// schema's flag name, so an autosave written before the rename would
/// otherwise lose the user's choice (the old entry is an unknown flag:
/// kept, never rendered, never emitted).
pub const LEGACY_FLAG_RENAMES: &[(&str, &str, &str)] = &[
    ("mnemonic:bundle", "--template", "--scheme"),
    ("mnemonic:verify-bundle", "--template", "--scheme"),
    ("mnemonic:convert", "--template", "--scheme"),
    ("mnemonic:export-wallet", "--template", "--scheme"),
    ("mnemonic:restore", "--template", "--scheme"),
    ("mnemonic:build-descriptor", "--archetype", "--scheme"),
    ("md:compose", "--preset", "--scheme"),
    ("md:compose", "--path", "--spend-path"),
    ("ms:derive", "--template", "--origin-path"),
    ("mnemonic:export-wallet", "--output", "--out"),
    ("mnemonic:restore", "--output", "--out"),
];

/// Load-time rename of [`LEGACY_FLAG_RENAMES`] keys in the persisted
/// per-subcommand `values`. Value shapes are unchanged by the rename, so the
/// entry moves verbatim. Idempotent; when a form somehow carries both
/// spellings, the new one wins and the old entry is dropped.
fn rename_legacy_flag_keys(state: &mut PersistedState) {
    for (form_key, old, new) in LEGACY_FLAG_RENAMES {
        let Some(form) = state.form_state_per_subcommand.get_mut(*form_key) else {
            continue;
        };
        let has_new = form.values.iter().any(|(k, _)| k == new);
        if has_new {
            form.values.retain(|(k, _)| k != old);
        } else {
            for (k, _) in form.values.iter_mut().filter(|(k, _)| k == old) {
                *k = (*new).to_string();
            }
        }
    }
}

/// Convenience for the GUI's `directories::ProjectDirs`-based config-dir
/// lookup. SPEC §10: `<config_dir>/state.json`. Returns `None` if no
/// platform config dir is available (rare; treated as "don't persist").
///
/// v0.35.0 (Phase-8 wiring, SPEC Decision 6): when the
/// `MNEMONIC_GUI_STATE_PATH` env var is set to a non-empty value, it
/// overrides the platform config-dir resolution and is used verbatim as
/// the state-file path. This is user-visible production behavior (point
/// the GUI at an alternate state file / a throwaway path) and the test
/// seam (integration tests never touch the real config dir).
pub fn default_state_path() -> Option<std::path::PathBuf> {
    if let Ok(overridden) = std::env::var("MNEMONIC_GUI_STATE_PATH") {
        if !overridden.is_empty() {
            return Some(std::path::PathBuf::from(overridden));
        }
    }
    let dirs = directories::ProjectDirs::from("org", "mnemonic-gui", "mnemonic-gui")?;
    Some(dirs.config_dir().join("state.json"))
}
