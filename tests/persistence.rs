//! state.json round-trip + never-persist audit (SPEC §B.10 + Phase 8).
//!
//! Cells:
//!   - Round-trip: write PersistedState → read → assert equality.
//!   - Never-persist set: write a state with secret-class entries; read;
//!     assert NONE of `SECRET_FLAG_NAMES`, `SECRET_NODE_TYPES_ARGV`,
//!     `SECRET_SLOT_SUBKEYS` survives. The audit reads the SECRET_*
//!     constants DYNAMICALLY (not hard-coded literals) so adding new
//!     upstream secret-bearing variants automatically extends the audit.
//!   - Schema-version migration: write a state with the wrong version;
//!     assert load returns None and leaves the original in place.
//!   - Schema-load round-trip / flag-name stability: serialize then
//!     deserialize a populated FormState; assert in-place stability.

use std::collections::BTreeMap;
use std::fs;

use mnemonic_gui::form::slot_editor::{SlotRow, SlotState, SlotSubkey};
use mnemonic_gui::persistence::{
    load, redact_for_persistence, redact_persisted_state, save, PersistedState, SCHEMA_VERSION,
};
use mnemonic_gui::schema::{FlagValue, FormState};
use mnemonic_gui::secrets::{SECRET_FLAG_NAMES, SECRET_NODE_TYPES_ARGV, SECRET_SLOT_SUBKEYS};

fn watch_only_form() -> FormState {
    FormState::from_pairs(vec![
        ("--network", FlagValue::Dropdown("mainnet".into())),
        ("--scheme", FlagValue::Dropdown("bip84".into())),
        ("--account", FlagValue::Number(0)),
    ])
    .with_slots(SlotState {
        rows: vec![
            SlotRow {
                index: 0,
                subkey: SlotSubkey::Xpub,
                value: "xpub...".into(),
            },
            SlotRow {
                index: 0,
                subkey: SlotSubkey::Fingerprint,
                value: "00000000".into(),
            },
        ],
    })
}

fn mixed_form_with_secrets() -> FormState {
    FormState::from_pairs(vec![
        ("--network", FlagValue::Dropdown("mainnet".into())),
        ("--scheme", FlagValue::Dropdown("bip84".into())),
        ("--passphrase", FlagValue::Text("hunter2".into())), // SECRET
        ("--bip38-passphrase", FlagValue::Text("scrypt".into())), // SECRET
        ("--passphrase-stdin", FlagValue::Boolean(true)), // SECRET
        (
            "--from",
            FlagValue::NodeValueComposite {
                node: "phrase".into(), // SECRET
                value: "abandon...".into(),
            },
        ),
        (
            "--to",
            FlagValue::NodeValueComposite {
                node: "xpub".into(), // watch-only — persists
                value: "".into(),
            },
        ),
    ])
    .with_slots(SlotState {
        rows: vec![
            SlotRow {
                index: 0,
                subkey: SlotSubkey::Phrase, // SECRET
                value: "abandon abandon...".into(),
            },
            SlotRow {
                index: 1,
                subkey: SlotSubkey::Xpub, // watch-only — persists
                value: "xpub...".into(),
            },
            SlotRow {
                index: 2,
                subkey: SlotSubkey::Wif, // SECRET
                value: "Kxxxxx...".into(),
            },
            SlotRow {
                index: 3,
                subkey: SlotSubkey::Fingerprint, // watch-only — persists
                value: "deadbeef".into(),
            },
        ],
    })
}

fn populated_persisted_state(form: FormState) -> PersistedState {
    let mut map = BTreeMap::new();
    map.insert("mnemonic:bundle".into(), form);
    let mut subs = BTreeMap::new();
    subs.insert("mnemonic".into(), "bundle".into());
    subs.insert("md".into(), "inspect".into());
    PersistedState {
        schema_version: SCHEMA_VERSION,
        last_cli_tab: "mnemonic".into(),
        last_subcommand_per_tab: subs,
        window_size: Some([1024.0, 768.0]),
        window_position: Some([100.0, 100.0]),
        show_cmdline: true,
        show_stdout: true,
        show_stderr: false,
        form_state_per_subcommand: map,
        ..Default::default()
    }
}

#[test]
fn cell_1_round_trip_watch_only_state() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let original = populated_persisted_state(watch_only_form());
    save(&original, &path).unwrap();
    let loaded = load(&path).expect("load");
    assert_eq!(loaded.schema_version, SCHEMA_VERSION);
    assert_eq!(loaded.last_cli_tab, "mnemonic");
    assert_eq!(
        loaded.last_subcommand_per_tab.get("mnemonic").unwrap(),
        "bundle"
    );
    assert_eq!(loaded.window_size, Some([1024.0, 768.0]));
    assert!(loaded.show_cmdline);
    assert!(!loaded.show_stderr);
    let loaded_form = loaded.form_state_per_subcommand.get("mnemonic:bundle").unwrap();
    // Watch-only form has 3 values; all survive.
    assert_eq!(loaded_form.values.len(), 3);
    assert_eq!(loaded_form.slots.rows.len(), 2);
}

