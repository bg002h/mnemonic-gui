//! The one-click wallet with the real `mnemonic` (`MNEMONIC_BIN`), checked
//! with the `bitcoin` and `mk_codec` crates alone
//! (design/SPEC_gui_one_click_wallet.md §10). Published test words only.

#![cfg(target_os = "linux")]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::str::FromStr;

use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;
use bitcoin::{Address, Network};
use mnemonic_gui::one_click::{run, Job};
use mnemonic_gui::seed_place::look;
use serde_json::Value;

const ABANDON: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
/// BIP-39's seed for those words with an empty passphrase.
const SEED: &str = "5eb00bbddcf069084889a8ab9155568165f5c453ccb85e70811aaed6f6da5fc19a5ac40b389cd370d086206dec8aa6c43daea6690f20ad3d8d48b2d2ce9e38e4";

#[test]
fn the_whole_run_with_the_real_tool() {
    let program = PathBuf::from(
        std::env::var_os("MNEMONIC_BIN")
            .filter(|v| !v.is_empty())
            .expect("MNEMONIC_BIN must name the pinned `mnemonic` (CI's schema-mirror job sets it)"),
    );
    let dir = tempfile::tempdir().unwrap();
    let seed_file = dir.path().join("seed.txt");
    std::fs::write(&seed_file, format!("{ABANDON}\n")).unwrap();
    std::fs::set_permissions(&seed_file, std::fs::Permissions::from_mode(0o600)).unwrap();
    let job = Job {
        shown: look(&seed_file),
        seed_file,
        folder: dir.path().to_path_buf(),
    };
    let out = run(&job, Ok(program));
    assert_eq!(out.error, None);
    assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    let cards = out.cards.expect("cards");
    assert_eq!(cards.fingerprint, "73c5da0a");
    let address = out.first_address.expect("first address");
    assert_eq!(address, "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu");
    let files = out.files.expect("files");
    let json = |p: &std::path::Path| -> Value {
        serde_json::from_slice(&std::fs::read(p).unwrap()).unwrap()
    };

    let desc = json(&files.core)[0]["desc"].as_str().unwrap().to_string();
    let from_core = desc.split(']').nth(1).unwrap().split('/').next().unwrap();
    let from_core = Xpub::from_str(from_core).unwrap();
    let sparrow = json(&files.sparrow);
    let from_sparrow = sparrow["keystores"][0]["extendedPublicKey"].as_str().unwrap();
    let from_sparrow = Xpub::from_str(from_sparrow).unwrap();
    let seed: Vec<u8> = (0..SEED.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&SEED[i..i + 2], 16).unwrap())
        .collect();
    let secp = Secp256k1::new();
    let account = DerivationPath::from_str("m/84'/0'/0'").unwrap();
    let derived = Xpriv::new_master(Network::Bitcoin, &seed)
        .unwrap()
        .derive_priv(&secp, &account)
        .unwrap();
    let derived = Xpub::from_priv(&secp, &derived);
    assert_eq!(from_core, derived);
    assert_eq!(from_sparrow, derived);

    let first = derived
        .derive_pub(&secp, &DerivationPath::from_str("m/0/0").unwrap())
        .unwrap();
    let first = Address::p2wpkh(&first.to_pub(), Network::Bitcoin);
    assert_eq!(first.to_string(), address);

    let strings: Vec<&str> = cards.mk1.iter().map(String::as_str).collect();
    let card = mk_codec::decode(&strings).expect("the mk1 card decodes");
    assert_eq!(card.xpub, derived);
}
