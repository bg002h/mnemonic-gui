//! Schema-mirror invariant test (SPEC §11).
//!
//! For each (CLI, subcommand) listed in the in-process `Schema`, take the
//! upstream flag-name set from `<cli> gui-schema`
//! (`schema_check::json_flag_names`) and assert set-equality with the
//! schema's flag-name set. A `gui-schema` that fails or lacks a mirrored
//! subcommand fails the test: there is no `--help` fallback (dead-code
//! sweep G6).
//!
//! Binary lookup: `<CLI_uppercase>_BIN` env var (e.g. `MNEMONIC_BIN`) wins;
//! otherwise the literal binary name is invoked through `$PATH`.

use std::collections::BTreeSet;
use std::process::Command;

use mnemonic_gui::schema;
use mnemonic_gui::schema_check::VisibilityProjection;

/// Resolve the binary name. `MNEMONIC_BIN` etc. override $PATH.
fn resolve_bin(cli_name: &str) -> String {
    let env_var = format!("{}_BIN", cli_name.to_ascii_uppercase().replace('-', "_"));
    std::env::var(&env_var).unwrap_or_else(|_| cli_name.to_string())
}

fn schema_flag_names(sub: &schema::SubcommandSchema) -> BTreeSet<String> {
    sub.flags.iter().map(|f| f.name.to_string()).collect()
}

fn assert_schema_matches_gui_schema(schema: &schema::Schema) {
    let bin = resolve_bin(schema.cli_name);
    for sub in schema.subcommands {
        let from_schema = schema_flag_names(sub);
        let from_upstream = mnemonic_gui::schema_check::json_flag_names(schema.cli_name, sub.name)
            .unwrap_or_else(|| {
                panic!(
                    "schema-mirror: no flag set for `{cli} {sub}` from `{bin} gui-schema`; run `{bin} gui-schema` to see why. If it fails or prints no JSON, put the pinned {cli} (pinned-upstream.toml) first on PATH or set {CLI}_BIN. If its JSON has no `{sub}`, the pinned {cli} does not offer that subcommand to GUIs: fix or remove the `{sub}` entry in src/schema/{cli}.rs. This gate has no `--help` fallback.",
                    cli = schema.cli_name,
                    sub = sub.name,
                    bin = bin,
                    CLI = schema.cli_name.to_ascii_uppercase().replace('-', "_"),
                )
            });
        let only_in_schema: Vec<_> = from_schema.difference(&from_upstream).collect();
        let only_in_upstream: Vec<_> = from_upstream.difference(&from_schema).collect();
        assert!(
            only_in_schema.is_empty() && only_in_upstream.is_empty(),
            "schema-mirror drift for `{} {}`:\n  only in schema: {:?}\n  only in upstream: {:?}",
            schema.cli_name,
            sub.name,
            only_in_schema,
            only_in_upstream,
        );
    }
}

#[test]
fn mnemonic_schema_flag_names_match_gui_schema() {
    assert_schema_matches_gui_schema(&schema::mnemonic::SCHEMA);
}

#[test]
fn md_schema_flag_names_match_gui_schema() {
    assert_schema_matches_gui_schema(&schema::md::SCHEMA);
}

#[test]
fn ms_schema_flag_names_match_gui_schema() {
    assert_schema_matches_gui_schema(&schema::ms::SCHEMA);
}

#[test]
fn mk_schema_flag_names_match_gui_schema() {
    assert_schema_matches_gui_schema(&schema::mk::SCHEMA);
}

// gui#90 review fold (s2 I5, s1 I2): the mr flag-name mirror. Skips visibly
// when MR_BIN is unset; CI (which installs mr and sets MR_BIN, checked by
// `ci_workflow_snapshot`) and the local gate both set it.
#[test]
fn mr_schema_flag_names_match_gui_schema() {
    if skip_mr_without_mr_bin("mr") {
        return;
    }
    assert_schema_matches_gui_schema(&schema::mr::SCHEMA);
}

#[test]
fn mt_schema_flag_names_match_gui_schema() {
    assert_schema_matches_gui_schema(&schema::mt::SCHEMA);
}

#[test]
fn me_schema_flag_names_match_gui_schema() {
    assert_schema_matches_gui_schema(&schema::me::SCHEMA);
}

// ── gui#90 review fold (s1 I2, s2 I4): defaults / choices / `global` ─────────
//
// The GUI suppresses a value equal to its mirrored default, so a pin bump that
// moves a default (e.g. `me seal --iterations`, `mr --network`) would make the
// GUI silently drop the holder's explicit choice. Spec §8 asks the mirror gate
// to cover names, dropdown values, defaults and `global` for mr, mt and me.