#[test]
fn cell_2_never_persist_audit_strips_all_secret_flags() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let mixed = populated_persisted_state(mixed_form_with_secrets());
    save(&mixed, &path).unwrap();

    // Read the raw on-disk JSON. NO secret-class flag name may appear
    // anywhere in the serialized representation.
    let on_disk = fs::read_to_string(&path).unwrap();

    for secret_flag in SECRET_FLAG_NAMES {
        assert!(
            !on_disk.contains(secret_flag),
            "secret flag {} leaked to disk:\n{}",
            secret_flag,
            on_disk
        );
    }
    // NodeValueComposite node tokens — quoted ("node-name") match.
    // cycle-3 H3: iterate the WIDE argv/redaction set (narrow + minikey) so the
    // authoritative redaction set is exercised here too (defense-in-depth). The
    // genuine minikey on-disk proof lives in tests/h3_minikey_secret_surfaces.rs
    // (this fixture has only phrase/xpub composites, so the minikey iteration is
    // a no-op against THIS state — the loop just tracks the authoritative set).
    for node in SECRET_NODE_TYPES_ARGV {
        let quoted = format!("\"{}\"", node);
        assert!(
            !on_disk.contains(&quoted),
            "secret node token {} leaked to disk via NodeValueComposite:\n{}",
            quoted,
            on_disk
        );
    }
    // R1 I-2 fold: `SlotSubkey` derives Serialize WITHOUT
    // #[serde(rename_all = "snake_case")], so serde emits PascalCase
    // variant names. The lowercase as_str() form (defence-in-depth)
    // passes vacuously because serde never produces it; the load-bearing
    // check is the PascalCase form, which exercises the actual
    // serialization path.
    const SECRET_SUBKEY_PASCAL: &[&str] = &["Phrase", "Entropy", "Wif", "Xprv"];
    for name in SECRET_SUBKEY_PASCAL {
        let quoted = format!("\"{}\"", name);
        assert!(
            !on_disk.contains(&quoted),
            "secret slot subkey {} (PascalCase) found in on-disk JSON — \
             redact_for_persistence is broken",
            quoted
        );
    }
    // Lowercase form retained as defence-in-depth: if a future
    // #[serde(rename_all = "snake_case")] annotation lands, this guard
    // catches the migration without rewriting the test.
    for subkey in SECRET_SLOT_SUBKEYS {
        let quoted_lc = format!("\"{}\"", subkey);
        assert!(
            !on_disk.contains(&quoted_lc),
            "secret slot subkey {} (lowercase) found in on-disk JSON",
            quoted_lc
        );
    }
    // Specifically: known secret VALUES from the fixture must not survive.
    for leak in [
        "hunter2",
        "scrypt",
        "abandon",
        "Kxxxxx",
    ] {
        assert!(
            !on_disk.contains(leak),
            "secret value `{}` leaked to disk:\n{}",
            leak,
            on_disk
        );
    }
}

#[test]
fn cell_3_watch_only_values_survive_redaction() {
    let mixed = mixed_form_with_secrets();
    let redacted = redact_for_persistence(&mixed);

    // Watch-only values that MUST survive:
    assert!(redacted
        .values
        .iter()
        .any(|(k, _)| k == "--network"));
    assert!(redacted
        .values
        .iter()
        .any(|(k, _)| k == "--scheme"));
    // The --to NodeValueComposite with node="xpub" must survive.
    assert!(redacted.values.iter().any(|(k, v)| k == "--to"
        && matches!(v, FlagValue::NodeValueComposite { node, .. } if node == "xpub")));

    // Secret-class values that MUST NOT survive:
    assert!(!redacted
        .values
        .iter()
        .any(|(k, _)| k == "--passphrase"));
    assert!(!redacted
        .values
        .iter()
        .any(|(k, _)| k == "--bip38-passphrase"));
    assert!(!redacted
        .values
        .iter()
        .any(|(k, _)| k == "--passphrase-stdin"));
    // The --from NodeValueComposite with node="phrase" must NOT survive.
    assert!(!redacted.values.iter().any(|(k, v)| k == "--from"
        && matches!(v, FlagValue::NodeValueComposite { node, .. } if node == "phrase")));

    // Slots: watch-only Xpub + Fingerprint survive; Phrase + Wif don't.
    let subkeys: Vec<SlotSubkey> = redacted.slots.rows.iter().map(|r| r.subkey).collect();
    assert!(subkeys.contains(&SlotSubkey::Xpub));
    assert!(subkeys.contains(&SlotSubkey::Fingerprint));
    assert!(!subkeys.contains(&SlotSubkey::Phrase));
    assert!(!subkeys.contains(&SlotSubkey::Wif));
}

#[test]
fn cell_4_schema_version_mismatch_preserves_original() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let bak = path.with_extension("json.bak");

    // Write a state.json with a stale schema_version.
    let mut state = populated_persisted_state(watch_only_form());
    state.schema_version = 999;
    let raw = serde_json::to_string_pretty(&state).unwrap();
    fs::write(&path, &raw).unwrap();
    assert!(!bak.exists(), "bak must not pre-exist");

    let result = load(&path);
    assert!(result.is_none(), "stale-version load must return None");
    assert!(!bak.exists(), "a legacy draft must not become a backup");
    assert_eq!(fs::read_to_string(&path).unwrap(), raw);
}

#[test]
fn cell_5_missing_file_yields_none() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    assert!(load(&path).is_none(), "missing file → None");
}

// Preservation is pinned by persistence_wiring_v0_35_0 T3.
#[test]
fn cell_6_malformed_json_yields_none() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    fs::write(&path, "{not valid json").unwrap();
    assert!(load(&path).is_none(), "malformed JSON → None");
}

#[test]
fn cell_7_form_state_round_trip_in_memory() {
    // Schema-load round-trip: serialize then deserialize a populated
    // FormState. Watch-only flags / slots survive byte-identically.
    let original = watch_only_form();
    let json = serde_json::to_string(&original).unwrap();
    let back: FormState = serde_json::from_str(&json).unwrap();

    assert_eq!(back.values.len(), original.values.len());
    assert_eq!(back.slots.rows.len(), original.slots.rows.len());
    for (orig, restored) in original.slots.rows.iter().zip(back.slots.rows.iter()) {
        assert_eq!(orig.index, restored.index);
        assert_eq!(orig.subkey, restored.subkey);
        assert_eq!(orig.value, restored.value);
    }
}

