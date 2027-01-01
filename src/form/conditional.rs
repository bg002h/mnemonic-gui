//! Per-subcommand conditional-visibility engine (SPEC §5).
//!
//! Each function pointer takes `&FormState` and returns a `FlagVisibility`
//! map listing the per-flag visibility OVERRIDES (Required / Disabled /
//! Hidden); flags absent from the map default to `Visible`.
//!
//! The constraints encoded here mirror the upstream clap-derive
//! `conflicts_with` / `required_unless_present_any` attributes in
//! `crates/mnemonic-toolkit/src/cmd/*.rs`. Phase 5's
//! `tests/conditional_visibility.rs` enumerates EVERY active constraint
//! as a discrete test cell — drift surfaces as a test failure.

use crate::form::invocation::{is_at_default, is_gui_managed_flag, ACCEPT_TIE_MISMATCH, UNTIED};
use crate::schema::{
    FlagSchema, FlagValue, FlagVisibility, FormState, SubcommandSchema, Visibility,
};

/// SPEC §6.10.7 single-sig template set, mirrored from
/// `mnemonic-toolkit::CliTemplate::is_multisig()` source-of-truth at
/// `crates/mnemonic-toolkit/src/template.rs:46-56`. Parity with the
/// toolkit's emitted `dropdown_value_in.values` set is enforced by the
/// drift gate test at `tests/gui_schema_conditional_drift.rs`.
///
/// v0.6.0 (SPEC §6.10.8 v3): the toolkit now also emits
/// `meta.template_groups.single_sig` per template-consuming subcommand;
/// `tests/schema_mirror.rs::single_sig_templates_const_matches_meta_template_groups`
/// asserts this const matches the toolkit's meta block. This pair-of-checks
/// posture (drift gate for the per-rule projection + const-vs-meta parity
/// for the bulk list) closes FOLLOWUP `gui-schema-template-groups-meta-field`
/// without coupling conditional-fn purity to a runtime subprocess fetch.
/// The const remains the runtime source-of-truth; the meta block is the
/// SPEC source-of-truth; the parity test gates them.
pub const SINGLE_SIG_TEMPLATES: &[&str] = &["bip44", "bip49", "bip84", "bip86"];

/// SPEC §6.10.8 multisig template set (mirror partition of
/// `SINGLE_SIG_TEMPLATES`). Source-of-truth: toolkit
/// `crates/mnemonic-toolkit/src/template.rs::CliTemplate::is_multisig()`
/// returning `true`. v0.7.0 SPEC §6.10.7 v3-cycle uses this list for
/// the bundle row-11 `disable_options` visibility projection
/// (`slot_count_eq: 1` → `--scheme` multisig options greyed out).
/// Parity with the toolkit's `meta.template_groups.multisig` is gated
/// by `tests/schema_mirror.rs` (sibling of the SINGLE_SIG parity test).
pub const MULTISIG_TEMPLATES: &[&str] = &[
    // Order matches toolkit `CliTemplate::value_variants()` iteration
    // order (template.rs:25-40). The drift gate's per-rule check
    // compares the GUI's emitted Vec<String> bit-exactly with the
    // toolkit's emitted JSON array, so order must be preserved.
    "wsh-multi",
    "wsh-sortedmulti",
    "sh-wsh-multi",
    "sh-wsh-sortedmulti",
    "tr-multi-a",
    "tr-sortedmulti-a",
];

/// SPEC §6.10.7 taproot-multi-leaf template set (templates that require an
/// explicit internal key). Same source-of-truth + drift-gate posture as
/// `SINGLE_SIG_TEMPLATES`.
pub const TAPROOT_INTERNAL_KEY_TEMPLATES: &[&str] = &["tr-multi-a", "tr-sortedmulti-a"];

/// v0.8.0 Phase 6 — descriptor canonicity classification (SPEC §4.12.a).
///
/// `Canonical` means the descriptor matches one of the 6 wrapper shapes in
/// md-codec's `canonical_origin` table (`canonical_origin.rs:45-79`). For
/// canonical descriptors, the toolkit's `gui-schema`-emitted
/// `DESCRIPTOR_WITH_NONZERO_ACCOUNT` rule (pin `--account` to 0) applies
/// unchanged. For `NonCanonical`, the GUI's `bundle()` Option-A override
/// LIFTS the pin so the user-typed `--account N` flows through to the
/// toolkit (which consumes it per SPEC §4.12.b default-path inference).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Canonicity {
    /// Descriptor matches a canonical wrapper shape (pkh/wpkh/sh-wpkh/tr-keypath/
    /// wsh-multi-sortedmulti/sh-wsh-multi-sortedmulti); canonical_origin
    /// table supplies the per-shape default origin path.
    Canonical,
    /// Descriptor is non-canonical (bare wsh(@N), wsh(miniscript-body),
    /// tr with TapTree, legacy sh(sortedmulti), etc.); default-path
    /// inference per SPEC §4.12.b applies (toolkit-side).
    NonCanonical,
}

/// v0.8.0 Phase 6 — classify a descriptor string by wrapper shape.
///
/// **Implementation: wrapper-form regex match** (R2 #5 fold from V4 plan-doc).
/// 5 patterns mirror md-codec's `canonical_origin` table verbatim; anything
/// else is `NonCanonical`. Regexes are wrapper-form prefix matches — they
/// don't care what's nested inside the canonical wrappers; the inner
/// miniscript body (if any) doesn't affect classification. The strip of
/// optional `[fp/path]` annotations is implicit because the wrapper-form
/// matches only look at the wrapper prefix.
///
/// **Empty descriptor** classifies as `NonCanonical` — the GUI may call this
/// before the user has typed anything; the banner-emission logic
/// (`descriptor_non_canonical_default_path_notice`) gates on whether the
/// user has supplied a descriptor at all, suppressing the banner when the
/// field is empty.
///
/// **Drift gate:** `tests/canonicity_drift.rs` exercises a corpus of
/// canonical + non-canonical fixtures + shells out to
/// `mnemonic gui-schema --classify-descriptor` to confirm the GUI's view
/// matches the toolkit's (R2 #2 fold from V4 plan-doc).
pub fn classify_descriptor_canonicity(desc: &str) -> Canonicity {
    use std::sync::OnceLock;
    static RES: OnceLock<[regex::Regex; 6]> = OnceLock::new();
    let res = RES.get_or_init(|| {
        [
            // pkh(@N) single-key — pkh( + optional PREFIX [fp/...] + @<digit>+
            // + optional SUFFIX [fp/...] (L12: the toolkit accepts the suffix
            // form `@N[fp/path]` and classifies it canonical; the second
            // bracket is byte-identical to the prefix bracket) + optional
            // multipath `/<...>` + optional `/*` or `/**` wildcard (BIP-388
            // shorthand) + close paren.
            regex::Regex::new(r"^pkh\((?:\[[0-9a-fA-F]{8}(?:/\d+'?h?)*\])?@\d+(?:\[[0-9a-fA-F]{8}(?:/\d+'?h?)*\])?(?:/<[0-9;]+>)?(?:/\*+'?h?)?\)$").expect("static regex"),
            // wpkh(@N)
            regex::Regex::new(r"^wpkh\((?:\[[0-9a-fA-F]{8}(?:/\d+'?h?)*\])?@\d+(?:\[[0-9a-fA-F]{8}(?:/\d+'?h?)*\])?(?:/<[0-9;]+>)?(?:/\*+'?h?)?\)$").expect("static regex"),
            // tr(@N) key-path-only — single arg, no comma, no TapTree
            regex::Regex::new(r"^tr\((?:\[[0-9a-fA-F]{8}(?:/\d+'?h?)*\])?@\d+(?:\[[0-9a-fA-F]{8}(?:/\d+'?h?)*\])?(?:/<[0-9;]+>)?(?:/\*+'?h?)?\)$").expect("static regex"),
            // wsh(multi(...)) or wsh(sortedmulti(...))
            regex::Regex::new(r"^wsh\((?:multi|sortedmulti)\(").expect("static regex"),
            // sh(wsh(multi(...))) or sh(wsh(sortedmulti(...)))
            regex::Regex::new(r"^sh\(wsh\((?:multi|sortedmulti)\(").expect("static regex"),
            // sh(wpkh(@N)) single-key (BIP-49): canonical since md-codec
            // 0.41.0 (toolkit v0.87.0); same key grammar as the wpkh arm.
            regex::Regex::new(r"^sh\(wpkh\((?:\[[0-9a-fA-F]{8}(?:/\d+'?h?)*\])?@\d+(?:\[[0-9a-fA-F]{8}(?:/\d+'?h?)*\])?(?:/<[0-9;]+>)?(?:/\*+'?h?)?\)\)$").expect("static regex"),
        ]
    });
    // Wrapper shape only. Keep the complete input for the toolkit to
    // validate the checksum when the user runs the command.
    let desc = match desc.split_once('#') {
        Some((body, suffix))
            if suffix.len() == 8
                && suffix.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()) =>
        {
            body
        }
        _ => desc,
    };
    if desc.is_empty() {
        return Canonicity::NonCanonical;
    }
    if res.iter().any(|re| re.is_match(desc)) {
        Canonicity::Canonical
    } else {
        Canonicity::NonCanonical
    }
}

/// v0.8.0 Phase 6 — `is_descriptor_non_canonical(state)` is the
/// canonicity-gating predicate used by `bundle()` to LIFT the
/// `--account → PinValue(0)` push when descriptor is non-canonical.
///
/// Returns true ONLY when `--descriptor` is supplied AND its value
/// classifies as `NonCanonical`. Returns false when `--descriptor` is
/// absent (so the existing pin still fires under template mode +
/// `--descriptor-file` — those modes preserve the v0.17.0 behavior).
fn is_descriptor_non_canonical(state: &FormState) -> bool {
    state
        .text_value("--descriptor")
        .map(|s| classify_descriptor_canonicity(s) == Canonicity::NonCanonical)
        .unwrap_or(false)
}

fn template_is_in(state: &FormState, names: &[&str]) -> bool {
    state
        .dropdown_value("--scheme")
        .map(|v| names.contains(&v))
        .unwrap_or(false)
}

/// `--multisig-path-family` belongs to a multisig scheme (bundle, verify-bundle,
/// export-wallet): with a one-key scheme the tool refuses the whole command
/// (journey 2026-12-23 c2), so a value left from another scheme is not sent.
fn path_family_needs_multisig(state: &FormState, vis: &mut FlagVisibility) {
    let scheme_off = state.has_value("--descriptor") || state.has_value("--descriptor-file");
    if scheme_off || !template_is_in(state, MULTISIG_TEMPLATES) {
        vis.push(("--multisig-path-family", Visibility::Disabled));
    }
}

