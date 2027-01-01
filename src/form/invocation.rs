//! Argv assembler + copy-command shell-quoting (SPEC §6).
//!
//! `assemble_argv` produces a `Vec<String>` from a (Schema, SubcommandSchema,
//! FormState) triple per the byte-exact SPEC §6.7 emission rules.
//! `render_copy_command` formats an argv vector for display-only copy-paste
//! under either POSIX or Windows shell flavors.
//!
//! The argv is passed directly to `std::process::Command::args()` (no shell
//! escaping needed); the copy-command output is for the user's eyes only
//! and is NEVER used to spawn the subprocess.

use crate::form::channels::{SourceForm, SourceSite};
use crate::schema::{
    FlagKind, FlagSchema, FlagValue, Schema, SubcommandSchema, TaggedOrIndexedValue,
    TimestampValue, Visibility,
};

/// F5 — the nested `#[command(subcommand)]` parents in the supported CLIs. The toolkit's `gui-schema` FLATTENS every nested
/// subcommand as `format!("{parent}-{child}")`, but clap parses the NESTED
/// grammar (`mnemonic seed-xor combine …`, NOT `mnemonic seed-xor-combine …`
/// — the latter is an "unrecognized subcommand", clap exit 64). Both parent
/// AND child names contain hyphens, so no naive hyphen-split works; the ONLY
/// reliable discriminator is this CLOSED set of complete-token prefixes.
/// A future nested parent MUST be added here (the tripwire unit test fires
/// if a schema subcommand flattens under an unlisted parent).
const NESTED_PARENTS: &[&str] = &[
    "seed-xor",
    "seedqr",
    "slip39",
    "ms-shares",
    "xpub-search",
    "sysw",
];

/// Reverse the toolkit's `{parent}-{child}` gui-schema flattening: a flattened
/// `name` is nested IFF it begins with `"<parent>-"` for one of the known
/// [`NESTED_PARENTS`]. Returns the argv token sequence for the subcommand — a
/// `[parent, child]` pair for a nested name (e.g. `["seed-xor", "combine"]`),
/// else the flat name unsplit (`import-wallet`/`export-wallet`/`verify-bundle`/
/// `decode-address` etc. begin with none of the complete-token prefixes and
/// pass through as `[name]`).
fn subcommand_argv_tokens(name: &str) -> Vec<&str> {
    for p in NESTED_PARENTS {
        // `p` is `&&str`; deref to `*p` so `strip_prefix`/the returned token
        // are `&str`, not `&&str`.
        if let Some(child) = name.strip_prefix(*p).and_then(|r| r.strip_prefix('-')) {
            return vec![*p, child];
        }
    }
    vec![name]
}

/// The argv token sequence for a (possibly nested) subcommand name.
pub fn subcommand_tokens(name: &str) -> Vec<&str> {
    subcommand_argv_tokens(name)
}

/// F-679 fold 1 — the end-of-options marker emitted before positionals.
pub const END_OF_OPTIONS: &str = "--";

/// F-679 — the CLI's opt-in for secret material on argv. `mnemonic` (toolkit
/// v0.104.0+) and `ms` (v0.19.0+) REFUSE a secret on the command line unless
/// this flag is present.
pub const ALLOW_ARGV_SECRET: &str = "--allow-argv-secret";

/// Network rule (toolkit Spec B unit 8a) — the CLI's override for the SOFT
/// coin-type refusal. GUI-managed: the form has no control for it yet. The
/// toolkit spells it `--allow-` since 0.115.0; md, mk and me spell it
/// [`ACCEPT_COIN_TYPE_MISMATCH`].
pub const ALLOW_COIN_TYPE_MISMATCH: &str = "--allow-coin-type-mismatch";

/// See [`ALLOW_COIN_TYPE_MISMATCH`].
pub const ACCEPT_COIN_TYPE_MISMATCH: &str = "--accept-coin-type-mismatch";

/// Preserve spaces at either end of the passphrase. Without this flag, a
/// command may trim them on recovery or refuse them on creation.
pub const PASSPHRASE_EXACT: &str = "--passphrase-exact";

/// Takes a path without its hardening marks, which the program refuses
/// otherwise (exit 2).
pub const PATH_EXACT: &str = "--path-exact";

/// Makes key cards that name no wallet (`mk encode`, `mnemonic bundle`), and asks
/// for one (`mk verify`).
pub const UNTIED: &str = "--untied";

/// Takes key cards of which none names the wallet that the keys make, which the
/// program refuses otherwise.
pub const ACCEPT_TIE_MISMATCH: &str = "--accept-tie-mismatch";

/// md 0.22.1's override for its invalid-miniscript refusal on `md address` and
/// `md descriptor` (Brian 2026-11-30: a checkbox behind a confirm dialog).
pub const ALLOW_INVALID_MINISCRIPT: &str = "--allow-invalid-miniscript";

/// Flags whose checkbox turns on only through a confirm dialog
/// (`widget::render_confirm_gated`), which are never saved to state.json
/// (`persistence`) and which a Run clears (`app_window`).
pub fn is_confirm_gated_flag(name: &str) -> bool {
    name == ALLOW_INVALID_MINISCRIPT
}

/// Consents whose name does not begin with `--accept` or `--allow`, nor end with
/// `-exact` or `-ok`.
const CONSENTS: [&str; 15] = [
    UNTIED,
    // mk encode: a card that older programs refuse.
    "--short-path",
    crate::schema::out_existing::REPLACE_FLAG,
    // md: a wallet with a path that needs no signature.
    "--experimental",
    // mr: a member or an epoch that is not handed out otherwise.
    "--beyond-horizon",
    "--for-spend",
    "--lockup-no-window",
    "--lockup-slot",
    "--open-slot",
    "--reorder-slot",
    // A secret goes where it does not go otherwise, or without encryption.
    "--no-passphrase",
    "--pack-preimage",
    "--reveal-secret",
    "--seal-secret",
    "--show-nonce",
];