/// Named exceptions to the default comparison, keyed `(cli, subcommand, flag)`.
/// Each entry is a ruled, pinned divergence, never an unexplained skip.
const DEFAULT_EXCEPTIONS: &[(&str, &str, &str)] = &[
    // Coordinator ruling (gui#90): the `mt --bitcoin-cli` mirror carries
    // `default_value: None` although mt's live default is `bitcoin-cli`,
    // because the GUI emits the flag whenever its value is non-empty (a typed
    // `bitcoin-cli` is sent, an empty field is not). The live default is
    // pinned separately by tests/all/tabs_bitcoin_cli.rs.
    ("mt", "encode", "--bitcoin-cli"),
    ("mt", "decode", "--bitcoin-cli"),
    ("mt", "inspect", "--bitcoin-cli"),
    ("mt", "verify", "--bitcoin-cli"),
];

/// The toolkit installer has no mr line, so a run that does not set `MR_BIN`
/// (CI and the local gate both do) has no mr to check. For mr only: when
/// `MR_BIN` is unset (or empty) print a visible SKIP line naming it and report
/// true so the caller returns. Never a silent pass.
fn skip_mr_without_mr_bin(cli: &str) -> bool {
    if cli != "mr" {
        return false;
    }
    if std::env::var("MR_BIN").map(|v| !v.is_empty()).unwrap_or(false) {
        return false;
    }
    eprintln!(
        "SKIP mr schema mirror: MR_BIN is unset; CI and the local gate set MR_BIN and run \
         this check"
    );
    true
}

/// `(subcommand, flag) -> global` from `<cli> gui-schema`. mr emits a boolean
/// `global` per flag; mt and me do not emit the key (absent means false).
fn live_globals(cli: &str) -> std::collections::BTreeMap<(String, String), bool> {
    let bin = resolve_bin(cli);
    let out = Command::new(&bin)
        .arg("gui-schema")
        .output()
        .unwrap_or_else(|e| panic!("run `{bin} gui-schema`: {e}"));
    assert!(out.status.success(), "`{bin} gui-schema` failed");
    let v: serde_json::Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("`{bin} gui-schema` is not JSON: {e}"));
    let mut m = std::collections::BTreeMap::new();
    for sub in v["subcommands"].as_array().expect("subcommands array") {
        let sname = sub["name"].as_str().expect("subcommand name").to_string();
        for f in sub["flags"].as_array().expect("flags array") {
            let fname = f["name"].as_str().expect("flag name").to_string();
            m.insert((sname.clone(), fname), f["global"].as_bool().unwrap_or(false));
        }
    }
    m
}

#[test]
fn mr_mt_me_choices_and_defaults_match_pinned_gui_schema() {
    use mnemonic_gui::schema_check::{json_flag_choices, json_flag_defaults};
    let mut bad: Vec<String> = Vec::new();
    for (cli, s) in [
        ("mr", &schema::mr::SCHEMA),
        ("mt", &schema::mt::SCHEMA),
        ("me", &schema::me::SCHEMA),
    ] {
        if skip_mr_without_mr_bin(cli) {
            continue;
        }
        let globals = live_globals(cli);
        for sub in s.subcommands {
            let jd = json_flag_defaults(cli, sub.name)
                .unwrap_or_else(|| panic!("no gui-schema defaults for `{cli} {}`", sub.name));
            let jc = json_flag_choices(cli, sub.name)
                .unwrap_or_else(|| panic!("no gui-schema choices for `{cli} {}`", sub.name));
            for f in sub.flags {
                // (a) default
                if !DEFAULT_EXCEPTIONS.contains(&(cli, sub.name, f.name)) {
                    let hand = f.default_value.filter(|d| !d.is_empty()).map(String::from);
                    let live = jd.get(f.name).cloned().flatten();
                    if hand != live {
                        bad.push(format!(
                            "{cli} {} {} default mirror={hand:?} live={live:?}",
                            sub.name, f.name
                        ));
                    }
                }
                // (b) dropdown values, where the live schema lists choices
                if let Some(live) = jc.get(f.name).cloned().flatten() {
                    let hand: Vec<String> = match &f.kind {
                        // `""` is the GUI's own "send nothing" entry.
                        schema::FlagKind::Dropdown(o) => {
                            o.iter().filter(|x| !x.is_empty()).map(|x| x.to_string()).collect()
                        }
                        _ => vec![],
                    };
                    if hand != live {
                        bad.push(format!(
                            "{cli} {} {} choices mirror={hand:?} live={live:?}",
                            sub.name, f.name
                        ));
                    }
                }
                // (c) global
                let live_global = globals
                    .get(&(sub.name.to_string(), f.name.to_string()))
                    .copied()
                    .unwrap_or_else(|| panic!("`{cli} {} {}` absent from gui-schema", sub.name, f.name));
                if f.global != live_global {
                    bad.push(format!(
                        "{cli} {} {} global mirror={} live={live_global}",
                        sub.name, f.name, f.global
                    ));
                }
            }
        }
    }
    assert!(bad.is_empty(), "mr/mt/me mirror drift:\n{}", bad.join("\n"));
}

