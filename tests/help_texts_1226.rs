//! Help texts that were false against the pinned programs, and two small faults
//! of the forms beside them (pre-release review 2026-12-25, halves A and B).

use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::form::render_emit::{all_forms, schema_for, seeded_fixture};
use mnemonic_gui::schema::{FlagValue, FormState, SubcommandSchema};

fn form(cli: &str, sub: &str) -> (mnemonic_gui::app::CliTab, &'static SubcommandSchema) {
    all_forms()
        .into_iter()
        .find(|(t, s)| t.bin_name() == cli && s.name == sub)
        .unwrap_or_else(|| panic!("no form {cli} {sub}"))
}

fn help(cli: &str, sub: &str, flag: &str) -> &'static str {
    let f = form(cli, sub).1.flags.iter().find(|f| f.name == flag);
    f.unwrap_or_else(|| panic!("no {cli} {sub} {flag}")).help
}

#[test]
fn a_public_nostr_field_never_asks_for_the_secret_key() {
    let pubkey = help("mnemonic", "nostr", "--pubkey");
    assert!(!pubkey.contains("nsec or npub"), "{pubkey}");
    assert!(pubkey.contains("Never an `nsec` here"), "{pubkey}");
    for flag in ["--secret", "--secret-file"] {
        let h = help("mnemonic", "nostr", flag);
        assert!(h.contains("nsec1") && !h.contains("BIP-39") && !h.contains("xprv"), "{h}");
    }
    let title = form("mnemonic", "nostr").1.human_name;
    assert_eq!(title, "Nostr (addresses for an npub/nsec key)");
}

#[test]
fn help_texts_say_what_the_programs_do() {
    for (cli, sub, flag, says, never) in [
        ("mnemonic", "restore", "--md1", "wsh, sh(wsh) and taproot policies", "sh(wsh) only"),
        ("mnemonic", "word-card", "--raid", "Recovery plates for a set of 2 or more", "split the card"),
        ("md", "compose", "--scheme", "`older1` locks the FIRST (primary) tier", ""),
        ("mnemonic", "compare-cost", "--descriptor", "single-leaf `tr(IK, {M})`", "deferred"),
        ("mnemonic", "import-wallet", "--network", "a contradiction is refused (exit 8)", "Re-bind"),
        ("mr", "export", "--child", "child plate reads.", "try-seatings"),
    ] {
        let h = help(cli, sub, flag);
        assert!(h.contains(says), "{sub} {flag}: {h}");
        assert!(never.is_empty() || !h.contains(never), "{sub} {flag}: {h}");
    }
}

#[test]
fn no_help_of_xpub_search_or_import_wallet_points_at_a_greyed_box() {
    let mut seen = 0;
    for (_, sub) in all_forms() {
        if !(sub.name.starts_with("xpub-search") || sub.name == "import-wallet") {
            continue;
        }
        for f in sub.flags {
            seen += 1;
            let h = f.help;
            assert!(!(h.contains("prefer --") && h.contains("-stdin")), "{} {}: {h}", sub.name, f.name);
            assert!(!h.contains("argv"), "{} {}: {h}", sub.name, f.name);
        }
    }
    assert!(seen > 20, "{seen}");
}

#[test]
fn dice_sides_is_sent_for_dice_only() {
    let (tab, sub) = form("mnemonic", "derive-child");
    for (application, sent) in [("bip39", false), ("dice", true)] {
        let mut st = seeded_fixture(tab, sub);
        set(&mut st, "--application", FlagValue::Dropdown(application.into()));
        set(&mut st, "--dice-sides", FlagValue::Number(6));
        let argv = assemble_argv(schema_for(tab), sub, &st);
        assert_eq!(argv.iter().any(|a| a.to_string() == "--dice-sides"), sent, "{application}");
    }
}

fn set(st: &mut FormState, name: &str, value: FlagValue) {
    match st.values.iter_mut().find(|(n, _)| n == name) {
        Some(row) => row.1 = value,
        None => st.values.push((name.into(), value)),
    }
}

#[test]
fn two_stdin_names_the_space_that_is_the_reason() {
    use mnemonic_gui::form::channels::plan;
    use mnemonic_gui::form::secret_model::SecretLineEdit;
    let (tab, sub) = form("ms", "derive");
    let mut st = FormState::default();
    let phrase = format!("{}about", "abandon ".repeat(11));
    for (flag, value) in [("--phrase", phrase.as_str()), ("--passphrase", "x ")] {
        let row = vec![SecretLineEdit::from_text(value)];
        st.secret_widgets.insert(flag.into(), row);
    }
    let no = plan(schema_for(tab), sub, &st, &|_| None, "linux").expect_err("two-stdin");
    let no = no.to_string();
    assert!(no.contains("two-stdin"), "{no}");
    assert!(no.contains("a space or a line end at its start or end"), "{no}");
}
