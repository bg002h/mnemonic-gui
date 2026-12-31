//! What the runner puts behind the descriptors of a program (§A6).
#![cfg(target_os = "linux")]

use mnemonic_gui::form::channels::RunPlan;
use mnemonic_gui::runner::run_plan;
use zeroize::Zeroizing;

/// What `sh -c <script> <name>` prints with `secret` on descriptor 3 and `first`
/// on stdin. `name` is how the command line names descriptor 3.
fn sh(script: &str, name: &str) -> (Option<i32>, String) {
    let mut p = RunPlan::plain(["/bin/sh", "-c", script, name].map(String::from).to_vec());
    p.stdin = Some(Zeroizing::new(b"first".to_vec()));
    p.fds = vec![(3, Zeroizing::new(b"secret".to_vec()))];
    let r = run_plan(&p).expect("sh starts");
    (r.exit_code, String::from_utf8_lossy(&r.stdout).into_owned())
}

#[test]
fn the_child_reads_its_descriptors() {
    for name in ["phrase=@fd:3", "/dev/fd/3"] {
        assert_eq!(
            sh("cat; cat <&3", name),
            (Some(0), "firstsecret".into()),
            "{name}"
        );
    }
}

#[test]
fn stdin_and_the_descriptor_are_sockets() {
    let kinds = "p=/proc/self/fd; [ -S $p/0 ] && echo socket; [ -S $p/3 ] && echo socket; true";
    assert_eq!(
        sh(kinds, "phrase=@fd:3"),
        (Some(0), "socket\nsocket\n".into())
    );
    // This one is not for `/dev/fd/3`: see the next test.
    assert_eq!(sh(kinds, "/dev/fd/3"), (Some(0), "socket\n".into()));
}

/// `--in /dev/fd/3`: the child opens the path.
#[test]
fn a_descriptor_that_argv_names_by_its_path_can_be_opened() {
    assert_eq!(sh("cat \"$0\"", "/dev/fd/3"), (Some(0), "secret".into()));
}
