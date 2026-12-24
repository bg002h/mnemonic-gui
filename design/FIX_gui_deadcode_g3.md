# FIX gui-deadcode-g3: the schema-mirror gate fails when `gui-schema` fails (G6); `--accept-search-time` help says deprecated (tk-3g)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-01. Track: small. Class: A (see §6).
Base: mnemonic-gui `origin/master` 9e611a2. Toolkit citations: mnemonic-toolkit `origin/master` 70d5e587.
Source: coordinator `handoffs/dead-code-sweep-handoff-1201.md` rows G6 (`:150`), tk-3g (`:152`, see tk-3 `:61`) and
group 1c / 3 (`:188`, `:190`). Rulings: G6 "fail instead; drop the fallback path and the `gui-schema-capable`
capability flag"; tk-3g "help text says it is deprecated and ignored, matching the toolkit's own `--help` line; keep
the field so the form still mirrors the CLI".

Repin note. The toolkit v0.109.0 repin (branch `pin/gui-tk109`, being built in `/scratch/cache/pin-gui-tk109/wt`,
uncommitted at the time of writing) touches `pinned-upstream.toml` hunk `@@ -27,7 +27,7 @@` (the `[mnemonic].tag`
line `:30`; the hunk headers in this paragraph are approximate, re-check at build, as the branch `pin/gui-tk109` is not pushed), `src/schema/mnemonic.rs` hunks `@@ -2846` (inserted after `REPAIR_FLAGS`) and `@@ -5394`,
`.github/workflows/schema-mirror.yml` `@@ -119`, `Cargo.toml`, `Cargo.lock` and `README.md`. None of the lines this
document cites moves: the `gui-schema-capable` lines (`pinned-upstream.toml:33-37,57,78,88`) and the comment block
above `:37` are below or outside its hunk, and the two help strings (`src/schema/mnemonic.rs:960-962`,
`:1389-1391`) are above `:2846`. If the repin lands first, the build re-checks these line numbers with
`git grep -n` before editing; the texts are what count.

## 1. Findings, re-verified at 9e611a2

### G6 — the schema-mirror gate cannot fail when `gui-schema` fails (still open)

- `tests/schema_mirror.rs:103-109`: `assert_schema_matches_help` calls
  `mnemonic_gui::schema_check::json_flag_names(cli, sub)` and on `None` falls back to `help_text_flag_names` (`:56-88`),
  a regex over `<cli> <sub> --help`.
- `src/schema_check.rs:349-371` `json_flag_names` returns `None` when the CLI's `gui-schema-capable` is false
  (`:355-357`), the binary cannot be spawned (`:362 .ok()?`), `gui-schema` exits non-zero (`:363-370`, a
  `tracing::warn!` that no test installs a subscriber for), stdout is not UTF-8 (`:371`), or the JSON does not parse
  or lacks the subcommand (`parse_gui_schema_json`, `:298-312`).
- All four CLIs carry `gui-schema-capable = true` (`pinned-upstream.toml:37,57,78,88`), so the flag decides nothing;
  `tests/schema_mirror.rs:453-475` `pinned_upstream_gui_schema_capable_all_true_at_c3` pins all four to `true`.
- Effect, measured (R1, §4): with every `gui-schema` refused, each mirror test silently checks its leading
  subcommands against a regex over `--help` and passes them (`md inspect`, `mnemonic addresses`, ...), then fails on
  the first subcommand whose `--help` prose names a `--flag` token the mirror does not list, with a false "drift"
  diagnosis (`md repair`: "only in upstream: [\"--force-chunked\"]"). **Correction to the finding:** at these pins the
  gate does fail overall, by luck of the prose; it does not "pass". What holds is that it checks the wrong source
  without saying so, passes the subcommands whose prose happens to match, and names the wrong cause. A CLI whose
  `--help` prose matched everywhere would pass outright. The ruling stands: the fallback is removed, so the gate
  fails at the first subcommand and names `gui-schema` as the cause.

Every reader of `gui-schema-capable` (from `git grep -n gui-schema-capable` at 9e611a2, excluding `design/` history):

