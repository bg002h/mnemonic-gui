//! Pinned schema for the `me` CLI (v0.20.0).
//!
//! First written from the pinned binary's `gui-schema` JSON and `--help` text; hand edits
//! are fine. `tests/schema_mirror.rs` is the drift gate (flag names), and
//! `tests/tabs_schema.rs` pins the choices made here.

use super::{FlagKind, FlagSchema, NumberMax, PathDialog, PositionalArgSchema, Schema, SubcommandSchema};

// `me ndef`
const NDEF_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--allow-world-readable",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Proceed even though stdout is a world-readable file (F-244).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--base64",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Print the NDEF bytes as base64 on stdout",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--echo",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "On success, echo the validated md1/mk1 string to stderr (for \
               pasting into a phone NFC-writer app). Off by default",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--hex",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Print the NDEF bytes as hex on stdout",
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
        help: "Read the input string from this file instead of stdin",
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
        help: "Write the NDEF bytes to this file (default: --stdout off => \
               requires --out or an encoding flag)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--stdout",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Write raw NDEF bytes to stdout",
        secret: false,
        default_value: None,
        global: false,
    },
];

const NDEF_POSITIONALS: &[PositionalArgSchema] = &[

];

// `me bundle`
const BUNDLE_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--in",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Read newline-separated public strings from this file instead \
               of stdin. One wallet at a time: two or more different md1 \
               cards are refused (exit 8)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--manifest",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Save,
        },
        required: false,
        repeating: false,
        help: "Write the manifest JSON to this file instead of stdout",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--png",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "With --preview, render PNG instead of SVG",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--preview",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Directory,
        },
        required: false,
        repeating: false,
        help: "Render each public plate to an image in this directory via the \
               `me-preview` sidecar. The sidecar is discovered only alongside \
               the `me` executable (release archives ship them together) — \
               `$PATH` is not searched. For a non-standard install, point at \
               it explicitly with `ME_PREVIEW_BIN=/path/to/me-preview`. If no \
               sidecar is found, previews are skipped (a note is printed) and \
               the manifest is still emitted",
        secret: false,
        default_value: None,
        global: false,
    },
    crate::schema::ACCEPT_COIN_TYPE_MISMATCH_FLAG,
];

const BUNDLE_POSITIONALS: &[PositionalArgSchema] = &[

];

// `me seal`
const SEAL_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--allow-argv-secret",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Proceed even though a record on ARGV is secret or bearer \
               material.",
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
        help: "Read newline-separated records to ENCRYPT from this file, or \
               from stdin when neither this nor argv records are given.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--iterations",
        kind: FlagKind::Number {
            min: 1,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "PBKDF2 iterations. 300,000 = 30.9 s on device, from the \
               measured 9,715 iters/sec (§7.1, measured 2026-08-07 on real \
               RP2350)",
        secret: false,
        default_value: Some("300000"),
        global: false,
    },
    FlagSchema {
        name: "--out",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Save,
        },
        required: true,
        repeating: false,
        help: "Write the UF2 here. Created 0600. REQUIRED — never stdout, \
               because the passphrase shares that stream. It may also be \
               given before `seal` (the converter's `--out`); \
               `apply_root_options` enforces the requirement after that \
               merge, with clap's own text",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--plaintext",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Records to carry in the CLEAR. Authenticated via the AAD when \
               something is also encrypted; unauthenticated otherwise. Never \
               an ms1 or a BIP-39 mnemonic",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--seal-secret",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Required to encrypt seed material — an ms1 record or a BIP-39 \
               mnemonic. A best-effort guard so it never happens by accident, \
               not a security boundary (§9, §12 item 6)",
        secret: false,
        default_value: None,
        global: false,
    },
];