/// `bundle` subcommand conditionals.
///
/// Upstream (`crates/mnemonic-toolkit/src/cmd/bundle.rs`):
///   :25 `--scheme` required_unless_present_any = ["descriptor", "descriptor_file"]
///   :30 `--descriptor` conflicts_with = "descriptor_file"
///   :51 (v0.13.0 drift fix) `--passphrase-stdin` conflicts_with = "passphrase"
pub fn bundle(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    let has_descriptor = state.has_value("--descriptor");
    let has_descriptor_file = state.has_value("--descriptor-file");
    let has_passphrase = state.has_value("--passphrase");
    let has_passphrase_stdin = state.has_value("--passphrase-stdin");
    let template_is_single_sig = template_is_in(state, SINGLE_SIG_TEMPLATES);

    // The envelope stands in for the scheme, and the tool refuses both.
    if state.has_value("--import-json") {
        vis.push(("--scheme", Visibility::Disabled));
        vis.push(("--threshold", Visibility::Disabled));
        vis.push(("--multisig-path-family", Visibility::Disabled));
    } else if !has_descriptor && !has_descriptor_file {
        vis.push(("--scheme", Visibility::Required));
    }
    if has_descriptor_file {
        vis.push(("--descriptor", Visibility::Disabled));
        // The tool refuses the file with any of these three, and a chosen
        // scheme cannot be unchosen.
        vis.push(("--scheme", Visibility::Disabled));
        vis.push(("--threshold", Visibility::Disabled));
        vis.push(("--multisig-path-family", Visibility::Disabled));
    }
    if has_descriptor {
        vis.push(("--descriptor-file", Visibility::Disabled));
    }
    // v0.3 drift fix: passphrase XOR passphrase-stdin.
    if has_passphrase {
        vis.push(("--passphrase-stdin", Visibility::Disabled));
    }
    if has_passphrase_stdin {
        vis.push(("--passphrase", Visibility::Disabled));
    }
    // v0.16.0 SPEC §6.10.7: descriptor-mode disables --scheme /
    // --threshold / --multisig-path-family. Emit BEFORE the single-sig
    // template rules so first-rule-wins per `main.rs:391-394` picks the
    // more-specific predicate. SPEC §6.6 row 2 +
    // bundle.rs::mode_text::{DESCRIPTOR_AND_TEMPLATE, DESCRIPTOR_WITH_THRESHOLD,
    // DESCRIPTOR_WITH_PATH_FAMILY}.
    if has_descriptor {
        vis.push(("--scheme", Visibility::Disabled));
        vis.push(("--threshold", Visibility::Disabled));
        vis.push(("--multisig-path-family", Visibility::Disabled));
        // v0.17.0 SPEC §6.10.7 row 12 (DESCRIPTOR_WITH_NONZERO_ACCOUNT):
        // the tool takes only --account 0 when --descriptor is present AND
        // the descriptor is canonical. The entry mirrors the tool's rule for
        // the drift gate; the value the form shows is sent all the same, and
        // the tool refuses another one by name (promise hunt 2026-12-24 F1).
        //
        // v0.8.0 Phase 6 R4 C1 fold (SPEC §6.10.7 row 12 amendment) — the
        // pin is canonicity-gated. Non-canonical descriptors (per SPEC
        // §4.12.a; classified GUI-side via `classify_descriptor_canonicity`)
        // CONSUME `--account N` for §4.12.b default-path inference; the
        // pin would silently coerce N to 0, defeating that feature. So the
        // pin lifts in non-canonical mode. The toolkit's gui-schema-emitted
        // rule remains unchanged (still encoded; drift-gate continues to
        // assert its presence); this Option-A override is GUI-internal.
        if !is_descriptor_non_canonical(state) {
            vis.push((
                "--account",
                Visibility::PinValue {
                    value: serde_json::json!(0),
                },
            ));
        }
    }
    // v0.16.0 SPEC §6.10.7: single-sig template disables --threshold /
    // --multisig-path-family. SPEC §6.6 rows T1 + T2 +
    // bundle.rs::mode_text::{THRESHOLD_WITHOUT_MULTISIG, PATH_FAMILY_WITHOUT_MULTISIG}.
    if template_is_single_sig {
        vis.push(("--threshold", Visibility::Disabled));
    }
    path_family_needs_multisig(state, &mut vis);
    // v0.7.1 introduced row 10/11 DisableOptions pushes here; v0.7.2
    // reverted them. Row 11 was a design flaw: slot_count == 1 is the
    // natural TRANSIENT state during multisig setup (slots added one
    // at a time, passing through 1 on the way to 2+). Disabling
    // multisig templates at that transient state prevented users from
    // selecting their intended template before completing slot setup.
    // Row 10 had the symmetric flaw on multisig→single-sig switches.
    // Template/slot_count mismatch detection migrated to
    // `template_slot_count_warning` + an inline warning banner
    // rendered in `main.rs` adjacent to the slot grid (Option A
    // pattern matching v0.7.1 row-8 slot-contiguity check).
    vis
}

/// v0.7.2 SPEC §6.6 rows 10/11 — GUI-internal template/slot_count
/// mismatch detector. Returns `Some(warning_text)` when the chosen
/// `--scheme` value combined with the current `slot_count` would
/// fail CLI row 10 or row 11 at runtime; `None` otherwise.
///
/// The returned text is rendered as an inline warning banner adjacent
/// to the slot grid (see `main.rs` consumer). Suggests both directions
/// of fix (change template OR adjust slot count) so the user can pick
/// whichever matches their intent.
///
/// **Option A pattern** (mirrors v0.7.1 row-8 `detect_slot_index_gaps`):
/// pure GUI-internal pre-check; no toolkit wire-format involvement.
/// The CLI's mode-violation ladder (§6.6 rows 10/11) remains the
/// authoritative gate.
///
/// `template` is `None` when descriptor mode is active (`--scheme`
/// disabled by the v0.16.0 mutex rule); the warning suppresses there.
/// v0.8.1 F3 — `coin_type` for the `--network` dropdown value. Mirrors
/// `mnemonic-toolkit::network::CliNetwork::coin_type` semantics inline
/// (BIP-44 coin index: mainnet=0; all test networks=1). Inline mirror per
/// the v0.20.0 plan §2 GUI row 2 — no full CliNetwork enum port needed
/// since the GUI's dropdown already carries the network as a string.
pub fn coin_type_for_network(network_str: &str) -> u32 {
    match network_str {
        "mainnet" => 0,
        _ => 1, // testnet / signet / regtest
    }
}

/// v0.8.1 F3 — non-canonical descriptor default-path-inference banner.
/// Closes the v0.19.0 cycle's I2 perceptibility gap: CLI users see the
/// `info: non-canonical descriptor; ...` stderr notice on default-path
/// emission (`bundle.rs:1381-1402`); GUI users get the correct behavior
/// but no visual cue. This helper produces a banner string for the GUI
/// to render adjacent to the slot grid in `main.rs`.
///
/// **Banner text shape (paraphrase-accepted per v0.20.0 plan R1 I1 fold):**
/// the toolkit emits `info: ... defaulting origin path for @0,@1,@2 to
/// m/48'/0'/0'/2' (BIP-48 cosigner path). Override per-placeholder ...`
/// with `idx_list` enumerating the actual defaulted `@N` indices. The GUI
/// does NOT have descriptor-parse infrastructure to compute
/// `defaulted_indices`, so we paraphrase using a literal "@N" reference;
/// the substantive content (default path, BIP-48 convention, override
/// mechanism) is preserved.
///
/// **Empty-descriptor guard (R3 mitigation):**
/// `classify_descriptor_canonicity` returns `NonCanonical` for empty
/// descriptor (v0.8.0 semantics; treats absence as the "more permissive"
/// branch). This helper additionally gates on `!descriptor.is_empty()`
/// so the banner doesn't fire on a fresh form before the user types.
///
/// **Strict-parity deferred:** a future FOLLOWUP would port
/// `bundle.rs::expand_descriptor_with_default_path`'s `defaulted_indices`
/// computation into the GUI (or surface it via a new
/// `--classify-descriptor-verbose` toolkit flag returning the indices),
/// then render the banner byte-for-byte against the stderr notice.
pub fn descriptor_non_canonical_default_path_notice(
    descriptor: &str,
    network: &str,
    account: u32,
) -> Option<String> {
    if descriptor.is_empty() {
        return None;
    }
    if classify_descriptor_canonicity(descriptor) != Canonicity::NonCanonical {
        return None;
    }
    let Some((path, label)) = default_origin_of(descriptor, network, account) else {
        return (!placeholders(descriptor).is_empty()).then(|| {
            "ℹ non-canonical descriptor with one key; the program takes no default path \
             for it. Give a missing one with [fp/path]@N or --slot @N.path=m/..."
                .into()
        });
    };
    Some(format!(
        "ℹ non-canonical descriptor; missing-origin @N placeholders default to \
         {path} ({label}). Override per-placeholder with [fp/path]@N or --slot @N.path=m/..."
    ))
}

/// The different `@N` of a descriptor. A wallet policy in JSON has none here:
/// it lists its own keys, and the program refuses one without a path.
fn placeholders(descriptor: &str) -> std::collections::BTreeSet<String> {
    let digits = |s: &str| s.chars().take_while(char::is_ascii_digit).collect::<String>();
    let parts = if descriptor.starts_with('{') { "" } else { descriptor }.split('@').skip(1);
    parts.map(digits).filter(|n| !n.is_empty()).collect()
}

/// The path `mnemonic bundle` and `verify-bundle` give a key without one in
/// this non-canonical descriptor, and whose rule it is (toolkit
/// `template::DefaultOriginFamily`): BIP-48 where it names the script type,
/// BIP-87 for every other. `None` for fewer than two different keys: the
/// program then takes no default.
pub fn default_origin_of(descriptor: &str, network: &str, account: u32) -> Option<(String, &'static str)> {
    if placeholders(descriptor).len() < 2 {
        return None;
    }
    let coin = coin_type_for_network(network);
    let bip48 = |script: u8| (format!("m/48'/{coin}'/{account}'/{script}'"), "BIP-48 cosigner path");
    Some(if descriptor.starts_with("sh(wsh(") {
        bip48(1)
    } else if descriptor.starts_with("sh(") || descriptor.starts_with("tr(") {
        (format!("m/87'/{coin}'/{account}'"), "BIP-87")
    } else {
        bip48(2)
    })
}

pub fn template_slot_count_warning(template: Option<&str>, slot_count: usize) -> Option<String> {
    let template = template?;
    if SINGLE_SIG_TEMPLATES.contains(&template) {
        // Row 10: single-sig requires exactly 1 slot.
        if slot_count >= 2 {
            return Some(format!(
                "⚠ template '{template}' is single-sig (requires 1 slot); \
                 you have {slot_count} slots. Use a multisig template or \
                 remove slots."
            ));
        }
    } else if MULTISIG_TEMPLATES.contains(&template) {
        // Row 11: multisig requires 2+ slots.
        if slot_count < 2 {
            return Some(format!(
                "⚠ template '{template}' is multisig (requires 2+ slots); \
                 you have {slot_count} slot{}. Add slots or use a \
                 single-sig template.",
                if slot_count == 1 { "" } else { "s" }
            ));
        }
    }
    None
}

// These inputs let clap defer the scheme decision to the card verifier.
fn verify_scheme_optional(state: &FormState) -> bool {
    state.has_value("--md1") || state.has_value("--bundle-json") || state.has_positional(0)
}

