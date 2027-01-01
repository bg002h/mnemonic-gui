//! A value the holder did not choose is not sent: no form that is fresh sends a
//! `--language`, and a chosen one is sent where the program has no default in
//! the form (`gui-always-sends-language-english`).

use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::form::render_emit::{all_forms, schema_for, seeded_fixture};
use mnemonic_gui::schema::FlagKind;

#[test]
fn no_fresh_form_sends_a_language() {
    let mut seen = 0;
    for (tab, sub) in all_forms() {
        let Some(flag) = sub.flags.iter().find(|f| f.name == "--language") else { continue };
        seen += 1;
        let argv = assemble_argv(schema_for(tab), sub, &seeded_fixture(tab, sub));
        let argv: Vec<String> = argv.iter().map(|a| a.to_string()).collect();
        assert!(!argv.iter().any(|a| a == "--language"), "{}: {argv:?}", sub.name);
        // A list that sends what it shows starts at nothing.
        if let (FlagKind::Dropdown(names), None) = (&flag.kind, flag.default_value) {
            assert_eq!(names.first(), Some(&""), "{}", sub.name);
        }
    }
    assert!(seen > 10, "{seen}");
}
