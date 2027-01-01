//! Never-persist sweep over every new secret field (spec §8): the stdin field
//! of the seven `stdin_secret` verbs lives only in `secret_widgets`
//! (`#[serde(skip)]`), so no serialized form state carries its text.

use mnemonic_gui::form::conditional::STDIN_FIELD_KEY;
use mnemonic_gui::form::secret_model::SecretLineEdit;
use mnemonic_gui::persistence::redact_for_persistence;
use mnemonic_gui::schema::{self, FormState};

const NEEDLE: &str = "NEEDLE-secret-text-0123456789";

#[test]
fn never_persist_sweep_covers_every_stdin_secret_verb() {
    let mut covered = 0;
    for s in [&schema::mt::SCHEMA, &schema::me::SCHEMA, &schema::mr::SCHEMA] {
        for sub in s.subcommands.iter().filter(|x| x.stdin_secret) {
            let mut st = FormState::default();
            st.secret_widgets
                .insert(STDIN_FIELD_KEY.to_string(), vec![SecretLineEdit::from_text(NEEDLE)]);
            let json = serde_json::to_string(&redact_for_persistence(&st)).unwrap();
            assert!(!json.contains(NEEDLE), "{} {}", s.cli_name, sub.name);
            let raw = serde_json::to_string(&st).unwrap();
            assert!(!raw.contains(NEEDLE), "{} {}: raw serialize", s.cli_name, sub.name);
            covered += 1;
        }
    }
    assert_eq!(covered, 7, "mt encode/decode/verify/inspect, me ndef/seal/sysw-pack");
}