#[test]
fn cell_8_dynamic_secret_set_audit_no_hardcoded_literals() {
    // Sanity: the test reads SECRET_NODE_TYPES_ARGV + SECRET_SLOT_SUBKEYS
    // FROM THE LIBRARY (re-exported from
    // `mnemonic_toolkit::secret_taxonomy` since v0.4.0; was
    // build.rs-generated in v0.3.x) — not hard-coded literals here.
    // R1 I-4 fold: dynamic source so adding new upstream
    // is_secret_bearing variants automatically extends the audit.
    // cycle-3 H3: the wide argv/redaction set is the authoritative
    // composite-drop set used by `redact_for_persistence`.
    assert!(!SECRET_NODE_TYPES_ARGV.is_empty());
    assert!(!SECRET_SLOT_SUBKEYS.is_empty());
    // Every entry in these arrays must be excluded from redacted output.
    let mixed = mixed_form_with_secrets();
    let redacted = redact_for_persistence(&mixed);
    for sk in &mixed.slots.rows {
        if SECRET_SLOT_SUBKEYS.contains(&sk.subkey.as_str()) {
            assert!(
                !redacted
                    .slots
                    .rows
                    .iter()
                    .any(|r| r.subkey == sk.subkey),
                "subkey {:?} not stripped",
                sk.subkey
            );
        }
    }
}

#[test]
fn cell_9_redact_persisted_state_idempotent() {
    // Redacting twice gives the same result.
    let state = populated_persisted_state(mixed_form_with_secrets());
    let once = redact_persisted_state(&state);
    let twice = redact_persisted_state(&once);
    assert_eq!(
        serde_json::to_string(&once).unwrap(),
        serde_json::to_string(&twice).unwrap()
    );
}

#[test]
fn cell_11_save_stamps_current_schema_version_even_with_default_input() {
    // R1 I-1 fold regression guard. PersistedState::default() has
    // schema_version: 0 would make load() refuse the saved draft.
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let default_state = PersistedState::default();
    assert_eq!(default_state.schema_version, 0, "default must be 0");
    save(&default_state, &path).unwrap();

    // Reload and verify schema_version got stamped to SCHEMA_VERSION.
    let loaded = load(&path).expect("default round-trip must succeed");
    assert_eq!(loaded.schema_version, SCHEMA_VERSION);
    let bak = path.with_extension("json.bak");
    assert!(
        !bak.exists(),
        "no .bak should be created — save() stamped current version"
    );
}

#[test]
fn cell_10_save_creates_parent_dirs() {
    // Config dir may not exist on first launch; save() must mkdir -p.
    let dir = tempfile::TempDir::new().unwrap();
    let nested = dir.path().join("a/b/c/state.json");
    let state = populated_persisted_state(watch_only_form());
    save(&state, &nested).unwrap();
    assert!(nested.exists());
}

// ─── v0.2 Phase B.1: secret_widgets never persist, both directions ───────

#[test]
fn secret_widgets_round_trip_never_persists_both_directions() {
    // SPEC §10 R1 N-4 fold: FormState::secret_widgets carries
    // #[serde(skip)], so the never-persist invariant is enforced by
    // type. Both directions must hold:
    //   (a) Serialize a populated FormState → secret_widgets absent.
    //   (b) Deserialize an arbitrary FormState JSON → secret_widgets
    //       default-constructs to empty.
    use mnemonic_gui::form::secret_widget::SecretLineEdit;

    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let mut form = FormState::default();
    form.values.push((
        "--network".to_string(),
        FlagValue::Dropdown("mainnet".into()),
    ));
    form.secret_widgets
        .insert("--passphrase".into(), vec![SecretLineEdit::from_text("hunter2")]);
    let mut state = PersistedState::default();
    state
        .form_state_per_subcommand
        .insert("mnemonic:bundle".into(), form);
    save(&state, &path).unwrap();

    let on_disk = fs::read_to_string(&path).unwrap();
    assert!(
        !on_disk.contains("secret_widgets"),
        "secret_widgets key must not appear on disk: {}",
        on_disk
    );
    assert!(
        !on_disk.contains("--passphrase"),
        "secret-flag name must not appear on disk: {}",
        on_disk
    );
    assert!(
        !on_disk.contains("hunter2"),
        "secret value must not appear on disk: {}",
        on_disk
    );

    // Direction (b): load it back; secret_widgets is empty.
    let loaded = load(&path).expect("round-trip must succeed");
    let new_form = loaded
        .form_state_per_subcommand
        .get("mnemonic:bundle")
        .expect("subcommand state present");
    assert!(
        new_form.secret_widgets.is_empty(),
        "deserialized secret_widgets must be empty (serde skip + Default)"
    );
    assert!(new_form.values.iter().any(|(k, _)| k == "--network"));
}

// ════════════════════════════════════════════════════════════════════════
// F6 (I-3) — address-of-xpub inference-dropdown load-time migration
// ════════════════════════════════════════════════════════════════════════
//
// Any user who ever opened `xpub-search-address-of-xpub` on ≤ v0.57.0 has
// `("--address-type", Dropdown("p2pkh"))` + `("--network", Dropdown("mainnet"))`
// persisted (the pre-F6 materialized opts[0]). The load-time migration DROPS
// exactly those two stale values under EXACTLY the flattened key
// `"mnemonic:xpub-search-address-of-xpub"` so a rehydrated form re-materializes
// the F6 inference sentinel `Dropdown("")` → emits nothing → the toolkit infers
// (else a funds false-negative "no match" persists post-upgrade). It preserves a
// deliberately-chosen non-default, is idempotent, and never touches other forms.

fn addr_form(values: Vec<(&str, FlagValue)>) -> FormState {
    FormState::from_pairs(values.into_iter().map(|(k, v)| (k.to_string(), v)))
}