/// Upstream (`crates/mnemonic-toolkit/src/cmd/verify_bundle.rs`):
///   :28 `--scheme`     required_unless_present_any = ["descriptor", "descriptor_file", "md1", "bundle_json", "extra_strings"]
///   :32 `--descriptor`   conflicts_with = "descriptor_file"
///   :51 (v0.13.0 drift fix) `--passphrase-stdin` conflicts_with = "passphrase"
///   :54 `--ms1`          conflicts_with = "bundle_json"
///   :57 `--mk1`          required_unless_present = "bundle_json", conflicts_with = "bundle_json"
///   :60 `--md1`          required_unless_present = "bundle_json", conflicts_with = "bundle_json"
///   :67 `--bundle-json`  conflicts_with_all = ["ms1", "mk1", "md1"]
pub fn verify_bundle(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    let has_descriptor = state.has_value("--descriptor");
    let has_descriptor_file = state.has_value("--descriptor-file");
    let has_bundle_json = state.has_value("--bundle-json");
    let has_ms1 = state.has_value("--ms1");
    let has_mk1 = state.has_value("--mk1");
    let has_md1 = state.has_value("--md1");
    let has_passphrase = state.has_value("--passphrase");
    let has_passphrase_stdin = state.has_value("--passphrase-stdin");
    let any_card = has_ms1 || has_mk1 || has_md1;
    let template_is_single_sig = template_is_in(state, SINGLE_SIG_TEMPLATES);

    // Descriptor-side mutual-required-one-of + XOR.
    if !has_descriptor && !has_descriptor_file && !verify_scheme_optional(state) {
        vis.push(("--scheme", Visibility::Required));
    }
    if has_descriptor_file {
        vis.push(("--descriptor", Visibility::Disabled));
    }
    if has_descriptor {
        vis.push(("--descriptor-file", Visibility::Disabled));
    }
    // v0.16.0 SPEC §6.10.7: --scheme disabled when --descriptor present
    // (mirrors bundle rule). SPEC §6.6 row 2 (verify-bundle mirror).
    // A chosen scheme cannot be unchosen, and the tool refuses both.
    if has_descriptor || has_descriptor_file {
        vis.push(("--scheme", Visibility::Disabled));
    }
    // v0.16.0 SPEC §6.10.7: single-sig template disables --threshold
    // (mirrors bundle rule T1); with a descriptor the tool ignores it.
    if template_is_single_sig || has_descriptor || has_descriptor_file {
        vis.push(("--threshold", Visibility::Disabled));
    }
    path_family_needs_multisig(state, &mut vis);

    // Card-side mutual-exclusion: --bundle-json XOR (--ms1, --mk1, --md1).
    if has_bundle_json {
        vis.push(("--ms1", Visibility::Disabled));
        vis.push(("--mk1", Visibility::Disabled));
        vis.push(("--md1", Visibility::Disabled));
    } else {
        // mk1 and md1 are required_unless bundle_json; ms1 is not required
        // unconditionally upstream — it's only `conflicts_with bundle_json`.
        vis.push(("--mk1", Visibility::Required));
        vis.push(("--md1", Visibility::Required));
    }
    if any_card {
        vis.push(("--bundle-json", Visibility::Disabled));
    }

    // v0.3 drift fix: passphrase XOR passphrase-stdin.
    if has_passphrase {
        vis.push(("--passphrase-stdin", Visibility::Disabled));
    }
    if has_passphrase_stdin {
        vis.push(("--passphrase", Visibility::Disabled));
    }

    vis
}

/// v0.10.0 B.4 helper — return true iff `--to` (a repeating Dropdown in the
/// convert subcommand schema) contains an entry whose Dropdown value equals
/// `target`. `dropdown_value` only inspects the first match in `state.values`,
/// so for repeating dropdowns we iterate manually.
///
/// SPEC §6.7 + `schema/mnemonic.rs` define `--to` as
/// `FlagKind::Dropdown(CONVERT_TO_NODES)` with `repeating: true`; the argv assembler
/// at `form/invocation.rs:175-178` consumes all matching rows in order. This
/// helper mirrors the same iteration shape so conditional predicates see
/// every populated `--to` value.
fn to_contains(state: &FormState, target: &str) -> bool {
    state
        .values
        .iter()
        .any(|(k, v)| k == "--to" && matches!(v, FlagValue::Dropdown(s) if s == target))
}

/// `convert` subcommand conditionals.
///
/// Upstream (`crates/mnemonic-toolkit/src/cmd/convert.rs`):
///   :181 `--passphrase-stdin` conflicts_with = "passphrase"
///   :203 (v0.13.0 drift fix) `--bip38-passphrase-stdin` conflicts_with = "bip38_passphrase"
///
/// v0.10.0 B.4 — add 6 gap rules (electrum, script-type, template, path,
/// xpub-prefix) gated on the `--from` node and the contents of the repeating
/// `--to` flag. Toolkit-side these are runtime refusals (not clap-derive
/// conflicts), so they're not emitted by the toolkit's `gui-schema`
/// `conditional_rules` projection — they live exclusively in the GUI fn.
pub fn convert(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    let has_passphrase = state.has_value("--passphrase");
    let has_passphrase_stdin = state.has_value("--passphrase-stdin");
    let has_bip38_passphrase = state.has_value("--bip38-passphrase");
    let has_bip38_passphrase_stdin = state.has_value("--bip38-passphrase-stdin");

    if has_passphrase {
        vis.push(("--passphrase-stdin", Visibility::Disabled));
    }
    if has_passphrase_stdin {
        vis.push(("--passphrase", Visibility::Disabled));
    }
    // v0.3 drift fix: bip38-passphrase XOR bip38-passphrase-stdin
    // (additive; the bip38 pair is independent of the non-bip38 pair).
    if has_bip38_passphrase {
        vis.push(("--bip38-passphrase-stdin", Visibility::Disabled));
    }
    if has_bip38_passphrase_stdin {
        vis.push(("--bip38-passphrase", Visibility::Disabled));
    }

    // ─── v0.10.0 B.4: 6 gap rules ────────────────────────────────────────
    //
    // Toolkit semantics ground each rule. None of these are clap-derive
    // conflicts; they're runtime refusals in `cmd/convert.rs` (or
    // value-dependent flag consumption). The GUI surfaces them pre-Run so
    // the user sees inapplicable flags grey out as they pick `--from` /
    // `--to` combinations.
    let from_is_electrum = state.composite_node("--from") == Some("electrum-phrase");
    let to_has_electrum = to_contains(state, "electrum-phrase");
    let to_has_address = to_contains(state, "address");
    let to_has_wif = to_contains(state, "wif");
    let to_has_bip38 = to_contains(state, "bip38");
    let to_has_xpub = to_contains(state, "xpub");
    let to_has_xprv = to_contains(state, "xprv");
    let to_has_fingerprint = to_contains(state, "fingerprint");
    let has_template = state.has_value("--scheme");

    // Gap 1 + 2: `--electrum-version` is read only by `--to electrum-phrase`;
    // `--electrum-language` by that and by `--from electrum-phrase=` with
    // `--to entropy` (`warn_unused_flags` in the toolkit's cmd/convert.rs,
    // which prints a warning when one is sent for another conversion).
    if !to_has_electrum {
        vis.push(("--electrum-version", Visibility::Disabled));
        if !(from_is_electrum && to_contains(state, "entropy")) {
            vis.push(("--electrum-language", Visibility::Disabled));
        }
    }

    // Gap 3: --script-type is used ONLY by (*, address) edges via
    // `resolve_script_type` (convert.rs:1461-1469).
    //   - Required when --to contains "address" AND no --scheme (else
    //     the toolkit refuses with `refusal_address_no_script_type` when
    //     both are absent).
    //   - Disabled when --to does NOT contain "address".
    // Required emits before Disabled so first-rule-wins picks Required
    // when both could fire (none can; the conditions are disjoint, but
    // the order matches export_wallet's --taproot-internal-key precedent).
    if to_has_address && !has_template {
        vis.push(("--script-type", Visibility::Required));
    }
    if !to_has_address {
        vis.push(("--script-type", Visibility::Disabled));
    }

    // Gap 4: --scheme is consumed by TWO paths in convert.rs:
    //   - Phrase/Entropy → {Xpub, Xprv, Fingerprint} derivation
    //     (convert.rs:1049-1063 — `needs_derive` gate).
    //   - resolve_script_type for (*, Address) script-type inference
    //     (convert.rs:1465 — used only when --script-type is absent).
    // Disable when --to has none of {address, xpub, xprv, fingerprint}.
    // (The recon's narrower "address-only" predicate would block the
    // legitimate phrase→xpub template-derivation case; we widen to match
    // toolkit ground truth.)
    if !to_has_address && !to_has_xpub && !to_has_xprv && !to_has_fingerprint {
        vis.push(("--scheme", Visibility::Disabled));
    }

    // Gap 5: --path is consumed when --to contains any of:
    //   - wif    (convert.rs:1094 phrase|entropy→wif; toolkit refuses with
    //              refusal_phrase_entropy_to_wif_no_path)
    //   - bip38  (convert.rs:1120 phrase|entropy→bip38 composite; same
    //              refusal helper as wif)
    //   - address (convert.rs:1164 / 1216 phrase|entropy→address and
    //              xpub→address; toolkit refuses with refusal_address_no_path)
    // --path is mandatory for these edges regardless of --scheme
    // (template feeds script-type, NOT path inference — line 1465 only
    // routes to script_type_from_template). For xpub and xprv the path is
    // taken beside or instead of --scheme (promise hunt 2026-12-24 M1), so it
    // stays open. The tool refuses it for the other targets.
    if to_has_wif || to_has_bip38 || to_has_address {
        vis.push(("--path", Visibility::Required));
    } else if !to_has_xpub && !to_has_xprv {
        vis.push(("--path", Visibility::Disabled));
    }

    // Gap 6: --xpub-prefix is the SLIP-0132 prefix swap on --to xpub
    // emission (convert.rs:277-289 doc cites SPEC v0.6.1 §11.a). The flag
    // is consumed only on (*, Xpub) targets where xpub_prefix re-encodes
    // the canonical xpub/tpub bytes. Disable when --to does NOT contain
    // "xpub".
    if !to_has_xpub {
        vis.push(("--xpub-prefix", Visibility::Disabled));
    }

    // Gap 7 (toolkit SPEC_convert_phrase_out_dir §7): --phrase-out-dir needs
    // `phrase` among the --to targets (runtime BadInput otherwise), and
    // --name-with-passphrase-fp is clap `requires = "phrase_out_dir"`.
    if !to_contains(state, "phrase") {
        vis.push(("--phrase-out-dir", Visibility::Disabled));
    }
    if !state.has_value("--phrase-out-dir")
        || !to_contains(state, "phrase")
        || !(has_passphrase || has_passphrase_stdin)
    {
        vis.push(("--name-with-passphrase-fp", Visibility::Disabled));
    }

    vis
}