/// Fields by which the holder takes what the program refuses or warns of. They are
/// never saved to state.json and never come back from it (`persistence`): the next
/// card, file, path or passphrase was not looked at. Unlike a confirm-gated box,
/// these stay as set for the session. `tests/wallet_tie.rs` reads the schema and
/// asks of every box whether it is one.
///
/// `mt encode --offline` is one in that form only: it makes strings though nobody
/// checked the signatures. In the other verbs of `mt`, a dropped tick would ask a
/// node that the holder said not to ask.
pub fn is_never_saved_flag(cli: &str, sub: &str, name: &str) -> bool {
    (cli, sub, name) == ("mt", "encode", "--offline")
        || name.starts_with("--accept")
        || name.starts_with("--allow")
        || name.ends_with("-exact")
        || name.ends_with("-ok")
        || CONSENTS.contains(&name)
}

/// F-679 — flags the GUI manages itself. They are mirrored in the schema (so
/// the schema-mirror gate stays set-equal with the CLI) but are never rendered
/// as a widget and never emitted from form state: the form cannot set them,
/// and a stale persisted value cannot smuggle one into argv.
pub fn is_gui_managed_flag(name: &str) -> bool {
    name == ALLOW_ARGV_SECRET
        || name == ALLOW_COIN_TYPE_MISMATCH
        || name == ACCEPT_COIN_TYPE_MISMATCH
}

/// Does an empty row of this repeating flag say something? `--ms1 ""` marks the
/// key at that place as watch-only (`mnemonic verify-bundle` and
/// `import-wallet`, `--help`).
pub fn empty_row_is_a_value(cli: &str, sub: &str, flag: &str) -> bool {
    cli == "mnemonic" && matches!(sub, "verify-bundle" | "import-wallet") && flag == "--ms1"
}

/// Does the program hold a given value of this flag against the cards, and take
/// the cards' own without one? Then a value the holder set is sent although it
/// equals the default (`--account 0` with cards of account 5 is refused).
fn typed_default_is_read(form: &str, flag: &str) -> bool {
    matches!(form, "mnemonic restore" | "mnemonic verify-bundle") && flag == "--account"
}

/// v0.10.0 B.3 (D33) — compare the user-typed `value` against the flag's
/// schema-declared `default_value` per the D33 per-FlagKind compare-predicate
/// table. Returns `true` iff the value equals the schema default; in that
/// case the argv assembler suppresses the flag from emission (the user
/// hasn't deviated from the toolkit's own default, so adding it to argv
/// would be noise).
///
/// Flags without a declared `default_value` (`default_value == None`) always
/// return `false` — those flags emit whenever Set per the existing
/// `emit_one` rules.
///
/// D33 compare-predicate table:
///
/// | FlagKind            | Predicate                                                          |
/// |---------------------|---------------------------------------------------------------------|
/// | Boolean             | `value == default` (trivially: false-default already suppressed)    |
/// | Text                | `value.is_empty() OR value == default_str`                          |
/// | Path                | `value == default_str` (sentinels like `"-"` matched literally)     |
/// | Number              | `value == default_int` (decimal parse of default_str)               |
/// | Range               | `"<a>,<b>" == default_str` (range serialization preserved)          |
/// | Timestamp           | `Now` matches `"now"`; `Epoch(n)` never matches `"now"`             |
/// | Dropdown            | `value == default_str`                                              |
/// | TaggedOrIndexed     | per-variant default rare; falls back to "always emit if Set"        |
/// | NodeValueComposite  | empty-value already trivially suppressed by `emit_one`              |
///
/// Defensive parse failures (e.g., garbage default_str on a Number flag)
/// return `false` so the flag emits — never silently drop a user-typed
/// value due to a schema typo.
pub fn is_at_default(flag: &FlagSchema, value: &FlagValue) -> bool {
    let Some(default_str) = flag.default_value else {
        return false;
    };
    match (&flag.kind, value) {
        // Boolean: presence-only emission. Boolean(false) is already
        // trivially suppressed by emit_one (no token emitted). Boolean(true)
        // when default is "true" (rare; toolkit v5 doesn't emit Boolean
        // defaults) is suppressed.
        (FlagKind::Boolean, FlagValue::Boolean(b)) => match default_str {
            "true" => *b,
            "false" => !*b,
            _ => false,
        },
        // Text: empty is already trivially suppressed; non-empty matches
        // default_str suppress.
        (FlagKind::Text, FlagValue::Text(s)) => s.is_empty() || s == default_str,
        // Path: empty already trivially suppressed; non-empty matches
        // default_str (e.g., "-" sentinel) suppress.
        (FlagKind::Path { .. }, FlagValue::Path(p)) => p == default_str,
        // Number: parse default_str as i64; compare. Parse failure → false
        // (defensive; emit user-typed value).
        (FlagKind::Number { .. }, FlagValue::Number(n)) => {
            default_str.parse::<i64>().is_ok_and(|d| d == *n)
        }
        // Range: format the user-typed pair the same way emit_one does
        // ("<a>,<b>") and compare against the schema default_str.
        (FlagKind::Range, FlagValue::Range(a, b)) => {
            format!("{},{}", a, b) == default_str
        }
        // Timestamp: `Now` is at-default only when the schema default_str is
        // literally "now" (export-wallet's default is "0" since toolkit
        // v0.47.3, so an explicit `Now` emits `--timestamp now`); `Unix(n)`
        // always emits per D33 (the default form seeds Unset, not a number).
        (FlagKind::Timestamp, FlagValue::Timestamp(t)) => match t {
            TimestampValue::Now => default_str == "now",
            TimestampValue::Unix(_) => false,
        },
        // Dropdown: literal string equality against default_str. A chosen
        // network always stands in the command.
        (FlagKind::Dropdown(opts), FlagValue::Dropdown(s)) => {
            s == default_str && !crate::schema::is_network_list(opts)
        }
        // TaggedOrIndexed: per-variant default is rare. Default to false
        // (always emit if Set).
        (FlagKind::TaggedOrIndexed(_), FlagValue::TaggedOrIndexed(_)) => false,
        // NodeValueComposite: empty value already trivially suppressed by
        // emit_one; non-empty composite values have no toolkit default
        // emission per v5 schema observation.
        (FlagKind::NodeValueComposite(_), FlagValue::NodeValueComposite { .. }) => false,
        // Unset / type-shape mismatch: not at default.
        _ => false,
    }
}