fn persisted_with(key: &str, form: FormState) -> PersistedState {
    let mut map = BTreeMap::new();
    map.insert(key.to_string(), form);
    PersistedState {
        schema_version: SCHEMA_VERSION,
        last_cli_tab: "mnemonic".into(),
        last_subcommand_per_tab: BTreeMap::new(),
        window_size: None,
        window_position: None,
        show_cmdline: true,
        show_stdout: true,
        show_stderr: true,
        form_state_per_subcommand: map,
        ..Default::default()
    }
}

/// The persisted `Dropdown` value string for `name`, or `None` if absent /
/// a different variant.
fn dropdown_of(form: &FormState, name: &str) -> Option<String> {
    form.values.iter().find_map(|(k, v)| match v {
        FlagValue::Dropdown(s) if k == name => Some(s.clone()),
        _ => None,
    })
}

const ADDR_KEY: &str = "mnemonic:xpub-search-address-of-xpub";

#[test]
fn f6_migration_drops_stale_p2pkh_and_mainnet_under_exact_key() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let form = addr_form(vec![
        ("--address-type", FlagValue::Dropdown("p2pkh".into())),
        ("--network", FlagValue::Dropdown("mainnet".into())),
        // an unrelated non-secret context value must be untouched
        ("--xpub", FlagValue::Text("xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V".into())),
    ]);
    save(&persisted_with(ADDR_KEY, form), &path).unwrap();

    let loaded = load(&path).expect("load");
    let form = loaded.form_state_per_subcommand.get(ADDR_KEY).unwrap();
    assert_eq!(
        dropdown_of(form, "--address-type"),
        None,
        "stale materialized --address-type p2pkh must be dropped → re-infers"
    );
    assert_eq!(
        dropdown_of(form, "--network"),
        None,
        "stale materialized --network mainnet must be dropped → re-infers"
    );
    assert!(
        form.values.iter().any(|(k, _)| k == "--xpub"),
        "the unrelated --xpub context value must survive the migration"
    );
}

#[test]
fn f6_migration_preserves_deliberate_non_default_selection() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let form = addr_form(vec![
        ("--address-type", FlagValue::Dropdown("p2tr".into())),
        ("--network", FlagValue::Dropdown("signet".into())),
    ]);
    save(&persisted_with(ADDR_KEY, form), &path).unwrap();

    let loaded = load(&path).expect("load");
    let form = loaded.form_state_per_subcommand.get(ADDR_KEY).unwrap();
    assert_eq!(
        dropdown_of(form, "--address-type"),
        Some("p2tr".into()),
        "a deliberately-chosen p2tr (≠ the stale p2pkh) must be PRESERVED"
    );
    assert_eq!(
        dropdown_of(form, "--network"),
        Some("signet".into()),
        "a deliberately-chosen signet (≠ the stale mainnet) must be PRESERVED"
    );
}

#[test]
fn f6_migration_is_idempotent_on_the_inference_sentinel() {
    // A form already carrying the post-fix Dropdown("") sentinel must survive
    // load unchanged (post-fix "" ≠ "p2pkh"/"mainnet").
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let form = addr_form(vec![
        ("--address-type", FlagValue::Dropdown(String::new())),
        ("--network", FlagValue::Dropdown(String::new())),
    ]);
    save(&persisted_with(ADDR_KEY, form), &path).unwrap();

    let loaded = load(&path).expect("load");
    let form = loaded.form_state_per_subcommand.get(ADDR_KEY).unwrap();
    assert_eq!(
        dropdown_of(form, "--address-type"),
        Some(String::new()),
        "the Dropdown(\"\") sentinel must survive (idempotent)"
    );
    assert_eq!(
        dropdown_of(form, "--network"),
        Some(String::new()),
        "the Dropdown(\"\") sentinel must survive (idempotent)"
    );
}

#[test]
fn f6_migration_never_touches_other_forms() {
    // The SAME (flag, value) that IS dropped under the address-of-xpub key must
    // be PRESERVED under a different real subcommand key — proving the migration
    // is gated on the EXACT flattened key, not the flag/value alone.
    // (`path-of-xpub` also carries a Dropdown `--network`.)
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let form = addr_form(vec![("--network", FlagValue::Dropdown("mainnet".into()))]);
    save(
        &persisted_with("mnemonic:xpub-search-path-of-xpub", form),
        &path,
    )
    .unwrap();

    let loaded = load(&path).expect("load");
    let form = loaded
        .form_state_per_subcommand
        .get("mnemonic:xpub-search-path-of-xpub")
        .unwrap();
    assert_eq!(
        dropdown_of(form, "--network"),
        Some("mainnet".into()),
        "another form's persisted --network mainnet must NOT be touched by the F6 migration"
    );
}

/// G3 (bug hunt 2026-11-25): `state.json` holds descriptors, xpubs,
/// fingerprints and paths (secrets are stripped) — owner-only on Unix, also
/// when it replaces an older world-readable file, and also via
/// `save_if_changed` (the autosave path).
#[cfg(unix)]
#[test]
fn g3_state_json_is_owner_only_on_unix() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    // an older GUI's world-readable file
    fs::write(&path, "{}").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    let state = populated_persisted_state(watch_only_form());
    save(&state, &path).unwrap();
    let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode & 0o077, 0, "state.json mode {mode:o} is readable by others");
    assert!(load(&path).is_some(), "still loads");

    let path2 = dir.path().join("sub").join("state.json");
    let mut cache = None;
    assert!(mnemonic_gui::persistence::save_if_changed(&state, &path2, &mut cache).unwrap());
    let mode = fs::metadata(&path2).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode & 0o077, 0, "autosave mode {mode:o}");
    // no temp left behind
    let left: Vec<_> = fs::read_dir(dir.path().join("sub")).unwrap().collect();
    assert_eq!(left.len(), 1);
}

