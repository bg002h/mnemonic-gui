//! Journey 2026-12-23 i3 and i5: a greyed tab says why and what to do, on
//! hover and to a screen reader; the notice after a pasted secret speaks to
//! the holder.

use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{tab_unavailable_tooltip, AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::channels;
use mnemonic_gui::form::secret_file::LoadKey;
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence;
use mnemonic_gui::schema;
use mnemonic_gui::secrets::paste_warn_modal_text;

const NOTICE: &str = "You pasted a secret. The program passes it to the tool privately, does not \
save it and keeps it out of the command. It is still on the clipboard: copy something else when \
you are done.";
const MS: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";

type Window = Harness<'static, MnemonicGuiApp>;

fn window(state: AppState) -> Window {
    let mut app = MnemonicGuiApp::new_headless(state, None, None);
    app.app_state.active_tab = CliTab::Ms;
    app.active_subcommand.insert(CliTab::Ms, "decode".into());
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(1400.0, 1400.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h
}

fn state() -> AppState {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/pinned/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: Detected::NotFound,
        mt_detect: f("/pinned/mt"),
        me_detect: Detected::Rejected(PathBuf::from("/usr/bin/me")),
        active_tab: CliTab::Ms,
    }
}

#[test]
fn i3_a_greyed_tab_says_why_on_hover_and_by_name() {
    for tab in [CliTab::Mr, CliTab::Me] {
        let mut h = window(state());
        let why = tab_unavailable_tooltip(h.state().app_state.detect_for(tab), tab);
        assert_eq!(h.query_all_by_label_contains(&why).count(), 1, "{tab:?}: not in the name");
        h.query_all_by_label_contains(&format!("{} (not installed)", tab.bin_name()))
            .next()
            .expect("the tab")
            .hover();
        // A tip shows after the pointer has rested.
        for _ in 0..40 {
            h.step();
        }
        assert_eq!(h.query_all_by_label_contains(&why).count(), 2, "{tab:?}: no tip on hover");
    }
}

#[test]
fn i5_the_notice_after_a_pasted_secret() {
    let mut h = window(state());
    let key = LoadKey::new("ms", "decode", "positional:ms1", 0);
    h.ctx.memory_mut(|m| m.request_focus(key.field_id()));
    h.run();
    h.input_mut().events.push(egui::Event::Paste(MS.into()));
    h.run();
    let form = &h.state().form_state["ms:decode"];
    assert!(form.secret_widgets.values().flatten().any(|w: &SecretLineEdit| w.as_string().as_str() == MS));
    assert!(h.query_by_label(paste_warn_modal_text(channels::current_os())).is_some(), "the notice shows");
    // Each half of it, on the text just pasted.
    let sub = schema::ms::SCHEMA.subcommands.iter().find(|s| s.name == "decode").unwrap();
    let plan = channels::plan(&schema::ms::SCHEMA, sub, form, &|_: &str| None, "linux").expect("it runs");
    assert!(!plan.argv.iter().any(|t| t.contains(MS)), "on the command line");
    let (posix, windows) = channels::copy::copy_commands(&schema::ms::SCHEMA, sub, form, &|_: &str| None);
    assert!(!format!("{posix:?}{windows:?}").contains(MS), "in a copied command");
    assert!(!serde_json::to_string(&persistence::redact_for_persistence(form)).unwrap().contains(MS), "saved");
}

#[test]
fn i5_the_notice_speaks_to_the_holder() {
    assert_eq!(paste_warn_modal_text("linux"), NOTICE);
    for os in ["linux", "macos", "windows"] {
        let t = paste_warn_modal_text(os);
        for word in ["FOLLOWUPS", "Zeroizing", "egui", "allocator", "argv", "binary", "API", "undo ring"] {
            assert!(!t.contains(word), "{os}: {word}");
        }
        assert!(t.starts_with("You pasted a secret. "), "{os}");
        assert!(t.ends_with("It is still on the clipboard: copy something else when you are done."), "{os}");
        // Only where secrets go to the tool does the notice say so.
        assert_eq!(t.contains("passes it to the tool privately"), os == "linux", "{os}");
    }
}