/// Shell flavor for `render_copy_command`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellFlavor {
    /// POSIX shells (bash, zsh, fish). `shlex::try_quote` does the heavy
    /// lifting; multi-token argv joined with single spaces.
    Posix,
    /// Windows `cmd.exe` + `CommandLineToArgvW`. Double-quote each arg;
    /// embedded `"` is encoded as `\"` per the `ArgvQuote` odd-backslash
    /// rule (see `cmd_quote` doc-comment for full rules — `""` is NOT a
    /// valid literal-`"` escape under `CommandLineToArgvW`). Lines joined
    /// with ` ^\r\n  ` for shell-side line continuation.
    /// R2 C-1 / R3 I-1 fold.
    WindowsCmd,
}

/// Assemble the argv for `<cli> <subcommand> [flags...]`.
///
/// Invariants per SPEC §6:
///   1. `argv[0]` = `schema.cli_name`. No absolute path.
///   2. `argv[1..]` (before flags) = the NESTED token sequence for
///      `subcommand.name` per [`subcommand_argv_tokens`] — a `[parent, child]`
///      pair for the nested `#[command(subcommand)]` parents (F5), else the
///      flat name as a single token.
///   3. Flag emission order = `subcommand.flags` declaration order.
///   4. Repeating flags emit one argv pair per FormState entry in form-
///      state order (slot-index ascending is the SlotEditor's responsibility;
///      Phase 3 wires it).
///   5. Empty / false / absent values are NOT emitted.
///   6. (v0.16.0 SPEC §6.10) Flags whose effective visibility is Hidden OR
///      Disabled are suppressed from emission. Required does not affect
///      emission (decorative marker only). Slot emission is unaffected by
///      visibility (slot values are not gated by §6.6/§6.9 rules in v1).
pub fn assemble_argv(
    schema: &Schema,
    subcommand: &SubcommandSchema,
    state: &crate::schema::FormState,
) -> Vec<String> {
    assemble_argv_with_secret_mask(schema, subcommand, state).0
}

/// Fixed redaction placeholder substituted for every secret VALUE token in
/// `render_copy_command_masked`. NOT shell-quoted (it is a display sentinel,
/// never run). Four `\u{2022}` bullets.
pub const SECRET_MASK: &str = "••••";

/// Like [`assemble_argv`], but also returns a parallel `mask: Vec<bool>` where
/// `mask[i] == true` iff `argv[i]` is a SECRET VALUE token. The mask is
/// correct-by-construction: every `argv.push` is paired with exactly one
/// `mask.push`, so `mask.len() == argv.len()` structurally.
///
/// A token is masked `true` at exactly the five secret-VALUE sources — the
/// same five `secrets::should_confirm_run` classifies: (1) secret Text flag
/// value; (2) secret slot row value token (`@N.subkey=value`, subkey
/// secret-bearing); (3) secret positional value; (4) `NodeValueComposite`
/// value token whose flag is secret-bearing OR whose node is argv-secret-classed
/// (`node_type_is_argv_secret` — the wide set, incl. `minikey`); (5) a
/// non-secret Text value of shape `<secret-node>=<value>`
/// (`secrets::text_value_is_secret_node_token` — `restore --from ms1=…`). All other
/// tokens (cli/subcommand names, flag
/// names, non-secret values, sentinels) are masked `false`.
pub fn assemble_argv_with_secret_mask(
    schema: &Schema,
    subcommand: &SubcommandSchema,
    state: &crate::schema::FormState,
) -> (Vec<String>, Vec<bool>) {
    let (argv, mask, _sites, _eoo) = assemble_argv_with_sources(schema, subcommand, state);
    (argv, mask)
}

