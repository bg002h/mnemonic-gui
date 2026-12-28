//! Whether the program runs without swap (design/SPEC_gui_one_click_wallet.md
//! §7), on a made-up control group tree.

use mnemonic_gui::no_swap::{guarded_in, swap_is_on};

const OWN: &str = "0::/user.slice/app.scope\n";

/// A tree with `memory.swap.max` = text at each given folder.
fn tree(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("user.slice/app.scope")).unwrap();
    for (folder, text) in files {
        std::fs::write(dir.path().join(folder).join("memory.swap.max"), text).unwrap();
    }
    dir
}

#[test]
fn zero_in_the_own_group() {
    let t = tree(&[("user.slice/app.scope", "0\n")]);
    assert!(guarded_in(OWN, t.path()));
}

#[test]
fn zero_in_a_parent() {
    let t = tree(&[("user.slice", "0\n"), ("user.slice/app.scope", "max\n")]);
    assert!(guarded_in(OWN, t.path()));
}

#[test]
fn max_and_no_file() {
    assert!(!guarded_in(OWN, tree(&[("user.slice/app.scope", "max\n")]).path()));
    assert!(!guarded_in(OWN, tree(&[]).path()));
}

#[test]
fn the_root_itself_is_not_read() {
    let t = tree(&[(".", "0\n")]);
    assert!(!guarded_in(OWN, t.path()));
    assert!(!guarded_in("0::/\n", t.path()));
}

#[test]
fn a_version_1_group_file() {
    let t = tree(&[("user.slice/app.scope", "0\n")]);
    assert!(!guarded_in("12:memory:/user.slice/app.scope\n", t.path()));
}

#[test]
fn a_path_with_two_dots() {
    let t = tree(&[("user.slice", "0\n")]);
    assert!(!guarded_in("0::/user.slice/app.scope/..\n", t.path()));
    assert!(!guarded_in("0::user.slice\n", t.path()));
}

#[test]
fn swap_with_and_without_a_device() {
    let head = "Filename\t\t\t\tType\t\tSize\t\tUsed\t\tPriority\n";
    assert!(!swap_is_on(head));
    assert!(!swap_is_on(""));
    assert!(swap_is_on(&format!("{head}/dev/vdb partition 524284 0 -2\n")));
}