/// `export-wallet` subcommand conditionals.
///
/// Upstream:
///   `cmd/export_wallet.rs:43`      — `--scheme conflicts_with = "descriptor"`
///   `cmd/export_wallet.rs:215-219` — runtime pre-check: neither flag set → BadInput
///                                    "export-wallet requires either --scheme or --descriptor"
///
/// Phase 5 R1 I-1 fold: model BOTH the clap conflicts_with AND the runtime
/// required-one-of pre-check, since the upstream help text already labels
/// the pair "Mutually-required-one-of." (Same posture would apply to any
/// similar runtime pre-check in a future subcommand.)
pub fn export_wallet(state: &FormState) -> FlagVisibility {
    if state.has_value("--from-import-json") {
        return vec![
            ("--scheme", Visibility::Disabled),
            ("--descriptor", Visibility::Disabled),
            ("--taproot-internal-key", Visibility::Disabled),
        ];
    }
    let mut vis = Vec::new();
    let has_descriptor = state.has_value("--descriptor");
    let has_template = state.has_value("--scheme");
    let template_is_single_sig = template_is_in(state, SINGLE_SIG_TEMPLATES);
    let template_needs_tr_internal_key = template_is_in(state, TAPROOT_INTERNAL_KEY_TEMPLATES);

    if has_descriptor {
        vis.push(("--scheme", Visibility::Disabled));
    }
    if has_template {
        vis.push(("--descriptor", Visibility::Disabled));
    }
    // Runtime pre-check (export_wallet.rs:215-219): if neither is set,
    // upstream refuses with BadInput. Mark both as Required so the form
    // signals the constraint pre-Run.
    if !has_descriptor && !has_template {
        vis.push(("--scheme", Visibility::Required));
        vis.push(("--descriptor", Visibility::Required));
    }
    // v0.16.0 SPEC §6.10.7: --taproot-internal-key is Required when the
    // chosen template is a taproot multi-leaf (tr-multi-a / tr-sortedmulti-a)
    // and Disabled otherwise. Required-rule emit BEFORE Disabled so
    // first-rule-wins honours the more-specific predicate.
    if template_needs_tr_internal_key {
        vis.push(("--taproot-internal-key", Visibility::Required));
    } else {
        vis.push(("--taproot-internal-key", Visibility::Disabled));
    }
    // v0.16.0 SPEC §6.10.7: single-sig template disables --threshold +
    // --multisig-path-family (mirrors bundle rule T1 + T2).
    if template_is_single_sig {
        vis.push(("--threshold", Visibility::Disabled));
    }
    path_family_needs_multisig(state, &mut vis);
    vis
}

/// `build-descriptor` subcommand conditionals (v0.30.0).
///
/// Upstream (toolkit presets, v0.51.0/v0.52.0): `--scheme` conflicts_with
/// `--spec` — a curated preset and a hand-written node-tree spec are
/// exclusive input modes. Mirrors the `export_wallet` mutex pattern above.
///
/// `--scheme`'s `""` UNSET sentinel (v0.30.0 R0-r1 C1): `has_value` is
/// `false` for an empty Dropdown, so the default form (seeded `Dropdown("")`)
/// leaves `--spec` enabled; selecting an archetype disables `--spec`;
/// re-selecting the "(none)" row re-enables it (R0-r2 I-1 round-trip).
///
/// The OTHER preset clap edges (10 `requires = "scheme"` parameter
/// edges + `--emit-spec` `conflicts_with_all = [--format, --json]`) stay
/// deliberately UN-projected — recorded decision (SPEC §4): the CLI is the
/// gate, and the A2 archetype-forms wizard supersedes the generic form as
/// the preset surface, so further projection investment is waste.
///
/// v0.31.0 adds archetype-mode awareness (archetype-forms SPEC §5): with a
/// selected archetype, the param flags NOT declared by it are `Hidden`
/// (argv-suppressed); declared params stay un-overridden (they must emit).
///
/// v0.32.0 adds the TREE-mode arm (node-tree SPEC §0 mode mutex): tree
/// enabled ⇒ `--spec` + `--scheme` `Disabled` AND ALL TEN
/// `requires = "scheme"` flags `Hidden` (the 9 params + `--emit-spec` —
/// a stale checked `--emit-spec` would emit the bare flag with
/// `--scheme` suppressed and clap-fail every tree-mode run; brainstorm
/// R0-r2 I-1). Both Disabled and Hidden suppress argv, so stale-populated
/// values from the other two modes NEVER ride a tree-mode run. The tree
/// arm returns early — it overrides the dropdown-derived rules below.
pub fn build_descriptor(state: &FormState) -> FlagVisibility {
    if state.tree.as_ref().is_some_and(|t| t.enabled) {
        let mut vis: FlagVisibility = vec![
            ("--spec", Visibility::Disabled),
            ("--scheme", Visibility::Disabled),
            ("--emit-spec", Visibility::Hidden),
        ];
        for &name in crate::schema::archetypes::ARCHETYPE_PARAM_FLAGS {
            vis.push((name, Visibility::Hidden));
        }
        return vis;
    }
    let mut vis = Vec::new();
    if state.has_value("--scheme") {
        vis.push(("--spec", Visibility::Disabled));
    }
    if state.has_value("--spec") {
        vis.push(("--scheme", Visibility::Disabled));
    }
    // v0.31.0 (archetype forms SPEC §5): when --scheme is a non-empty
    // ARCHETYPE_SPECS id, each of the 9 param flags NOT declared by that
    // archetype is Hidden — the toolkit refuses inapplicable params, and
    // the assembler already suppresses Hidden flags, so stale rows carried
    // over from another archetype never emit. DECLARED params get NO entry
    // here (they must emit; the host loop's name-set `continue` handles
    // their render suppression — NOT Hidden, see archetype_form). The
    // `--spec` handling above is UNCHANGED (still Disabled — cell_13).
    if let Some(id) = state.dropdown_value("--scheme") {
        if let Some(spec) = crate::schema::archetypes::find(id) {
            for &name in crate::schema::archetypes::ARCHETYPE_PARAM_FLAGS {
                if !spec.params.iter().any(|p| p.flag == name) {
                    vis.push((name, Visibility::Hidden));
                }
            }
        }
    }
    vis
}

/// `derive-child` subcommand conditionals (v0.3 drift fix).
///
/// Upstream (`crates/mnemonic-toolkit/src/cmd/derive_child.rs`):
///   :68 `--passphrase-stdin` conflicts_with = "passphrase"
///
/// (v0.8.1 had no clap conflicts; v0.13.0 adds `--passphrase-stdin`.
/// SubcommandSchema entry flips `conditional: None` → `Some(...)` in
/// schema/mnemonic.rs.)
pub fn derive_child(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    let has_passphrase = state.has_value("--passphrase");
    let has_passphrase_stdin = state.has_value("--passphrase-stdin");
    let application_is_dice = state
        .dropdown_value("--application")
        .map(|v| v == "dice")
        .unwrap_or(false);

    if has_passphrase {
        vis.push(("--passphrase-stdin", Visibility::Disabled));
    }
    if has_passphrase_stdin {
        vis.push(("--passphrase", Visibility::Disabled));
    }
    // v0.16.0 SPEC §6.10.7: --dice-sides is Required when --application is
    // set to "dice" (mirrors cmd/derive_child.rs clap-derive required_if_eq).
    if application_is_dice {
        vis.push(("--dice-sides", Visibility::Required));
    } else {
        vis.push(("--dice-sides", Visibility::Disabled));
    }
    vis
}

/// Phrase, file and entropy sources for `ms encode` and `ms split`.
///
/// Upstream: `--phrase` XOR `--hex` (required_one_of with mutual
/// exclusion); hide `--language` for raw entropy.
pub fn ms_encode(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    let has_phrase = state.has_value("--phrase");
    let has_hex = state.has_value("--hex");
    // F-679 (ms-cli v0.19.0): `--in FILE` is the third member of the
    // required one-of group (`<--phrase|--hex|--in>`), and the private one.
    let has_in = state.has_value("--in");
    if has_phrase {
        vis.push(("--hex", Visibility::Disabled));
        vis.push(("--in", Visibility::Disabled));
    }
    if has_hex {
        vis.push(("--phrase", Visibility::Disabled));
        vis.push(("--in", Visibility::Disabled));
        // An entropy card carries no language. A non-English value is refused.
        vis.push(("--language", Visibility::Hidden));
    }
    if has_in {
        // `--in` reads a PHRASE (never hex), so --language still applies.
        vis.push(("--phrase", Visibility::Disabled));
        vis.push(("--hex", Visibility::Disabled));
    }
    if !has_phrase && !has_hex && !has_in {
        vis.push(("--phrase", Visibility::Required));
        vis.push(("--hex", Visibility::Required));
        vis.push(("--in", Visibility::Required));
    }
    vis
}

/// v0.2 D.2: `mk encode` conditionals.
///
/// Upstream mutual-exclusion: `--origin-fingerprint` ↔ `--privacy-preserving`.
/// The mk-cli source does NOT carry a clap `conflicts_with`; the constraint
/// is enforced by a runtime guard at `mk-cli/src/cmd/encode.rs:58-62`. The
/// help-text + doc-comments phrase it as "Mutually exclusive", which renders
/// in `--help` but does not add a clap conflict (manual-gui batch-8 R0 catch).
pub fn mk_encode(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    let has_fp = state.has_value("--origin-fingerprint");
    let has_priv = state.has_value("--privacy-preserving");
    if has_fp {
        vis.push(("--privacy-preserving", Visibility::Disabled));
    }
    if has_priv {
        vis.push(("--origin-fingerprint", Visibility::Disabled));
    }
    // mk-cli 0.16.0: `--in FILE` carries its own key records, so it is
    // mutually exclusive with the single-card inputs (measured refusals:
    // "--in and --xpub are mutually exclusive; each key record carries its
    // own origin", likewise --origin-path and --privacy-preserving;
    // --origin-fingerprint is refused with --in).
    const SINGLE_CARD: [&str; 4] = [
        "--xpub",
        "--origin-path",
        "--origin-fingerprint",
        "--privacy-preserving",
    ];
    if state.has_value("--in") {
        for flag in SINGLE_CARD {
            vis.push((flag, Visibility::Disabled));
        }
    }
    if SINGLE_CARD.iter().any(|f| state.has_value(f)) {
        vis.push(("--in", Visibility::Disabled));
    }
    // gui-journey-no-guidance-order: mk refuses a card that does not say which
    // wallet it names (with `--in` too); any one of the three says it, or
    // `--untied` that it names none.
    if !names_a_wallet(state) && !state.has_value(UNTIED) {
        for flag in NAMES_A_WALLET {
            vis.push((flag, Visibility::Required));
        }
    }
    vis
}

const NAMES_A_WALLET: [&str; 3] = ["--tie", "--from-md1", "--from-md1-set"];

fn names_a_wallet(state: &FormState) -> bool {
    NAMES_A_WALLET.iter().any(|f| state.has_value(f))
}

/// The stops of the `mk` forms on the wallet that a card names, in the words
/// `mk` refuses the same command with (SPEC_mk1_optional_wallet_tie v0.4, M2, M3,
/// M5 and 5.5). `--untied` and the tie fields are not greyed by each other: the
/// holder reads which of the two to leave out.
fn tie_blocker(sub: &str, state: &FormState) -> Option<&'static str> {
    let untied = state.has_value(UNTIED);
    if sub == "encode" {
        if untied && names_a_wallet(state) {
            return Some("--untied makes a card that names no wallet; leave out --tie, --from-md1 and --from-md1-set");
        }
        if !untied && !names_a_wallet(state) {
            return Some("say which wallet the card names: --from-md1 or --from-md1-set with the policy card that holds every key, or --tie as mr create printed it for this plate; or --untied for a shorter card that names none");
        }
    } else if untied && state.has_value("--tie") {
        return Some("--untied asks that the card names no wallet, and --tie that it names one; give one of them");
    }
    let ties = state.values.iter().filter_map(|(k, v)| match v {
        FlagValue::Text(t) if k == "--tie" && !t.is_empty() => Some(t.as_str()),
        _ => None,
    });
    for tie in ties {
        if tie.len() != 8 || !tie.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Some("--tie takes 8 hex characters.");
        }
        if sub == "encode" && tie == "00000000" {
            return Some("--tie 00000000 names no wallet; use --untied");
        }
    }
    None
}