/// DESIGN §A4.1 — like [`assemble_argv_with_secret_mask`], plus every SECRET
/// SOURCE in the argv with the channel-table key it is measured under: a
/// secret Text flag's value, a secret `--slot` row, a composite whose node is
/// argv-secret, a plain Text `<node>=<v>` with an argv-secret node (whatever
/// `<v>` is — C1 decides what `-`/`@env:` mean), and a secret positional (one
/// source, or `ms combine`'s group). The private-channel planner
/// (`form::channels`) reads these; nothing else about a source is inferred
/// from argv text.
pub fn assemble_argv_with_sources(
    schema: &Schema,
    subcommand: &SubcommandSchema,
    state: &crate::schema::FormState,
) -> (Vec<String>, Vec<bool>, Vec<SourceSite>, Option<usize>) {
    let base = crate::form::channels::key_base(schema, subcommand);
    let mut eoo_at: Option<usize> = None;
    let mut sites: Vec<SourceSite> = Vec::new();
    let mut argv: Vec<String> = Vec::new();
    let mut mask: Vec<bool> = Vec::new();
    argv.push(schema.cli_name.to_string());
    mask.push(false);
    // F5: emit the NESTED token sequence (`[parent, child]` for the nested
    // `#[command(subcommand)]` parents, else the flat name). One
    // `mask.push(false)` per token — both tokens are non-secret, so mask/argv
    // parallelism is preserved.
    for token in subcommand_argv_tokens(subcommand.name) {
        argv.push(token.to_string());
        mask.push(false);
    }

    // v0.16.0 SPEC §6.10 visibility gate. Compute the per-frame visibility
    // override map once. `subcommand.conditional` is `Option<fn(&FormState)
    // -> FlagVisibility>`; absent fn → empty Vec (no overrides; every flag
    // defaults to Visible). First-rule-wins per `main.rs:391-394` semantics.
    //
    // v0.6.0 (Visibility no longer Copy due to v3 PinValue carrying
    // serde_json::Value): `visibility_of` clones rather than derefs.
    let vis: Vec<(&'static str, Visibility)> = subcommand
        .conditional
        .map(|f| f(state))
        .unwrap_or_default();
    let visibility_of = |name: &str| -> Visibility {
        vis.iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.clone())
            .unwrap_or(Visibility::Visible)
    };
    // v0.7.0 SPEC §6.10.4 v4-cycle: `Visibility::DisableOptions` is
    // SCHEMA-TIME ONLY — it greys out specific Dropdown options at
    // render time but does NOT join the suppress set. If `state.values`
    // already holds a now-disabled option value (carried over from a
    // prior frame), argv emits it; CLI rows 10/11 catch the residual.
    // `Visibility::PinValue` changes nothing here (promise hunt 2026-12-24
    // F1): the field shows the holder's value, so that value is sent and the
    // tool answers it. Sending the pinned one made the cards of account 0
    // under a form that said 5.
    let suppresses = |v: &Visibility| matches!(v, Visibility::Hidden | Visibility::Disabled);

    for flag in subcommand.flags {
        // SPEC §6.10: Hidden AND Disabled suppress emission. Slot emission
        // (next branch) is exempt — slot values are not gated by §6.6/§6.9
        // rules in v1. The gate fires BEFORE the secret-flag + values
        // branches so a typed-then-mutex-disabled secret value (e.g., user
        // types --passphrase=foo then sets --passphrase-stdin) is NOT
        // emitted — fixing a pre-v0.16.0 latent bug where the value would
        // emit and trigger clap's `conflicts_with` rejection downstream.
        //
        // F-679: GUI-managed flags never emit from form state, and no other
        // path adds `--allow-argv-secret`.
        if is_gui_managed_flag(flag.name) {
            continue;
        }
        let flag_vis = visibility_of(flag.name);
        if (flag.name != "--slot" || !subcommand.allows_slots) && suppresses(&flag_vis) {
            continue;
        }
        // SPEC §6.4: when allows_slots == true, the `--slot` flag is
        // emitted from SlotState (not from `values`), in slot-index
        // ascending order. The schema still carries a `--slot` FlagSchema
        // entry so the schema-mirror flag-name test sees it.
        if flag.name == "--slot" && subcommand.allows_slots {
            // v0.6.1 P3 #5A defense-in-depth: the visibility gate above is
            // wrapped in `if flag.name != "--slot" || !subcommand.allows_slots`
            // and so does NOT run for --slot on slot-bearing subcommands. A
            // future toolkit rule that targets --slot with PinValue would
            // silently fall through to this slot-emission branch and emit
            // malformed argv (pin_value's single-value emission semantic
            // doesn't map onto the multi-row @N.subkey=value slot grammar).
            // debug_assert fails loud in dev / CI debug-profile; release-
            // mode `if-suppress` is the defensive net. A future cycle that
            // legitimately wants pin_value-on-slot semantics MUST remove
            // this debug_assert and replace with the new design.
            // Tracks FOLLOWUP `gui-pin-value-effect-on-slot-flag-gap`.
            debug_assert!(
                !matches!(flag_vis, Visibility::PinValue { .. }),
                "pin_value on --slot is unspecified — see FOLLOWUP \
                 gui-pin-value-effect-on-slot-flag-gap. Encountered \
                 pin_value for --slot on subcommand `{}`",
                subcommand.name,
            );
            if matches!(flag_vis, Visibility::PinValue { .. }) {
                continue;
            }
            // Slot tokens come in pairs ["--slot", "@N.subkey=value"]; the
            // value token is a secret SOURCE iff its subkey is secret-bearing
            // (Phrase / Seedqr / Entropy / Ms1 / Wif / Xprv).
            // `to_slot_argv_masked` carries the mask bit (the "--slot" token
            // is always false), which also covers a public subkey whose value
            // is not what the subkey says.
            for (token, secret) in state.slots.to_slot_argv_masked() {
                let named = |t: &str| {
                    t.split_once('=')
                        .and_then(|(lhs, _)| lhs.split_once('.'))
                        .is_some_and(|(_, k)| crate::secrets::SECRET_SLOT_SUBKEYS.contains(&k))
                };
                if secret && named(&token) {
                    if let Some((lhs, _)) = token.split_once('=') {
                        let subkey = lhs.split_once('.').map(|(_, k)| k).unwrap_or(lhs);
                        sites.push(SourceSite {
                            key: format!("{base} --slot @N.{subkey}="),
                            form: SourceForm::Node {
                                prefix: format!("{lhs}="),
                            },
                            flag_at: Some(argv.len() - 1),
                            value_at: vec![argv.len()],
                        });
                    }
                }
                argv.push(token);
                mask.push(secret);
            }
            continue;
        }
        // SPEC §3 / v0.2 Phase B.1 + v0.31.1 repeating-secrets fold:
        // secret-flag branch, KIND-GATED to mirror the widget dispatch.
        //
        // SUPERSESSION NOTE (v0.31.1): the v0.3 fold documented here an
        // intent to route REPEATING secrets through `state.values` like
        // non-secret repeating — but the widget layer never wrote secret
        // Text rows into `state.values` (its secret dispatch routed every
        // secret Text flag, repeating or not, to a single `secret_widgets`
        // entry), so the values-read below was a DEAD source and live
        // forms emitted NOTHING for `--ms1` / `--share` (FOLLOWUP
        // `repeating-secret-flags-never-reach-argv`). v0.31.1 inverts the
        // fix direction: `secret_widgets` became `BTreeMap<String,
        // Vec<SecretLineEdit>>` (scalar = the 1-element vec) and the
        // assembler reads the rows from it — per-row secrets STAY in
        // `secret_widgets`, never entering `state.values`, so the
        // never-persist invariant remains TYPE-level (#[serde(skip)]).
        // Trade-off posture unchanged: the transient plain `String` copies
        // pushed into argv exist exactly as the pre-v0.31.1 scalar
        // `as_string()` path always produced.
        //
        // R0-r1 C1: the branch MIRRORS the widget dispatch (kind-gated),
        // because flag_is_secret is kind-BLIND while the widget routes only
        // Text secrets to secret_widgets:
        // - Text → the secret_widgets vec, unconditional `continue` (a
        //   values-synthesized Text-secret entry emits NOTHING).
        // - NodeValueComposite (seed-xor-combine --share) → falls through
        //   to the generic values paths (render_repeating writes
        //   state.values; emit_one's composite arm emits; values-routed
        //   composites are redaction-covered at persist — SPEC §3).
        // - Boolean *-stdin secrets → `continue`, preserving today's
        //   no-emit (the old kind-blind branch ate them; FOLLOWUP
        //   `boolean-stdin-secret-toggles-never-emit` tracks whether they
        //   should emit).
        if crate::secrets::flag_is_secret(flag) {
            if matches!(flag.kind, FlagKind::Text) {
                if let Some(rows) = state.secret_widgets.get(flag.name) {
                    // Promise hunt 2026-12-24 F4: the tool counts these cards
                    // by their place, and an empty one marks a watch-only key.
                    let by_place = empty_row_is_a_value(schema.cli_name, subcommand.name, flag.name)
                        && rows.iter().any(|w| !w.is_empty());
                    for w in rows {
                        // scalar = 1-element vec; row order = vec order =
                        // visual order (argv order preserved). Empty rows
                        // (added-but-blank) emit nothing; Run names them
                        // (`conditional::left_out_blocker`).
                        if w.is_empty() && by_place {
                            argv.push(flag.name.to_string());
                            mask.push(false);
                            argv.push(String::new());
                            mask.push(false);
                        } else if !w.is_empty() {
                            // B.1 R1 I-2 fold: as_string() returns
                            // Zeroizing<String> directly; the wrap is
                            // type-level rather than caller-applied.
                            let value = w.as_string();
                            argv.push(flag.name.to_string());
                            mask.push(false);
                            argv.push(value.as_str().to_string());
                            mask.push(true); // secret Text value
                            sites.push(SourceSite {
                                key: format!("{base} {}", flag.name),
                                form: SourceForm::Value,
                                flag_at: Some(argv.len() - 2),
                                value_at: vec![argv.len() - 1],
                            });
                        }
                    }
                }
                continue;
            }
            if matches!(flag.kind, FlagKind::NodeValueComposite(_)) {
                // fall through to the generic values paths (seed-xor
                // --share keeps emitting).
            } else {
                continue; // Boolean *-stdin secrets: preserve today's no-emit.
            }
        }
        if flag.repeating {
            let from = argv.len();
            for (_, value) in state.values.iter().filter(|(k, _)| k == flag.name) {
                emit_one(flag, value, &mut argv, &mut mask, &base, &mut sites);
            }
            if crate::secrets::flag_rows_refusal(&base, flag.name, &state.values).is_some() {
                for (t, m) in argv[from..].iter().zip(&mut mask[from..]) {
                    *m |= t != flag.name;
                }
            }
        } else if let Some((_, value)) = state.values.iter().find(|(k, _)| k == flag.name) {
            emit_one(flag, value, &mut argv, &mut mask, &base, &mut sites);
        }
    }

    // Positional args (Phase 6; v0.34.0 audit-I5 split) — emit at the end
    // of argv. SECRET positionals (every table has ≤1 entry) emit from
    // their `secret_widgets["positional:<name>"]` rows in row order; any
    // stale `state.positionals` content is IGNORED for them (the widget
    // path is authoritative — mirrors the v0.31.1 kind-gated flag
    // discipline). Non-secret positionals keep the `state.positionals`
    // path, skipping empty strings (SPEC §6.7 parity).
    //
    // F-679 fold 1 (review I2): positionals go after an end-of-options `--`
    // whenever at least one is emitted. Without it a multi-value option
    // emitted just before them (`md address --from-mk1 <STRING>...`) swallows
    // the positional as one more of its values. `--` is emitted
    // UNCONDITIONALLY (not only after a multi-value option) because every
    // mirrored subcommand that takes positionals was measured to accept it
    // with byte-identical output (md/ms/mk/mnemonic release binaries), and a
    // rule keyed on "which options are multi-value" is one more hand list to
    // drift. It also protects a positional value that begins with `-`. Copy,
    // Preview, the confirm modal and Run all derive from this one argv.
    let mut positionals: Vec<(String, bool)> = Vec::new();
    let secret_pos = subcommand.positional_args.iter().find(|p| p.secret);
    if let Some(pos) = secret_pos {
        if let Some(rows) = state.secret_widgets.get(&format!("positional:{}", pos.name)) {
            for w in rows {
                if !w.is_empty() {
                    let value = w.as_string();
                    positionals.push((value.as_str().to_string(), true)); // secret positional value
                }
            }
        }
    } else {
        let name = subcommand.positional_args.first().map_or("", |p| p.name);
        let rows = state.positionals.iter().map(String::as_str);
        let together = crate::secrets::rows_refusal(&base, &format!("<{name}>"), rows).is_some();
        for pos in &state.positionals {
            if !pos.is_empty() {
                positionals.push((
                    pos.clone(),
                    together || !crate::secrets::judge_positional(&base, name, pos).is_public(),
                ));
            }
        }
    }
    if !positionals.is_empty() {
        eoo_at = Some(argv.len());
        argv.push(END_OF_OPTIONS.to_string());
        mask.push(false);
        let mut secret_at = Vec::new();
        for (token, secret) in positionals {
            if secret {
                secret_at.push(argv.len());
            }
            argv.push(token);
            mask.push(secret);
        }
        if let (Some(pos), false) = (secret_pos, secret_at.is_empty()) {
            let key = format!("{base} <{}>", pos.name);
            if pos.repeating {
                sites.push(SourceSite {
                    key,
                    form: SourceForm::Group,
                    flag_at: None,
                    value_at: secret_at,
                });
            } else {
                for at in secret_at {
                    sites.push(SourceSite {
                        key: key.clone(),
                        form: SourceForm::Pos,
                        flag_at: None,
                        value_at: vec![at],
                    });
                }
            }
        }
    }

    debug_assert_eq!(
        argv.len(),
        mask.len(),
        "secret-mask length must track argv length — a push site is missing its mask.push"
    );
    (argv, mask, sites, eoo_at)
}