// TRACE G6-1
#[cfg(unix)]
#[test]
fn schema_mirror_fails_when_gui_schema_fails() {
    use std::os::unix::fs::PermissionsExt;
    let real = resolve_bin("md");
    let stub = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("g6-stub-md");
    std::fs::write(
        &stub,
        format!(
            "#!/bin/sh\nif [ \"$1\" = gui-schema ]; then echo 'stub: gui-schema refused' >&2; exit 1; fi\nexec '{real}' \"$@\"\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["schema_mirror::md_schema_flag_names_match_gui_schema", "--exact"])
        .env("MD_BIN", &stub)
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !out.status.success(),
        "G6: the md mirror test passed with `md gui-schema` refused; the schema-mirror gate must fail instead of falling back to --help\n{text}"
    );
    assert!(text.contains("no flag set for `md inspect`"), "{text}");
    assert!(text.contains("This gate has no `--help` fallback"), "{text}");
}

// v0.4.0: The Phase 7 source-level audit (`mod source_audit`) was
// deleted in lockstep with `build.rs`. The taxonomy is now a public
// crate API on `mnemonic-toolkit` (v0.14.0+ `pub mod secret_taxonomy`),
// with per-variant parity tests enforced inside the toolkit at toolkit
// test time. The GUI consumes the constants via `pub use` in
// `src/secrets.rs`, with an additional compile-time supply-chain
// guard against drift from the v0.3.3 committed snapshot. Runtime
// backstop in `tests/all/secret_taxonomy_pin.rs`.

// ── Phase 9: CI workflow snapshot regression guard (continued below) ───


// ── Phase 9: CI workflow snapshot regression guard ─────────────────────
//
// Phase 9 IMPL_PLAN: tests/all/schema_mirror.rs::ci_workflow_snapshot reads
// .github/workflows/schema-mirror.yml and asserts the YAML's required
// step names are present. Authored AFTER the workflow YAML is on disk
// (post-implementation snapshot, NOT RED-driver) — guards against
// accidental workflow regression.

#[test]
fn ci_workflow_snapshot() {
    let workflow_path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/schema-mirror.yml");
    let body = std::fs::read_to_string(&workflow_path)
        .unwrap_or_else(|e| panic!("read {:?}: {}", workflow_path, e));

    // Required step names (substring assertion — simpler + more
    // diff-resistant than full YAML parsing).
    let required_steps = [
        // v0.5.1: workflow-pre step that loads `pinned-upstream.toml`
        // and exports per-CLI tag values consumed by the install-*
        // steps below. Single source of truth for sibling-CLI pins.
        "parse-pinned-upstream",
        "install-mnemonic-toolkit",
        "install-md-cli",
        "install-ms-cli",
        "install-mk-cli",
        "install-mt-cli",
        "install-me-cli",
        "install-mr-cli",
        "cargo-test-schema-mirror",
        "compare-forms-with-pinned-programs",
        "python3 -IB ci/check-forms.py",
        // Phase C.3 v0.2: per-CLI gui-schema smoke steps assert that
        // each installed binary exposes a SPEC §7 `gui-schema` subcommand
        // emitting `{version:1, cli:<name>, ...}`. If the smoke step is
        // dropped the CI gate stops noticing a regression at the
        // subcommand boundary even when the rest of the workflow
        // passes.
        "smoke-gui-schema-mnemonic",
        "smoke-gui-schema-md",
        "smoke-gui-schema-ms",
        "smoke-gui-schema-mk",
        "smoke-gui-schema-mt",
        "smoke-gui-schema-me",
        "smoke-gui-schema-mr",
    ];
    for step in &required_steps {
        assert!(
            body.contains(step),
            "schema-mirror.yml must contain step `{}`",
            step
        );
    }

    // gui90-ci-mr-mirror-skips: mr is built from source at its pinned tag
    // (mnemonic-refugium is public), and `MR_BIN: mr` is set on the
    // mirror, form comparisons and full suite. Without it the mr real-binary
    // tests skip visibly and pass, so a workflow that drops the variable would
    // go green while checking nothing.
    let mr_bin_lines = body
        .lines()
        .filter(|l| !l.trim_start().starts_with('#') && l.trim() == "MR_BIN: mr")
        .count();
    assert_eq!(
        mr_bin_lines, 3,
        "schema-mirror.yml needs MR_BIN on the mirror, form comparisons and full suite"
    );
    // gui#90 review fold (s1 I4): the installer's release mt and me are the
    // binaries `measured_with.json` records; copying the cargo-built ones over
    // them in PINNED_BIN_DIR fails regen_check's sha256 identity check.
    assert!(
        !body.contains("command -v mt"),
        "schema-mirror.yml must not copy cargo-built mt/me over the installer's release binaries"
    );

    // v0.5.1 v2-wiring: the workflow no longer hardcodes per-CLI
    // install tags. The previous v0.4.0-era assertion block hardcoded
    // four literal pin strings and inadvertently survived the v0.5.0
    // cycle's toolkit-pin bump (v0.14.0 → v0.16.0) only because a
    // comment in the workflow continued to mention `v0.14.0` —
    // satisfying `body.contains("mnemonic-toolkit-v0.14.0")` as an
    // incidental substring match while the actual pin was already
    // v0.16.0. The v0.5.1 cycle removes those literal comments,
    // surfacing the latent gap.
    //
    // Post-v0.5.1 contract: tags flow from `pinned-upstream.toml` via
    // the `parse-pinned-upstream` step's `steps.pins.outputs.<cli>_tag`.
    // The drift gate at `tests/all/gui_schema_conditional_drift.rs` already
    // enforces toolkit-source-vs-GUI-mirror parity for the toolkit;
    // if the wrong toolkit tag is installed, that gate fails.
    //
    // We pin the v2 wiring here: each install step must reference its
    // corresponding `steps.pins.outputs.<cli>_tag` env-var binding (per
    // GitHub's hardening pattern for `${{ }}` substitution — see the
    // `env:` block above each install step's `run:` script).
    let required_pinned_upstream_refs = [
        "steps.pins.outputs.mnemonic_tag",
        "steps.pins.outputs.md_tag",
        "steps.pins.outputs.ms_tag",
        "steps.pins.outputs.mk_tag",
        "steps.pins.outputs.mt_tag",
        "steps.pins.outputs.me_tag",
        "steps.pins.outputs.mr_tag",
    ];
    for r in &required_pinned_upstream_refs {
        assert!(
            body.contains(r),
            "schema-mirror.yml must reference `{}` (v0.5.1 v2 wiring; \
             tag values flow from `pinned-upstream.toml` via the \
             `parse-pinned-upstream` step)",
            r
        );
    }

    // v0.4.0: `MNEMONIC_GUI_UPSTREAM_ROOT` assertion was retired with
    // the source_audit module. The env var is no longer set by the
    // workflow (no consumer in the test tree after source_audit
    // deletion).
}

// ── Phase A.1 (v0.2): doubled-prefix artifact fix snapshot ─────────────
//
// SPEC §9 / Phase A.1: build.yml computes a `VERSION` env var by
// stripping the `mnemonic-gui-` prefix from `github.ref_name`, and
// templates artifact filenames against `${{ env.VERSION }}`. Pre-fix,
// the workflow templated against `${{ env.REF_NAME }}` (raw ref name),
// producing doubled-prefix artifacts like
// `mnemonic-gui-mnemonic-gui-v0.1.0-x86_64-linux.tar.gz`. This cell
// pins the fix: future edits that drop `compute-version` or reintroduce
// `env.REF_NAME` in any artifact-name template fail this snapshot.
//
// Authored AFTER the workflow YAML is on disk (post-implementation
// snapshot, NOT RED-driver) — Phase A.1 declared a RED-test exception
// because CI YAML correctness is not reachable from `cargo test`.

#[test]
fn ci_build_version_step_present() {
    let workflow_path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/build.yml");
    let body = std::fs::read_to_string(&workflow_path)
        .unwrap_or_else(|e| panic!("read {:?}: {}", workflow_path, e));

    // Required: a `compute-version` step exists and uses `shell: bash`
    // (Windows runners default to PowerShell; bash makes the strip
    // portable across all five matrix targets).
    assert!(
        body.contains("name: compute-version"),
        "build.yml must contain a `compute-version` step that strips \
         the `mnemonic-gui-` prefix from github.ref_name into a \
         `VERSION` env var (Phase A.1 / SPEC §9)"
    );
    assert!(
        body.contains("shell: bash"),
        "build.yml `compute-version` step must declare `shell: bash` \
         so the prefix-strip parameter expansion works on the Windows \
         runner (PowerShell default would break it)"
    );

    // Forbidden: any GitHub Actions template expression accessing the
    // raw `env.REF_NAME` value (which carries the doubled prefix).
    // Artifact-name templates must use `env.VERSION` instead.
    assert!(
        !body.contains("env.REF_NAME"),
        "build.yml must not reference `env.REF_NAME` — that's the \
         pre-Phase-A.1 raw ref name that produced doubled-prefix \
         artifacts. Use `env.VERSION` (computed by the \
         `compute-version` step) in artifact-name templates."
    );

    // Required (Phase E follow-up to Phase A.1): the compute-version
    // step must sanitize slashes in the stripped VERSION. PR refs
    // are `<N>/merge` (head merge-ref); interpolating that raw into
    // `mnemonic-gui-${VERSION}-<suffix>.tar.gz` makes tar/7z try to
    // create a path with a directory separator in the basename and
    // fail with "Failed to open". The fix replaces `/` with `-` so
    // any ref (PR or tag) yields a single-segment filename. The
    // exact bash form `${VERSION//\//-}` is searched for here so a
    // future maintainer accidentally dropping the sanitize fails the
    // snapshot rather than the macOS package step.
    assert!(
        body.contains("${VERSION//\\//-}"),
        "build.yml `compute-version` step must sanitize slashes in \
         VERSION via the bash `${{VERSION//\\//-}}` form. PR refs \
         like `1/merge` would otherwise break tar/7z when \
         interpolated into the artifact filename."
    );

    // Required: artifact-name templates use `env.VERSION`. Four sites
    // mirror the four template locations in build.yml: `package-unix`
    // ARTIFACT, `package-windows` ARTIFACT, `upload-artifact` name,
    // `upload-artifact` path. The `build` and `build-nightly` jobs
    // (alpha-mode split of the Linux and Windows/macOS legs) each carry
    // all four, so the file holds eight.
    let env_version_count = body.matches("env.VERSION").count();
    assert_eq!(
        env_version_count, 8,
        "build.yml must reference `env.VERSION` exactly 8 times (four \
         in each of `build` and `build-nightly`: package-unix ARTIFACT, \
         package-windows ARTIFACT, upload-artifact name, upload-artifact path) — found {}",
        env_version_count
    );
}

// ── Phase C.1 (v0.2): `--gui-schema` JSON consumer ─────────────────────

#[test]
fn schema_check_json_parse_returns_flag_names() {
    use mnemonic_gui::schema_check::parse_gui_schema_json;
    // SPEC §7 sample: minimal JSON with one subcommand + one flag.
    let json = r#"{
        "version": 1,
        "cli": "md",
        "subcommands": [
            {
                "name": "encode",
                "flags": [
                    { "name": "--output", "required": false, "kind": "path", "choices": null }
                ],
                "positionals": []
            }
        ]
    }"#;
    let names = parse_gui_schema_json(json, "encode")
        .expect("encode subcommand present + version 1");
    assert!(names.contains("--output"));
}

