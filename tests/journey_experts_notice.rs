//! Brian 2026-12-23: the first screen says that the program is for experts and
//! names Refugium Wallet for everyone else, at its top, readable without
//! scrolling at every window size walked.

use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::path_detect::Detected;

const NOTICE: &str = "For experts. This program is a set of forms for the mnemonic command-line tools. To make, use or restore a wallet, use Refugium Wallet instead.";

/// The window sizes of `journey_i1_run_bar`, with its two ways to a small
/// window: a zoom of 150 % and letters half as large again.
const SIZES: &[([f32; 2], f32)] = &[
    ([920.0, 720.0], 1.0),
    ([640.0, 480.0], 1.0),
    ([920.0 / 1.5, 720.0 / 1.5], 1.0),
    ([640.0 / 1.5, 480.0 / 1.5], 1.0),
    ([920.0, 720.0], 1.5),
    ([640.0, 480.0], 1.5),
];

#[test]
fn the_first_screen_says_who_the_program_is_for() {
    for &(size, text) in SIZES {
        let f = |p: &str| Detected::Found(PathBuf::from(p));
        let found = AppState {
            mnemonic_detect: f("/pinned/mnemonic"),
            md_detect: f("/pinned/md"),
            ms_detect: f("/pinned/ms"),
            mk_detect: f("/pinned/mk"),
            mr_detect: f("/pinned/mr"),
            mt_detect: f("/pinned/mt"),
            me_detect: f("/pinned/me"),
            active_tab: CliTab::Mnemonic,
        };
        // No saved state: the screen of a first start.
        let app = MnemonicGuiApp::new_headless(found, None, None);
        let mut h = Harness::builder()
            .with_size(egui::Vec2::from(size))
            .with_max_steps(64)
            .build_state(
                move |ctx, app: &mut MnemonicGuiApp| {
                    ctx.style_mut(|s| {
                        let base = egui::Style::default().text_styles;
                        for (k, f) in &mut s.text_styles {
                            f.size = base[k].size * text;
                        }
                    });
                    app.ui(ctx)
                },
                app,
            );
        h.run();
        let at = |label: &str| h.get_by_label(label).raw_bounds().expect("a place");
        let said = at(NOTICE);
        assert!(
            said.x0 >= 0.0 && said.y0 >= 0.0,
            "{size:?} x{text}: {said:?}"
        );
        assert!(
            said.x1 <= f64::from(size[0]) + 0.5 && said.y1 <= f64::from(size[1]) + 0.5,
            "{size:?} x{text}: not all in the window: {said:?}"
        );
        // Above the tabs, so above everything else.
        assert!(said.y1 <= at("mnemonic-gui").y0 + 0.5, "{size:?} x{text}: not at the top");
    }
}