// v0.39.0: `mask` tracks `argv` 1:1 — every `argv.push` here pairs a
// `mask.push`. Two value tokens can be secret in this function (secret Text +
// secret positionals are handled in the caller's secret branch BEFORE reaching
// emit_one; secret non-Text/non-Composite flags are Boolean-suppressed):
// - the `NodeValueComposite` value token, bit `flag_is_secret(flag) ||
//   node_type_is_argv_secret(node)` — covering both the secret flag `--share`
//   and the value-dependent `--from phrase=<seed>` / `--from minikey=<key>`
//   (flag non-secret, NODE secret; cycle-3 widened to the argv set so minikey
//   masks);
// - a non-secret Text value of shape `<secret-node>=<value>`
//   (`restore --from ms1=<card>`), bit
//   `secrets::text_value_is_secret_node_token(v)`.
fn emit_one(
    flag: &FlagSchema,
    value: &FlagValue,
    argv: &mut Vec<String>,
    mask: &mut Vec<bool>,
    base: &str,
    sites: &mut Vec<SourceSite>,
) {
    // v0.10.0 B.3 (D33): default-value suppression. When the user's typed
    // value equals the toolkit-declared default for this flag, omit the
    // flag from argv entirely — the toolkit will pick up the same value
    // from its own defaults at parse time, so emitting it explicitly is
    // noise. See `is_at_default` doc for the per-FlagKind compare table.
    if is_at_default(flag, value) && !typed_default_is_read(base, flag.name) {
        return;
    }
    // The one judge (journey 2026-12-23 c1): this value's token is masked
    // unless it is proven public here, whatever any other field holds.
    let masked = crate::secrets::flag_is_secret(flag)
        || !crate::secrets::judge_flag(base, flag.name, value).is_public();
    match (&flag.kind, value) {
        (FlagKind::Text, FlagValue::Text(v))
            if !v.is_empty() => {
                argv.push(flag.name.to_string());
                mask.push(false);
                argv.push(crate::secrets::unlabelled_xpub(flag.name, v).to_string());
                // A non-secret Text flag whose VALUE names a secret node
                // (`restore --from ms1=<card>`) is a secret SOURCE by
                // content (DESIGN §A4.1), whatever follows the `=`.
                let named = crate::form::channels::text_value_names_secret_node(v);
                mask.push(masked);
                if let Some((node, _)) = named {
                    sites.push(SourceSite {
                        key: format!("{base} {} {node}=", flag.name),
                        form: SourceForm::Node {
                            prefix: format!("{node}="),
                        },
                        flag_at: Some(argv.len() - 2),
                        value_at: vec![argv.len() - 1],
                    });
                }
            }
        (FlagKind::Number { .. }, FlagValue::Number(n)) => {
            argv.push(flag.name.to_string());
            mask.push(false);
            argv.push(n.to_string());
            mask.push(false);
        }
        // DESIGN §B5: a GUI-only value (hashlock's "all kinds — lookup only")
        // omits the flag on purpose.
        (FlagKind::Dropdown(_), FlagValue::Dropdown(v))
            if !v.is_empty() && !crate::schema::dropdown_value_is_gui_only(v) => {
                argv.push(flag.name.to_string());
                mask.push(false);
                argv.push(v.clone());
                mask.push(masked);
            }
        (FlagKind::Boolean, FlagValue::Boolean(true)) => {
            argv.push(flag.name.to_string());
            mask.push(false);
        }
        (FlagKind::Boolean, FlagValue::Boolean(false)) => {
            // Omitted.
        }
        (FlagKind::Range, FlagValue::Range(a, b)) => {
            argv.push(flag.name.to_string());
            mask.push(false);
            argv.push(format!("{},{}", a, b));
            mask.push(false);
        }
        (FlagKind::Timestamp, FlagValue::Timestamp(t)) => {
            argv.push(flag.name.to_string());
            mask.push(false);
            argv.push(match t {
                TimestampValue::Now => "now".to_string(),
                TimestampValue::Unix(n) => n.to_string(),
            });
            mask.push(false);
        }
        (
            FlagKind::NodeValueComposite(_),
            FlagValue::NodeValueComposite { node, value },
        )
            // SPEC §6.7 R3 I-3 fold: empty value → omit (matches Text/Path
            // empty-value rule and avoids upstream's "value is empty"
            // rejection from `parse_from_input` at convert.rs:128-132).
            if !value.is_empty() => {
                argv.push(flag.name.to_string());
                mask.push(false);
                argv.push(format!("{}={}", node, value));
                // v0.39.0: secret iff the flag is secret-bearing (--share), the
                // node is a secret class (--from phrase=<seed>, `minikey=…`),
                // or the value is not what its public node says.
                mask.push(masked);
                if crate::secrets::node_type_is_argv_secret(node) {
                    sites.push(SourceSite {
                        key: format!("{base} {} {node}=", flag.name),
                        form: SourceForm::Node {
                            prefix: format!("{node}="),
                        },
                        flag_at: Some(argv.len() - 2),
                        value_at: vec![argv.len() - 1],
                    });
                }
            }
        // Seat row (`mr --passphrase-file 2=/p`, `--seed-language 1=french`,
        // `--accept-seed-language 3`): ONE token after the flag, `N=VALUE`,
        // or `N` for a position-only row. A row with no position, or a
        // valued kind with no value, is incomplete and emits nothing.
        (FlagKind::SeatRow(kind), FlagValue::NodeValueComposite { node, value }) => {
            let node = node.trim();
            if node.is_empty() {
                return;
            }
            let token = match kind {
                crate::schema::SeatValue::None => node.to_string(),
                _ if value.is_empty() => return,
                _ => format!("{node}={value}"),
            };
            argv.push(flag.name.to_string());
            mask.push(false);
            argv.push(token);
            mask.push(masked);
        }
        (FlagKind::TaggedOrIndexed(_), FlagValue::TaggedOrIndexed(tv)) => {
            argv.push(flag.name.to_string());
            mask.push(false);
            argv.push(match tv {
                TaggedOrIndexedValue::Tag(t) => t.clone(),
                TaggedOrIndexedValue::Indexed(n) => format!("@{}", n),
            });
            mask.push(masked);
        }
        (FlagKind::Path { stdio_sentinel, .. }, FlagValue::Path(p)) => {
            if p.is_empty() {
                return;
            }
            if p == "-" && !stdio_sentinel {
                // Schema explicitly disallows stdin sentinel for this flag;
                // the GUI form should have rejected it at validation time.
                // Defensive guard: skip emission.
                return;
            }
            argv.push(flag.name.to_string());
            mask.push(false);
            argv.push(p.clone());
            mask.push(masked);
        }
        // Type-shape mismatch: state carries the wrong FlagValue for this
        // flag's FlagKind. Phase 2 trusts the form widget to maintain the
        // invariant; we silently skip rather than panic. Phase 5+ may add
        // a debug assertion if useful.
        _ => {}
    }
}

