//! Journey 2026-12-23 i4, i7 and m9: a copied card goes back into the program.
//! Several pasted lines are several values, one for each line.

use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::card_intake_widget::row_id;
use mnemonic_gui::form::secret_file::LoadKey;
use mnemonic_gui::form::widget::text_box_id;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::schema::{self, FlagValue, FormState};

const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const MK1: [&str; 2] = [
    "mk1qprsqhpqqsq3cqtsleeutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qp3yxg3dpe854wq4",
    "mk1qprsqhpp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nwa2n977sw6zh34rma0nh",
];
const MD1: [&str; 3] = [
    "md1fgdxlpqpqpm6jzzqqvqpdqw0za5zs4gyy55aq4vsmnhy4s6wyaypu34c7raqu8np",
    "md1fgdxlpqf2zcgefcpupmel75q5435j7seugaj5jr7qyur6vt76es5cdeyrq7zdy0d",
    "md1fgdxlpq3xa2dk8vwpj7gx74hwqxqdp083jehp5tdrfa0n5zdfkqcdlrvnh5r62jn",
];

type Window = Harness<'static, MnemonicGuiApp>;

fn window(tab: CliTab, sub: &str, st: FormState) -> Window {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    let state = AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/pinned/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: f("/pinned/mr"),
        mt_detect: f("/pinned/mt"),
        me_detect: f("/pinned/me"),
        active_tab: tab,
    };
    let mut app = MnemonicGuiApp::new_headless(state, None, None);
    app.app_state.active_tab = tab;
    app.active_subcommand.insert(tab, sub.to_string());
    app.form_state.insert(format!("{}:{sub}", tab.bin_name()), st);
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 2400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h
}

fn paste(h: &mut Window, id: egui::Id, text: &str) {
    h.ctx.memory_mut(|m| m.request_focus(id));
    h.run();
    h.input_mut().events.push(egui::Event::Paste(text.to_string()));
    h.run();
}

fn form<'a>(h: &'a Window, key: &str) -> &'a FormState {
    &h.state().form_state[key]
}

fn texts(st: &FormState, flag: &str) -> Vec<String> {
    st.values
        .iter()
        .filter(|(k, _)| k == flag)
        .map(|(_, v)| match v {
            FlagValue::Text(s) => s.clone(),
            _ => panic!("{flag} is no text"),
        })
        .collect()
}

fn secrets(st: &FormState, key: &str) -> Vec<String> {
    st.secret_widgets.get(key).map_or(Vec::new(), |rows| rows.iter().map(|r| r.as_string().to_string()).collect())
}

#[test]
fn i7_pasted_lines_become_rows_of_a_positional() {
    for (tab, sub, name, cards) in [
        (CliTab::Mk, "decode", "mk1-strings", &MK1[..]),
        (CliTab::Md, "decode", "strings", &MD1[..]),
        (CliTab::Md, "address", "phrases", &MD1[..]),
    ] {
        let mut h = window(tab, sub, FormState::default());
        let key = format!("{}:{sub}", tab.bin_name());
        // As a copied terminal shows it: a break after each, and an empty line.
        paste(&mut h, text_box_id(tab.bin_name(), sub, name, None), &format!("{}\n\n", cards.join("\r\n")));
        assert_eq!(form(&h, &key).positionals, cards, "{key}");
        assert!(h.query_by_label_contains(&format!("Pasted {} rows", cards.len())).is_some(), "{key}");
    }
}

#[test]
fn i7_pasted_lines_become_rows_of_a_flag() {
    let st = FormState::from_pairs(vec![
        ("--mk1", FlagValue::Text(String::new())),
        ("--mk1", FlagValue::Text("mk1last".into())),
    ]);
    let mut h = window(CliTab::Mnemonic, "inspect", st);
    paste(&mut h, text_box_id("mnemonic", "inspect", "--mk1", Some(0)), &MK1.join("\n"));
    assert_eq!(texts(form(&h, "mnemonic:inspect"), "--mk1"), [MK1[0], MK1[1], "mk1last"]);
}

/// The groups of a card stay together, and typed text is not lost: a paste
/// into a filled row goes into new rows after it.
#[test]
fn i7_nothing_is_split_at_a_space_and_nothing_typed_is_lost() {
    let st = FormState::from_pairs(vec![("--md1", FlagValue::Text("md1typed".into()))]);
    let mut h = window(CliTab::Mnemonic, "inspect", st);
    paste(&mut h, text_box_id("mnemonic", "inspect", "--md1", Some(0)), "md1fg dxlpq\nmd1fg dxlp3\n");
    assert_eq!(texts(form(&h, "mnemonic:inspect"), "--md1"), ["md1typed", "md1fg dxlpq", "md1fg dxlp3"]);
}

