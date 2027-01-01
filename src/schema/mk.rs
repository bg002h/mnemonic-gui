//! Pinned schema for the `mk` CLI (mk-cli-v0.26.0).
//!
//! Scope: `inspect` (from v0.1) plus `encode`, `decode`, `verify`, `vectors`;
//! `repair` (backfilled into the mirror at v0.6 — it shipped in v0.4 but was
//! never mirrored); and the v0.6 read-only derivation pair `address` + `derive`.
//! See Phase D.1 audit report at
//! `design/agent-reports/v0_2-phase-D1-help-audit-r1.md` for the original
//! per-flag provenance.

use super::{
    FlagKind, FlagSchema, NumberMax, PathDialog, PositionalArgSchema, Schema, SubcommandSchema,
};

// mstring display-grouping (mk-cli v0.9.0): `--separator` keyword values.
// SPEC §I7 — keyword dropdown; the toolkit reports `--separator` as kind
// `text`, the GUI narrows it. Names-only gate.
// F-679 (mk-cli v0.16.0): `hyphen` and `comma` are RETIRED — mk refuses them
// ("separator hyphen was removed: display grouping is whitespace-only"). The
// drift gate cannot see it (mk reports `--separator` as `text`), so this was
// measured against the release binary. One-value dropdown, as md/ms/mnemonic.
use super::SEPARATORS;

// ─── inspect ─────────────────────────────────────────────────────────────

// `mk inspect [MK1_STRINGS]... [--json]`
const INSPECT_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--in",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Read mk1 strings from FILE, one per line, instead of (or in \
               addition to) the positional arguments. Display separators are \
               stripped, so a card transcribed in \
               grouped form re-ingests. \
               The CLI reads stdin for -. Choose a file here, using ./- for a file named -.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--json",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Emit structured JSON instead of multi-line text.",
        secret: false,
        default_value: None,
        global: false,
    },
];

const INSPECT_POSITIONALS: &[PositionalArgSchema] = &[PositionalArgSchema {
    name: "mk1-strings",
    required: false,
    repeating: true,
    help: "One or more mk1 strings. Use `-` to read one string per line from stdin.",
    secret: false,
}];

// ─── encode ──────────────────────────────────────────────────────────────

