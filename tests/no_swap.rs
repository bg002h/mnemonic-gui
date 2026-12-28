//! Whether the program runs without swap (design/SPEC_gui_one_click_wallet.md
//! §7), on a made-up control group tree.

use mnemonic_gui::no_swap::{can_forbid_swap, guarded_in, own_pid_space, swap_is_on};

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

#[test]
fn the_memory_controller_is_needed() {
    assert!(can_forbid_swap("cpuset cpu io memory pids\n"));
    assert!(!can_forbid_swap("cpu io pids\n"));
    assert!(!can_forbid_swap("memory_x\n"));
}

#[test]
fn a_process_number_of_a_container() {
    assert!(own_pid_space("Name:\tx\nNSpid:\t4711\n"));
    assert!(own_pid_space("Name:\tx\n"));
    assert!(!own_pid_space("Name:\tx\nNSpid:\t4711\t12\n"));
}

#[cfg(target_os = "linux")]
#[test]
fn version_does_not_ask_systemd() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let busctl = dir.path().join("busctl");
    std::fs::write(&busctl, "#!/bin/sh\n: > \"$(dirname \"$0\")/asked\"\n").unwrap();
    std::fs::set_permissions(&busctl, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut all = vec![dir.path().to_path_buf()];
    all.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    let done = std::process::Command::new(env!("CARGO_BIN_EXE_mnemonic-gui"))
        .arg("--version")
        .env("PATH", std::env::join_paths(all).unwrap())
        .env_remove("MNEMONIC_GUI_SWAP_TRIED")
        .output()
        .unwrap();
    assert!(done.status.success());
    assert!(!dir.path().join("asked").exists());
}