/// The line under a box on the wallet that key cards name: what the holder gives
/// up, or accepts, in the spec's words. It stands there before the box is ticked.
pub fn tie_box_line(cli: &str, sub: &str, flag: &str) -> Option<&'static str> {
    Some(match (cli, sub, flag) {
        ("mk", "encode", UNTIED) => "The card names no wallet. Nothing on it will show if it is mixed up with a card of another wallet of the same kind.",
        ("mnemonic", "bundle", UNTIED) => "The key cards name no wallet. Nothing on them will show if one is mixed up with a card of another wallet of the same kind.",
        (_, _, ACCEPT_TIE_MISMATCH) => "Goes on when no key card names the wallet that these keys make. A card of another wallet may be among them. Compare the first two addresses with ones you know before you trust it.",
        _ => return None,
    })
}

/// The line under the box `--offline` of `mt encode` while it is not ticked. The
/// tick is never saved (`invocation::is_never_saved_flag`), so a restored form
/// comes back without it.
pub fn offline_box_line(cli: &str, sub: &str, flag: &str, state: &FormState) -> Option<&'static str> {
    ((cli, sub, flag) == ("mt", "encode", "--offline") && !state.has_value(flag)).then_some(
        "Not ticked: Run gives the whole signed transaction to your Bitcoin node to check it. The node does not send it on. This tick is never saved, so set it again each time you open the window.",
    )
}

/// v0.2 D.3: `md encode` conditionals.
///
/// Upstream constraints (md encode --help + md-cli source):
/// - `[TEMPLATE]` positional XOR `--from-policy` (runtime pre-check;
///   neither clap-required individually).
/// - `--context` is conditionally required when `--from-policy` is set.
/// - `--unspendable-key` is rejected when `--context` value == "segwitv0"
///   (value-inspect, not presence-check).
/// - `--key` and `--fingerprint` are template-placeholder substitutions;
///   irrelevant when the positional template is filled (which already
///   includes resolved keys).
pub fn md_encode(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    // F-679 (md-cli v0.20.3): `--in FILE` supplies the template the positional
    // would, so it counts as the template input mode.
    let has_template_pos = state.has_positional(0) || state.has_value("--in");
    let has_from_policy = state.has_value("--from-policy");

    if has_template_pos {
        vis.push(("--from-policy", Visibility::Disabled));
        vis.push(("--context", Visibility::Hidden));
        vis.push(("--unspendable-key", Visibility::Hidden));
    }
    if has_from_policy {
        // The positional template input slot would conflict if filled.
        vis.push(("--context", Visibility::Required));
    }
    if !has_template_pos && !has_from_policy {
        // Neither input mode chosen — both Required for the runtime
        // pre-check to pass.
        vis.push(("--from-policy", Visibility::Required));
        // (positional Required marker is handled by PositionalArgSchema,
        // not FlagVisibility — leave to widget layer.)
    }
    // --unspendable-key value-disabled by --context (D.1 finding #2,
    // first dropdown-value-inspect conditional in the codebase).
    if state.dropdown_value("--context") == Some("segwitv0") {
        vis.push(("--unspendable-key", Visibility::Disabled));
    }
    vis
}

/// v0.2 D.3: `md compile` conditionals.
///
/// Upstream: `--unspendable-key` rejected when `--context` is "segwitv0".
/// `--context` is clap-required, so no `Required` marker needed here.
pub fn md_compile(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    if state.dropdown_value("--context") == Some("segwitv0") {
        vis.push(("--unspendable-key", Visibility::Disabled));
    }
    vis
}

/// v0.2 D.3: `md address` conditionals.
///
/// Upstream constraints (md address --help):
/// - `[PHRASES]` positional XOR `--template`.
/// - `--key` and `--fingerprint` require `--template` (they substitute
///   into the template's `@i` placeholders); disabled when the positional
///   is filled.
/// - `--change` / `--chain` relationship: help describes `--change` as
///   "Sugar for --chain 1". Upstream clap `conflicts_with` not confirmed
///   from help; left out of conditional fn pending md-cli source audit.
pub fn md_address(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    let has_phrases_pos = state.has_positional(0);
    let has_template = state.has_value("--template");
    // F-679 (md-cli v0.20.3): `--from-mk1` / `--from-mk1-file` seat key cards
    // into a KEYLESS policy card's phrases; upstream makes `--from-mk1` a
    // member of the required one-of group and mutually exclusive with
    // `--template`.
    let has_mk1 = state.has_value("--from-mk1") || state.has_value("--from-mk1-file");

    if has_phrases_pos {
        vis.push(("--template", Visibility::Disabled));
        vis.push(("--key", Visibility::Disabled));
        vis.push(("--fingerprint", Visibility::Disabled));
    }
    if has_mk1 {
        vis.push(("--template", Visibility::Disabled));
    }
    if has_template {
        vis.push(("--from-mk1", Visibility::Disabled));
        vis.push(("--from-mk1-file", Visibility::Disabled));
        vis.push(("--seat", Visibility::Disabled));
    }
    // Without a key card there is no tie to accept.
    if !has_mk1 || has_template {
        vis.push((ACCEPT_TIE_MISMATCH, Visibility::Disabled));
    }
    // F-679 fold 1 (review M2): key cards need the KEYLESS policy card's
    // phrases on the positional — mark it Required when only mk1 is given.
    if has_mk1 && !has_phrases_pos {
        vis.push(("positional:phrases", Visibility::Required));
    }
    if !has_phrases_pos && !has_template && !has_mk1 {
        vis.push(("--template", Visibility::Required));
        // positional Required handled at widget layer.
    }
    vis
}

/// v0.3: `slip39-split` subcommand conditionals.
///
/// Upstream (`crates/mnemonic-toolkit/src/cmd/slip39.rs`):
///   :101 `--passphrase` conflicts_with = "passphrase_stdin"
///   :131 `--language`   doc: "BIP-39 language of input phrase; ignored
///                              for `entropy=` inputs" — Hidden when
///                              `--from` node == entropy.
pub fn slip39_split(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    let has_passphrase = state.has_value("--passphrase");
    let has_passphrase_stdin = state.has_value("--passphrase-stdin");

    if has_passphrase {
        vis.push(("--passphrase-stdin", Visibility::Disabled));
    }
    if has_passphrase_stdin {
        vis.push(("--passphrase", Visibility::Disabled));
    }

    // --language is input-side only (BIP-39 parsing of `--from phrase=…`);
    // ignored when `--from entropy=…`. Hide when entropy mode.
    if state.composite_node("--from") == Some("entropy") {
        vis.push(("--language", Visibility::Hidden));
    }
    vis
}

/// v0.3: `slip39-combine` subcommand conditionals.
///
/// Upstream (`cmd/slip39.rs`):
///   :157 `--passphrase` conflicts_with = "passphrase_stdin"
///   :170 `--language`   doc: "BIP-39 language for `--to phrase`; ignored
///                              for `--to entropy`" — Hidden when
///                              `--to` == entropy (the default).
pub fn slip39_combine(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    let has_passphrase = state.has_value("--passphrase");
    let has_passphrase_stdin = state.has_value("--passphrase-stdin");

    if has_passphrase {
        vis.push(("--passphrase-stdin", Visibility::Disabled));
    }
    if has_passphrase_stdin {
        vis.push(("--passphrase", Visibility::Disabled));
    }

    // --language used only when --to == "phrase"; ignored for entropy
    // (the default). Hidden when entropy mode (matches `md_encode` precedent
    // for --language Hidden-when-form-irrelevant).
    let to = state.dropdown_value("--to");
    if to == Some("entropy") || to.is_none() {
        vis.push(("--language", Visibility::Hidden));
    }
    vis
}

/// v0.10.0 Tranche C.2 (D36) — 3-way card at-least-one helper shared
/// between `repair` and `inspect`. Replaces the prior v0.9.0 A.2
/// 3-way-card-mutex helper in lockstep with toolkit's D35 drop of the
/// `<--ms1|--mk1|--md1>` clap required-group: the toolkit now accepts
/// mixed-HRP invocations (2 or 3 cards in a single run), so the GUI
/// must stop disabling the "other" cards once one is filled.
///
/// **NET-NEW pattern** — `verify_bundle::*` at L415-428 above is a
/// `--bundle-json XOR (cards-group)` mutex (a 2-way between one flag and
/// a group), NOT a 3-way among 3 equal-status cards. Phase A.0 recon
/// (v0.9.0) confirmed no prior `conditional.rs` rule had this shape;
/// C.2 keeps the helper shape and only shifts the semantic from mutex
/// to at-least-one.
///
/// Semantics (count of populated card flags in `state.has_value`):
/// - 0 set → all 3 marked Required (visual prompt: "fill at least one";
///   toolkit-CLI will fail with its own at-least-one diagnostic if all
///   three are still empty at Run time).
/// - ≥1 set → emit NOTHING for the three card flags; they all fall
///   through to `Visibility::Visible` via `vis_of`'s default. 2 or 3
///   cards filled is allowed (matches D35's mixed-HRP capability) and
///   carries no Disabled/Required override.
fn three_way_card_at_least_one(state: &FormState) -> FlagVisibility {
    let any_set = ["--ms1", "--mk1", "--md1"]
        .iter()
        .any(|name| state.has_value(name));
    let mut vis = Vec::new();
    if !any_set {
        vis.push(("--ms1", Visibility::Required));
        vis.push(("--mk1", Visibility::Required));
        vis.push(("--md1", Visibility::Required));
    }
    // ≥1 set: no override emitted; all 3 stay Visible per default.
    vis
}

/// `repair` subcommand conditionals (v0.9.0 Phase A.2 → v0.10.0 C.2).
///
/// 3-way at-least-one rule among `--ms1` / `--mk1` / `--md1`. `--json`
/// is orthogonal (always Visible; never Required; never Disabled).
///
/// Upstream (`crates/mnemonic-toolkit/src/cmd/repair.rs`): D35 dropped
/// the prior `<--ms1|--mk1|--md1>` clap required-group; the toolkit now
/// accepts any non-empty subset (1, 2, or 3 cards) in a single
/// invocation and emits its own diagnostic if all three are empty.
pub fn repair(state: &FormState) -> FlagVisibility {
    if state.has_value("--in") {
        return Vec::new();
    }
    three_way_card_at_least_one(state)
}

/// `inspect` subcommand conditionals (v0.9.0 Phase A.2 → v0.10.0 C.2).
///
/// Same 3-way at-least-one rule as `repair`. `--reveal-secret` and
/// `--json` are orthogonal (always Visible; never Required; never
/// Disabled). Same upstream D35 while history as `repair`.
pub fn inspect(state: &FormState) -> FlagVisibility {
    three_way_card_at_least_one(state)
}

/// `compare-cost` subcommand conditionals (v0.11.0 / toolkit v0.26.0).
///
/// `--miniscript` and `--descriptor` are mutually exclusive (exactly-one-of):
/// when one is filled, the other is Disabled. When neither is filled, both
/// are Visible and the user can choose. Clap-side `conflicts_with` is the
/// authoritative gate; the GUI surface mirrors the same UX for the user.
pub fn compare_cost(state: &FormState) -> FlagVisibility {
    let mut vis: FlagVisibility = Vec::new();
    let has_miniscript = state
        .text_value("--miniscript")
        .map(|v| !v.is_empty())
        .unwrap_or(false);
    let has_descriptor = state
        .text_value("--descriptor")
        .map(|v| !v.is_empty())
        .unwrap_or(false);
    if has_miniscript {
        vis.push(("--descriptor", Visibility::Disabled));
    }
    if has_descriptor {
        vis.push(("--miniscript", Visibility::Disabled));
    }
    vis
}

