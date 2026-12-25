//! codex-gui-conv-persist, named change (grader, 2026-12-03): `public_composite_value`
//! parses with the bitcoin and mk-codec crates, not with the toolkit's parser. A
//! spelling only the toolkit accepts would be falsely refused and its draft
//! value silently scrubbed. This differential asks the PINNED toolkit
//! (`MNEMONIC_BIN` required for this test) whether it accepts each
//! spelling of `convert --from <node>=`, and requires the GUI to accept every
//! spelling the toolkit accepts. Public vectors only (the BIP-84 account key
//! of the all-"abandon" test phrase, and an mk1 card minted from it).

use std::process::{Command, Stdio};

use bitcoin::base58;
use mnemonic_gui::secrets::public_composite_value;

const XPUB: &str = "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";
const MK1_A: &str = "mk1qp4s45pqqsqsqqqqq9eutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qt6j955srfjnxqr6";
const MK1_B: &str =
    "mk1qp4s45pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nwkzksav2xvju354rlgm6";

/// The same key re-encoded under a SLIP-0132 (or BIP-32 testnet) version prefix.
fn with_prefix(prefix: [u8; 4]) -> String {
    let mut raw = base58::decode_check(XPUB).unwrap();
    raw[0..4].copy_from_slice(&prefix);
    base58::encode_check(&raw)
}

fn toolkit_accepts(bin: &str, args: &[&str]) -> bool {
    Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("spawn the pinned mnemonic")
        .success()
}

const MISSING_TOOLKIT: &str =
    "set MNEMONIC_BIN to the pinned mnemonic binary to run the public composite comparison";

#[test]
fn composite_comparison_needs_a_configured_toolkit() {
    for missing in [None, Some(""), Some(" \t")] {
        assert_eq!(compare_with_toolkit(missing), Err(MISSING_TOOLKIT));
    }
}

#[test]
fn codex_gui_conv_persist_public_composite_accepts_every_spelling_the_toolkit_accepts(
) -> Result<(), &'static str> {
    compare_with_toolkit(std::env::var("MNEMONIC_BIN").as_deref().ok())
}

fn compare_with_toolkit(bin: Option<&str>) -> Result<(), &'static str> {
    let bin = bin
        .filter(|b| !b.trim().is_empty())
        .ok_or(MISSING_TOOLKIT)?;
    let mut cases: Vec<(&str, String)> = vec![("xpub", XPUB.to_string())];
    // SLIP-0132 mainnet (ypub Ypub zpub Zpub) and testnet (tpub upub Upub vpub Vpub) prefixes.
    for p in [
        [0x04, 0x9D, 0x7C, 0xB2],
        [0x02, 0x95, 0xB4, 0x3F],
        [0x04, 0xB2, 0x47, 0x46],
        [0x02, 0xAA, 0x7E, 0xD3],
        [0x04, 0x35, 0x87, 0xCF],
        [0x04, 0x4A, 0x52, 0x62],
        [0x02, 0x42, 0x89, 0xEF],
        [0x04, 0x5F, 0x1C, 0xF6],
        [0x02, 0x57, 0x54, 0x83],
    ] {
        cases.push(("xpub", with_prefix(p)));
    }
    // mk1: whitespace between chunks, `-` and `,` grouping marks, a newline.
    cases.push(("mk1", format!("{MK1_A} {MK1_B}")));
    cases.push(("mk1", format!("{MK1_A}\n{MK1_B}")));
    cases.push(("mk1", format!("{}-{} {MK1_B}", &MK1_A[..20], &MK1_A[20..])));
    cases.push(("mk1", format!("{},{} {MK1_B}", &MK1_A[..20], &MK1_A[20..])));
    // Side inputs: the toolkit reads `--from path=` and `--from fingerprint=` beside a
    // primary node (and ignores their text), so every ordinary spelling is accepted.
    for p in ["m", "m/84'/0'/0'", "m/84h/0h/0h", "84h/0h/0h"] {
        cases.push(("path", p.to_string()));
    }
    for f in ["73c5da0a", "73C5DA0A"] {
        cases.push(("fingerprint", f.to_string()));
    }

    let mut accepted_by_toolkit = 0;
    for (node, value) in &cases {
        let from = format!("{node}={value}");
        // A key below the master has no master fingerprint to give (0.115.0).
        let to = if *node == "mk1" { "fingerprint" } else { "xpub" };
        let ok = match *node {
            "path" | "fingerprint" => toolkit_accepts(
                bin,
                &[
                    "convert",
                    "--from",
                    &format!("xpub={XPUB}"),
                    "--from",
                    &from,
                    "--to",
                    to,
                ],
            ),
            _ => toolkit_accepts(bin, &["convert", "--from", &from, "--to", to]),
        };
        if ok {
            accepted_by_toolkit += 1;
            assert!(
                public_composite_value(node, value),
                "the toolkit accepts `--from {node}=` with this spelling but the GUI refuses it: node {node}, {} chars",
                value.len()
            );
        }
    }
    // The oracle must have said yes to the core spellings, or the test proves nothing.
    assert!(
        accepted_by_toolkit >= 14,
        "oracle accepted only {accepted_by_toolkit} spellings"
    );
    Ok(())
}

#[test]
fn codex_gui_conv_persist_public_composite_refuses_private_and_unparsed_text() {
    let phrase = "synthetic private phrase words";
    for node in ["xpub", "fingerprint", "path", "mk1", "address"] {
        assert!(!public_composite_value(node, phrase), "{node}");
        assert!(
            public_composite_value(node, ""),
            "{node}: an empty value is public"
        );
    }
    for node in [
        "phrase", "xprv", "wif", "ms1", "entropy", "seedqr", "minikey", "bip38",
    ] {
        assert!(
            !public_composite_value(node, ""),
            "{node}: a private node is never public"
        );
    }
    assert!(public_composite_value("fingerprint", "73c5da0a"));
    assert!(public_composite_value("path", "m/84'/0'/0'"));
    assert!(public_composite_value(
        "address",
        "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu"
    ));
}

/// `public_composite_value` judges only the five public conversion nodes; any
/// other label it passes (the tabs' seat rows use the seat number). So every
/// NAMED node a schema offers must be an argv-secret node or one of the five,
/// or a new public-looking node would pass unchecked.
#[test]
fn public_node_vocabulary_covers_every_schema_node() {
    use mnemonic_gui::schema::{self, FlagKind};
    let public = ["xpub", "fingerprint", "path", "mk1", "address"];
    for s in [
        &schema::mnemonic::SCHEMA,
        &schema::md::SCHEMA,
        &schema::mk::SCHEMA,
        &schema::ms::SCHEMA,
        &schema::mr::SCHEMA,
        &schema::mt::SCHEMA,
        &schema::me::SCHEMA,
    ] {
        for sub in s.subcommands {
            for f in sub.flags {
                if let FlagKind::NodeValueComposite(nodes) = f.kind {
                    for n in nodes {
                        assert!(
                            mnemonic_gui::secrets::node_type_is_argv_secret(n)
                                || public.contains(n),
                            "{} {} {}: node {n} is neither argv-secret nor a judged public node",
                            s.cli_name,
                            sub.name,
                            f.name
                        );
                    }
                }
            }
        }
    }
}