| reader | site | change |
|---|---|---|
| `src/schema_check.rs` struct field | `:27-33` (`PinnedCliEntry.gui_schema_capable`, serde `rename = "gui-schema-capable"`) | delete the field and its doc |
| `src/schema_check.rs` `json_flag_names` | `:355-357` | delete the check |
| `src/schema_check.rs` `run_gui_schema_json` | `:386-388` | delete the check |
| `src/schema_check.rs` docs | `:6-12`, `:56-58`, `:336-348`, `:377-382`, `:437-439` | reword (§2.2) |
| `tests/schema_mirror.rs` | `:94-102` (comment), `:400-404` (comment), `:443` (message), `:452-475` (test) | §3 |
| `tests/schema_mirror_defaults_drift.rs` panic messages | `:169`, `:255` | reword (§3) |
| `pinned-upstream.toml` | `:33-37`, `:57`, `:78`, `:88` | delete (§2.3) |
| `.github/workflows/schema-mirror.yml` | none: its `parse-pinned-upstream` step reads only `d[cli]['tag']` (`:62-69`) | no change |
| `CHANGELOG.md:2240`, `:2336`; `design/PLAN_v0_3.md:474-475,1046`; `design/agent-reports/v0_2-phase-C*` | history | no change |

No reader outside this repo: `grep -rln gui-schema-capable` over coordinator `scripts/`, mnemonic-toolkit
`scripts/`, `docs/` and `CLAUDE.md` finds nothing.

Other `json_flag_names` callers, unchanged in behaviour: `tests/xpub_search_schema_mirror.rs:243-253` already fails
closed (its `None` arm `continue`s, then `:267-272` asserts every subcommand was checked); `tests/schema_mirror.rs:440`
(unit cell, §3). `json_flag_defaults` / `json_flag_choices` callers (`tests/schema_mirror_defaults_drift.rs:166,173,
252,259`) already panic on `None`.

### tk-3g — GUI help for `--accept-search-time` is false (still open)

- `src/schema/mnemonic.rs:955-966` (in `RESTORE_FLAGS`, `:620`) help: "Override the 1-hour search-time ceiling for a
  multisig template completion. Must be ≥ the printed estimate. Accepts a humantime duration (e.g. 2h, 90min)."
- `src/schema/mnemonic.rs:1384-1395` (in `VERIFY_BUNDLE_FLAGS`, `:1142`) help: "Override the 1-hour search-time
  ceiling for a multisig template completion (mirrors restore --accept-search-time). Must be ≥ the printed estimate.
  Humantime duration (2h, 90min)."
- The pinned toolkit says the flag is ignored. `mnemonic restore --help` and `mnemonic verify-bundle --help`, run on
  the pinned v0.108.0 (`/scratch/cache/tk-pinned-root/bin/mnemonic`, `mnemonic 0.108.0`) and on v0.109.0
  (`/scratch/cache/pin-gui-tk109/pinned/bin/mnemonic`, `mnemonic 0.109.0`), print the same text for the lines quoted below only. The full `verify-bundle --help` differs at `--ms1`:

  restore (`--help` line 83):

      DEPRECATED and IGNORED since v0.99.0 — accepted so existing scripts do not fail on an unknown flag, but it changes nothing. There is no longer a search-time ceiling to acknowledge: `restore` declares its estimate up front and reports progress while it scans, and you decide whether to wait (Ctrl-C stops it). Still parses a humantime duration (e.g. `2h`, `90min`)

  verify-bundle (`--help` line 96):

      DEPRECATED and IGNORED since v0.99.0 (as on `restore`) — accepted so existing scripts do not fail on an unknown flag, but it changes nothing. There is no search-time ceiling any more: the completion declares its estimate and reports progress instead (Ctrl-C stops it). Still parses a humantime duration (e.g. `2h`, `90min`) when a search runs

- No other GUI form names the flag: `git grep -n accept-search-time -- src tests` finds only `:956` and `:1385`.
- Where the help shows: hover text on the flag label (`src/form/widget.rs:455`, Text kind), never drawn in a form, so
  no form or tutorial PNG snapshot changes. `git grep -n -i "humantime\|printed estimate\|search-time ceiling" --
  tests` finds no test that pins the string. The schema-mirror gate compares flag names only, so it stays green.