/// `restore` subcommand conditionals (v0.25.0 / toolkit v0.44.0).
///
/// Mirrors `RestoreArgs.from` `required_unless_present = "md1"`
/// (`crates/mnemonic-toolkit/src/cmd/restore.rs`): `--from` is required for
/// single-sig restore, but OPTIONAL (an own-cosigner cross-check) once
/// `--md1` is supplied (multisig-cosigner restore reconstructs the
/// descriptor from the md1 alone). When neither is present the toolkit
/// errors at run time; the GUI surfaces the requirement up-front by marking
/// `--from` Required while `--md1` is empty.
///
/// Toolkit-projected + drift-gated rule (since `mnemonic-toolkit-v0.46.2`):
/// the `gui-schema` `conditional_rules` projection
/// (`build_subcommand_conditional_rules`, `cmd/gui_schema.rs`) now carries a
/// `restore` arm (`restore_conditional_rules()`) emitting
/// `not(flag_present "--md1") → {--from, required}` — exactly the shape this
/// fn produces. So this rule IS covered by `gui_schema_conditional_drift`
/// (with `("restore", 1)` in `SUBCOMMAND_FLOORS`), and this fn MUST keep
/// matching the toolkit projection. The mirrored-shape precedent is
/// `verify_bundle`'s `required_unless_present` modeling above.
pub fn restore(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    if !state.has_value("--md1") {
        vis.push(("--from", Visibility::Required));
    }
    vis
}

// ─── F-679 fold 1 (review M1): ms input-source exclusivity ────────────────
//
// ms 0.19.0 added `--in FILE` to every material verb, and clap refuses it
// together with the verb's other input (exit 64). Positionals cannot be
// disabled (they always render and emit), so the rule is PRECEDENCE: the
// first present source in `order` wins and every later FLAG source is
// Disabled (suppressed from argv). A positional is listed first, so a filled
// positional always wins. `required_group`: when nothing is present, mark
// every source Required (the verbs whose clap group is required).
fn ms_one_input_source(
    state: &FormState,
    order: &[&'static str],
    required_group: bool,
) -> FlagVisibility {
    let mut vis = Vec::new();
    match order.iter().position(|n| state.has_value(n)) {
        Some(winner) => {
            for n in order.iter().skip(winner + 1) {
                if n.starts_with("--") {
                    vis.push((*n, Visibility::Disabled));
                }
            }
        }
        None if required_group => {
            for n in order {
                vis.push((*n, Visibility::Required));
            }
        }
        None => {}
    }
    vis
}

/// `ms inspect|decode|verify`: `[MS1]` XOR `--in`.
pub fn ms_ms1_or_in(state: &FormState) -> FlagVisibility {
    ms_one_input_source(state, &["positional:ms1", "--in"], false)
}

/// `ms derive`: one of `[MS1]`, `--in`, `--phrase`, `--hex`.
pub fn ms_derive(state: &FormState) -> FlagVisibility {
    ms_one_input_source(
        state,
        &["positional:ms1", "--in", "--phrase", "--hex"],
        false,
    )
}

/// `ms repair`: `<--ms1|--in>` (required group).
pub fn ms_repair(state: &FormState) -> FlagVisibility {
    ms_one_input_source(state, &["--ms1", "--in"], true)
}

/// `ms combine`: `<SHARES|--in>` (required group).
pub fn ms_combine(state: &FormState) -> FlagVisibility {
    ms_one_input_source(state, &["positional:shares", "--in"], true)
}

// ─── DESIGN secret channels Part B: the five forms ──────────────────────────

/// B1 `md compose`: `--spend-path` (repeating) XOR `--scheme` (clap "cannot be used
/// with"; one of them is needed), and `--unspendable` only with `--wrapper
/// tr` (md refuses it with `wsh`: an invalid input, exit 2) — greyed otherwise.
pub fn md_compose(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    let has_path = state.has_value("--spend-path");
    let has_scheme = state.has_value("--scheme");
    if has_path {
        vis.push(("--scheme", Visibility::Disabled));
    }
    if has_scheme {
        vis.push(("--spend-path", Visibility::Disabled));
    }
    if !has_path && !has_scheme {
        vis.push(("--spend-path", Visibility::Required));
        vis.push(("--scheme", Visibility::Required));
    }
    if state.dropdown_value("--wrapper") != Some("tr") {
        vis.push(("--unspendable", Visibility::Disabled));
    }
    vis
}

/// B2 `md shape-key`: `<PHRASES>...` XOR `--descriptor` (clap refuses both).
pub fn md_shape_key(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    let has_phrases = state.has_positional(0);
    let has_desc = state.has_value("--descriptor");
    if has_phrases {
        vis.push(("--descriptor", Visibility::Disabled));
    }
    if !has_phrases && !has_desc {
        vis.push(("--descriptor", Visibility::Required));
        vis.push(("positional:phrases", Visibility::Required));
    }
    vis
}

/// B3 `md descriptor`: three input modes.
/// - A: md1 phrases — `--key` / `--fingerprint` cannot be used with them;
/// - B: `--template` (requires ≥1 `--key`, "--key @i=<XPUB> required when
///   --template is supplied", a usage error, exit 64) with `--key`/`--fingerprint`;
/// - C: `--from-mk1`/`--from-mk1-file` with the KEYLESS phrases (+ `--seat`).
///
/// `--emit md1` only with mode C (md refuses otherwise, a usage
/// error, exit 64); `--out`,
/// `--group-size` and `--separator` are meaningful only with `--emit md1`;
/// `--chain` XOR `--change` (clap).
pub fn md_descriptor(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    let has_phrases = state.has_positional(0);
    let has_template = state.has_value("--template");
    let has_mk1 = state.has_value("--from-mk1") || state.has_value("--from-mk1-file");
    let emit_md1 = state.dropdown_value("--emit") == Some("md1");
    if has_phrases {
        vis.push(("--template", Visibility::Disabled));
    }
    if has_phrases || !has_template {
        vis.push(("--key", Visibility::Disabled));
        vis.push(("--fingerprint", Visibility::Disabled));
    }
    if has_template {
        vis.push(("--from-mk1", Visibility::Disabled));
        vis.push(("--from-mk1-file", Visibility::Disabled));
        if !state.has_value("--key") {
            vis.push(("--key", Visibility::Required));
        }
    }
    if !has_mk1 {
        vis.push(("--seat", Visibility::Disabled));
    }
    if !has_mk1 || has_template {
        vis.push((ACCEPT_TIE_MISMATCH, Visibility::Disabled));
    }
    if has_mk1 && !has_phrases {
        vis.push(("positional:phrases", Visibility::Required));
    }
    if !has_phrases && !has_template && !has_mk1 {
        vis.push(("--template", Visibility::Required));
        vis.push(("positional:phrases", Visibility::Required));
    }
    // `md1` is offered only in mode C. Its only other choice is "(none)", so
    // outside mode C the whole dropdown greys — which also keeps a stale
    // `md1` off argv (DisableOptions would still emit it).
    if !has_mk1 {
        vis.push(("--emit", Visibility::Disabled));
    }
    if !emit_md1 {
        vis.push(("--out", Visibility::Disabled));
        vis.push(("--group-size", Visibility::Disabled));
        vis.push(("--separator", Visibility::Disabled));
    }
    if state.has_value("--chain") {
        vis.push(("--change", Visibility::Disabled));
    }
    if state.has_value("--change") {
        vis.push(("--chain", Visibility::Disabled));
    }
    vis
}

/// B4 `md decompose`: `<DESCRIPTORS>` XOR `--in` (clap "cannot be used with").
pub fn md_decompose(state: &FormState) -> FlagVisibility {
    let mut vis = Vec::new();
    let has_pos = state.has_positional(0);
    let has_in = state.has_value("--in");
    if has_pos {
        vis.push(("--in", Visibility::Disabled));
    }
    if !has_pos && !has_in {
        vis.push(("--in", Visibility::Required));
        vis.push(("positional:descriptors", Visibility::Required));
    }
    vis
}

/// B5 `ms hashlock`: exactly ONE source — the `<ms1>` plate, the phrase,
/// `--hex`, `--in`, `--random` or `--random-phrase` — the first filled wins and
/// the others grey out (R0 M6; otherwise phrase + hex would reach the planner's
/// `two-stdin` refusal instead of "exactly one source"). The two random ones
/// require `--out` ("--random needs --out FILE", exit 64). `--method` and
/// `--emit-record` are for a phrase only ("--emit-record needs a phrase", exit 64).
pub fn ms_hashlock(state: &FormState) -> FlagVisibility {
    let mut vis = ms_one_input_source(
        state,
        &[
            "positional:ms1",
            "--hashlock-phrase",
            "--hex",
            "--in",
            "--random",
            "--random-phrase",
        ],
        true,
    );
    // ms refuses `--replace` with `--random` and `--random-phrase` (exit 64).
    // One that another source greys out does not run, so it takes nothing away.
    let runs = |name: &'static str| {
        state.has_value(name) && !vis.contains(&(name, Visibility::Disabled))
    };
    let new_phrase = runs("--random-phrase");
    let random_runs = runs("--random") || new_phrase;
    if random_runs {
        vis.push(("--replace", Visibility::Disabled));
    }
    let phrase_wins = !state.has_value("positional:ms1") && state.has_value("--hashlock-phrase");
    if !phrase_wins && !new_phrase {
        vis.push(("--method", Visibility::Disabled));
        vis.push(("--emit-record", Visibility::Disabled));
    }
    if random_runs && !state.has_value("--out") {
        vis.push(("--out", Visibility::Required));
    }
    vis
}

/// The pinned toolkit checks account templates at both window endpoints
/// (xpub_search/candidate_paths.rs::check_add_paths). Do not expand a scan
/// here or print the user's input in a diagnostic.
fn bad_search_path(state: &FormState) -> bool {
    use bitcoin::bip32::DerivationPath;
    let number = |key| state.number_value(key).and_then(|n| u32::try_from(n).ok());
    let lo = number("--min-account").unwrap_or(0);
    let mut hi = lo.saturating_add(number("--number-of-accounts").unwrap_or(20));
    if let Some(max) = number("--max-account") {
        hi = hi.max(max.saturating_add(1));
    }
    state.values.iter().any(|(name, row)| match row {
        FlagValue::Text(path) if name == "--add-path" && !path.is_empty() => {
            if path.contains("account") {
                lo < hi && [lo, hi - 1].into_iter().any(|account| {
                    path.replacen("account", &account.to_string(), 1)
                        .parse::<DerivationPath>()
                        .is_err()
                })
            } else {
                path.trim().is_empty() || path.parse::<DerivationPath>().is_err()
            }
        }
        _ => false,
    })
}

/// DESIGN §B5: Run is disabled until a `--kind` is chosen. Omitting `--kind`
/// puts a sha256 record on stdout (the F-553 pipe hazard), so the "(choose)"
/// sentinel is not a default. `None` = Run may proceed.
pub fn run_blocker(cli: &str, sub: &str, state: &FormState) -> Option<&'static str> {
    choice_blocker(cli, sub, state).or_else(|| input_blocker(cli, sub, state))
}