// `mk encode --xpub --origin-path [--origin-fingerprint|--privacy-preserving]
//            (--untied | [--tie]... [--from-md1]... [--from-md1-set]...)
//            [--chunk-set-id] [--json]`
//
// Upstream mutual-exclusion: `--origin-fingerprint` ↔ `--privacy-preserving`,
// enforced ONLY by a runtime guard at `mk-cli/src/cmd/encode.rs:58-62`
// (the clap `#[arg(long)]` attributes carry no `conflicts_with`). The
// doc-comments phrase it as "Mutually exclusive". Conditional fn at
// `form::conditional::mk_encode` (manual-gui batch-8 R0 catch).
const ENCODE_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--group-size",
        kind: FlagKind::Number {
            min: 0,
            max: NumberMax::Static(65535),
        },
        required: false,
        repeating: false,
        help: "Group each mk1 string on stdout every N characters, for hand \
               engraving (default 0 = unbroken). Cosmetic — intake strips \
               separators, so any grouping re-ingests.",
        secret: false,
        default_value: Some("0"),
        global: false,
    },
    FlagSchema {
        name: "--separator",
        kind: FlagKind::Dropdown(SEPARATORS),
        required: false,
        repeating: false,
        help: "Separator for --group-size: `space` only (hyphen and comma were \
               retired). Cosmetic — non-load-bearing.",
        secret: false,
        default_value: Some("space"),
        global: false,
    },
    FlagSchema {
        name: "--xpub",
        kind: FlagKind::Text,
        required: true,
        repeating: false,
        help: "Extended public key to encode.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--origin-fingerprint",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Master fingerprint (8 hex chars). Conflicts with --privacy-preserving.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--origin-path",
        kind: FlagKind::Text,
        required: true,
        repeating: false,
        help: "BIP-32 derivation path from master to the supplied xpub.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--path-exact",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Take an origin path as it stands, also when it begins with 44, 45, 48, 49, 84, 86 or 87 and the purpose, coin type, account or (for 48) script type has no hardening mark (`h` or `'`); under 45 only the purpose counts. Without this such a path is refused (exit 2). Such a wallet is one that no other wallet program shows by itself.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--short-path",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Write the path in its short form where it has one, so fewer characters to engrave. A program that does not know the form refuses the card: read the card with each program you will use before you rely on it.",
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
        help: "Read the key records from FILE, `mk encode`'s own input \
               material (one `[fingerprint/path]xpub` per line). Mutually \
               exclusive with --xpub, --origin-path, --origin-fingerprint \
               and --privacy-preserving. \
               The CLI reads stdin for -. Choose a file here, using ./- for a file named -.",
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
        help: "Write the mk1 artifact to FILE, created 0600, instead of to \
               stdout. OVERWRITES an existing file. \
               Use ./- for a file named -. Leave the field empty to see the output in this window.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--tie",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "A wallet that the card names, by its tie: 8 hex characters, as `mr create` or `md inspect` prints it. It is not checked against the key. Repeating: a key in several wallets can name each.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--from-md1",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "An md1 string of a policy card that holds every key; the card names its wallet. Repeating.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--from-md1-set",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: true,
        help: "Choose a file, do not paste a card here. Repeatable. Read md1 strings from FILE (what `md encode --out` \
               writes) and name their wallets exactly as repeated --from-md1 \
               does. Lines that are not md1 strings are skipped; a file with \
               no md1 string is refused. \
               The CLI reads stdin for -. Choose a file here, using ./- for a file named -.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: crate::form::invocation::UNTIED,
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Make a shorter card that names no wallet. Nothing on it will show if it is mixed up with a card of another wallet of the same kind. Not together with --tie, --from-md1 or --from-md1-set. Never saved.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--privacy-preserving",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Omit master fingerprint from the mk1. Conflicts with --origin-fingerprint.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--chunk-set-id",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        // Arrived in mk-cli 0.13.0. This schema mirrors the PINNED CLI, so it
        // could not be carried until pinned-upstream.toml moved off v0.11.0 --
        // adding it early made the mirror test pass against a local 0.13.0
        // build and FAIL in CI with the drift inverted ("only in schema").
        help: "Pin the 20-bit chunk_set_id (hex, 0x prefix optional) instead of \
               deriving it from the payload. Chunked output only. For vector \
               regeneration and conformance fixtures — the derived default is \
               already deterministic, so ordinary encoding never needs this.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--json",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Emit JSON instead of text output.",
        secret: false,
        default_value: None,
        global: false,
    },
    crate::schema::ACCEPT_COIN_TYPE_MISMATCH_FLAG,
];

const ENCODE_POSITIONALS: &[PositionalArgSchema] = &[];

// ─── decode ──────────────────────────────────────────────────────────────

// `mk decode [MK1_STRINGS]... [--json]`
const DECODE_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--in",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Read mk1 strings from FILE, one per line, instead of (or in \
               addition to) the positional arguments. Display separators are \
               stripped, so a card transcribed in \
               grouped form re-ingests. \
               The CLI reads stdin for -. Choose a file here, using ./- for a file named -.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--json",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Emit JSON instead of text output.",
        secret: false,
        default_value: None,
        global: false,
    },
];

const DECODE_POSITIONALS: &[PositionalArgSchema] = &[PositionalArgSchema {
    name: "mk1-strings",
    required: false,
    repeating: true,
    help: "One or more mk1 strings to decode. Use `-` to read one string per line from stdin.",
    secret: false,
}];

// ─── verify ──────────────────────────────────────────────────────────────