/// m9: the whole result of a bundle goes into the Cards box; its comment lines
/// stay out, and the window says which.
#[test]
fn m9_a_copied_bundle_goes_into_the_cards_box() {
    let bundle = format!(
        "# ms1 (entropy, BCH-checksummed)\n{MS1}\n\n# mk1 (xpub, BCH-checksummed)\n{}\n{}\n\n# md1 (template)\n{}\n",
        MK1[0], MK1[1], MD1[0]
    );
    let mut h = window(CliTab::Mnemonic, "verify-bundle", FormState::default());
    paste(&mut h, row_id("mnemonic", "verify-bundle", 0), &bundle);
    let key = mnemonic_gui::form::card_intake::INTAKE_KEY;
    assert_eq!(secrets(form(&h, "mnemonic:verify-bundle"), key), [MS1, MK1[0], MK1[1], MD1[0]]);
    let note = "Pasted 4 rows, one for each line. Left out, not a card: \"# ms1 (entropy, BCH-checksummed)\", \
                \"# mk1 (xpub, BCH-checksummed)\", \"# md1 (template)\".";
    assert!(h.query_by_label(note).is_some());
    // The sorter takes them as they are, and the seed card stays in its private field.
    h.get_by_label(mnemonic_gui::form::card_intake_widget::SORT_LABEL).click();
    h.run();
    let st = form(&h, "mnemonic:verify-bundle");
    assert_eq!(secrets(st, "--ms1"), [MS1]);
    assert_eq!(texts(st, "--mk1"), MK1);
    assert_eq!(texts(st, "--md1"), [MD1[0]]);
}

#[test]
fn i7_pasted_shares_become_secret_rows() {
    let shares = ["ms12namea320zyxwvutsrqpnmlkjhgfedcaxrpp870hkkqrm", "ms12namecacdefghjklmnpqrstuvwxyz023ftr2gdzmpy6pn"];
    let mut h = window(CliTab::Ms, "combine", FormState::default());
    let id = LoadKey::new("ms", "combine", "positional:shares", 0).field_id();
    paste(&mut h, id, &format!("{}\n", shares.join("\n")));
    let st = form(&h, "ms:combine");
    assert_eq!(secrets(st, "positional:shares"), shares);
    // Never in the public values, whatever the number of rows.
    assert!(st.values.iter().all(|(_, v)| !format!("{v:?}").contains("ms12name")));
    assert!(st.positionals.is_empty());
}

/// i4: one card with its line break, as a terminal copies it.
#[test]
fn i4_a_seed_card_with_its_line_break_pastes_clean() {
    let mut h = window(CliTab::Ms, "verify", FormState::default());
    let id = LoadKey::new("ms", "verify", "positional:ms1", 0).field_id();
    paste(&mut h, id, &format!("{MS1}\n"));
    assert_eq!(secrets(form(&h, "ms:verify"), "positional:ms1"), [MS1]);
}

/// A card of mr in chunks is ONE value of `--card` (the tool's own rule).
#[test]
fn i7_the_chunks_of_an_mr_card_stay_one_value() {
    let st = FormState::from_pairs(vec![("--card", FlagValue::Text(String::new()))]);
    let mut h = window(CliTab::Mr, "decode", st);
    paste(&mut h, text_box_id("mr", "decode", "--card", Some(0)), "# a comment\nmr1qqqq\nmr1pppp\n");
    assert_eq!(texts(form(&h, "mr:decode"), "--card"), ["mr1qqqq mr1pppp"]);
}

/// A field that also takes other things than cards drops nothing.
#[test]
fn i7_comments_go_only_where_a_field_takes_cards_only() {
    use mnemonic_gui::form::card_paste::card_rows;
    assert!(card_rows("mk decode", "<mk1-strings>").unwrap().cards_only);
    assert!(card_rows("mnemonic inspect", "--ms1").unwrap().cards_only);
    assert!(!card_rows("mr export", "--keys").unwrap().cards_only);
    assert!(!card_rows("mr lost-or-stolen", "<mr1 strings and ITEMs>").unwrap().cards_only);
    assert!(card_rows("mnemonic seed-xor-combine", "--share").is_none(), "seed words are no card");
    assert!(card_rows("mnemonic verify-message", "--message").is_none());
}

/// The one box of a repeating public positional grows; more than one public
/// positional on a form would share its values.
#[test]
fn i7_a_form_has_at_most_one_public_positional() {
    for sch in [
        &schema::mnemonic::SCHEMA,
        &schema::md::SCHEMA,
        &schema::ms::SCHEMA,
        &schema::mk::SCHEMA,
        &schema::mr::SCHEMA,
        &schema::mt::SCHEMA,
        &schema::me::SCHEMA,
    ] {
        for s in sch.subcommands {
            assert!(s.positional_args.iter().filter(|p| !p.secret).count() <= 1, "{} {}", sch.cli_name, s.name);
        }
    }
}