// ─── 2026-11-26 flag renames: a pre-rename autosave keeps its choice ────────
//
// `--template` → `--scheme` (toolkit wallet-scheme verbs), `--archetype` →
// `--scheme` (build-descriptor), `md compose --preset` → `--scheme`, `md compose --path` → `--spend-path`,
// `ms derive --template` → `--origin-path`. The load-time pass moves the old
// key to the new one; without it the old entry is an unknown flag that never
// renders or emits, and the user's selection silently resets.

fn schema_sub(form_key: &str) -> &'static mnemonic_gui::schema::SubcommandSchema {
    let (cli, sub) = form_key.split_once(':').unwrap();
    let sch = match cli {
        "mnemonic" => &mnemonic_gui::schema::mnemonic::SCHEMA,
        "md" => &mnemonic_gui::schema::md::SCHEMA,
        "ms" => &mnemonic_gui::schema::ms::SCHEMA,
        other => panic!("unexpected cli {other}"),
    };
    sch.subcommands.iter().find(|s| s.name == sub).unwrap()
}

#[test]
fn legacy_flag_renames_name_real_schema_flags() {
    use mnemonic_gui::persistence::LEGACY_FLAG_RENAMES;
    assert_eq!(LEGACY_FLAG_RENAMES.len(), 11);
    for form_key in ["mnemonic:export-wallet", "mnemonic:restore"] {
        assert!(
            LEGACY_FLAG_RENAMES.contains(&(form_key, "--output", "--out")),
            "{form_key}: a saved --output file name must move to --out"
        );
    }
    for (form_key, old, new) in LEGACY_FLAG_RENAMES {
        let sub = schema_sub(form_key);
        assert!(
            sub.flags.iter().any(|f| f.name == *new),
            "{form_key}: {new} must be a schema flag"
        );
        assert!(
            !sub.flags.iter().any(|f| f.name == *old),
            "{form_key}: {old} must no longer be a schema flag"
        );
    }
}

#[test]
fn legacy_flag_rename_moves_a_pre_rename_value_on_load() {
    use mnemonic_gui::persistence::LEGACY_FLAG_RENAMES;
    for (form_key, old, new) in LEGACY_FLAG_RENAMES {
        let dir = tempfile::TempDir::new().unwrap();
        let path = dir.path().join("state.json");
        let value = if *form_key == "md:compose" && *old == "--path" {
            FlagValue::Text("2of3".into())
        } else if *form_key == "md:compose" {
            FlagValue::Text("kofn-recovery,2of3,older=26280".into())
        } else if *old == "--output" {
            FlagValue::Path("/tmp/x.txt".into())
        } else if *form_key == "mnemonic:build-descriptor" {
            FlagValue::Dropdown("decaying-multisig".into())
        } else {
            FlagValue::Dropdown("bip48".into())
        };
        let form = addr_form(vec![(old, value.clone()), ("--json", FlagValue::Boolean(true))]);
        save(&persisted_with(form_key, form), &path).unwrap();

        let loaded = load(&path).expect("load");
        let form = loaded.form_state_per_subcommand.get(*form_key).unwrap();
        assert!(
            !form.values.iter().any(|(k, _)| k == old),
            "{form_key}: the old {old} key must be gone"
        );
        let got: Vec<_> = form.values.iter().filter(|(k, _)| k == new).collect();
        assert_eq!(got.len(), 1, "{form_key}: exactly one {new} entry");
        assert_eq!(got[0].1, value, "{form_key}: the value moves verbatim");
        assert!(
            form.values.iter().any(|(k, _)| k == "--json"),
            "{form_key}: unrelated values survive"
        );
    }
}

#[test]
fn legacy_flag_rename_prefers_an_existing_new_key_and_is_idempotent() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let form = addr_form(vec![
        ("--template", FlagValue::Dropdown("bip44".into())),
        ("--scheme", FlagValue::Dropdown("bip86".into())),
    ]);
    save(&persisted_with("mnemonic:bundle", form), &path).unwrap();
    let loaded = load(&path).expect("load");
    save(&loaded, &path).unwrap();
    let loaded = load(&path).expect("reload");
    let form = loaded.form_state_per_subcommand.get("mnemonic:bundle").unwrap();
    assert_eq!(dropdown_of(form, "--scheme"), Some("bip86".into()));
    assert_eq!(dropdown_of(form, "--template"), None);
    assert_eq!(form.values.len(), 1);
}

#[test]
fn legacy_flag_rename_leaves_md_bip388_template_alone() {
    // md's `--template` is BIP 388 template text and was NOT renamed.
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let form = addr_form(vec![("--template", FlagValue::Text("wpkh(@0/**)".into()))]);
    save(&persisted_with("md:address", form), &path).unwrap();
    let loaded = load(&path).expect("load");
    let form = loaded.form_state_per_subcommand.get("md:address").unwrap();
    assert!(form.values.iter().any(|(k, _)| k == "--template"));
    assert!(!form.values.iter().any(|(k, _)| k == "--scheme"));
}

#[test]
fn codex_gui_slot_persist_unparsed_public_slot_never_serialized() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let mut form = watch_only_form();
    for row in &mut form.slots.rows {
        row.value = "private canary words".into();
    }
    // gui92-s2 I3: the Path and MasterXpub subkeys have their own parse arms.
    for (i, subkey) in [SlotSubkey::Path, SlotSubkey::MasterXpub].into_iter().enumerate() {
        form.slots.rows.push(SlotRow {
            index: 1 + i as u8,
            subkey,
            value: "abandon ability able".into(),
        });
    }
    save(&populated_persisted_state(form), &path).unwrap();
    let saved = fs::read_to_string(path).unwrap();
    assert!(!saved.contains("private canary words"));
    assert!(!saved.contains("abandon ability able"), "a phrase under a Path/MasterXpub slot was saved");
}