// `mk verify [MK1_STRINGS]... [--xpub] [--origin-fingerprint] [--origin-path]
//            [--tie]... [--untied] [--from-md1]... [--from-md1-set]... [--json]`
//
// All content-match flags are optional; --untied and --tie exclude each other.
const VERIFY_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--in",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Read mk1 strings from FILE, one per line, instead of (or in \
               addition to) the positional arguments. Display separators are \
               stripped, so a card transcribed in \
               grouped form re-ingests. \
               The CLI reads stdin for -. Choose a file here, using ./- for a file named -.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--xpub",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Expected extended public key.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--origin-fingerprint",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Expected master fingerprint (8 hex chars).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--origin-path",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Expected BIP-32 derivation path.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--tie",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "A wallet that the card must name, by its tie: 8 hex characters. Repeating; the order does not matter. A further tie on the card is named in a note.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: crate::form::invocation::UNTIED,
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "The card must name no wallet. Not together with --tie. Never saved.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--from-md1",
        kind: FlagKind::Text,
        required: false,
        repeating: true,
        help: "An md1 string of a policy card that holds every key. The card's key and path are compared with the policy, and a card that names a wallet must name this one. A card that names none is compared by its key and path. Repeating.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--from-md1-set",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: true,
        help: "Choose a file, do not paste a card here. Repeatable. Read md1 strings from FILE, as in `mk encode`: \
               lines that are not md1 strings are skipped. \
               The CLI reads stdin for -. Choose a file here, using ./- for a file named -.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--json",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Emit JSON instead of text output.",
        secret: false,
        default_value: None,
        global: false,
    },
];

const VERIFY_POSITIONALS: &[PositionalArgSchema] = &[PositionalArgSchema {
    name: "mk1-strings",
    required: false,
    repeating: true,
    help: "One or more mk1 strings to verify. Use `-` to read one string per line from stdin.",
    secret: false,
}];

// ─── vectors ─────────────────────────────────────────────────────────────

// `mk vectors [--pretty] [--out PATH]` — maintainer tool. `--pretty` is
// honored even when `--out` is set (each per-fixture file is pretty-printed;
// not a clap conflicts_with).
const VECTORS_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--pretty",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Pretty-print JSON output. Also honored when --out is set (each per-fixture file is pretty-printed).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--out",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Directory,
        },
        required: false,
        repeating: false,
        help: "Optional output directory. When set, writes one `<name>.json` file per fixture \
               in the corpus's `vectors` array instead of emitting to stdout.",
        secret: false,
        default_value: None,
        global: false,
    },
];

const VECTORS_POSITIONALS: &[PositionalArgSchema] = &[];

// ─── address (v0.6) ──────────────────────────────────────────────────────

// `mk address [MK1_STRINGS]... [--address-type] [--count] [--range]
//             [--chain] [--network] [--json]`
const ADDRESS_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--in",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Read mk1 strings from FILE, one per line, instead of (or in \
               addition to) the positional arguments. Display separators are \
               stripped, so a card transcribed in \
               grouped form re-ingests. \
               The CLI reads stdin for -. Choose a file here, using ./- for a file named -.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--address-type",
        // `""` first: a fresh form sends no type, and the tool reads it from
        // the card's origin path.
        kind: FlagKind::Dropdown(&["", "p2pkh", "p2sh-p2wpkh", "p2wpkh", "p2tr"]),
        required: false,
        repeating: false,
        help: "Explicit script-type for address rendering. Accepts p2pkh / \
               p2sh-p2wpkh / p2wpkh / p2tr.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--count",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Number of addresses per chain, from index 0 (default 10). Conflicts with --range.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--range",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Inclusive index range A,B. Conflicts with --count.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--chain",
        kind: FlagKind::Dropdown(&["receive", "change", "both"]),
        required: false,
        repeating: false,
        help: "Which chain(s) to render: receive (default), change, or both.",
        secret: false,
        default_value: Some("receive"),
        global: false,
    },
    FlagSchema {
        name: "--network",
        kind: FlagKind::Dropdown(&["mainnet", "testnet", "signet", "regtest"]),
        required: false,
        repeating: false,
        help: "Network override; must agree with the xpub's network kind.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--json",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Emit JSON instead of text output.",
        secret: false,
        default_value: None,
        global: false,
    },
    crate::schema::ACCEPT_COIN_TYPE_MISMATCH_FLAG,
];

const ADDRESS_POSITIONALS: &[PositionalArgSchema] = &[PositionalArgSchema {
    name: "mk1-strings",
    required: false,
    repeating: true,
    help: "One or more mk1 strings whose xpub controls the addresses. Use `-` for stdin.",
    secret: false,
}];

