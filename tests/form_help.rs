use mnemonic_gui::schema::{mk, mnemonic, mr, Schema};
fn help(schema: &Schema, sub: &str, flag: &str) -> &'static str {
    schema
        .subcommands
        .iter()
        .find(|s| s.name == sub)
        .unwrap()
        .flags
        .iter()
        .find(|f| f.name == flag)
        .unwrap()
        .help
}
#[test]
fn restore_time_is_conditional() {
    assert!(help(&mnemonic::SCHEMA, "restore", "--accept-search-time")
        .contains("when a multisig search runs"));
}
#[test]
fn export_family_explains_the_choice() {
    let h = help(&mnemonic::SCHEMA, "export-wallet", "--multisig-path-family");
    assert!(h.contains("bip48") && h.contains("bip87") && !h.contains("seeds"));
}
#[test]
fn repair_explains_file_input() {
    let h = help(&mnemonic::SCHEMA, "repair", "--mt1");
    assert!(h.contains("--in FILE") && !h.contains("positionals"));
}
#[test]
fn from_md1_set_distinguishes_paths_from_cards() {
    assert!(help(&mk::SCHEMA, "encode", "--from-md1-set").contains("paste"));
}
#[test]
fn network_help_matches_the_form() {
    let flags = mr::SCHEMA
        .subcommands
        .iter()
        .flat_map(|s| s.flags)
        .filter(|f| f.name == "--network")
        .collect::<Vec<_>>();
    assert_eq!(flags.len(), 10);
    for f in flags {
        let mnemonic_gui::schema::FlagKind::Dropdown(opts) = &f.kind else {
            panic!("network dropdown")
        };
        assert!(mnemonic_gui::schema::starts_unchosen(opts, f.default_value));
        assert!(f.help.contains("no preset"));
    }
}

#[test]
fn input_file_help_distinguishes_literal_dash() {
    for schema in [&mnemonic_gui::schema::md::SCHEMA, &mk::SCHEMA] {
        for sub in schema.subcommands {
            for flag in sub.flags {
                if matches!(flag.name, "--in" | "--verify-against" | "--from-md1-set") {
                    assert!(flag.help.contains("./-"), "{} {}", sub.name, flag.name);
                }
            }
        }
        assert!(help(schema, "encode", "--out").contains("Leave the field empty"));
    }
}