#[test]
fn codex_gui_slot_persist_legacy_draft_scrubbed_on_open() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let mut form = watch_only_form();
    form.slots.rows[0].value = "private draft marker".into();
    // gui92-s2 I3: a legacy draft holding a phrase under a Path / MasterXpub slot.
    for (i, subkey) in [SlotSubkey::Path, SlotSubkey::MasterXpub].into_iter().enumerate() {
        form.slots.rows.push(SlotRow {
            index: 1 + i as u8,
            subkey,
            value: "abandon ability able".into(),
        });
    }
    fs::write(&path, serde_json::to_vec(&populated_persisted_state(form)).unwrap()).unwrap();
    let state = load(&path).unwrap();
    let rows = &state.form_state_per_subcommand["mnemonic:bundle"].slots.rows;
    assert!(rows[0].value.is_empty());
    assert!(rows.iter().all(|r| r.value != "abandon ability able"), "Path/MasterXpub phrase survived load: {rows:?}");
    let on_disk = fs::read_to_string(&path).unwrap();
    assert!(!on_disk.contains("private draft marker"));
    assert!(!on_disk.contains("abandon ability able"));
}

#[test]
fn codex_gui_conv_persist_legacy_conversion_draft_scrubbed_and_refused() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let marker = "private conversion draft marker";
    let form = FormState::from_pairs(vec![("--from", FlagValue::NodeValueComposite {
        node: "xpub".into(),
        value: marker.into(),
    })]);
    assert!(redact_for_persistence(&form).values.is_empty());
    let schema = &mnemonic_gui::schema::mnemonic::SCHEMA;
    let sub = schema.subcommands.iter().find(|s| s.name == "convert").unwrap();
    let reason = mnemonic_gui::form::channels::plan(schema, sub, &form, &|_| None, "linux").unwrap_err();
    assert_eq!(reason.code, "invalid-public-input");
    assert!(!reason.to_string().contains(marker));
    let mut draft = PersistedState { schema_version: SCHEMA_VERSION, ..Default::default() };
    draft.form_state_per_subcommand.insert("mnemonic:convert".into(), form);
    fs::write(&path, serde_json::to_vec(&draft).unwrap()).unwrap();
    let scrubbed = load(&path).unwrap();
    assert!(scrubbed.form_state_per_subcommand["mnemonic:convert"].values.is_empty());
    assert!(!fs::read_to_string(path).unwrap().contains(marker));
}

const FROM_XPUB: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";

#[test]
fn codex_gui_conv_persist_text_from_phrase_under_a_public_node_is_never_saved_or_run() {
    // gui92-s1 F4: `restore --from xpub=<phrase>` is a plain-Text value (not a
    // node composite): the label says public, the text is a seed. Every
    // mnemonic verb with a Text `--from` drops it from the draft, scrubs it on
    // open and refuses it at plan (`invalid-public-input`).
    use mnemonic_gui::schema::FlagKind;
    let schema = &mnemonic_gui::schema::mnemonic::SCHEMA;
    let marker = "abandon ability able";
    let mut verbs = 0;
    for sub in schema.subcommands {
        if !sub.flags.iter().any(|f| f.name == "--from" && matches!(f.kind, FlagKind::Text)) {
            continue;
        }
        verbs += 1;
        for node in ["xpub", "fingerprint", "path", "mk1", "address"] {
            let form = FormState::from_pairs(vec![("--from", FlagValue::Text(format!("{node}={marker}")))]);
            let saved = redact_for_persistence(&form);
            assert!(saved.values.is_empty(), "{} {node}: saved {:?}", sub.name, saved.values);
            for os in ["linux", "macos"] {
                let e = mnemonic_gui::form::channels::plan(schema, sub, &form, &|_| None, os)
                    .expect_err("a phrase under a public node label does not run");
                assert_eq!(e.code, "invalid-public-input", "{} {node} {os}: {e}", sub.name);
                assert!(!e.to_string().contains(marker), "{} {node} {os}: {e}", sub.name);
            }
        }
    }
    assert!(verbs >= 5, "the mirror still has the Text --from verbs: {verbs}");
    // load() scrubs a legacy draft that already holds one.
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("state.json");
    let form = FormState::from_pairs(vec![("--from", FlagValue::Text(format!("xpub={marker}")))]);
    let mut draft = PersistedState { schema_version: SCHEMA_VERSION, ..Default::default() };
    draft.form_state_per_subcommand.insert("mnemonic:restore".into(), form);
    fs::write(&path, serde_json::to_vec(&draft).unwrap()).unwrap();
    let loaded = load(&path).unwrap();
    assert!(loaded.form_state_per_subcommand["mnemonic:restore"].values.is_empty());
    assert!(!fs::read_to_string(path).unwrap().contains(marker));
}

