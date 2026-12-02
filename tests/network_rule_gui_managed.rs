//! Network rule (toolkit Spec B unit 8f, schema leg): the toolkit's
//! `--accept-coin-type-mismatch` is mirrored on exactly the eight verbs that
//! carry it, and is GUI-managed (never a widget, never emitted from form
//! state).

use mnemonic_gui::form::invocation::{
    assemble_argv, is_gui_managed_flag, ACCEPT_COIN_TYPE_MISMATCH,
};
use mnemonic_gui::schema::{self, FlagKind, FlagValue, FormState};

#[test]
fn nr8f_schema_flag_gui_managed() {
    assert!(is_gui_managed_flag(ACCEPT_COIN_TYPE_MISMATCH));

    let mut declaring: Vec<&str> = Vec::new();
    for schema in [
        &schema::mnemonic::SCHEMA,
        &schema::md::SCHEMA,
        &schema::ms::SCHEMA,
        &schema::mk::SCHEMA,
    ] {
        for s in schema.subcommands {
            if let Some(f) = s.flags.iter().find(|f| f.name == ACCEPT_COIN_TYPE_MISMATCH) {
                assert_eq!(schema.cli_name, "mnemonic", "{}", s.name);
                assert!(matches!(f.kind, FlagKind::Boolean), "{}", s.name);
                assert!(!f.secret && !f.required && !f.global && f.default_value.is_none());
                declaring.push(s.name);
            }
        }
    }
    declaring.sort_unstable();
    assert_eq!(
        declaring,
        [
            "build-descriptor",
            "bundle",
            "convert",
            "export-wallet",
            "import-wallet",
            "restore",
            "verify-bundle",
            "xpub-search-account-of-descriptor",
        ]
    );

    // A stale persisted `true` never reaches argv.
    for name in &declaring {
        let s = schema::mnemonic::SCHEMA
            .subcommands
            .iter()
            .find(|s| s.name == *name)
            .unwrap();
        let state =
            FormState::from_pairs(vec![(ACCEPT_COIN_TYPE_MISMATCH, FlagValue::Boolean(true))]);
        let argv = assemble_argv(&schema::mnemonic::SCHEMA, s, &state);
        assert!(
            !argv.iter().any(|t| t == ACCEPT_COIN_TYPE_MISMATCH),
            "{name}: {argv:?}"
        );
    }
}