/// Render a shell-quoted single-line command for display copy-paste.
/// Per SPEC §6.6 this output is for the user's eyes only — it is NEVER
/// re-parsed or used to spawn the subprocess.
///
/// The `WindowsCmd` form is safe to paste into `cmd.exe` only when
/// [`windows_cmd_copy_blocker`] returns `None` for `argv`; every Copy button
/// checks that first (G2).
pub fn render_copy_command(argv: &[String], flavor: ShellFlavor) -> String {
    match flavor {
        ShellFlavor::Posix => argv
            .iter()
            .map(|s| posix_quote(s))
            .collect::<Vec<_>>()
            .join(" "),
        ShellFlavor::WindowsCmd => argv
            .iter()
            .map(|s| cmd_quote(s))
            .collect::<Vec<_>>()
            .join(" ^\r\n  "),
    }
}

/// v0.39.0 — DISPLAY-ONLY variant of [`render_copy_command`] that substitutes
/// the fixed [`SECRET_MASK`] placeholder (un-quoted — it is a sentinel, never
/// run) for every token whose `mask` bit is `true`, shell-quoting the rest as
/// usual. The masked output is NEVER copied to the clipboard or run — only the
/// real [`render_copy_command`] feeds Run and the deliberate-reveal copy.
///
/// `mask` is the parallel vector from [`assemble_argv_with_secret_mask`];
/// `mask.len()` is expected to equal `argv.len()`; a shorter mask FAILS CLOSED
/// (every token past the mask's end renders as [`SECRET_MASK`]), in debug and
/// release alike (gui-mask-failopen-release).
pub fn render_copy_command_masked(argv: &[String], mask: &[bool], flavor: ShellFlavor) -> String {
    let render = |i: usize, s: &String| -> String {
        if mask.get(i).copied().unwrap_or(true) {
            SECRET_MASK.to_string()
        } else {
            match flavor {
                ShellFlavor::Posix => posix_quote(s),
                ShellFlavor::WindowsCmd => cmd_quote(s),
            }
        }
    };
    let parts: Vec<String> = argv.iter().enumerate().map(|(i, s)| render(i, s)).collect();
    match flavor {
        ShellFlavor::Posix => parts.join(" "),
        ShellFlavor::WindowsCmd => parts.join(" ^\r\n  "),
    }
}

