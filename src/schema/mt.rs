//! Pinned schema for the `mt` CLI (mt-cli-v0.4.0).
//!
//! First written from the pinned binary's `gui-schema` JSON and `--help` text; hand edits
//! are fine. `tests/schema_mirror.rs` is the drift gate (flag names), and
//! `tests/tabs_schema.rs` pins the choices made here.

/// NAMED EXCEPTION to "the mirror's default equals the CLI's": `mt`'s `--bitcoin-cli`
/// is `default: bitcoin-cli` in its `gui-schema`, and the three verbs that take it
/// (`encode`, `decode`, `inspect`) mirror it with `default_value: None`. Why: the CLI
/// treats NAMING the flag, even as `bitcoin-cli`, as "the node is required" (a missing
/// or silent node adds 32 to the exit status), while omitting it only warns. The GUI's
/// default-suppression would drop an explicit `bitcoin-cli` from argv, silently turning
/// "required" into "optional". With `None` the field is empty by default (flag not named)
/// and any non-empty text, this value included, is emitted. `tests/tabs_bitcoin_cli.rs`
/// pins both halves, including that the live CLI default is still this value.
pub const BITCOIN_CLI_GUI_EMPTY_DEFAULT: &str = "bitcoin-cli";

use super::{FlagKind, FlagSchema, NumberMax, PathDialog, PositionalArgSchema, Schema, SubcommandSchema};

// `mt encode`
const ENCODE_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--allow-argv-secret",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accepted for compatibility; it changes nothing. A transaction, \
               PSBT or mt1 string given as an argument is used as given, with \
               a warning (§8.2f).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--allow-world-readable",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Proceed even though stdout is a world-readable file (§8.2h).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--bitcoin-cli",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Path to `bitcoin-cli`, for a binary not on `PATH`. Leave it empty for the CLI's \
               default (`bitcoin-cli`: used if it answers, a warning if not). Naming it, even \
               as `bitcoin-cli`, makes the node required: a path that is missing, fails or \
               does not answer adds 32 to the exit status. To run offline use --offline.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--elide-prefix",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Emit the set's invariant 8 characters on the first string \
               only.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--from",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Wallet id or fingerprint for the legend's `FROM` line",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--group-size",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "Group the output every N characters, for hand engraving.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--in",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Read the transaction from a file. Defaults to stdin.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--input-value",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "An input's value, as `<index>:<amount>`. Repeatable, one per \
               input.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--json",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Machine-readable report",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--offline",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Never ask a node: no `bitcoin-cli` is run, not even one on \
               `PATH`.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--out",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Save,
        },
        required: false,
        repeating: false,
        help: "Write the artifact to a FILE, **created owner-only (0600)**, \
               instead of stdout.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--qr",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Emit the `tx:` RECORD for `me sysw pack` — the SeedHammer II \
               path — instead of `mt1` strings to engrave by hand.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--quiet",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Suppress the inspection report. **Warnings and refusals are \
               never suppressed**, on any verb",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--separator",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Separator to use with `--group-size`. **Whitespace only, never \
               a newline.**",
        secret: false,
        default_value: Some(" "),
        global: false,
    },
    FlagSchema {
        name: "--to",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Wallet id or fingerprint for the legend's `TO` line",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--to-label",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Free-text destination label.",
        secret: false,
        default_value: None,
        global: false,
    },
];

const ENCODE_POSITIONALS: &[PositionalArgSchema] = &[

];

// `mt decode`
const DECODE_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--allow-argv-secret",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accepted for compatibility; it changes nothing. A transaction, \
               PSBT or mt1 string given as an argument is used as given, with \
               a warning (§8.2f).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--bitcoin-cli",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Path to `bitcoin-cli`, for a binary not on `PATH`. Leave it empty for the CLI's \
               default (`bitcoin-cli`: used if it answers, a warning if not). Naming it, even \
               as `bitcoin-cli`, makes the node required: a path that is missing, fails or \
               does not answer adds 32 to the exit status. To run offline use --offline.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--in",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Read the strings from a file. Defaults to stdin",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--json",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Machine-readable report",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--offline",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Never ask a node: no `bitcoin-cli` is run, not even one on \
               `PATH` (`decode` and `inspect`; `verify` never asks a node and \
               refuses it, 64).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--quiet",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Suppress the report. Warnings and refusals are never \
               suppressed",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--transaction",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Compare against a transaction, by FULL txid. Takes a **PATH**.",
        secret: false,
        default_value: None,
        global: false,
    },
];

