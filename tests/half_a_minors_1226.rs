//! Half A of the pre-release review 2026-12-25: its Minors.

use mnemonic_gui::form::render_emit::all_forms;
use mnemonic_gui::form::widget::no_folder_note;
use mnemonic_gui::schema::{FlagKind, NumberMax};

/// The pinned programs refuse outside these (each run by hand, 2026-12-26).
#[test]
fn number_fields_are_no_wider_than_the_program() {
    for (cli, sub, flag, low, high) in [
        ("md", "address", "--count", 1, 1_000),
        ("mr", "member", "--next", 1, 2_147_482),
        ("mr", "address", "--index", 0, 2_147_483_647),
    ] {
        let (_, form) = all_forms()
            .into_iter()
            .find(|(t, s)| t.bin_name() == cli && s.name == sub)
            .unwrap();
        let f = form.flags.iter().find(|f| f.name == flag).unwrap();
        let FlagKind::Number { min, max: NumberMax::Static(max) } = f.kind else {
            panic!("{sub} {flag}: not a static number");
        };
        assert_eq!((min, max), (low, high), "{cli} {sub} {flag}");
    }
}

#[test]
fn a_file_name_without_a_folder_says_where_it_goes() {
    let cwd = std::env::current_dir().unwrap();
    let note = format!("No folder given: the file goes to {}.", cwd.display());
    assert_eq!(no_folder_note("wallet.json"), Some(note));
    for placed in ["", "-", "./wallet.json", "/a/wallet.json", "a/wallet.json"] {
        assert_eq!(no_folder_note(placed), None, "{placed}");
    }
}