- Lockstep sites in mnemonic-toolkit (70d5e587): the GUI manual still describes the ceiling
  (`docs/manual-gui/src/40-mnemonic/4d-restore.md:66`, `:633-638`; `43-verify-bundle.md:49`, `:378-384`). The CLI
  manual is already right (`docs/manual/src/40-cli-reference/41-mnemonic.md:1161`, `:1779`, "Deprecated and ignored
  since v0.99.0"), so it does not change. `docs/manual-gui/tests/expected_gui_schema_inventory.json:2115,2628` and
  `transcripts/gui/mnemonic-{restore,verify-bundle}.gui` carry no help text and do not change.

## 2. Spec delta

No SPEC in `design/` states the schema-mirror fallback or the help strings (the v0.2 "SPEC §7" the doc comments
cite is not in the repo). The rules live in doc comments, help strings and the manual; exact texts follow.

### 2.1 Rule G6 (the gate fails closed)

For every subcommand a GUI schema mirrors, the schema-mirror gate takes the upstream flag set only from
`<cli> gui-schema`. When `json_flag_names` returns `None` for any reason, the test panics with exactly (rendered
with `{}` placeholders filled; `<bin>` is `resolve_bin(cli)`, `<CLI>` is the upper-case env prefix):

    schema-mirror: no flag set for `<cli> <sub>` from `<bin> gui-schema`; run `<bin> gui-schema` to see why. If it fails or prints no JSON, put the pinned <cli> (pinned-upstream.toml) first on PATH or set <CLI>_BIN. If its JSON has no `<sub>`, the pinned <cli> does not offer that subcommand to GUIs: fix or remove the `<sub>` entry in src/schema/<cli>.rs. This gate has no `--help` fallback.

DECIDED: `json_flag_names` keeps its `Option` signature (callers in three test files stay as they are; the message
names the command to rerun for the cause). Reason: the ruling is "fail instead", and a typed error would add an API
the dead-code sweep is shrinking.

DECIDED: no `SKIP` rule. Today a missing binary already panics inside `help_text_flag_names` (`:60-68`); after the
fix it panics with the message above. CI sets `*_BIN` (`schema-mirror.yml:178-182`).

G6 changes open Minor `gui-drop-md-repair-form`: once md hides `repair` from `gui-schema`, the md mirror test fails at `md repair` (no fallback), so that repin must drop the `repair` entry in the same PR.

### 2.2 `src/schema_check.rs` doc-comment and log texts (developer-facing; exact new text)

- `:6-12` module doc, old: "v0.2 Phase C.1 (SPEC §7): `--gui-schema` JSON consumer. The GUI shells out to
  `<cli> gui-schema` when `pinned-upstream.toml`'s per-CLI `gui-schema-capable` field is `true`, parses the emitted
  JSON per SPEC §7, and returns the per-subcommand flag-name set. When `gui-schema-capable` is `false`, returns
  `None` and the caller falls back to the v0.1 regex-on-`--help` path (`tests/schema_mirror.rs::help_text_flag_names`)."
  New: "v0.2 Phase C.1 (SPEC §7): `gui-schema` JSON consumer. The tests shell out to `<cli> gui-schema`, parse the
  emitted JSON per SPEC §7, and get the per-subcommand flag-name set. There is no `--help` fallback: when
  `gui-schema` fails these functions return `None` and the schema-mirror gate fails (dead-code sweep G6)."
- `:21-34` `PinnedCliEntry`: delete the field `gui_schema_capable` and its doc `:27-31`; struct doc "(subset — only
  the fields C.1 needs)" stays.
- `:56-58` old: "Returns `None` on any I/O or parse error (the caller treats `None` as \"fall back to regex path\")."
  New: "Returns `None` on any I/O or parse error (the caller gets no flag set and the gate fails)."
- `:305` warn text, old "gui-schema JSON version unsupported: got {}, expected >= 1; falling back"; new
  "gui-schema JSON version unsupported: got {}, expected >= 1".
- `:336-348` `json_flag_names` doc, old first lines "shell out to `<cli> gui-schema` (when the CLI's
  `gui-schema-capable` flag is `true` in `pinned-upstream.toml`), parse ... Returns `None` if: - `gui-schema-capable
  = false` for the CLI (caller falls back to the v0.1 regex-on-`--help` path). - The CLI is not in ..."; new: drop
  the parenthesis and the first bullet; the remaining bullets stay; append the line "The schema-mirror gate treats
  `None` as a failure (no `--help` fallback)."
- `:363-368` warn text, old "{} gui-schema exited non-zero ({}); falling back to regex path"; new
  "{} gui-schema exited non-zero ({})".
- `:377-382` `run_gui_schema_json` doc, old "run `<cli> gui-schema` (gui-schema-capable CLIs only) and return its
  stdout JSON. `None` when the CLI is not gui-schema-capable, absent from `pinned-upstream.toml`, ..."; new "run
  `<cli> gui-schema` and return its stdout JSON. `None` when the CLI is absent from `pinned-upstream.toml`, ...".