#[test]
fn schema_check_json_accepts_version_one_and_two() {
    use mnemonic_gui::schema_check::parse_gui_schema_json;
    // SPEC §6.10.6 (v0.16.0 v2 bump): the flag-name extractor accepts both
    // v1 and v2 docs (v2 is additive: the new `conditional_rules` field is
    // ignored by this function). Only version < 1 is rejected.
    let v1 = r#"{"version":1,"cli":"md","subcommands":[
        {"name":"encode","flags":[{"name":"--out","required":false,"kind":"path","choices":null}],"positionals":[]}
    ]}"#;
    let v2 = r#"{"version":2,"cli":"md","subcommands":[
        {"name":"encode","flags":[{"name":"--out","required":false,"kind":"path","choices":null}],"positionals":[],"conditional_rules":[]}
    ]}"#;
    assert!(parse_gui_schema_json(v1, "encode").is_some(), "v1 accepted");
    assert!(parse_gui_schema_json(v2, "encode").is_some(), "v2 accepted (additive)");
    // Version 0 is illegal — fall back path.
    let v0 = r#"{"version":0,"cli":"md","subcommands":[]}"#;
    assert!(parse_gui_schema_json(v0, "encode").is_none(), "version < 1 rejected");
}

#[test]
fn schema_check_conditional_rules_requires_v2() {
    use mnemonic_gui::schema_check::parse_gui_schema_conditional_rules;
    // SPEC §6.10.6: parse_gui_schema_conditional_rules requires version >= 2
    // (the `conditional_rules` field is only emitted by v2+ producers).
    let v1 = r#"{"version":1,"cli":"mnemonic","subcommands":[
        {"name":"bundle","flags":[],"positionals":[]}
    ]}"#;
    assert!(
        parse_gui_schema_conditional_rules(v1, "bundle").is_none(),
        "v1 docs return None — predates SPEC §6.10"
    );
    let v2 = r#"{"version":2,"cli":"mnemonic","subcommands":[
        {"name":"bundle","flags":[],"positionals":[],"conditional_rules":[
            {"rationale":"r","spec_ref":"s","when":{"kind":"flag_present","flag":"--x"},
             "effect":{"flag":"--y","visibility":"disabled"}}
        ]}
    ]}"#;
    let rules = parse_gui_schema_conditional_rules(v2, "bundle")
        .expect("v2 docs yield Some");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].effect.flag, "--y");
}