// `me sysw-pack`
const SYSW_PACK_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--allow-argv-secret",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Proceed even though a record was passed on argv (ruling \
               2026-08-26).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--allow-weak",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Accepted and ignored. `me` warns rather than refusing (spec \
               §13 D3); kept so existing invocations keep working",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--allow-world-readable",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Proceed even though stdout is a world-readable file (F-244).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--as",
        // `""` first: card records take no `--as`; a descriptor is refused
        // by name until one is chosen.
        kind: FlagKind::Dropdown(&["", "descriptor", "md1"]),
        required: false,
        repeating: false,
        help: "How a wallet DESCRIPTOR is packed. Required whenever the input \
               is a descriptor; there is no default and no fallback.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--expect",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Refuse unless the container holds every kind listed here — \
               comma-separated: descriptor, cosigner, transaction, mnemonic, \
               secret.",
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
        help: "Read newline-separated records from this file instead of argv.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--iterations",
        kind: FlagKind::Number {
            min: 1,
            max: NumberMax::Static(4_294_967_295),
        },
        required: false,
        repeating: false,
        help: "PBKDF2 rounds",
        secret: false,
        default_value: Some("100000"),
        global: false,
    },
    FlagSchema {
        name: "--no-now",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Never append the pack time, even when a `key:`/`hash:` record \
               is present. A fixture whose output must be a pure function of \
               its inputs passes this",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--no-passphrase",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "No passphrase — the plaintext variant",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--now",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Append the pack time as a trailing `now:` record to THIS \
               payload even though it holds no `key:`/`hash:` record. By \
               default `pack` appends `now:<hex of unix seconds>` as the LAST \
               record only when the records include a composer-only record \
               (`key:` or `hash:`) and no `now:` of their own, so a Wallet \
               Policy build gets a lower bound on the present beside a time \
               lock (SPEC_wallet_policy_composer.md §6a) while every other p",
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
        required: true,
        repeating: false,
        help: "Write the blob here instead of stdout",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--pack-preimage",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Admit a hashlock PREIMAGE into this payload: an ms1 kind-0x03 \
               plate string, or a `phrase:` record carrying a hashlock phrase \
               and its method.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--parent",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: true,
        help: "The transaction that made a pay-to-anchor output which a payment here spends: a file with its raw hex, signed or not. Repeatable. No plate is cut from it.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--passphrase-words",
        kind: FlagKind::Number {
            min: 2,
            max: NumberMax::Static(24),
        },
        required: false,
        repeating: false,
        help: "Generate a passphrase of N words (2..=24)",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--passphrase-exact",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Take the passphrase of a `pass:` record exactly as given, also when it begins or ends with a space. Without this such a record is refused (exit 8). It says nothing about the passphrase that seals this payload.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--phrase-looks-like-digest-ok",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Confirm a `phrase:` record whose phrase LOOKS LIKE a digest in \
               hex (F-677, the same flag as `ms hashlock`'s F-539).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--region",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Pad the container out to a full `REGION_LEN` image, ready to \
               write at `0x10D00000`.",
        secret: false,
        default_value: None,
        global: false,
    },
    crate::schema::ACCEPT_COIN_TYPE_MISMATCH_FLAG,
];

// `me sysw-show`
const SYSW_SHOW_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--path-stdin",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Read the blob file name from stdin instead of the argument.",
        secret: false,
        default_value: None,
        global: false,
    },
];

const SYSW_SHOW_POSITIONALS: &[PositionalArgSchema] = &[
    PositionalArgSchema {
        name: "file",
        required: true,
        repeating: false,
        help: "The blob file to read back.",
        secret: false,
    },
];

// `me sysw-wipe`
const SYSW_WIPE_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--fill",
        kind: FlagKind::Dropdown(&["random", "zeros", "ones"]),
        required: false,
        repeating: false,
        help: "random (default), zeros, or ones. NOTE: ones is the ERASED \
               state of NOR flash, so that region is indistinguishable from \
               one never written",
        secret: false,
        default_value: Some("random"),
        global: false,
    },
    FlagSchema {
        name: "--out",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Save,
        },
        required: true,
        repeating: false,
        help: "Write the image to this file (created owner-only).",
        secret: false,
        default_value: None,
        global: false,
    },
];

const SYSW_WIPE_POSITIONALS: &[PositionalArgSchema] = &[

];

const SUBCOMMANDS: &[SubcommandSchema] = &[
    SubcommandSchema {
        name: "ndef",
        human_name: "NDEF (convert to an NFC tag record)",
        flags: NDEF_FLAGS,
        positional_args: NDEF_POSITIONALS,
        allows_slots: false,
        stdin_secret: true,
        secret_output: crate::schema::SecretOutput::StdoutWith(&["--hex", "--base64"]),
        conditional: Some(crate::form::conditional::me_ndef),
    },
    SubcommandSchema {
        name: "bundle",
        human_name: "Bundle (plate manifest and previews)",
        flags: BUNDLE_FLAGS,
        positional_args: BUNDLE_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "seal",
        human_name: "Seal (encrypt records to a UF2)",
        flags: SEAL_FLAGS,
        positional_args: &[], // secret positional (argv): not mirrored, spec 4.1
        allows_slots: false,
        stdin_secret: true,
        secret_output: crate::schema::SecretOutput::StderrPassphrase,
        conditional: Some(crate::form::conditional::me_seal),
    },
    SubcommandSchema {
        name: "sysw-pack",
        human_name: "Sysw pack (records -> SeedHammer II blob)",
        flags: SYSW_PACK_FLAGS,
        positional_args: &[], // secret positional (argv): not mirrored, spec 4.1
        allows_slots: false,
        stdin_secret: true,
        secret_output: crate::schema::SecretOutput::StderrPassphrase,
        conditional: Some(crate::form::conditional::me_sysw_pack),
    },
    SubcommandSchema {
        name: "sysw-show",
        human_name: "Sysw show (read a blob back)",
        flags: SYSW_SHOW_FLAGS,
        positional_args: SYSW_SHOW_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::Stdout,
        conditional: Some(crate::form::conditional::me_sysw_show),
    },
    SubcommandSchema {
        name: "sysw-wipe",
        human_name: "Sysw wipe (create a region-overwrite image to flash)",
        flags: SYSW_WIPE_FLAGS,
        positional_args: SYSW_WIPE_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
];

pub const SCHEMA: Schema = Schema {
    cli_name: "me",
    pinned_version: "me 0.20.0",
    subcommands: SUBCOMMANDS,
};