/// POSIX shell quoting. Wraps `shlex::try_quote` and falls back to a manual
/// single-quote encoding for the (rare) inputs `shlex` rejects (interior
/// NULs — not expected in clap argv but defended against).
///
/// `pub` since v0.32.0 P3: the tree-mode POSIX pipeline copy
/// (`tree_form::posix_pipeline_command`) quotes the spec JSON with the
/// same machinery the argv copy uses — one quoting implementation, no
/// hand-rolled second path.
pub fn posix_quote(s: &str) -> String {
    match shlex::try_quote(s) {
        Ok(cow) => cow.into_owned(),
        Err(_) => {
            // Fallback: encode each `'` as `'\''` and wrap in single quotes.
            let escaped = s.replace('\'', "'\\''");
            format!("'{}'", escaped)
        }
    }
}

/// Characters that `cmd.exe` acts on even inside the `"…"` that [`cmd_quote`]
/// produces (bug hunt 2026-11-25, G2). [`cmd_quote`] targets
/// `CommandLineToArgvW` only: a literal `"` becomes `\"`, which `cmd.exe`
/// does not know — its `"` ends cmd's quoted region, so a following `&`, `|`,
/// `<` or `>` runs as shell syntax. `%NAME%` is expanded inside quotes, `!` is
/// expanded under delayed expansion, and CR/LF end the command line. Rather
/// than add a second, untestable-here layer of `cmd` escaping, the Windows
/// Copy is disabled for a token holding any of these.
pub const CMD_UNSAFE_CHARS: &[char] = &['"', '%', '!', '\r', '\n'];