- `:437-439` old "`None` when the CLI is not gui-schema-capable / the binary is unavailable (caller LOUD-SKIPs)."; new
  "`None` when the binary is unavailable or its `gui-schema` fails (the caller panics)." (The callers at
  `tests/schema_mirror_defaults_drift.rs:166-178` panic; "LOUD-SKIP" was already stale.)

### 2.3 `pinned-upstream.toml`

Delete `:33-37` (the four-line "v0.2 Phase C.1: GUI consults ..." comment and `gui-schema-capable = true`) and the
`gui-schema-capable = true` lines `:57`, `:78`, `:88`. No other line changes.

### 2.4 tk-3g help texts (holder-visible, `src/schema/mnemonic.rs`)

Restore (`:960-962`), old:

    Override the 1-hour search-time ceiling for a multisig template completion. Must be ≥ the printed estimate. Accepts a humantime duration (e.g. 2h, 90min).

new:

    DEPRECATED and IGNORED since v0.99.0 — accepted so existing scripts do not fail on an unknown flag, but it changes nothing. There is no longer a search-time ceiling to acknowledge: `restore` runs the search until it finishes. Still parses a humantime duration (e.g. `2h`, `90min`).

Verify-bundle (`:1389-1391`), old:

    Override the 1-hour search-time ceiling for a multisig template completion (mirrors restore --accept-search-time). Must be ≥ the printed estimate. Humantime duration (2h, 90min).

new:

    DEPRECATED and IGNORED since v0.99.0 (as on `restore`) — accepted so existing scripts do not fail on an unknown flag, but it changes nothing. There is no search-time ceiling any more: the completion runs the search until it finishes. Still parses a humantime duration (e.g. `2h`, `90min`) when a search runs.

DECIDED: the toolkit's `--help` sentences verbatim, except that the clause after the colon becomes "`restore` runs the search until it finishes" (restore) and "the completion runs the search until it finishes" (verify-bundle), with a closing full stop. Reason: the GUI runs the CLI to completion inside the Run click (`src/app_window.rs:1370-1380`) with no terminal, so a GUI holder neither sees the estimate or progress while it scans (they reach the stderr pane only when the run ends) nor can stop it with Ctrl-C; every other GUI help string ends with a full stop. DECIDED (coordinator, 2026-12-01; GUI blocks during Run, `src/app_window.rs:1370-1380`): adopt this "runs until it finishes" wording. Field kind, name, `required`, `repeating`, `secret`, `default_value` and `global` are unchanged.

### 2.5 Lockstep: GUI manual (mnemonic-toolkit, separate PR)

Carried by a mnemonic-toolkit PR (branch name chosen by its builder), independent of this GUI PR; neither blocks the
other. No CLI flag or printed text changes, so the CLI manual `docs/manual/src/40-cli-reference/` does not change.

- `docs/manual-gui/src/40-mnemonic/4d-restore.md:66`, old "— override the adaptive search-time ceiling"; new
  "— deprecated and ignored since v0.99.0".
- `docs/manual-gui/src/40-mnemonic/4d-restore.md:635-638`, old "(#28 phase 2) Override the adaptive ~1-hour
  search-time ceiling for a multisig-template completion. Must be ≥ the tool's printed estimated exhaustive time (a
  forced acknowledgment). Accepts a humantime duration (e.g. `2h`, `90min`). The GUI renders this as a Text widget."
  New: "Deprecated and ignored since v0.99.0: accepted so existing scripts do not fail on an unknown flag, but it
  changes nothing. There is no search-time ceiling any more; `restore` runs the search until it finishes. The GUI keeps the field so its form mirrors the CLI, and renders it as a Text widget."
- `docs/manual-gui/src/40-mnemonic/43-verify-bundle.md:49`, old "— override the adaptive search-time ceiling"; new
  "— deprecated and ignored since v0.99.0".
