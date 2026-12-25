//! What each released program does when an output file already exists: one
//! row per Save-dialog row of every form. The "Replace it?" question
//! (`form::replace_question`) reads it, and `tests/out_existing_table.rs` runs
//! every pinned program on an existing file to keep it true.

/// The flag that lets a program replace a file.
pub const REPLACE_FLAG: &str = "--replace";

/// The program's answer to an existing output file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnExisting {
    /// Replaces it with no flag.
    Replaces,
    /// Never replaces it.
    Never,
    /// Replaces it only with [`REPLACE_FLAG`]; with one of `never_with` on the
    /// command line it never does.
    ReplaceFlag { never_with: &'static [&'static str] },
}

/// One output flag of one form.
pub struct OutputRow {
    pub cli: &'static str,
    pub sub: &'static str,
    pub flag: &'static str,
    pub on: OnExisting,
}

/// Every Save-dialog row of every form.
pub const OUTPUT_ON_EXISTING: &[OutputRow] = &[
    row("mnemonic", "export-wallet", "--out", NEVER),
    row("mnemonic", "restore", "--out", NEVER),
    row("mnemonic", "electrum-decrypt", "--json-out", REPLACES),
    row("mnemonic", "final-word", "--json-out", REPLACES),
    row("mnemonic", "seed-xor-split", "--json-out", NEVER),
    row("mnemonic", "seed-xor-combine", "--json-out", REPLACES),
    row("mnemonic", "seedqr-encode", "--json-out", REPLACES),
    row("mnemonic", "seedqr-decode", "--json-out", REPLACES),
    row("mnemonic", "slip39-split", "--json-out", NEVER),
    row("mnemonic", "slip39-combine", "--json-out", REPLACES),
    row("mnemonic", "repair", "--out", REPLACES),
    row("md", "encode", "--out", REPLACES),
    row("md", "descriptor", "--out", REPLACES),
    row("ms", "encode", "--out", ON_DEMAND),
    row("ms", "decode", "--out", ON_DEMAND),
    row("ms", "repair", "--out", ON_DEMAND),
    row("ms", "split", "--out", NEVER),
    row("ms", "combine", "--out", ON_DEMAND),
    row(
        "ms",
        "hashlock",
        "--out",
        OnExisting::ReplaceFlag {
            never_with: &["--random", "--random-phrase"],
        },
    ),
    row("mk", "encode", "--out", REPLACES),
    row("mr", "export", "--heir-file", REPLACES),
    row("mt", "encode", "--out", REPLACES),
    row("me", "ndef", "--out", REPLACES),
    row("me", "bundle", "--manifest", REPLACES),
    row("me", "seal", "--out", REPLACES),
    row("me", "sysw-pack", "--out", REPLACES),
    row("me", "sysw-wipe", "--out", REPLACES),
];

const REPLACES: OnExisting = OnExisting::Replaces;
const NEVER: OnExisting = OnExisting::Never;
const ON_DEMAND: OnExisting = OnExisting::ReplaceFlag { never_with: &[] };

const fn row(
    cli: &'static str,
    sub: &'static str,
    flag: &'static str,
    on: OnExisting,
) -> OutputRow {
    OutputRow { cli, sub, flag, on }
}

/// The row of `cli sub flag`.
pub fn on_existing(cli: &str, sub: &str, flag: &str) -> Option<OnExisting> {
    OUTPUT_ON_EXISTING
        .iter()
        .find(|r| r.cli == cli && r.sub == sub && r.flag == flag)
        .map(|r| r.on)
}