fn choice_blocker(cli: &str, sub: &str, state: &FormState) -> Option<&'static str> {
    if cli == "ms" && sub == "hashlock" {
        let kind = state.dropdown_value("--kind").unwrap_or("");
        if kind.is_empty() {
            return Some(
                "choose a --kind first: without one, stdout carries the sha256 record \
                 whatever your wallet's kind is",
            );
        }
    }
    if cli == "mk" && matches!(sub, "encode" | "verify") {
        if let Some(b) = tie_blocker(sub, state) {
            return Some(b);
        }
    }
    // Journey 2026-12-23 i11: without a network mr takes main, and a signet
    // card reads as another wallet with exit 0. Measured on the pinned mr:
    // only these two print the same on any network.
    if cli == "mr"
        && !matches!(sub, "procedure" | "units")
        && state.dropdown_value("--network").unwrap_or("").is_empty()
    {
        return Some(CHOOSE_NETWORK);
    }
    // Journey 2026-12-24 i2: the other tools take mainnet, so a testnet card
    // gives a mainnet address with exit 0.
    if takes_mainnet_unasked(cli, sub) && state.dropdown_value("--network").unwrap_or("").is_empty()
    {
        return Some(CHOOSE_NETWORK_FIRST);
    }
    // Journey 2026-12-24 c1: a preset scheme reported correct cards as another
    // wallet's. A descriptor stands in for the scheme, and so does `bundle`'s
    // import envelope (`verify-bundle` has no such input).
    if cli == "mnemonic"
        && state.dropdown_value("--scheme").unwrap_or("").is_empty()
        && !state.has_value("--descriptor")
        && !state.has_value("--descriptor-file")
        && !(sub == "bundle" && state.has_value("--import-json"))
    {
        match sub {
            "bundle" => return Some(CHOOSE_BUNDLE_SCHEME),
            "verify-bundle" if !verify_scheme_optional(state) => return Some(CHOOSE_VERIFY_SCHEME),
            _ => {}
        }
    }
    // A multisig wallet's path family and threshold are the holder's: a seeded
    // bip48 called a correct bip87 bundle a mismatch, and a seeded 2 made a
    // 3-of-5 wallet 2-of-5. `verify-bundle` refuses a missing threshold by
    // name; `export-wallet` takes every key as the threshold, unasked.
    if cli == "mnemonic"
        && matches!(sub, "bundle" | "verify-bundle" | "export-wallet")
        && template_is_in(state, MULTISIG_TEMPLATES)
        && !state.has_value("--descriptor")
        && !state.has_value("--descriptor-file")
        && !(sub == "bundle" && state.has_value("--import-json"))
    {
        if state.dropdown_value("--multisig-path-family").unwrap_or("").is_empty() {
            return Some(if sub == "verify-bundle" {
                CHOOSE_VERIFY_PATH_FAMILY
            } else {
                CHOOSE_PATH_FAMILY
            });
        }
        if sub != "verify-bundle" && !state.has_value("--threshold") {
            return Some(ENTER_THRESHOLD);
        }
    }
    // md refuses to guess the script type; a preset answered taproot.
    if cli == "md" {
        let unset = |flag| state.dropdown_value(flag).unwrap_or("").is_empty();
        match sub {
            "compose" if unset("--wrapper") => return Some(CHOOSE_WRAPPER),
            "compile" if unset("--context") => return Some(CHOOSE_CONTEXT),
            // A template (typed or `--in`) switches `--from-policy` off.
            "encode"
                if state.has_value("--from-policy")
                    && !state.has_positional(0)
                    && !state.has_value("--in")
                    && unset("--context") =>
            {
                return Some(CHOOSE_CONTEXT)
            }
            _ => {}
        }
    }
    // SPEC_gui_positional_intake §4: cards pasted into the "Cards (any kind)"
    // rows are not part of the command until sorted into their fields. Never
    // auto-sort: the user sees where each card went before it is used.
    if crate::form::card_intake::unsorted_count(cli, sub, state) > 0 {
        return Some(crate::form::card_intake::UNSORTED_BLOCK);
    }
    if cli == "mnemonic"
        && sub == "export-wallet"
        && state.has_value("--from-import-json")
        && (state.has_value("--scheme") || state.has_value("--descriptor"))
    {
        return Some("Clear --from-import-json before changing the scheme or descriptor. Use only one source.");
    }
    // convert.rs::needs_env_sentinel_resolution only resolves secret nodes.
    if cli == "mnemonic" && sub == "convert" && state.values.iter().any(|(name,row)| {
        name == "--from" && matches!(row, FlagValue::NodeValueComposite { node, value }
            if matches!(node.as_str(), "xpub" | "fingerprint") && value.starts_with("@env:"))
    }) {
        return Some("Convert needs the public xpub or fingerprint itself. It cannot read that node from an environment variable.");
    }
    None
}

/// The stops for an input that is missing or malformed. They name no row.
fn input_blocker(cli: &str, sub: &str, state: &FormState) -> Option<&'static str> {
    if cli == "mr"
        && state.values.iter().any(|(flag, row)| {
            matches!(flag.as_str(), "--seed-language" | "--passphrase-file")
                && matches!(row, FlagValue::NodeValueComposite { node, value }
                if node.trim().is_empty() != value.is_empty())
        })
    {
        return Some("Enter both a seed number and its language or file path, or clear the row.");
    }
    if cli == "mnemonic" && sub == "xpub-search-address-of-seed" && bad_search_path(state) {
        return Some("Check --add-path. Use a path such as m/0h or m/84h/0h/account'.");
    }
    let has_source = state.has_value(STDIN_FIELD_KEY) || state.has_value("--in")
        || (cli == "me" && sub == "seal" && state.has_value("--plaintext"));
    if matches!(
        (cli, sub),
        ("me", "ndef" | "seal" | "sysw-pack") | ("mt", "encode" | "decode" | "verify" | "inspect")
    ) && !has_source
    {
        return Some("Enter the input or choose a file with --in.");
    }
    None
}

/// Why Run and Copy are off, if they are: a choice to make, a field the
/// program would not use, a field or row the command would leave out without a
/// word (it is named, so it comes before the stops that name none), then
/// `input_blocker`.
pub fn run_block_text(cli: &str, sub: &str, state: &FormState) -> Option<String> {
    choice_blocker(cli, sub, state)
        .map(str::to_string)
        .or_else(|| not_used_blocker(cli, sub, state))
        .or_else(|| left_out_blocker(cli, sub, state))
        .or_else(|| input_blocker(cli, sub, state).map(str::to_string))
}

/// Review of #111: beside a descriptor that holds its own keys, or an import
/// envelope, `mnemonic` takes another account and any slot with exit 0 and
/// does not use them, so the cards were not those the form showed. What a
/// `--descriptor-file` holds the form cannot see.
fn not_used_blocker(cli: &str, sub: &str, state: &FormState) -> Option<String> {
    if cli != "mnemonic" || !matches!(sub, "bundle" | "verify-bundle" | "export-wallet") {
        return None;
    }
    let descriptor = !state.has_value("--descriptor-file")
        && state.text_value("--descriptor").is_some_and(descriptor_holds_its_keys);
    let envelope = sub == "bundle" && state.has_value("--import-json");
    if let Some(n) = state.number_value("--account").filter(|n| *n != 0) {
        if descriptor || envelope {
            let source = if descriptor { "descriptor" } else { "envelope" };
            return Some(format!(
                "--account {n} is not used: the {source} holds its own keys and paths. Set it to 0."
            ));
        }
    }
    // An empty slot too: "fill it in" would lead back here.
    let source = if descriptor {
        "descriptor"
    } else if sub == "export-wallet" && state.has_value("--from-import-json") {
        "envelope"
    } else {
        return None;
    };
    if only_the_forms_own_slot(sub, state) {
        return None;
    }
    let row = state.slots.rows_sorted().into_iter().next()?;
    Some(format!(
        "Slot @{}.{} is not used: the {source} holds its own keys. Remove the slot.",
        row.index,
        row.subkey.as_str()
    ))
}

/// A descriptor with keys in it, not places (`@0`) for them. A wallet policy
/// (`{...}`) brings its keys beside its places.
fn descriptor_holds_its_keys(d: &str) -> bool {
    let d = d.trim();
    let has_place = d.as_bytes().windows(2).any(|w| w[0] == b'@' && w[1].is_ascii_digit());
    !d.is_empty() && (d.starts_with('{') || !has_place)
}

/// Promise hunt 2026-12-24 F2: a row that holds nothing is left out of the
/// command, and a 2-of-3 form made a 2-of-2 with exit 0. The first such row of
/// the form is named, and so is a file field whose `-` the tool does not take.
///
/// A row that the form puts there itself (the first of a required field, an
/// archetype's single key, a positional) is an open question like any empty
/// field: alone it stops nothing.
fn left_out_blocker(cli: &str, sub: &str, state: &FormState) -> Option<String> {
    use crate::schema::{FlagKind, SeatValue};
    let sub = form_schema(cli)?.subcommands.iter().find(|s| s.name == sub)?;
    if sub.allows_slots && !only_the_forms_own_slot(sub.name, state) {
        if let Some(r) = state.slots.rows_sorted().into_iter().find(|r| r.value.trim().is_empty()) {
            let slot = format!("@{}.{}", r.index, r.subkey.as_str());
            return Some(format!("Slot {slot} is empty: fill it in or remove it."));
        }
    }
    let vis = sub.conditional.map(|f| f(state)).unwrap_or_default();
    let off = |name: &str| {
        vis.iter()
            .find(|(k, _)| *k == name)
            .is_some_and(|(_, v)| matches!(v, Visibility::Hidden | Visibility::Disabled))
    };
    let single_key = |name: &str| {
        crate::form::mode_predicates::active_archetype(state)
            .filter(|_| sub.name == "build-descriptor")
            .is_some_and(|a| a.params.iter().any(|p| p.flag == name && !p.repeatable))
    };
    for flag in sub.flags {
        if (flag.name == "--slot" && sub.allows_slots)
            || crate::form::invocation::is_gui_managed_flag(flag.name)
            || off(flag.name)
        {
            continue;
        }
        let values = || state.values.iter().filter(|(k, _)| k == flag.name).map(|(_, v)| v);
        if matches!(flag.kind, FlagKind::Path { stdio_sentinel: false, .. })
            && values().any(|v| matches!(v, FlagValue::Path(p) if p == "-"))
        {
            return Some(format!("{} takes no \"-\": enter the name of a file.", flag.name));
        }
        if !flag.repeating
            || crate::form::invocation::empty_row_is_a_value(cli, sub.name, flag.name)
        {
            continue;
        }
        let seat = |v: &FlagValue| match (&flag.kind, v) {
            (FlagKind::SeatRow(k), FlagValue::NodeValueComposite { node, value }) => {
                !node.trim().is_empty() && (matches!(k, SeatValue::None) || !value.is_empty())
            }
            _ => crate::schema::flag_value_is_present(v),
        };
        let filled: Vec<bool> =
            if crate::secrets::flag_is_secret(flag) && matches!(flag.kind, FlagKind::Text) {
                let rows = state.secret_widgets.get(flag.name);
                rows.into_iter().flatten().map(|w| !w.is_empty()).collect()
            } else {
                values().map(seat).collect()
            };
        if filled.len() == 1 && (flag.required || single_key(flag.name)) {
            continue;
        }
        if let Some(i) = filled.iter().position(|f| !f) {
            let how = if matches!(flag.kind, FlagKind::SeatRow(_)) { "not complete" } else { "empty" };
            return Some(format!(
                "Row {} of {} is {how}: fill it in or remove it.",
                i + 1,
                flag.name
            ));
        }
    }
    for pos in sub.positional_args.iter().filter(|p| p.repeating) {
        let filled: Vec<bool> = if pos.secret {
            let rows = state.secret_widgets.get(&format!("positional:{}", pos.name));
            rows.into_iter().flatten().map(|w| !w.is_empty()).collect()
        } else {
            state.positionals.iter().map(|p| !p.is_empty()).collect()
        };
        if let Some(i) = filled.iter().position(|f| !f).filter(|_| filled.len() > 1) {
            return Some(format!(
                "Row {} of {} is empty: fill it in or remove it.",
                i + 1,
                pos.name
            ));
        }
    }
    None
}

