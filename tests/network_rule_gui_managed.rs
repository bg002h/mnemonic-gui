//! Network rule (toolkit Spec B unit 8f, schema leg): the override of the
//! coin-type refusal is mirrored on exactly the verbs that carry it, in the
//! spelling of each program, and is GUI-managed (never a widget, never emitted
//! from form state).

use mnemonic_gui::form::invocation::{
    assemble_argv, is_gui_managed_flag, ACCEPT_COIN_TYPE_MISMATCH, ALLOW_COIN_TYPE_MISMATCH,
};
use mnemonic_gui::schema::{self, FlagKind, FlagValue, FormState};

#[test]
fn nr8f_schema_flag_gui_managed() {
    assert!(is_gui_managed_flag(ALLOW_COIN_TYPE_MISMATCH));
    assert!(is_gui_managed_flag(ACCEPT_COIN_TYPE_MISMATCH));

    let mut declaring: Vec<String> = Vec::new();
    for schema in [
        &schema::mnemonic::SCHEMA,
        &schema::md::SCHEMA,
        &schema::ms::SCHEMA,
        &schema::mk::SCHEMA,
        &schema::mr::SCHEMA,
        &schema::mt::SCHEMA,
        &schema::me::SCHEMA,
    ] {
        // The toolkit alone spells it `--allow-` (0.115.0).
        let (spelled, other) = if schema.cli_name == "mnemonic" {
            (ALLOW_COIN_TYPE_MISMATCH, ACCEPT_COIN_TYPE_MISMATCH)
        } else {
            (ACCEPT_COIN_TYPE_MISMATCH, ALLOW_COIN_TYPE_MISMATCH)
        };
        for s in schema.subcommands {
            assert!(!s.flags.iter().any(|f| f.name == other), "{} {}", schema.cli_name, s.name);
            let Some(f) = s.flags.iter().find(|f| f.name == spelled) else {
                continue;
            };
            assert!(matches!(f.kind, FlagKind::Boolean), "{}", s.name);
            assert!(!f.secret && !f.required && !f.global && f.default_value.is_none());
            declaring.push(format!("{} {}", schema.cli_name, s.name));

            // A stale persisted `true` never reaches argv, in either spelling.
            for name in [spelled, other] {
                let state = FormState::from_pairs(vec![(name, FlagValue::Boolean(true))]);
                let argv = assemble_argv(schema, s, &state);
                assert!(!argv.iter().any(|t| t.contains("coin-type-mismatch")), "{argv:?}");
            }
        }
    }
    declaring.sort_unstable();
    assert_eq!(
        declaring,
        [
            "md address",
            "md decompose",
            "md descriptor",
            "md encode",
            "me bundle",
            "me sysw-pack",
            "mk address",
            "mk encode",
            "mnemonic build-descriptor",
            "mnemonic bundle",
            "mnemonic convert",
            "mnemonic export-wallet",
            "mnemonic import-wallet",
            "mnemonic restore",
            "mnemonic verify-bundle",
            "mnemonic xpub-search-account-of-descriptor",
        ]
    );
}
