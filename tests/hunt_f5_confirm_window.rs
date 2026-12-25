//! Promise hunt 2026-12-24, F5: the confirm window scrolls, and its buttons
//! are in reach however long the command is.
#![cfg(target_os = "linux")]

mod hunt_common;

use egui_kittest::kittest::Queryable;
use hunt_common::{pick, slots, text, window, with_form, Window, A, ABANDON};
use mnemonic_gui::form::slot_editor::SlotSubkey;
use mnemonic_gui::schema::{FlagValue, FormState};

const TITLE: &str = "Confirm secret-bearing run";
const MK1: &str = "mk1pp5nhspqpcqum5dru3eutks2zvzrtp70pm6trteu3ssr0mjvzcsa5rf53k63zcmsnf3z6rfg8rw7dkzpn3glvvquvgpms3re96gd0lngh4st";

fn press(h: &mut Window, label: &str) {
    h.query_all_by_label(label).last().unwrap_or_else(|| panic!("no {label}")).click();
    h.run();
}

/// `verify-bundle` with 14 cards, in the program's own window and others.
#[test]
fn hunt_f5_the_confirm_buttons_are_in_reach() {
    for size in [[1290.0, 980.0], [920.0, 720.0], [640.0, 480.0], [460.0, 320.0]] {
        let mut st = FormState::from_pairs(vec![
            ("--network", pick("signet")),
            ("--scheme", pick("wsh-sortedmulti")),
            ("--multisig-path-family", pick("bip48")),
            ("--threshold", FlagValue::Number(2)),
        ])
        .with_slots(slots(&[(0, SlotSubkey::Xpub, A), (1, SlotSubkey::Phrase, ABANDON)]));
        st.values.extend((0..14).map(|_| ("--mk1".to_string(), text(MK1))));
        let mut h = window("verify-bundle", with_form("mnemonic:verify-bundle", st), size);
        press(&mut h, "Run");
        h.run_steps(5);
        assert!(h.query_by_label(TITLE).is_some(), "{size:?}: no question");
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size.into());
        for label in ["Run", "Cancel"] {
            let r = h.query_all_by_label(label).last().unwrap().raw_bounds().unwrap();
            let r = egui::Rect::from_min_max(
                egui::pos2(r.x0 as f32, r.y0 as f32),
                egui::pos2(r.x1 as f32, r.y1 as f32),
            );
            assert!(screen.contains_rect(r), "{size:?}: {label} is at {r:?}");
        }
        press(&mut h, "Cancel");
        assert!(h.query_by_label(TITLE).is_none(), "{size:?}: Cancel");
    }
}

/// The last line of the list can be read: the wheel moves it into the window.
#[test]
fn hunt_f5_the_list_scrolls_to_its_end() {
    let mut st = FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--scheme", pick("wsh-sortedmulti")),
        ("--multisig-path-family", pick("bip48")),
        ("--threshold", FlagValue::Number(2)),
    ])
    .with_slots(slots(&[(0, SlotSubkey::Xpub, A), (1, SlotSubkey::Phrase, ABANDON)]));
    st.values.extend((0..14).map(|_| ("--mk1".to_string(), text(MK1))));
    let mut h = window("verify-bundle", with_form("mnemonic:verify-bundle", st), [920.0, 720.0]);
    press(&mut h, "Run");
    h.run_steps(5);
    let last = |h: &Window| h.get_by_label("Secrets:").raw_bounds().unwrap().y1;
    let buttons = |h: &Window| h.query_all_by_label("Cancel").last().unwrap().raw_bounds().unwrap().y0;
    assert!(last(&h) > buttons(&h), "the list is longer than its window");
    h.input_mut().events.push(egui::Event::PointerMoved(egui::pos2(460.0, 360.0)));
    h.run();
    h.input_mut().events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -5000.0),
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(30);
    assert!(last(&h) <= buttons(&h), "{} is not above {}", last(&h), buttons(&h));
}
