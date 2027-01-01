//! `AppState::detect_all` runs the identity probe on every `$PATH` hit, and a
//! Rejected binary is not an available tab (SPEC_gui_mr_mt_me_tabs §7, §8).
//! One test per process: it sets `PATH` for its whole process (nextest gives each test its own).

use std::os::unix::fs::PermissionsExt;

use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::path_detect::Detected;

#[test]
fn detect_all_rejects_a_foreign_mt_and_the_tab_is_unavailable() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("mt");
    std::fs::write(&p, "#!/bin/sh\necho 'mt-st 1.7'\n").unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    // SAFETY: this binary has one test; nothing else reads PATH concurrently.
    unsafe { std::env::set_var("PATH", d.path()) };
    let st = AppState::detect_all();
    assert_eq!(st.mt_detect, Detected::Rejected(p.clone()));
    assert!(!st.tab_available(CliTab::Mt));
    assert_eq!(st.me_detect, Detected::NotFound);
}