/// The Windows Copy tooltip when a value holds a [`CMD_UNSAFE_CHARS`] char.
pub const WINDOWS_CMD_UNSAFE_TOOLTIP: &str =
    "a value holds \" % ! or a line break, which cmd.exe would not pass through \
     unchanged; use Run, or the POSIX copy";

/// `Some(tooltip)` when any of `tokens` holds a char `cmd.exe` would act on
/// inside [`cmd_quote`]'s quotes (see [`CMD_UNSAFE_CHARS`]); the Windows Copy
/// must then be disabled. `None` means every token survives `cmd.exe`
/// verbatim inside its double quotes.
pub fn windows_cmd_copy_blocker<'a, I>(tokens: I) -> Option<&'static str>
where
    I: IntoIterator<Item = &'a str>,
{
    tokens
        .into_iter()
        .any(|t| t.contains(CMD_UNSAFE_CHARS))
        .then_some(WINDOWS_CMD_UNSAFE_TOOLTIP)
}

/// Windows quoting compatible with `CommandLineToArgvW` (the universal
/// Win32 parser used by cmd.exe → CreateProcess → target-binary startup).
/// Implements Daniel Colascione's canonical `ArgvQuote` rules from the
/// Microsoft "Everyone quotes command line arguments the wrong way" post:
///
/// 1. Wrap the token in `"…"`.
/// 2. For each run of `n` consecutive `\` followed by a literal `"`
///    (interior): emit `2n+1` `\` + `"`. The odd-count rule produces a
///    literal `"` and preserves in-quotes mode.
/// 3. For each run of `n` consecutive `\` at end-of-string (before the
///    close-`"`): emit `2n` `\`. The even-count rule produces `n`
///    literal `\` and toggles in-quotes mode (closing the wrapper).
/// 4. For each interior run of `n` consecutive `\` (not followed by a
///    `"`): emit `n` `\` (pass-through).
/// 5. A bare `"` (no preceding `\`) is encoded as `\"` (n=0 → 1 `\`).
///
/// R1 I-1 / R2 C-1 fold: prior implementations used `""` for embedded
/// `"`, which `CommandLineToArgvW` does NOT recognize as a literal-`"`
/// escape — it parses as (close-quote, reopen-quote) and the literal `"`
/// is lost from the resulting argv. The odd-backslash rule is the only
/// universal encoding.
pub(crate) fn cmd_quote(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' {
            let mut n = 0usize;
            while i < chars.len() && chars[i] == '\\' {
                n += 1;
                i += 1;
            }
            if i == chars.len() {
                // 2b: end of input; double the run so close-`"` is
                // unambiguously the quote-close, not the escape target.
                for _ in 0..(n * 2) {
                    out.push('\\');
                }
            } else if chars[i] == '"' {
                // 2a: emit 2n+1 backslashes + the literal `"`.
                for _ in 0..(n * 2 + 1) {
                    out.push('\\');
                }
                out.push('"');
                i += 1;
            } else {
                // 2c: interior; pass through.
                for _ in 0..n {
                    out.push('\\');
                }
            }
        } else if chars[i] == '"' {
            // Rule 3: lone literal `"` → `\"`.
            out.push('\\');
            out.push('"');
            i += 1;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod nested_argv_tests {
    use super::{subcommand_argv_tokens, NESTED_PARENTS};

    /// F5 tripwire: the nested parents split into a `[parent, child]` pair,
    /// and flat subcommands pass through UNSPLIT. Guards the closed-prefix
    /// split rule against a naive hyphen-split regression and against a
    /// future nested parent being added to the schema without being
    /// registered in `NESTED_PARENTS`.
    #[test]
    fn nested_parents_split_flat_subcommands_pass_through() {
        // All 13 nested subcommands → the exact nested pair.
        let nested: &[(&str, [&str; 2])] = &[
            ("seed-xor-split", ["seed-xor", "split"]),
            ("seed-xor-combine", ["seed-xor", "combine"]),
            ("seedqr-encode", ["seedqr", "encode"]),
            ("seedqr-decode", ["seedqr", "decode"]),
            ("slip39-split", ["slip39", "split"]),
            ("slip39-combine", ["slip39", "combine"]),
            ("ms-shares-split", ["ms-shares", "split"]),
            ("ms-shares-combine", ["ms-shares", "combine"]),
            ("xpub-search-path-of-xpub", ["xpub-search", "path-of-xpub"]),
            (
                "xpub-search-account-of-descriptor",
                ["xpub-search", "account-of-descriptor"],
            ),
            ("xpub-search-address-of-xpub", ["xpub-search", "address-of-xpub"]),
            (
                "xpub-search-passphrase-of-xpub",
                ["xpub-search", "passphrase-of-xpub"],
            ),
            (
                "xpub-search-address-of-seed",
                ["xpub-search", "address-of-seed"],
            ),
        ];
        for (flat, pair) in nested {
            assert_eq!(
                subcommand_argv_tokens(flat),
                pair.to_vec(),
                "nested `{flat}` must split into {pair:?}"
            );
        }
        // Flat subcommands (begin with none of the complete-token prefixes)
        // pass through unsplit — the anti-corruption pin.
        for flat in [
            "import-wallet",
            "export-wallet",
            "verify-bundle",
            "decode-address",
            "bundle",
            "restore",
        ] {
            assert_eq!(
                subcommand_argv_tokens(flat),
                vec![flat],
                "flat `{flat}` must pass through unsplit"
            );
        }
        // A bare parent token (no child) is NOT split (defensive — no such
        // flattened leaf exists, but the rule must not corrupt one).
        for &p in NESTED_PARENTS {
            assert_eq!(
                subcommand_argv_tokens(p),
                vec![p],
                "bare parent `{p}` (no trailing `-<child>`) must pass unsplit"
            );
        }
    }
}