- `docs/manual-gui/src/40-mnemonic/43-verify-bundle.md:380-384`, old "(#28 phase 2) Override the adaptive ~1-hour
  search-time ceiling for a multisig-template completion (mirrors [`restore
  --accept-search-time`](#mnemonic-restore-accept-search-time)). Must be ≥ the printed exhaustive-time estimate (a
  forced acknowledgment). Accepts a humantime duration (e.g. `2h`, `90min`). The GUI renders this as a Text widget."
  New: "Deprecated and ignored since v0.99.0 (as on [`restore
  --accept-search-time`](#mnemonic-restore-accept-search-time)): accepted so existing scripts do not fail on an
  unknown flag, but it changes nothing. There is no search-time ceiling any more; the completion runs the search until it finishes. The GUI keeps the field so its form mirrors the CLI, and renders it as a
  Text widget."

DECIDED: the manual drops "(#28 phase 2)" (a provenance tag for a behaviour that no longer exists) and keeps the
anchor ids and the Text-widget sentence (the form still shows the field).

DECIDED: the toolkit PR adds one paragraph at the top of `## [Unreleased]` in `docs/manual-gui/CHANGELOG.md`: "**`--accept-search-time` is described as deprecated and ignored** (Restore, Verify Bundle). The GUI manual said it overrode an adaptive ~1-hour search-time ceiling; the toolkit has had no ceiling since v0.99.0 and ignores the flag. The form keeps the field." The toolkit's root `CHANGELOG.md` does not change (no CLI change).

When it can land. The GUI help change sends nothing new: the field and its argv are unchanged, and the pinned
v0.108.0 and the v0.109.0 repin both accept `--accept-search-time` (their `--help` above). It can land before or
after the repin. The toolkit manual-gui PR can land at any time.

### 2.6 CHANGELOG (`## Unreleased`, `CHANGELOG.md:6`)

DECIDED (the repo records every holder-visible and gate change there):

- "**`--accept-search-time` help** (`restore`, `verify-bundle`) now says the flag is deprecated and ignored since
  toolkit v0.99.0, as the toolkit's own `--help` does; it said it overrode a 1-hour search-time ceiling that no
  longer exists. The field stays, so the form still mirrors the CLI (dead-code sweep tk-3g)."
- "**The schema-mirror gate fails when `gui-schema` fails.** It no longer falls back to a regex over `--help`, which
  let a broken or incomplete `gui-schema` pass; the unused `gui-schema-capable` key is gone from
  `pinned-upstream.toml` (dead-code sweep G6)."

## 3. Tests that change (all in `tests/`, D class)

`tests/schema_mirror.rs`:

- `:1-9` file doc, old "shell out to `<cli> <subcommand> --help`, regex-extract every `--<flag-name>` token, and
  assert set-equality with the schema's flag-name set (excluding the auto-injected `--help`)."; new "take the
  upstream flag-name set from `<cli> gui-schema` (`schema_check::json_flag_names`) and assert set-equality with the
  schema's flag-name set. A `gui-schema` that fails or lacks a mirrored subcommand fails the test: there is no
  `--help` fallback (dead-code sweep G6)." The binary-lookup paragraph stays.
- `:94-109` `assert_schema_matches_help`: drop the comment `:94-102`; `None` panics with the §2.1 message.
- Delete `help_text_flag_names` (`:56-88`) and `extract_flag_names` (`:17-43`), whose only other caller is its own
  unit test; delete that test `extract_flag_names_handles_basic_help_text` (`:515-525`).
- Delete `pinned_upstream_gui_schema_capable_all_true_at_c3` (`:452-475`). DECIDED: no replacement test. Reason: the
  key has no reader; serde ignores an unknown key, so a stray one is inert.
- `schema_check_json_invokes_gui_schema_on_capable_cli` (`:400-450`): rename to
  `schema_check_json_invokes_gui_schema`; its comment `:402-404` drops "all four CLIs are now `gui-schema-capable =
  true` in pinned-upstream.toml, in lockstep with the bumped tags (...)"; its message `:443` becomes
  "gui-schema expects Some(_) for {cli} {sub}; got None". DECIDED: its dev-laptop skip on a failing probe stays
  (the four mirror tests now carry the failure).
- The four mirror tests keep their names (`{mnemonic,md,ms,mk}_schema_flag_names_match_help_text`). DECIDED: CI
  and other docs name them; a rename is churn with no reader.
- NEW `schema_mirror_fails_when_gui_schema_fails` (TRACE G6-1), `#[cfg(unix)]`. It writes a stub script to
  `Path::new(env!("CARGO_TARGET_TMPDIR")).join("g6-stub-md")` (mode 0755, using the compile-time directory) that, when its first argument is `gui-schema`, prints
  `stub: gui-schema refused` to stderr and exits 1, and otherwise `exec`s the real md (`resolve_bin("md")`) with all
  arguments. It then runs its own test binary (`std::env::current_exe()`) with arguments
  `md_schema_flag_names_match_help_text --exact` and `MD_BIN` set to the stub, captures stdout and stderr, and
  asserts (a) the child did not succeed and (b) its output contains ``no flag set for `md inspect` `` and
  ``This gate has no `--help` fallback``. On a child that succeeded, the message is "G6: the md mirror test passed
  with `md gui-schema` refused; the schema-mirror gate must fail instead of falling back to --help". Re-running the
  binary as a child keeps the env change out of the parent (libtest runs tests as threads; `cargo test --test
  schema_mirror` in CI, `schema-mirror.yml:183`). `md inspect` is the first `md` subcommand the mirror checks
  (`src/schema/md.rs:1165`).

`tests/schema_mirror_defaults_drift.rs:168-169` and `:254-255`: "returned None despite a resolvable,
gui-schema-capable binary" becomes "returned None despite a resolvable binary".

No test changes for tk-3g (§1: nothing pins the string).

## 4. RED rows (run on 9e611a2)

Setup (signet-free: no key material involved). Stub directory `/scratch/cache/wt-gui-dc-g3-stub/` holds `mnemonic`,
`md`, `ms`, `mk`, each a shell script that exits 1 with `stub: gui-schema refused` on stderr for `gui-schema` and
otherwise `exec`s the pinned binary in `/scratch/cache/tk-pinned-root/bin/` (`mnemonic 0.108.0`, `md 0.22.1`,
`ms 0.22.0`, `mk 0.18.0`, the `pinned-upstream.toml` tags). Script: `/scratch/cache/wt-gui-dc-g3-stub/run-red.sh`.
Every run: `env -u DISPLAY -u WAYLAND_DISPLAY -u MNEMONIC_BIN -u MD_BIN -u MS_BIN -u MK_BIN`,
`/scratch/cache/fakebin` first in PATH (then the stub directory and the pinned binary directory `/scratch/cache/tk-pinned-root/bin/`, all ahead of `~/.cargo/bin`), `cargo nextest run --locked --target-dir /scratch/cache/wt-gui-dc-g3-target
--build-jobs 6 -j 6 --no-fail-fast --test schema_mirror -E 'test(/_schema_flag_names_match_help_text$/)'`.

R0 (baseline, pinned binaries first on PATH), output (`/scratch/cache/wt-gui-dc-g3-stub/red.log`):

        PASS [   0.024s] (1/4) mnemonic-gui::schema_mirror mk_schema_flag_names_match_help_text
        PASS [   0.035s] (2/4) mnemonic-gui::schema_mirror ms_schema_flag_names_match_help_text
        PASS [   0.039s] (3/4) mnemonic-gui::schema_mirror md_schema_flag_names_match_help_text
        PASS [   0.265s] (4/4) mnemonic-gui::schema_mirror mnemonic_schema_flag_names_match_help_text
     Summary [   0.265s] 4 tests run: 4 passed, 17 skipped

R1 (G6: the stub directory between fakebin and the pinned binaries on PATH, so every `gui-schema` exits 1). It is
RED for the stated reason: the gate never says `gui-schema` failed. It falls back to `--help`, passes the leading
subcommands (`md inspect`, `encode`, ... up to `repair`), and reports false drift:

    schema-mirror drift for `mk encode`:
      only in schema: []
      only in upstream: ["--keys"]
    schema-mirror drift for `mnemonic bundle`:
      only in schema: []
      only in upstream: ["--format", "--ms1", "--origin"]
    schema-mirror drift for `ms decode`:
      only in schema: []
      only in upstream: ["--out"]
    schema-mirror drift for `md repair`:
      only in schema: []
      only in upstream: ["--force-chunked"]
     Summary [   0.049s] 4 tests run: 0 passed, 4 failed, 17 skipped

None of these flags is drift: R0, on the same binaries, passes. After the fix each test fails at its first
subcommand with the §2.1 message (G2).

R2 (TRACE G6-1, `schema_mirror_fails_when_gui_schema_fails`). The author added the §3 test to a scratch copy of
`tests/schema_mirror.rs` at 9e611a2, ran it, and reverted (`/scratch/cache/wt-gui-dc-g3-stub/run-g3.sh`, logs
`g3-red.log`, `g3-green-proto.log`). Under nextest and under `cargo test --test schema_mirror` it FAILS at its
message assertion (``no flag set for `md inspect` ``), because the child fails with the fallback's
``schema-mirror drift for `md repair` `` instead:

        FAIL [   0.181s] (1/1) mnemonic-gui::schema_mirror schema_mirror_fails_when_gui_schema_fails
    nextest exit 100
    test schema_mirror_fails_when_gui_schema_fails ... FAILED
    libtest exit 101

With the §2.1 panic patched into the scratch copy, the same test PASSES under both runners, and R1 fails all four
tests with the §2.1 message, e.g. ``schema-mirror: no flag set for `md inspect` from `md gui-schema`; run `md gui-schema` to see why. If it fails or prints no JSON, put the pinned md (pinned-upstream.toml) first on PATH or set MD_BIN. If its JSON has no `inspect`, the pinned md does not offer that subcommand to GUIs: fix or remove the `inspect` entry in src/schema/md.rs. This gate has no `--help` fallback.`` (and the same for `mnemonic
addresses`, `ms inspect`, `mk inspect`). The scratch edits are reverted; the commit holds only this document.

tk-3g has no failing-test RED (nothing pins a help string, §1). Its RED is R3:
`git grep -n "1-hour search-time ceiling" -- src` at 9e611a2 prints `src/schema/mnemonic.rs:960` and `:1389`; the
pinned `mnemonic restore --help` / `verify-bundle --help` print "DEPRECATED and IGNORED since v0.99.0" (§1).

## 5. GREEN rows (the build runs these)

- G1: R0 again: 4 passed.
- G2: R1 again: all four mirror tests FAIL, each with the §2.1 message for its first subcommand
  (``no flag set for `mnemonic addresses` ``, `` `md inspect` ``, `` `ms inspect` ``, `` `mk inspect` ``).
- G3: `schema_mirror_fails_when_gui_schema_fails` passes with the pinned binaries first on PATH. The build shows
  its RED first (test added, fix not): it fails at the message assertion, as R2.
- G4: `git grep -n gui-schema-capable -- src tests pinned-upstream.toml` prints nothing.
- G5: `git grep -n "1-hour search-time ceiling" -- src` prints nothing.
- G6: the full gate (below) passes.

Gate: every job of `build.yml` and `schema-mirror.yml`. Locally, before push, with the pinned binaries first on PATH (ahead of `~/.cargo/bin`, which holds other `mnemonic`/`md`/`ms`/`mk` builds) and `*_BIN` set as `schema-mirror.yml:178-182`: `cargo clippy --locked --all-targets -- -D warnings`; `cargo build --locked -p mnemonic-gui --no-default-features` and `cargo clippy --locked --no-default-features -- -D warnings` (job `headless`); `cargo +1.88.0 check --locked` (job `msrv`); `GUI_SNAPSHOTS=1 cargo test --locked --test gui_form_snapshots` (job `snapshots`); `cargo nextest run --locked` (whole suite); and `cargo test --locked --test schema_mirror` once (the CI step runs it under libtest, where G3's child re-exec matters). The `tutorial-snapshots` job and the release-build legs count as green CI on the head. No `cargo fmt --check`: CI has no fmt job and origin/master is not rustfmt-clean, so do not reformat. Run each once to a file and grep it. For the full nextest run set `XDG_CONFIG_HOME` to an empty directory (the fish test, papercuts.md:217).

## 6. Review class

A. `review-class.sh`'s path lists are mnemonic-refugium paths and would print nothing above D here, so this is set
by judgement, upward: `src/schema/mnemonic.rs` help strings are holder-facing text (A); `src/schema_check.rs` is
library code used only by tests (C); `tests/`, `pinned-upstream.toml`, `CHANGELOG.md` are D. Review: one Opus
executed-advice slice (hover both help strings in a running GUI, compare with `mnemonic restore --help` /
`verify-bundle --help` at the pin) and a Sonnet tests-can-fail slice (G6-1 and R1 must fail on a fallback).
`.github/`: no change is in scope (`schema-mirror.yml` reads only the tags); none is expected, and one appearing in
the diff is a finding.

## 7. FOLLOWUPS

None proposed. The flag's eventual removal belongs to tk-3 (a toolkit FOLLOWUP, handoff `:61`); when the toolkit
removes it, the GUI mirror drops the two `FlagSchema` entries in the same paired PR (repo `CLAUDE.md`
"Mirror invariant").