// ─── derive (v0.6) ───────────────────────────────────────────────────────

// `mk derive [MK1_STRINGS]... (--path | --index) [--json]`
const DERIVE_FLAGS: &[FlagSchema] = &[
    FlagSchema {
        name: "--in",
        kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Open,
        },
        required: false,
        repeating: false,
        help: "Read mk1 strings from FILE, one per line, instead of (or in \
               addition to) the positional arguments. Display separators are \
               stripped, so a card transcribed in \
               grouped form re-ingests. \
               The CLI reads stdin for -. Choose a file here, using ./- for a file named -.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--path",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Relative derivation path, unhardened only (e.g. m/0/5).",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--index",
        kind: FlagKind::Text,
        required: false,
        repeating: false,
        help: "Single external-chain index: sugar for --path m/0/<N>.",
        secret: false,
        default_value: None,
        global: false,
    },
    FlagSchema {
        name: "--json",
        kind: FlagKind::Boolean,
        required: false,
        repeating: false,
        help: "Emit JSON instead of text output.",
        secret: false,
        default_value: None,
        global: false,
    },
];

const DERIVE_POSITIONALS: &[PositionalArgSchema] = &[PositionalArgSchema {
    name: "mk1-strings",
    required: false,
    repeating: true,
    help: "One or more mk1 strings to derive a child xpub from. Use `-` for stdin.",
    secret: false,
}];

// ─── gen-man ─────────────────────────────────────────────────────────────
//
// man-pages cycle (mk-cli v0.11.0): emit roff man pages for the whole CLI
// tree into `--out <DIR>`. Single required directory-path flag; no
// positionals, no global flags.
const GEN_MAN_FLAGS: &[FlagSchema] = &[FlagSchema {
    name: "--out",
    kind: FlagKind::Path {
            stdio_sentinel: false,
            dialog: PathDialog::Directory,
        },
    required: true,
    repeating: false,
    help: "Directory to write the `*.1` man pages into (created if absent). \
           One page per (nested) subcommand, hyphen-joined parent→child.",
    secret: false,
    default_value: None,
    global: false,
}];

const GEN_MAN_POSITIONALS: &[PositionalArgSchema] = &[];

// ─── SCHEMA constant ─────────────────────────────────────────────────────

const SUBCOMMANDS: &[SubcommandSchema] = &[
    SubcommandSchema {
        name: "inspect",
        human_name: "Inspect (structural commentary)",
        flags: INSPECT_FLAGS,
        positional_args: INSPECT_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "encode",
        human_name: "Encode (xpub -> mk1)",
        flags: ENCODE_FLAGS,
        positional_args: ENCODE_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: Some(crate::form::conditional::mk_encode),
    },
    SubcommandSchema {
        name: "decode",
        human_name: "Decode (mk1 -> xpub)",
        flags: DECODE_FLAGS,
        positional_args: DECODE_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "verify",
        human_name: "Verify (mk1 content-match)",
        flags: VERIFY_FLAGS,
        positional_args: VERIFY_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "vectors",
        human_name: "Vectors (test-vector dump)",
        flags: VECTORS_FLAGS,
        positional_args: VECTORS_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "address",
        human_name: "Address (xpub -> receive/change addresses)",
        flags: ADDRESS_FLAGS,
        positional_args: ADDRESS_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "derive",
        human_name: "Derive (xpub -> child xpub)",
        flags: DERIVE_FLAGS,
        positional_args: DERIVE_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
    SubcommandSchema {
        name: "gen-man",
        human_name: "Gen Man (emit roff man pages for the whole CLI tree)",
        flags: GEN_MAN_FLAGS,
        positional_args: GEN_MAN_POSITIONALS,
        allows_slots: false,
        stdin_secret: false,
        secret_output: crate::schema::SecretOutput::None,
        conditional: None,
    },
];

pub const SCHEMA: Schema = Schema {
    cli_name: "mk",
    pinned_version: "mk 0.26.0",
    subcommands: SUBCOMMANDS,
};
