//! `ms` warns when nobody chose a wordlist: a card that holds plain entropy
//! names none, and English and Japanese give two wallets. A preset
//! `--language english` tells `ms` that the holder chose, so the warning is
//! gone. A fresh form sends no `--language`; a choice is sent, English too.

use mnemonic_gui::app::CliTab;
use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::form::render_emit::{all_forms, schema_for, seeded_fixture};
use mnemonic_gui::schema::FlagValue;

fn argv(verb: &str, choice: Option<&str>) -> Vec<String> {
    let (tab, sub) = all_forms()
        .into_iter()
        .find(|(t, s)| *t == CliTab::Ms && s.name == verb)
        .expect("the form is there");
    let mut st = seeded_fixture(tab, sub);
    if let Some(c) = choice {
        let row = st.values.iter_mut().find(|(n, _)| n == "--language").expect("the row is there");
        row.1 = FlagValue::Dropdown(c.to_string());
    }
    assemble_argv(schema_for(tab), sub, &st)
        .iter()
        .map(|a| a.to_string())
        .collect()
}

#[test]
fn a_fresh_form_claims_no_wordlist_choice() {
    for verb in ["decode", "derive"] {
        let a = argv(verb, None);
        assert!(!a.iter().any(|x| x == "--language"), "ms {verb}: {a:?}");
    }
}

#[test]
fn a_chosen_wordlist_is_sent_english_too() {
    for verb in ["decode", "derive"] {
        for lang in ["english", "japanese"] {
            let a = argv(verb, Some(lang));
            assert!(a.windows(2).any(|w| w[0] == "--language" && w[1] == lang), "ms {verb}: {a:?}");
        }
    }
}
