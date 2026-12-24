//! A public value that an older version saved in a field that no longer takes
//! it is dropped without the words "had saved a seed" (review of #106).
use mnemonic_gui::persistence::{load, PersistedState, SCHEMA_VERSION};
use mnemonic_gui::schema::{FlagValue, FormState};

const XPUB: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";
const MD1: &str = "md1f2yz9pqpqpm6j8pqqxqqksts6yd7y25zp8lq205rc35qkd495j5xlq5qnsvhm029";
const PUBKEY: &str = "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";

fn seed_notice(key: &str, flag: &str, value: &str) -> bool {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    let form = FormState::from_pairs(vec![(flag, FlagValue::Text(value.to_string()))]);
    let old = PersistedState {
        schema_version: SCHEMA_VERSION,
        form_state_per_subcommand: [(key.to_string(), form)].into(),
        ..Default::default()
    };
    std::fs::write(&path, serde_json::to_string(&old).unwrap()).unwrap();
    load(&path).unwrap().load_notice.is_some()
}

#[test]
fn a_public_value_from_an_old_draft_is_not_called_a_seed() {
    let tx = "02000000".repeat(30);
    for (key, flag, value) in [
        ("mnemonic:restore", "--from", XPUB),
        ("mnemonic:restore", "--from", MD1),
        ("mnemonic:xpub-search-account-of-descriptor", "--descriptor-from", MD1),
        ("mnemonic:build-descriptor", "--key", PUBKEY),
        ("mnemonic:verify-nonce", "--signed-tx", tx.as_str()),
    ] {
        assert!(!seed_notice(key, flag, value), "{key} {flag}: {value}");
    }
}

#[test]
fn a_secret_from_an_old_draft_still_is() {
    let phrase = "legal winner thank year wave sausage worth useful legal winner thank yellow";
    let hex = "7f".repeat(16);
    let labelled = format!("ms1={phrase}");
    for (key, flag, value) in [
        ("mnemonic:restore", "--from", phrase),
        ("mnemonic:restore", "--from", "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f"),
        ("mnemonic:restore", "--from", hex.as_str()),
        ("mnemonic:restore", "--from", labelled.as_str()),
        ("mnemonic:restore", "--from", "KwDiBf89QgGbjEhKnhXJuH7LrciVrZi3qYjgd9M7rFU73sVHnoWn"),
        ("mnemonic:verify-message", "--message", phrase),
        ("mnemonic:build-descriptor", "--key", hex.as_str()),
    ] {
        assert!(seed_notice(key, flag, value), "{key} {flag}: {value}");
    }
}