/// A fresh Bundle form has one empty `@0.xpub` row. Beside a descriptor or an
/// import envelope the keys come from there, and a descriptor that needs a slot
/// is refused by the tool ("no --slot inputs supplied"), so that row alone
/// counts for nothing.
fn only_the_forms_own_slot(sub: &str, state: &FormState) -> bool {
    use crate::form::slot_model::SlotSubkey;
    let keys_elsewhere = state.has_value("--descriptor")
        || state.has_value("--descriptor-file")
        || (sub == "bundle" && state.has_value("--import-json"));
    keys_elsewhere
        && matches!(&state.slots.rows[..],
            [r] if r.index == 0 && r.subkey == SlotSubkey::Xpub && r.value.trim().is_empty())
}

/// The number of keys the form states against the keys the command names.
/// `None` when they are the same; else what Run says instead of running.
pub fn keys_not_sent(
    sub: &crate::schema::SubcommandSchema,
    state: &FormState,
    argv: &[String],
) -> Option<String> {
    if !sub.allows_slots || only_the_forms_own_slot(sub.name, state) {
        return None;
    }
    let shown = state.slots.key_places();
    let missing: Vec<String> = shown
        .iter()
        .map(|i| format!("@{i}"))
        .filter(|at| {
            let named = format!("{at}.");
            !argv.windows(2).any(|w| w[0] == "--slot" && w[1].starts_with(&named))
        })
        .collect();
    (!missing.is_empty()).then(|| {
        format!(
            "The form has {} keys, but the command leaves out {}.",
            shown.len(),
            missing.join(", ")
        )
    })
}

fn form_schema(cli: &str) -> Option<&'static crate::schema::Schema> {
    Some(match cli {
        "mnemonic" => &crate::schema::mnemonic::SCHEMA,
        "md" => &crate::schema::md::SCHEMA,
        "ms" => &crate::schema::ms::SCHEMA,
        "mk" => &crate::schema::mk::SCHEMA,
        "mr" => &crate::schema::mr::SCHEMA,
        "mt" => &crate::schema::mt::SCHEMA,
        "me" => &crate::schema::me::SCHEMA,
        _ => return None,
    })
}

/// Does this form have a `--network` list that begins with `mainnet`?
fn takes_mainnet_unasked(cli: &str, sub: &str) -> bool {
    let Some(schema) = form_schema(cli) else {
        return false;
    };
    schema
        .subcommands
        .iter()
        .filter(|s| s.name == sub)
        .flat_map(|s| s.flags)
        .any(|f| {
            f.name == "--network"
                && matches!(f.kind, crate::schema::FlagKind::Dropdown(o) if o.first() == Some(&"mainnet"))
        })
}

/// Why Run is off on an mr form before the holder chose a network.
pub const CHOOSE_NETWORK: &str = "Choose the network this Refugium is on.";

/// The same on the mnemonic, md, ms and mk forms.
pub const CHOOSE_NETWORK_FIRST: &str = "Choose the network first.";

/// Why Run is off on `mnemonic bundle` with no scheme and no descriptor.
pub const CHOOSE_BUNDLE_SCHEME: &str = "Choose the wallet's scheme first.";

/// The same on `mnemonic verify-bundle`.
pub const CHOOSE_VERIFY_SCHEME: &str = "Choose the scheme the bundle was made with or supply its descriptor.";

/// Why Run is off on a multisig `bundle` or `export-wallet` with no path family.
pub const CHOOSE_PATH_FAMILY: &str = "Choose the multisig path family first.";

/// The same on `mnemonic verify-bundle`.
pub const CHOOSE_VERIFY_PATH_FAMILY: &str =
    "Choose the multisig path family the bundle was made with first.";

/// Why Run is off on a multisig `bundle` or `export-wallet` with no threshold.
pub const ENTER_THRESHOLD: &str =
    "Enter the number of signatures the wallet needs (threshold) first.";

/// Why Run is off on `md compose` with no wrapper.
pub const CHOOSE_WRAPPER: &str = "Choose the script wrapper first.";

/// Why Run is off on `md compile`, and on `md encode` from a policy, with no context.
pub const CHOOSE_CONTEXT: &str = "Choose the script context first.";

/// Notices shown beside a form's result (DESIGN §B5).
pub fn form_notices(cli: &str, sub: &str, state: &FormState) -> Vec<&'static str> {
    let mut out = Vec::new();
    if crate::form::invocation::empty_row_is_a_value(cli, sub, "--ms1")
        && state.secret_widgets.get("--ms1").is_some_and(|rows| {
            !rows.is_empty() && rows.iter().all(|row| row.is_empty())
        })
    {
        out.push("All --ms1 rows are empty. No --ms1 seed cards will be sent.");
    }
    if cli == "ms" && sub == "hashlock" {
        if state.dropdown_value("--kind") == Some(crate::schema::ms::HASHLOCK_KIND_ALL) {
            out.push("stdout is the sha256 record; your wallet's kind may differ");
        }
        if state.has_value("--json") {
            out.push("--json: stdout then carries the secret");
        }
    }
    out
}

/// The fields that hold a value the command goes without, because another field
/// greys them out or hides them. They keep the value, so the form names them.
pub fn not_in_command(sub: &SubcommandSchema, state: &FormState) -> Option<String> {
    let vis = sub.conditional.map(|f| f(state)).unwrap_or_default();
    let off = |name: &str| {
        vis.iter()
            .find(|(k, _)| *k == name)
            .is_some_and(|(_, v)| matches!(v, Visibility::Hidden | Visibility::Disabled))
    };
    let at_default = |flag: &FlagSchema| {
        let mut rows = state.values.iter().filter(|(k, _)| k == flag.name).peekable();
        rows.peek().is_some() && rows.all(|(_, v)| is_at_default(flag, v))
    };
    let flags = sub.flags.iter().filter(|f| {
        !is_gui_managed_flag(f.name)
            && (f.name != "--slot" || !sub.allows_slots)
            && off(f.name)
            && state.has_value(f.name)
            && !at_default(f)
    });
    let mut names: Vec<&str> = flags.map(|f| f.name).collect();
    for (i, p) in sub.positional_args.iter().enumerate() {
        let key = format!("positional:{}", p.name);
        if off(&key) && (state.has_value(&key) || (!p.secret && state.has_positional(i))) {
            names.push(p.name);
        }
    }
    let them = if names.len() == 1 { "it" } else { "them" };
    (!names.is_empty()).then(|| {
        format!(
            "Filled in but not in the command: {}. Another field switches {them} off.",
            names.join(", ")
        )
    })
}

// ─── mt / me tabs (SPEC_gui_mr_mt_me_tabs.md §3, §4.1) ──────────────────────

/// The reserved `secret_widgets` key of a `stdin_secret` verb's one
/// multi-line secret field. A flag name always starts with `--`, so the key
/// cannot collide with one; `FormState::has_value` reads it.
pub const STDIN_FIELD_KEY: &str = "stdin";

/// Flags the GUI never offers on the new tabs, whatever the verb: `--allow-argv-secret`
/// would put a secret on argv, which Decision B1 forbids (mt accepts it and
/// "changes nothing"; me's guard needs it only for argv records, which the
/// forms never send).
const NEVER_OFFERED: &str = "--allow-argv-secret";

fn stdin_vs_in(state: &FormState, vis: &mut FlagVisibility) {
    // A filled stdin field disables `--in` (the CLIs refuse both).
    if state.has_value(STDIN_FIELD_KEY) {
        vis.push(("--in", Visibility::Disabled));
    }
}

/// `--offline` and `--bitcoin-cli` conflict (64); naming either disables the other.
fn node_pair(state: &FormState, vis: &mut FlagVisibility) {
    if state.has_value("--offline") {
        vis.push(("--bitcoin-cli", Visibility::Disabled));
    }
    if state.has_value("--bitcoin-cli") {
        vis.push(("--offline", Visibility::Disabled));
    }
}

/// `mt encode`: `--qr` is refused with `--group-size` and `--elide-prefix`.
pub fn mt_encode(state: &FormState) -> FlagVisibility {
    let mut vis = vec![(NEVER_OFFERED, Visibility::Hidden)];
    stdin_vs_in(state, &mut vis);
    node_pair(state, &mut vis);
    if state.has_value("--qr") {
        vis.push(("--group-size", Visibility::Disabled));
        vis.push(("--elide-prefix", Visibility::Disabled));
    }
    if state.has_value("--group-size") || state.has_value("--elide-prefix") {
        vis.push(("--qr", Visibility::Disabled));
    }
    vis
}

/// `mt decode` / `mt inspect`: ask a node by themselves.
pub fn mt_decode(state: &FormState) -> FlagVisibility {
    let mut vis = vec![(NEVER_OFFERED, Visibility::Hidden)];
    stdin_vs_in(state, &mut vis);
    node_pair(state, &mut vis);
    vis
}

/// See [`mt_decode`].
pub fn mt_inspect(state: &FormState) -> FlagVisibility {
    mt_decode(state)
}

/// `mt verify`: asks a node about the signatures.
pub fn mt_verify(state: &FormState) -> FlagVisibility {
    let mut vis = vec![(NEVER_OFFERED, Visibility::Hidden)];
    stdin_vs_in(state, &mut vis);
    node_pair(state, &mut vis);
    vis
}

/// `me ndef`: `--stdout` would write raw NDEF bytes into the output pane, so it is hidden;
/// `--echo` is hidden because it echoes the input, which may be a bearer mt1 string, to
/// stderr, where the pane would show it unmasked; `--out` is required unless `--hex` or
/// `--base64` prints text.
pub fn me_ndef(state: &FormState) -> FlagVisibility {
    let mut vis = vec![("--stdout", Visibility::Hidden), ("--echo", Visibility::Hidden)];
    stdin_vs_in(state, &mut vis);
    if !state.has_value("--hex") && !state.has_value("--base64") {
        vis.push(("--out", Visibility::Required));
    }
    vis
}

/// `me seal`.
pub fn me_seal(state: &FormState) -> FlagVisibility {
    let mut vis = vec![(NEVER_OFFERED, Visibility::Hidden)];
    stdin_vs_in(state, &mut vis);
    vis
}

/// `me sysw show`: the form passes the file as an argument and never sends a file
/// name on stdin, so `--path-stdin` is hidden.
pub fn me_sysw_show(_state: &FormState) -> FlagVisibility {
    vec![("--path-stdin", Visibility::Hidden)]
}

/// `me sysw pack`.
pub fn me_sysw_pack(state: &FormState) -> FlagVisibility {
    let mut vis = vec![(NEVER_OFFERED, Visibility::Hidden)];
    stdin_vs_in(state, &mut vis);
    vis
}