const DECODE_POSITIONALS: &[PositionalArgSchema] = &[

];

// `mt verify`
const VERIFY_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--allow-argv-secret",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accepted for compatibility; it changes nothing. A transaction, \
               PSBT or mt1 string given as an argument is used as given, with \
               a warning (§8.2f).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--bitcoin-cli",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Path to `bitcoin-cli`, for a binary not on `PATH`. Leave it empty for the CLI's \
               default (`bitcoin-cli`: used if it answers, a warning if not). Naming it, even \
               as `bitcoin-cli`, makes the node required: a path that is missing, fails or \
               does not answer adds 32 to the exit status. To run offline use --offline.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--in",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Read the strings from a file. Defaults to stdin",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--json",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Machine-readable report",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--offline",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Never ask a node: no `bitcoin-cli` is run, not even one on \
               `PATH` (`decode` and `inspect`; `verify` never asks a node and \
               refuses it, 64).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--quiet",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Suppress the report. Warnings and refusals are never \
               suppressed",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--transaction",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Compare against a transaction, by FULL txid. Takes a **PATH**.",
        secret: false,
        default_value: None,
        global: false,
    },
];

const VERIFY_POSITIONALS: &[PositionalArgSchema] = &[

];

// `mt inspect`
const INSPECT_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--allow-argv-secret",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accepted for compatibility; it changes nothing. A transaction, \
               PSBT or mt1 string given as an argument is used as given, with \
               a warning (§8.2f).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--bitcoin-cli",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Path to `bitcoin-cli`, for a binary not on `PATH` (`decode` \
               and `inspect`; `verify` never asks a node and refuses it, 64).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--in",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Read the strings from a file. Defaults to stdin",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--json",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Machine-readable report",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--offline",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Never ask a node: no `bitcoin-cli` is run, not even one on \
               `PATH` (`decode` and `inspect`; `verify` never asks a node and \
               refuses it, 64).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--quiet",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Suppress the report. Warnings and refusals are never \
               suppressed",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--transaction",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Compare against a transaction, by FULL txid. Takes a **PATH**.",
        secret: false,
        default_value: None,
        global: false,
    },
];

const INSPECT_POSITIONALS: &[PositionalArgSchema] = &[

];

const SUBCOMMANDS: &[SubcommandSchema] = &[
    SubcommandSchema {
        name: "encode",
        human_name: "Encode (signed transaction -> mt1)",
        flags: ENCODE_FLAGS,
        positional_args: ENCODE_POSITIONALS,
        allows_slots: false,
        stdin_secret: true,
        secret_output: crate::schema::SecretOutput::Stdout,
        conditional: Some(crate::form::conditional::mt_encode),
    },
    SubcommandSchema {
        name: "decode",
        human_name: "Decode (mt1 -> transaction)",
        flags: DECODE_FLAGS,
        positional_args: DECODE_POSITIONALS,
        allows_slots: false,
        stdin_secret: true,
        secret_output: crate::schema::SecretOutput::Stdout,
        conditional: Some(crate::form::conditional::mt_decode),
    },
    SubcommandSchema {
        name: "verify",
        human_name: "Verify (mt1 against a transaction)",
        flags: VERIFY_FLAGS,
        positional_args: VERIFY_POSITIONALS,
        allows_slots: false,
        stdin_secret: true,
        secret_output: crate::schema::SecretOutput::None,
        conditional: Some(crate::form::conditional::mt_verify),
    },
    SubcommandSchema {
        name: "inspect",
        human_name: "Inspect (mt1 report)",
        flags: INSPECT_FLAGS,
        positional_args: INSPECT_POSITIONALS,
        allows_slots: false,
        stdin_secret: true,
        secret_output: crate::schema::SecretOutput::None,
        conditional: Some(crate::form::conditional::mt_inspect),
    },
];

pub const SCHEMA: Schema = Schema {
    cli_name: "mt",
    pinned_version: "mt 0.4.0",
    subcommands: SUBCOMMANDS,
};