#[test]
fn schema_check_json_returns_none_for_missing_subcommand() {
    use mnemonic_gui::schema_check::parse_gui_schema_json;
    let json = r#"{"version":1,"cli":"md","subcommands":[{"name":"decode","flags":[]}]}"#;
    assert!(parse_gui_schema_json(json, "encode").is_none());
}

#[test]
fn schema_check_json_invokes_gui_schema() {
    // `json_flag_names` should exec the installed binary's
    // `gui-schema` subcommand and return `Some(...)` for an existing
    // subcommand.
    //
    // The binary lookup matches schema_check.rs::json_flag_names: it
    // honours the per-CLI *_BIN env var (set by CI), falling back to
    // bare-name PATH lookup. Skip the cell if a binary cannot be
    // located so dev-laptop runs without the sibling CLIs installed
    // don't spuriously fail.
    for (cli, sub) in [
        ("mnemonic", "bundle"),
        ("md", "encode"),
        ("ms", "encode"),
        ("mk", "encode"),
    ] {
        let env_var = format!("{}_BIN", cli.to_uppercase());
        let candidate = std::env::var(&env_var).ok().unwrap_or_else(|| cli.to_string());
        let probe = std::process::Command::new(&candidate)
            .arg("gui-schema")
            .output();
        match probe {
            Ok(o) if o.status.success() => {}
            Ok(o) => {
                eprintln!(
                    "skipping {cli}: gui-schema exited {:?} stderr={}",
                    o.status,
                    String::from_utf8_lossy(&o.stderr)
                );
                continue;
            }
            Err(e) => {
                eprintln!("skipping {cli}: cannot exec {candidate:?}: {e}");
                continue;
            }
        }
        let result = mnemonic_gui::schema_check::json_flag_names(cli, sub);
        assert!(
            result.is_some(),
            "gui-schema expects Some(_) for {cli} {sub}; got None"
        );
        assert!(
            !result.as_ref().unwrap().is_empty(),
            "{cli} {sub} should expose at least one flag via gui-schema"
        );
    }
}