#[test]
fn codex_gui_conv_persist_text_from_public_values_and_env_references_still_run() {
    // The check judges the text under a public label, not the label alone: a
    // real xpub and an `@env:NAME` reference (the toolkit reads the variable
    // itself) keep saving and planning; a value with surrounding spaces is
    // refused (the toolkit refuses it too); the mt tab's `--from` is a free-text
    // wallet id and is not judged at plan.
    let schema = &mnemonic_gui::schema::mnemonic::SCHEMA;
    let sub = schema.subcommands.iter().find(|s| s.name == "addresses").unwrap();
    for ok in [format!("xpub={FROM_XPUB}"), "xpub=@env:MY_XPUB_1".to_string(), "xpub=@env:_FP".to_string()] {
        let form = FormState::from_pairs(vec![("--from", FlagValue::Text(ok.clone()))]);
        assert_eq!(redact_for_persistence(&form).values.len(), 1, "{ok} was dropped from the draft");
        let r = mnemonic_gui::form::channels::plan(schema, sub, &form, &|_| None, "linux");
        assert!(r.is_ok(), "{ok}: {:?}", r.err().map(|e| e.code));
    }
    for bad in [format!("xpub= {FROM_XPUB}"), format!("xpub={FROM_XPUB} "), "xpub=@env:abandon ability able".to_string(), "xpub=@env:".to_string(), "xpub=@env:1X".to_string()] {
        let form = FormState::from_pairs(vec![("--from", FlagValue::Text(bad.clone()))]);
        assert!(redact_for_persistence(&form).values.is_empty(), "{bad} was saved");
        let e = mnemonic_gui::form::channels::plan(schema, sub, &form, &|_| None, "linux").expect_err("refused");
        assert_eq!(e.code, "invalid-public-input", "{bad}");
    }
    let mt = &mnemonic_gui::schema::mt::SCHEMA;
    let enc = mt.subcommands.iter().find(|s| s.name == "encode").unwrap();
    let form = FormState::from_pairs(vec![("--from", FlagValue::Text("path=wallet-a".into()))]);
    let r = mnemonic_gui::form::channels::plan(mt, enc, &form, &|_| None, "linux");
    assert!(r.is_ok(), "mt encode --from is a free-text wallet id: {:?}", r.err().map(|e| e.code));
}

