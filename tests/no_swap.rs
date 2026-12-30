//! Whether the program runs without swap (design/SPEC_gui_one_click_wallet.md
//! §7), on a made-up control group tree.

use mnemonic_gui::no_swap::{can_forbid_swap, first_pid_space, guarded_in, swap_is_on};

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
    assert!(first_pid_space("pid:[4026531836]"));
    assert!(!first_pid_space("pid:[4026532302]"));
    assert!(!first_pid_space(""));
}

/// The program, with a `busctl` of ours first on `PATH` that notes in `dir`
/// that it was asked, and fails. `MNEMONIC_GUI_BIN` is for a copy of this test
/// run where the build folder is not.
#[cfg(target_os = "linux")]
fn program(dir: &std::path::Path) -> std::process::Command {
    use std::os::unix::fs::PermissionsExt;
    let busctl = dir.join("busctl");
    std::fs::write(&busctl, "#!/bin/sh\n: > \"$(dirname \"$0\")/asked\"\nexit 1\n").unwrap();
    std::fs::set_permissions(&busctl, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut all = vec![dir.to_path_buf()];
    all.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    let program = std::env::var_os("MNEMONIC_GUI_BIN")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_mnemonic-gui").into());
    let mut command = std::process::Command::new(program);
    command
        .env("PATH", std::env::join_paths(all).unwrap())
        .env_remove("MNEMONIC_GUI_SWAP_TRIED");
    command
}

#[cfg(target_os = "linux")]
#[test]
fn version_does_not_ask_systemd() {
    let dir = tempfile::tempdir().unwrap();
    let done = program(dir.path()).arg("--version").output().unwrap();
    assert!(done.status.success());
    assert!(!dir.path().join("asked").exists());
}

/// Without a display the program opens no window and ends by itself.
#[cfg(target_os = "linux")]
#[test]
fn a_normal_start_asks_systemd() {
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    let controllers = std::fs::read_to_string("/sys/fs/cgroup/cgroup.controllers");
    let link = std::fs::read_link("/proc/self/ns/pid");
    let why = if mnemonic_gui::no_swap::guarded() {
        Some("this test already runs without swap")
    } else if !controllers.is_ok_and(|c| can_forbid_swap(&c)) {
        Some("no memory controller")
    } else if !link.is_ok_and(|l| l.to_str().is_some_and(first_pid_space)) {
        Some("not in the first process-number space")
    } else {
        None
    };
    if let Some(why) = why {
        eprintln!("not run: {why}");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let mut command = program(dir.path());
    for name in ["HOME", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"] {
        command.env(name, dir.path());
    }
    for name in ["DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET"] {
        command.env_remove(name);
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let until = Instant::now() + Duration::from_secs(30);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= until {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the program did not end");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(dir.path().join("asked").exists());
}
