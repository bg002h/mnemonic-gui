//! The stand-in `mnemonic` of the one-click tests, and its good answers.
//! Published test words only.
#![allow(dead_code)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde_json::{json, Value};

pub const ABANDON: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
pub const LEGAL: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";
pub const FP: &str = "73c5da0a";
pub const XPUB: &str = "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";
pub const ADDRESS: &str = "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu";
pub const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

pub const FAKE: &str = r#"#!/bin/sh
d=$(dirname "$0")
case "$1" in
  --version) key=version ;;
  --help) key=help ;;
  bundle) key=bundle ;;
  verify-bundle) key=verify ;;
  restore) case "$*" in *bitcoin-core*) key=core ;; *) key=sparrow ;; esac ;;
  *) key=other ;;
esac
echo "$key" >> "$d/calls"
env >> "$d/env"
for a in "$@"; do printf '%s\n' "$a" >> "$d/argv"; done
case "$key" in
  version|help) ;;
  *) for a in "$@"; do printf '%s\n' "$a" >> "$d/$key.argv"; done
     cat > "$d/$key.stdin" ;;
esac
if [ "$key" = verify ]; then cat <&3 > "$d/verify.fd3"; fi
if [ -f "$d/$key.sh" ]; then . "$d/$key.sh"; fi
if [ -f "$d/$key.err" ]; then cat "$d/$key.err" >&2; fi
if [ -f "$d/$key.out" ]; then cat "$d/$key.out"; fi
if [ -f "$d/$key.exit" ]; then exit "$(cat "$d/$key.exit")"; fi
exit 0
"#;

/// The oldest `mnemonic` this GUI runs, as `--version` prints it.
pub fn pinned() -> &'static str {
    mnemonic_gui::cli_version::pinned_version_for("mnemonic").unwrap()
}

/// Written once, before any test spawns: a script still open for writing
/// cannot be run. Each test links to it.
pub fn script() -> &'static Path {
    static SCRIPT: OnceLock<PathBuf> = OnceLock::new();
    SCRIPT.get_or_init(|| {
        let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("fake-one-click-{}", std::process::id()));
        fs::write(&path, FAKE).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
        path
    })
}

pub fn bundle() -> Value {
    json!({
        "mode": "full", "network": "mainnet", "template": "bip84", "account": 0,
        "origin_path": "m/84'/0'/0'", "master_fingerprint": FP, "multisig": null,
        "ms1": [MS1], "mk1": ["mk1first", "mk1second"], "md1": ["md1only"],
    })
}

pub fn checks() -> Value {
    let rows: Vec<Value> = [
        "ms1_decode",
        "ms1_entropy_match",
        "mk1_xpub_match",
        "mk1_fingerprint_match",
        "mk1_path_match",
        "md1_xpub_match",
        "md1_origin_match",
    ]
    .iter()
    .map(|n| json!({"name": n, "status": "ok"}))
    .collect();
    json!({"result": "ok", "checks": rows})
}

pub fn core_payload(xpub: &str) -> String {
    let d = |i: u8| format!("wpkh([{FP}/84'/0'/0']{xpub}/{i}/*)#abcdefgh");
    serde_json::to_string_pretty(&json!([
        {"desc": d(0), "internal": false}, {"desc": d(1), "internal": true},
    ]))
    .unwrap()
}

pub fn sparrow_payload(xpub: &str) -> String {
    serde_json::to_string_pretty(&json!({
        "network": "mainnet", "policyType": "SINGLE", "scriptType": "P2WPKH",
        "keystores": [{
            "keyDerivation": {"masterFingerprint": FP, "derivationPath": "m/84'/0'/0'"},
            "extendedPublicKey": xpub,
        }],
    }))
    .unwrap()
}

pub fn restore(xpub: &str, payload: String) -> Value {
    json!({
        "network": "mainnet", "master_fingerprint": FP, "passphrase_applied": false,
        "verification": {"status": "verified"},
        "wallets": [{
            "wallet_type": "bip84", "first_addresses": [ADDRESS],
            "descriptor": format!("wpkh([{FP}/84'/0'/0']{xpub}/<0;1>/*)#abcdefgh"),
        }],
        "import_payload": payload,
    })
}