#[test]
fn public_node_prefix_variants_never_leave_the_form() {
    use mnemonic_gui::form::channels::{copy::copy_commands, plan};
    let schema = &mnemonic_gui::schema::mnemonic::SCHEMA;
    let sub = schema.subcommands.iter().find(|s| s.name == "addresses").unwrap();
    let mut draft = PersistedState { schema_version: SCHEMA_VERSION, ..Default::default() };
    for label in ["XPUB", " xpub", "xpub ", "x pub", "FINGERPRINT", "pa th", "Mk1", "Address"] {
        let marker = "private draft marker";
        let form = FormState::from_pairs(vec![("--from", FlagValue::Text(format!("{label}={marker}")))]);
        assert!(redact_for_persistence(&form).values.is_empty());
        for os in ["linux", "macos", "windows"] {
            let refusal = plan(schema, sub, &form, &|_| None, os).unwrap_err();
            assert_eq!(refusal.code, "invalid-public-input");
            assert!(!refusal.to_string().contains(marker));
        }
        let (a, b) = copy_commands(schema, sub, &form, &|_| None);
        assert!(a.text().is_none() && b.text().is_none());
        let (argv, mask) = mnemonic_gui::form::invocation::assemble_argv_with_secret_mask(schema, sub, &form);
        let index = argv.iter().position(|s| s.contains(marker)).unwrap();
        assert!(mask[index]);
        draft.form_state_per_subcommand.insert(format!("mnemonic:{label}"), form);
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    fs::write(&path, serde_json::to_vec(&draft).unwrap()).unwrap();
    let restored = load(&path).unwrap();
    assert!(restored.form_state_per_subcommand.values().all(|s| s.values.is_empty()));
    assert!(!fs::read_to_string(&path).unwrap().contains("private draft marker"));
}

#[test]
fn mt_from_wallet_id_survives_only_in_its_own_context() {
    let mut draft = PersistedState { schema_version: SCHEMA_VERSION, ..Default::default() };
    for key in ["mt:encode", "mnemonic:addresses"] {
        draft.form_state_per_subcommand.insert(key.into(), FormState::from_pairs(vec![
            ("--from", FlagValue::Text("path=wallet-a".into())),
        ]));
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    save(&draft, &path).unwrap();
    let restored = load(&path).unwrap();
    let forms = &restored.form_state_per_subcommand;
    assert!(forms["mnemonic:addresses"].values.is_empty());
    assert!(matches!(&forms["mt:encode"].values[..], [(k, FlagValue::Text(v))] if k == "--from" && v == "path=wallet-a"));
}

#[test]
fn bare_seed_words_in_public_text_are_refused_and_excluded_from_drafts() {
    use mnemonic_gui::form::channels::{copy::copy_commands, plan};
    use mnemonic_gui::form::invocation::assemble_argv_with_secret_mask;
    use mnemonic_gui::schema::{md, mnemonic};

    // Public, synthetic word-list entries. The shape guard must not depend
    // on a correct checksum, or on the phrase being in English.
    assert_eq!(bip39::Language::ALL.len(), 10);
    for lang in bip39::Language::ALL {
        let words = [lang.word_list()[0]; 12].join("\u{3000}").to_uppercase();
        let form = FormState::from_pairs(vec![("--descriptor", FlagValue::Text(words))]);
        assert!(redact_for_persistence(&form).values.is_empty());
    }
    let words = ["abandon"; 12].join(" ");
    for (schema, verb, flag) in [
        (&mnemonic::SCHEMA, "addresses", "--from"),
        (&mnemonic::SCHEMA, "xpub-search-address-of-seed", "--cosigner"),
        (&md::SCHEMA, "shape-key", "--descriptor"),
    ] {
        let sub = schema.subcommands.iter().find(|s| s.name == verb).unwrap();
        let form = FormState::from_pairs(vec![(flag, FlagValue::Text(words.clone()))]);
        assert!(redact_for_persistence(&form).values.is_empty());
        for os in ["linux", "macos", "windows"] {
            let r = plan(schema, sub, &form, &|_| None, os).unwrap_err();
            assert!(!r.to_string().contains("abandon"));
            if verb == "addresses" {
                // A kind=value field asks for the kind (journey 2026-12-23 c1).
                assert_eq!(r.code, "name-the-kind");
                continue;
            }
            assert_eq!(r.code, "invalid-public-input");
            assert_eq!(
                r.why,
                "this looks like seed words; a public field never takes a seed, and this value is not run, copied or saved: clear the field"
            );
        }
        let (a, b) = copy_commands(schema, sub, &form, &|_| None);
        assert!(a.text().is_none() && b.text().is_none());
        let (argv, mask) = assemble_argv_with_secret_mask(schema, sub, &form);
        let index = argv.iter().position(|s| s == &words).unwrap();
        assert!(mask[index]);
    }
    let mut draft = PersistedState { schema_version: SCHEMA_VERSION, ..Default::default() };
    draft.form_state_per_subcommand.insert("md:shape-key".into(), FormState::from_pairs(vec![
        ("--descriptor", FlagValue::Text(words)),
    ]));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    fs::write(&path, serde_json::to_vec(&draft).unwrap()).unwrap();
    assert!(load(&path).unwrap().form_state_per_subcommand["md:shape-key"].values.is_empty());
    assert!(!fs::read_to_string(&path).unwrap().contains("abandon"));
    // Prose in a field that takes no kind is kept (`--from` does take one in
    // the toolkit's forms, so there the same text is not saved).
    for (flag, kept) in [("--to-label", 1), ("--from", 0)] {
        let ordinary = FormState::from_pairs(vec![(flag, FlagValue::Text(
            "A public wallet label with more than twelve words for an example test".into(),
        ))]);
        assert_eq!(redact_for_persistence(&ordinary).values.len(), kept, "{flag}");
    }
}

#[test]
fn invalid_public_node_keeps_its_own_refusal_text() {
    use mnemonic_gui::form::channels::plan;
    use mnemonic_gui::schema::mnemonic;

    let sub = mnemonic::SCHEMA.subcommands.iter().find(|s| s.name == "addresses").unwrap();
    let form = FormState::from_pairs(vec![("--from", FlagValue::Text("xpub=not-a-node".into()))]);
    let r = plan(&mnemonic::SCHEMA, sub, &form, &|_| None, "linux").unwrap_err();
    assert_eq!(r.code, "invalid-public-input");
    assert_eq!(r.why, "the input does not parse as the selected public node type");
}

#[test]
fn seed_word_counts_and_composed_forms() {
    use mnemonic_gui::form::channels::plan;
    use unicode_normalization::UnicodeNormalization;
    // A free text field: there a phrase is recognized wherever it stands.
    let sub = mnemonic_gui::schema::mnemonic::SCHEMA.subcommands.iter().find(|s| s.name == "export-wallet").unwrap();
    // 11 is what `mnemonic final-word` takes: all words but the last.
    for (n, refused) in [(10, false), (11, true), (12, true), (15, true), (18, true), (21, true), (24, true), (25, true)] {
        let form = FormState::from_pairs(vec![("--wallet-name", FlagValue::Text(["abandon"; 30][..n].join(" ")))]);
        let r = plan(&mnemonic_gui::schema::mnemonic::SCHEMA, sub, &form, &|_| None, "linux");
        assert_eq!(r.is_err(), refused, "{n} words");
        assert_eq!(redact_for_persistence(&form).values.is_empty(), refused, "{n} words saved");
    }
    let list = bip39::Language::French.word_list();
    let w = list.iter().find(|w| w.nfc().collect::<String>() != **w).unwrap();
    let nfc: String = w.nfc().collect();
    let form = FormState::from_pairs(vec![("--descriptor", FlagValue::Text([nfc.as_str(); 12].join(" ")))]);
    assert!(redact_for_persistence(&form).values.is_empty(), "composed (NFC) word {nfc}");
}

#[test]
fn public_node_variant_with_a_valid_value_is_still_refused() {
    use mnemonic_gui::secrets::text_public_node_value_invalid;
    const XPUB: &str = "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";
    assert!(!text_public_node_value_invalid(&format!("xpub={XPUB}")));
    for label in ["XPUB", " xpub", "xpub ", "x pub"] {
        assert!(text_public_node_value_invalid(&format!("{label}={XPUB}")), "{label}");
    }
}

#[test]
fn bare_seed_words_in_a_public_positional_are_refused() {
    use mnemonic_gui::form::channels::copy::copy_commands;
    use mnemonic_gui::form::channels::plan;
    let md = &mnemonic_gui::schema::md::SCHEMA;
    let sub = md.subcommands.iter().find(|s| s.name == "inspect").unwrap();
    let form = FormState { positionals: vec![["abandon"; 12].join(" ")], ..Default::default() };
    let r = plan(md, sub, &form, &|_| None, "linux").unwrap_err();
    assert_eq!(r.code, "invalid-public-input");
    assert!(!r.to_string().contains("abandon"));
    let (a, b) = copy_commands(md, sub, &form, &|_| None);
    assert!(a.text().is_none() && b.text().is_none());
}

#[test]
fn b15_message_and_label_digest_guidance() {
    use mnemonic_gui::form::channels::plan;
    use mnemonic_gui::schema::{mnemonic, mt};
    for (schema,verb,flag,expected) in [
        (&mnemonic::SCHEMA,"verify-message","--message","--message-file"),
        (&mt::SCHEMA,"encode","--to-label","shorter label"),
    ] {
        let sub = schema.subcommands.iter().find(|s| s.name == verb).unwrap();
        let form = FormState::from_pairs(vec![(flag, FlagValue::Text("ab".repeat(32)))]);
        let r = plan(schema, sub, &form, &|_| None, "linux").unwrap_err();
        assert_eq!(r.code,"private-key-in-public-field");
        assert!(r.why.contains(expected),"{}",r.why);
    }
}

#[test]
fn b15_from_labels() {
    use mnemonic_gui::secrets::judge_flag;
    for (label,public) in [("Vault",true),("Vault One",true),("xpub =not-a-node",false),("5HpHagT65TZzG1PH3CSu63k8DbpvD8s5ip4nEB3kEsreAnchuDf",false)] {
        assert_eq!(judge_flag("mt encode","--from",&FlagValue::Text(label.into())).is_public(),public);
    }
}