// ── Phase B.2 (v0.2): platform module compile gate ─────────────────────

#[test]
fn platform_module_compiles_linux() {
    // SPEC §4 / Phase B.2 plan line 801: assert the platform module
    // signature is importable and exposes the expected function. The
    // test cannot drive a live WindowHandle in a unit-test context;
    // it asserts the public function type-checks. Linux CI implicitly
    // exercises the cfg-not-any branch; macOS/Windows CI implicitly
    // exercise their cfg-gated branches.
    use raw_window_handle::WindowHandle;
    let f: fn(WindowHandle<'_>) = mnemonic_gui::platform::apply_window_capture_protection;
    // Use `f` so the binding doesn't get dead-code-eliminated. (The
    // function is never invoked here — no live WindowHandle exists.)
    let _ = f;

    // Linux build must not emit any `unsafe` block from this module
    // (cfg-not-any branch is pure tracing::debug). Spot-check via
    // source-substring: there is no `unsafe` token inside the
    // cfg-not-any branch.
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/platform.rs"),
    )
    .expect("read src/platform.rs");
    let linux_branch_start = src
        .find("#[cfg(not(any(target_os = \"macos\", windows)))]")
        .expect("Linux cfg-not-any branch present");
    let linux_branch_end = src[linux_branch_start..]
        .find("\n}")
        .map(|n| linux_branch_start + n)
        .unwrap_or(src.len());
    let linux_branch = &src[linux_branch_start..linux_branch_end];
    assert!(
        !linux_branch.contains("unsafe"),
        "Linux branch of src/platform.rs must contain no `unsafe`"
    );
}

