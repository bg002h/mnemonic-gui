//! Exit badges for the mr, mt and me tabs (spec §8): the shared legend means
//! each binary's root `--help` is classified Bits; 16 alone is amber
//! "Corrected" (never green); `me` invalid input is 2 (red).

use mnemonic_gui::cli_version::probe_scheme;
use mnemonic_gui::exit_badge::{classify, BadgeKind, CodeScheme};
use std::time::Duration;

fn bin(var: &str, name: &str) -> Option<String> {
    match std::env::var(var) {
        Ok(v) => Some(v),
        Err(_) if which(name) => Some(name.to_string()),
        Err(_) => {
            eprintln!("tabs_exit_badge: SKIP {name}: {var} unset and not on PATH");
            None
        }
    }
}

fn which(name: &str) -> bool {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|d| d.join(name).is_file()))
        .unwrap_or(false)
}

#[test]
fn real_mt_me_mr_root_help_is_classified_bits() {
    let mut checked = 0;
    for (var, name) in [("MT_BIN", "mt"), ("ME_BIN", "me"), ("MR_BIN", "mr")] {
        let Some(b) = bin(var, name) else { continue };
        let s = probe_scheme(&b, Duration::from_secs(10));
        assert_eq!(s, CodeScheme::Bits, "{name} ({b})");
        checked += 1;
    }
    // MT_BIN set (CI and the local gate): mt and me must both be checked. mr must
    // be checked too unless it is absent (MR_BIN unset and not on PATH): CI cannot
    // install mr (mnemonic-refugium is private), so that leg skipped, visibly, above.
    if std::env::var_os("MT_BIN").is_some() {
        let mr = usize::from(std::env::var_os("MR_BIN").is_some() || which("mr"));
        assert_eq!(checked, 2 + mr, "MT_BIN is set: mt and me (and mr when present) must be checked");
    }
}

#[test]
fn mr_repair_exit_16_is_amber_corrected_never_green() {
    let argv: Vec<String> = ["mr", "repair"].iter().map(|s| s.to_string()).collect();
    let b = classify(&argv, Some(16), None, &CodeScheme::Bits);
    assert_eq!(b.kind, BadgeKind::Corrected);
    assert_ne!(b.kind, BadgeKind::Repaired);
}

#[test]
fn me_invalid_input_exit_2_is_red() {
    let argv: Vec<String> = ["me", "ndef"].iter().map(|s| s.to_string()).collect();
    let b = classify(&argv, Some(2), None, &CodeScheme::Bits);
    assert_eq!(b.kind, BadgeKind::Failed);
    assert!(b.text.contains("is invalid"), "{}", b.text);
}
