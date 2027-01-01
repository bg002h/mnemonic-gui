//! Journey 2026-12-23 i8 and i9: a text box keeps the keyboard when what is
//! typed into it rearranges the form, and the md template and key boxes show
//! an example.

use std::path::PathBuf;

use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::flag_defaults::default_flag_value_for_flag;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::schema::{self, FlagKind, FormState, Schema, SubcommandSchema};

const TEMPLATE: &str = "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))";
const KEY: &str = "@0=xpub... : the number is the key's place in the template";

fn found() -> AppState {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/pinned/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: f("/pinned/mr"),
        mt_detect: f("/pinned/mt"),
        me_detect: f("/pinned/me"),
        active_tab: CliTab::Mnemonic,
    }
}

fn schemas() -> [(CliTab, &'static Schema); 7] {
    [
        (CliTab::Mnemonic, &schema::mnemonic::SCHEMA),
        (CliTab::Md, &schema::md::SCHEMA),
        (CliTab::Ms, &schema::ms::SCHEMA),
        (CliTab::Mk, &schema::mk::SCHEMA),
        (CliTab::Mr, &schema::mr::SCHEMA),
        (CliTab::Mt, &schema::mt::SCHEMA),
        (CliTab::Me, &schema::me::SCHEMA),
    ]
}

/// The form with one empty row in every repeating field.
fn one_row_each(s: &SubcommandSchema) -> FormState {
    let mut st = FormState::default();
    for f in s.flags {
        if f.repeating && !matches!(f.kind, FlagKind::Dropdown(_)) && !mnemonic_gui::secrets::flag_is_secret(f) {
            st.values.push((f.name.into(), default_flag_value_for_flag(f)));
        }
    }
    st
}

fn window(tab: CliTab, sub: &str, st: FormState) -> Harness<'static, MnemonicGuiApp> {
    let mut app = MnemonicGuiApp::new_headless(found(), None, None);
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

const BOXES: [Role; 3] = [Role::TextInput, Role::MultilineTextInput, Role::PasswordInput];

/// What the boxes hold, in drawing order.
fn boxes(h: &Harness<'_, MnemonicGuiApp>) -> Vec<String> {
    let mut out = Vec::new();
    for role in BOXES {
        out.extend(h.query_all_by_role(role).map(|n| n.value().unwrap_or_default()));
    }
    out
}

/// Type into the `n`th box as a person does: click once, then type.
fn typed(h: &mut Harness<'_, MnemonicGuiApp>, n: usize, text: &str) {
    let mut left = n;
    for role in BOXES {
        let of_role = h.query_all_by_role(role).count();
        if left < of_role {
            h.query_all_by_role(role).nth(left).unwrap().focus();
            break;
        }
        left -= of_role;
    }
    h.run();
    for c in text.chars() {
        h.input_mut().events.push(egui::Event::Text(c.to_string()));
        h.run();
    }
}

/// Every text box of every form takes two letters after one click.
#[test]
fn i8_every_box_keeps_the_keyboard_while_the_form_moves() {
    let (mut walked, mut greyed) = (0, 0);
    let mut bad = Vec::new();
    for (tab, sch) in schemas() {
        for s in sch.subcommands {
            let n = boxes(&window(tab, s.name, one_row_each(s))).len();
            for i in 0..n {
                let mut h = window(tab, s.name, one_row_each(s));
                // A box the form has greyed out takes no letter at all.
                let mut roles = BOXES.iter().flat_map(|r| h.query_all_by_role(*r));
                if roles.nth(i).is_some_and(|n| n.is_disabled()) {
                    greyed += 1;
                    continue;
                }
                drop(roles);
                let before = boxes(&h);
                typed(&mut h, i, "78");
                walked += 1;
                let after = boxes(&h);
                // A password box shows two dots for the two letters.
                let holds = |v: &String| v.contains("78") || v.chars().count() == 2 && !v.contains(['7', '8']);
                if after.iter().filter(|v| holds(v)).count() <= before.iter().filter(|v| holds(v)).count() {
                    bad.push(format!("{} {} box {i}: {after:?}", sch.cli_name, s.name));
                }
            }
        }
    }
    assert!(walked > 300 && greyed < 20, "walked {walked}, greyed out {greyed}");
    assert!(bad.is_empty(), "{} of {walked}:\n{}", bad.len(), bad.join("\n"));
}

/// The tree builder's boxes, which only the tree draws.
#[test]
fn i8_the_tree_boxes_keep_the_keyboard() {
    use mnemonic_gui::form::tree_model::{TreeNode, TreeState};
    for (kind, least) in [("pk", 1), ("sha256", 1), ("multi", 2)] {
        let st = || {
            let mut ts = TreeState::fresh();
            ts.enabled = true;
            ts.root = TreeNode { kind: kind.into(), ..Default::default() };
            if kind == "multi" {
                ts.root.keys = vec![String::new(), String::new()];
            }
            ts.recompute_next_id();
            FormState { tree: Some(ts), ..Default::default() }
        };
        let n = boxes(&window(CliTab::Mnemonic, "build-descriptor", st())).len();
        assert!(n >= least, "{kind}: {n} boxes");
        for i in 0..n {
            let mut h = window(CliTab::Mnemonic, "build-descriptor", st());
            typed(&mut h, i, "78");
            assert!(boxes(&h).iter().any(|v| v.contains("78")), "{kind} box {i}: {:?}", boxes(&h));
        }
    }
}

/// Every text the last frame painted.
fn painted(h: &Harness<'_, MnemonicGuiApp>) -> String {
    fn walk(s: &egui::Shape, out: &mut String) {
        match s {
            egui::Shape::Text(t) => {
                out.push_str(t.galley.text());
                out.push('\n');
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = String::new();
    for c in &h.output().shapes {
        walk(&c.shape, &mut out);
    }
    out
}

#[test]
fn i9_the_md_template_and_key_boxes_show_an_example() {
    let md = &schema::md::SCHEMA;
    let mut seen = 0;
    for s in md.subcommands {
        let template = s.flags.iter().any(|f| f.name == "--template")
            || s.positional_args.iter().any(|p| p.name == "template");
        let key = s.flags.iter().any(|f| f.name == "--key");
        let mut h = window(CliTab::Md, s.name, FormState::default());
        let text = painted(&h);
        assert_eq!(text.contains(TEMPLATE), template, "{} template", s.name);
        assert_eq!(text.contains(KEY), key, "{} --key", s.name);
        seen += usize::from(template) + usize::from(key);
        // Typed text takes the example's place, and nothing of it is sent.
        if s.name == "encode" {
            let i = boxes(&h).len() - 1;
            typed(&mut h, i, "wpkh");
            assert!(!painted(&h).contains(TEMPLATE));
        }
    }
    assert!(seen >= 8, "encode, verify, address and descriptor have both: {seen}");
}