// ── v0.6.0 SPEC §6.10.3 v3 VisibilityProjection custom Deserialize ──────

#[test]
fn vis_projection_deserialize_accepts_bare_string_v2_back_compat() {
    // SPEC §6.10.6 v3 back-compat: v2 bare-string Visibility shape must
    // still parse bit-identically on v3 GUI consumers.
    let hidden: VisibilityProjection = serde_json::from_str("\"hidden\"").unwrap();
    assert!(matches!(hidden, VisibilityProjection::Hidden));
    let disabled: VisibilityProjection = serde_json::from_str("\"disabled\"").unwrap();
    assert!(matches!(disabled, VisibilityProjection::Disabled));
    let required: VisibilityProjection = serde_json::from_str("\"required\"").unwrap();
    assert!(matches!(required, VisibilityProjection::Required));
}

#[test]
fn vis_projection_deserialize_accepts_pin_value_v3_tagged_object() {
    // SPEC §6.10.3 v3 pin_value wire shape: `{"pin_value": {"value": V}}`
    // with V any JSON value. v0.6.0 ships row-12 use case (V == 0 over
    // Number flag); String / Bool primitives covered for future pin
    // coercions over Dropdown / Text.
    let parsed: VisibilityProjection =
        serde_json::from_str(r#"{"pin_value": {"value": 0}}"#).unwrap();
    match parsed {
        VisibilityProjection::PinValue { value } => {
            assert_eq!(value, serde_json::json!(0));
        }
        other => panic!("expected PinValue, got {other:?}"),
    }
    let parsed: VisibilityProjection =
        serde_json::from_str(r#"{"pin_value": {"value": "preset"}}"#).unwrap();
    match parsed {
        VisibilityProjection::PinValue { value } => {
            assert_eq!(value, serde_json::json!("preset"));
        }
        other => panic!("expected PinValue with string, got {other:?}"),
    }
}

#[test]
fn vis_projection_deserialize_rejects_unknown_bare_string() {
    let err = serde_json::from_str::<VisibilityProjection>("\"frobnicated\"")
        .expect_err("unknown bare-string variant must reject");
    let msg = err.to_string();
    assert!(
        msg.contains("frobnicated") || msg.contains("variant"),
        "error must mention offending value or 'variant'; got: {msg}",
    );
}

#[test]
fn vis_projection_deserialize_rejects_unknown_tagged_object_key() {
    let err = serde_json::from_str::<VisibilityProjection>(r#"{"frob": {"value": 0}}"#)
        .expect_err("unknown tagged-object key must reject");
    let msg = err.to_string();
    assert!(msg.contains("frob"), "error must mention unknown key; got: {msg}");
}

#[test]
fn vis_projection_deserialize_rejects_pin_value_missing_value_field() {
    let err = serde_json::from_str::<VisibilityProjection>(r#"{"pin_value": {}}"#)
        .expect_err("pin_value without inner `value` must reject");
    let msg = err.to_string();
    assert!(
        msg.contains("value"),
        "error must cite the missing `value` field; got: {msg}",
    );
}

// ── v0.6.0 SPEC §6.10.8 v3 meta.template_groups parity ──────────────────

#[test]
fn single_sig_templates_const_matches_meta_template_groups() {
    // SPEC §6.10.8: toolkit emits per-subcommand `meta.template_groups`
    // as the SPEC source-of-truth for the single-sig vs multisig template
    // split. The GUI's `SINGLE_SIG_TEMPLATES` const at
    // `src/form/conditional.rs:23` is the runtime mirror for hand-coded
    // conditional fns. This parity test enforces that the const matches
    // the toolkit's meta block for every template-consuming subcommand.
    // Closes FOLLOWUP `gui-schema-template-groups-meta-field` via the
    // pair-of-checks posture (drift-by-test rather than runtime fetch).
    //
    // Skipped when MNEMONIC_BIN is unset AND `mnemonic` is not on PATH
    // (matches the drift-gate's runtime-skip discipline).
    let bin: String = match std::env::var("MNEMONIC_BIN").ok() {
        Some(b) => b,
        None => match Command::new("mnemonic").arg("--help").output() {
            Ok(_) => "mnemonic".into(),
            Err(_) => {
                eprintln!(
                    "MNEMONIC_BIN unset + PATH lookup failed; \
                     skipping single_sig_templates const-vs-meta parity"
                );
                return;
            }
        },
    };
    let out = Command::new(&bin)
        .arg("gui-schema")
        .output()
        .expect("failed to spawn `mnemonic gui-schema`");
    assert!(
        out.status.success(),
        "`mnemonic gui-schema` exited non-zero: {:?}",
        out.status
    );
    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("gui-schema stdout must be JSON");
    let subs = json["subcommands"].as_array().expect("subcommands array");
    let const_set: BTreeSet<String> = mnemonic_gui::form::conditional::SINGLE_SIG_TEMPLATES
        .iter()
        .map(|s| s.to_string())
        .collect();
    let mut checked = 0_usize;
    for sub in subs {
        let Some(meta) = sub.get("meta") else { continue };
        let Some(groups) = meta.get("template_groups") else { continue };
        let single_sig: BTreeSet<String> = groups["single_sig"]
            .as_array()
            .expect("single_sig array")
            .iter()
            .map(|v| v.as_str().expect("template name string").to_string())
            .collect();
        assert_eq!(
            single_sig,
            const_set,
            "SINGLE_SIG_TEMPLATES const drift vs toolkit's meta.template_groups \
             for subcommand `{}`. Update the const in lockstep with the toolkit's \
             CliTemplate::is_multisig() partition.",
            sub["name"].as_str().unwrap_or("<?>"),
        );
        checked += 1;
    }
    assert!(
        checked > 0,
        "expected at least one subcommand with meta.template_groups; got {checked}",
    );
}

#[test]
fn multisig_templates_const_matches_meta_template_groups() {
    // SPEC §6.10.8 v3-cycle (v0.7.0) sibling of the SINGLE_SIG parity
    // test. The GUI's `MULTISIG_TEMPLATES` const at
    // `src/form/conditional.rs` is the runtime source-of-truth for the
    // bundle row-11 `disable_options` projection (slot_count_eq: 1 →
    // multisig template options greyed out). Drift between the const
    // and the toolkit's `meta.template_groups.multisig` block would
    // surface as a row-11 emission that disables the WRONG template
    // values — a silent correctness bug. Same skip discipline as the
    // SINGLE_SIG sibling.
    let bin: String = match std::env::var("MNEMONIC_BIN").ok() {
        Some(b) => b,
        None => match Command::new("mnemonic").arg("--help").output() {
            Ok(_) => "mnemonic".into(),
            Err(_) => {
                eprintln!(
                    "MNEMONIC_BIN unset + PATH lookup failed; \
                     skipping multisig_templates const-vs-meta parity"
                );
                return;
            }
        },
    };
    let out = Command::new(&bin)
        .arg("gui-schema")
        .output()
        .expect("failed to spawn `mnemonic gui-schema`");
    assert!(
        out.status.success(),
        "`mnemonic gui-schema` exited non-zero: {:?}",
        out.status
    );
    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("gui-schema stdout must be JSON");
    let subs = json["subcommands"].as_array().expect("subcommands array");
    let const_set: BTreeSet<String> = mnemonic_gui::form::conditional::MULTISIG_TEMPLATES
        .iter()
        .map(|s| s.to_string())
        .collect();
    let mut checked = 0_usize;
    for sub in subs {
        let Some(meta) = sub.get("meta") else { continue };
        let Some(groups) = meta.get("template_groups") else { continue };
        let multisig: BTreeSet<String> = groups["multisig"]
            .as_array()
            .expect("multisig array")
            .iter()
            .map(|v| v.as_str().expect("template name string").to_string())
            .collect();
        assert_eq!(
            multisig, const_set,
            "MULTISIG_TEMPLATES const drift vs toolkit's meta.template_groups \
             for subcommand `{}`. Update the const in lockstep with the toolkit's \
             CliTemplate::is_multisig() partition.",
            sub["name"].as_str().unwrap_or("<?>"),
        );
        checked += 1;
    }
    assert!(
        checked > 0,
        "expected at least one subcommand with meta.template_groups; got {checked}",
    );
}
