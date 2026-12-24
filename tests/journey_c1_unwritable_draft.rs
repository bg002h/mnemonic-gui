//! A settings file that cannot be rewritten: the holder is told that it still
//! holds the seed.
#![cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use mnemonic_gui::persistence::{self, PersistedState, SCHEMA_VERSION};
use mnemonic_gui::schema::{FlagValue, FormState};

#[test]
fn c1_a_seed_that_cannot_be_removed_is_said() {
    const PHRASE: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    let form = FormState::from_pairs(vec![("--from", FlagValue::Text(PHRASE.into()))]);
    let old = PersistedState {
        schema_version: SCHEMA_VERSION,
        form_state_per_subcommand: [("mnemonic:restore".to_string(), form)].into(),
        ..Default::default()
    };
    std::fs::write(&path, serde_json::to_string(&old).unwrap()).unwrap();
    let lock = |mode| std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(mode)).unwrap();
    lock(0o500);
    let loaded = persistence::load(&path);
    lock(0o700);
    let notice = loaded.expect("loads").load_notice.expect("a notice");
    assert!(notice.contains("could NOT be removed") && notice.contains("state.json"), "{notice}");
    assert!(std::fs::read_to_string(&path).unwrap().contains(PHRASE), "the premise: still there");
}
