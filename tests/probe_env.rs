//! A program not yet checked gets none of the GUI's environment but what it
//! needs to find its own files (`prerelease-gui-b-n6-probe-environment`).
#![cfg(target_os = "linux")]

use std::os::unix::fs::PermissionsExt;

#[test]
fn no_probe_hands_its_environment_to_the_program() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("mnemonic");
    let seen = d.path().join("seen");
    let script = format!(
        "#!/bin/sh\nenv >> '{}'\nif [ \"$1\" = --version ]; then echo mnemonic 99.0.0; exit; fi\n\
         echo '{{\"cli\":\"mnemonic\",\"version\":1,\"subcommands\":[]}}'\n",
        seen.display()
    );
    std::fs::write(&p, script).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::env::set_var("MNEMONIC_BIN", &p);
    std::env::set_var("GUI_CANARY", "canary-in-the-environment");
    for probe in ["identity", "flag names", "defaults"] {
        let _ = std::fs::remove_file(&seen);
        match probe {
            "identity" => drop(mnemonic_gui::identity::probe("mnemonic", &p)),
            "flag names" => drop(mnemonic_gui::schema_check::json_flag_names("mnemonic", "bundle")),
            _ => drop(mnemonic_gui::schema_check::json_flag_defaults("mnemonic", "bundle")),
        }
        let env = std::fs::read_to_string(&seen).expect(probe);
        assert!(env.contains("PATH="), "{probe}");
        // The environment is never printed: a failing run would log it.
        assert!(!env.contains("canary"), "{probe}: the environment reached the program");
    }
}
