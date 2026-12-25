# SPEC — `mr`, `mt` and `me` tabs in mnemonic-gui

Status: **draft for Brian's review** (2026-11-28), revision 2 (R0 folded).
Nothing here is built. Brian asked for these tabs on 2026-11-28 ("5) yes",
to the question "should mnemonic-gui get tabs for mr, mt and me?").

Measured against these trees (local debug builds):

| repo | rev | binary prints |
| --- | --- | --- |
| mnemonic-gui | `f901421` (master) | — |
| mnemonic-refugium | `25051a0` (master) | `mr 0.1.0-alpha.2 (25051a06)` |
| mnemonic-transaction | `9b094e0` (main) | `mt 0.2.0` |
| mnemonic-engrave | `80dfaeb` (master) | `me 0.13.0` |
| mnemonic-toolkit | `d72a18b` (master) | — |

Flag lists come from `<bin> <verb> --help` on those builds. Open PRs that
move these surfaces are in §10; the mirror is written against the names
those PRs land. The R0 review is
`/mnt/project-files/gui-mr-mt-me-tabs/review-r0-opus.md` (project folder);
§12 maps each finding to where it is folded.

mr-gui (refugium-wallet) is a separate app and is not part of this.

---

## 1. What a tab is today

Four pieces exist for each of `mnemonic`, `md`, `ms`, `mk`.

1. **A `gui-schema` verb in the CLI.** One line of JSON describing the clap
   tree. `md`'s builder (`descriptor-mnemonic/crates/md-cli/src/cmd/gui_schema.rs`)
   emits version 1: `{version, cli, subcommands: [{name, flags: [{name,
   required, kind, choices}], positionals: [{name, required, repeating}]}]}`,
   and does not recurse into nested verbs. The toolkit emits version 5, which
   adds per-flag `default_value`, `global` and `secret`, and per-subcommand
   `conditional_rules`, and flattens nested verbs with a hyphen
   (`seed-xor-split`). mk adds hand tables (`CLI_ONLY_FLAGS`,
   `REQUIRED_IN_GUI_FORM`) where the GUI form differs from clap on purpose.
2. **A hand mirror in the GUI.** `src/schema/<cli>.rs`, a static `Schema`.
   The tab list is `CliTab` (`src/app.rs`). Code that switches per CLI:
   `CliTab` matches in `app.rs` (incl. `AppState`'s per-CLI detect fields and
   `detect_all`), `app_window.rs`, `persistence.rs` (incl.
   `default_subcommand`, which is `"inspect"` for every codec tab),
   `form/render_emit.rs`, `form/fixtures.rs`, `form/widget.rs`; and
   CLI-name **string** matches in `schema_check.rs` (`PinnedRoot::entry`).
   The assembler un-flattens nested names only for `NESTED_PARENTS`
   (`form/invocation.rs`).
3. **A pin.** `pinned-upstream.toml` `[<cli>]`. CI (`schema-mirror.yml`,
   push to master, tags and dispatch; no `pull_request` trigger) runs
   `cargo install --git … --tag` per pin, and `tests/schema_mirror.rs`
   compares flag names with `<cli> gui-schema`. A second step installs the
   pinned **release binaries** through the toolkit `scripts/install.sh` at a
   pinned SHA into `$PINNED_BIN_DIR`, for the secret-channel measurement
   (`regen_check.py` loops over every pinned section, reads
   `$PINNED_BIN_DIR/<cli>` and `measured_with.json[cli]`, checks sha256, and
   requires a channel-table row for every secret source in the schema;
   `table_build.py` hard-codes the four CLIs).
   `Schema::pinned_version` is the minimum of the runtime gate
   `cli_version::gate_secret_run` (gui 0.64): a run that carries a secret is
   refused unless `<bin> --version` names the same program at that version or
   newer; a plan with no secret runs unprobed. `pinned_version_for` names the
   four CLIs, so a new tab must be added there or its secret runs are refused
   as "unknown binary". Non-secret runs are not gated: the GUI still runs
   whatever `path_detect` finds on PATH.
4. **Secret channels.** Each secret source has a measured row in
   `design/measurements/secret-channels/channel_table.json`; the planner
   (`src/form/channels/`, executable spec `plan.py`) sends it over `@env:`,
   stdin or an fd pipe (`pipe_payload_max` 4096 bytes). Only on Linux
   (`private_channels_on: ["linux"]`). Elsewhere no plan carries a secret:
   the GUI never puts a secret on a child's argv, on any OS (codex-gui-child-argv-env,
   policy P1/P3, Brian Q1 2026-12-03; the interim argv path is deleted) and
   every secret field of every tab is disabled, as B1 below does. An OS joins
   `private_channels_on` only when CI runs the real-binary channel tests
   there. A `Group` source (one stdin payload, values joined by `\n`) exists
   only for a repeating secret **positional** (`ms combine`), measured by
   `measure_groups.py` for `ms combine` alone.

Two more things every new tab inherits and must not reuse blindly:
- **Exit badge** (`render_exit_badge`, `app_window.rs:1307`): the scheme
  is read per binary from its root `--help` (`exit_scheme_cached`): a binary
  whose help ends with the exact exit legend is decoded bit by bit (shared
  table, 16 alone = amber "Corrected"); one with no `Exit status:` paragraph
  gets the old toolkit meanings (4 amber, 5 green for `repair`). mt, me and mr
  all print the legend. A failed probe or an unrecognised `Exit status:`
  paragraph selects `Undecoded`, which displays the exit code without
  assigning it a meaning.
- **Output pane** (`app_window.rs:430-478`): stdout and stderr as lossy
  UTF-8 text behind "show" checkboxes; no Copy, no Save. The run is
  synchronous on the UI thread, and its buffers are zeroized.

## 2. What is missing, per CLI

| | `mr` | `mt` | `me` |
| --- | --- | --- | --- |
| `gui-schema` verb | no | no | no |
| tag CI can `cargo install` | yes (`mr-cli-v0.1.0-alpha.2`, prerelease) | yes (`mt-cli-v0.2.0`) | yes (`v0.13.0`) |
| release archive | **no** (FOLLOWUP `w1-bi-13`) | yes | yes (with the `me-preview` sidecar) |
| in toolkit `install.sh` | no | no | no |
| name collides on PATH | **yes**: myrepos `mr` | **yes**: tape `mt`, Windows SDK `mt.exe` | no known |
| secret input on argv | refused, **no override** | accepted with a warning (§8.2f); `--allow-argv-secret` is a no-op kept for compatibility | refused, `--allow-argv-secret` on `seal`, `sysw pack` only |
| verbless form | no | no | **yes**: the NFC converter is `me` with no verb |

## 3. Scope: which verbs each tab shows

### 3.1 `mt` — `encode`, `decode`, `verify`, `inspect`

- The tab omits `mt repair`, now a hidden pointer to `mnemonic repair`.
- `--bitcoin-cli PATH` is a path widget on `encode`, `decode` and `inspect` (not
  `verify`): they ask a local node by themselves when `bitcoin-cli` answers, with no
  timeout, so the window freezes while they run, and a desktop-launched GUI's short
  PATH may not find `bitcoin-cli`, so a node-less run goes offline silently. Naming
  the flag makes the node required (a failure adds 32). `--offline` (in mt 0.3.0) is
  mirrored on `encode`, `decode` and `inspect`; it conflicts with `--bitcoin-cli`.
  `verify` never asks a node and refuses both (64), so its form omits them.
  `--transaction PATH` is mirrored on `verify` only (compare by full txid); `decode`
  and `inspect` refuse it (64). The form says all of this.

### 3.2 `me` — `ndef`, `bundle`, `seal`, `sysw-pack`, `sysw-show`, `sysw-wipe`

- **The converter gets a verb.** `me ndef` (CLI-Consistency CLI-17), bare
  `me` kept as its alias; the form runs `me ndef`. (Rejected alternative: a
  form with an empty subcommand name, new to the assembler and persistence.)
- Nested verbs use the toolkit's hyphen flattening (`sysw-pack`), `"sysw"`
  joins `NESTED_PARENTS`, and `me gui-schema` recurses into `sysw`.
- **`hash` is not shown in the first tab.** It takes records only on argv
  and refuses `mt1` altogether (use `sysw pack` for it). With no `--in` or stdin, a GUI form for it would
  either put records on argv or offer half the verb. It comes back when `me
  hash` gains `--in`/stdin.
- `bundle --preview`: not gated by the GUI. `me` finds `me-preview` beside
  its own executable or through `ME_PREVIEW_BIN` (never PATH), and without it
  prints a note and still writes the manifest; the form shows that note.
- `sysw-pack --passphrase-ask` reads the terminal (`rpassword`), which a GUI
  does not have (and from a terminal-launched GUI it would block the UI
  thread on that terminal). It goes in `me gui-schema`'s `CLI_ONLY_FLAGS`
  table, as mk does, so the mirror omits it. `--passphrase-words N` (the
  default) and `--no-passphrase` stay. After CLI-10 the three become
  `--seal-passphrase-*`; the mirror takes the canonical names only.
- **Binary output goes to a file.** `sysw-pack`, `sysw-wipe`, `seal` and
  `ndef` (raw NDEF) produce binary; their forms require `--out` (a save-file
  widget). `ndef` with `--hex`/`--base64` may print to the pane.

### 3.3 `mr` — public verbs first

`mr` has about 290 flags (`create` alone 78), and its seed inputs need
planner work (§4.3), so it comes in steps.

- **Step 1 (this spec):** `decode`, `units`, `current`, `procedure`,
  `verify`, `member`, `address`, `export`, `lost-or-stolen`, and `repair` only
  if per-format repair stays visible. In step 1 the typed and prompted
  seed-bearing flags (`--seeds`,
  `--passphrase-stdin`, the refused `--passphrase`, and on `verify` the
  parentage form's `--hot-record`, `--hot-key`, `--hot-parent-fp` and
  `--hot-parent-passphrase` (the form needs seed L's seed, and
  `--hot-parent-passphrase yes` makes `mr` ask seed L's passphrase on stdin
  when neither passphrase flag is given) are in `mr gui-schema`’s
  `CLI_ONLY_FLAGS`. Forms accept public cards, ids, keys and records. Typed
  seeds remain a CLI task. Seeds and
  passphrases from files the holder picks are in step 1: `--seeds-file` and
  `--passphrase-file N=PATH` (on `verify`, `member`, `address` and `export`)
  are repeating Open rows. Seeds are read in file order. For `--passphrase-file`, use a
  row of seed position and path, sent as `N=PATH`. N counts seeds across all files. `--seed-language N=LANG` (a repeating row of seed position and a dropdown of `mr`'s ten list names, sent as
  `N=LANG`) and `--accept-seed-language N` (a repeating seed-position row) are ordinary rows on the same four verbs,
  not secret: a seed in a seeds file that is not English needs `--accept-seed-language N`, and a `0x00` ms1 plate of
  one also `--seed-language N=LANG`; without them `mr` refuses it (exit 8) naming the flag. The GUI passes
  the path and never opens the file; `mr` reads it and checks a seeds file’s permissions (§4.3). The paths in these rows are remembered between runs like any other path row (the file contents never are) (Brian 2026-12-02). They
  are listed in mr’s internal `SECRET_FILE_FLAGS` table and emitted as ordinary `secret: false` flags, so there
  is no GUI-held secret, no channel row, no release archive and no planner
  change, and the rows work on every OS. The parentage form stays CLI-only. See the mr specification §19,
  item 4 for `--hot-record` and the eleven flags that require it.
  The build derives and cross-checks the `CLI_ONLY_FLAGS` list against help.
  `--hot-parent-passphrase` stays hand-listed because only the error mentions the prompt. A
  test fails if a flag that reads a seed or a passphrase (from stdin, a file
  or a prompt) is in neither `CLI_ONLY_FLAGS` nor `SECRET_FILE_FLAGS`.
- **Step 2:** typed seeds and passphrases (Decision A1; B1 off Linux). Needs
  the `mr` release archive (`w1-bi-13`) and the planner work in §4.3.
- **Step 3:** `create`, `upgrade` with their own form design (most of their
  flags are `--accept-*` and seat attestations; they want the archetype-form
  treatment `build-descriptor` got).
- **Never:** `root`, `child` (offline-computer verbs, moving to `mr-sitting`
  under `w1-bi-17`; `mr root` reads coin, dice or pill draws), `vectors`
  (hidden developer verb).
- `--network` is a clap `global` arg on `mr`; `mr gui-schema` emits it on
  each verb with `global: true`, as the toolkit does. Dropdown: `main`,
  `signet`, `testnet`, `regtest`; default `main`.
- The card (`<mr1>...` positional) is each verb's main input; every step-1
  verb mirrors its positional.
- `persistence::default_subcommand` needs a value per new tab (`mr` and
  `me` have no `inspect`): `decode` for `mr`, `inspect` for `mt`, `ndef` for
  `me`.

## 4. Secrets

### 4.1 Inputs

| CLI | input | CLI channels | GUI source |
| --- | --- | --- | --- |
| `mt` | `encode`'s signed transaction; `decode`/`verify`/`inspect`'s mt1 strings (bearer) | `--in PATH`, stdin (default), argv (accepted, with a warning; the GUI never uses it) | one multi-line secret field, sent on **stdin** (no 4096-byte fd cap); `--in` stays an ordinary path widget for a file the user already has |
| `me` | `ndef` input when it is `mt1` (bearer) | `--in FILE`, stdin | one secret field on stdin; the whole field is secret class whatever it holds |
| `me` | `seal` records to encrypt; `sysw-pack` records of a secret or bearer class: ms1 (incl. kind-0x03 preimage), a raw BIP-39 mnemonic, `phrase:`, `pass:`, `tx:`, `mt1` | `seal`: `--in`, argv (fixtures only); `sysw-pack`: `--in`, stdin, `-` positional, argv with override | one multi-line secret field on stdin; the `seal [PAYLOAD]` and `sysw-pack [RECORDS]` positionals are not mirrored as form rows (they are argv) |
| `me` | `bundle` strings | public; the CLI refuses secret ones | ordinary field |
| `mr` | step 1: `--seeds-file`, `--passphrase-file N=PATH` | the file, read by `mr` | a Browse… path row; the GUI passes the path and never reads the file; not a secret field, so enabled on every OS |

`--in` is never marked secret: it is a path, and the GUI never sees the
file's content. The secret attribute marks a value the GUI holds.

Unchanged rules apply: trailing CR/LF and channel-lookalike refusals, never
persist, run-confirm, no fallback to argv. The CR/LF refusal would trip on a
pasted file, so a multi-line secret field strips **one** trailing newline
before planning and refuses any further trailing CR/LF. Whether that matches
how each CLI reads a trailing newline on stdin is measured with the channel
rows, not assumed. This is a planner change and gets a test.

### 4.2 Outputs

| form | output | GUI treatment |
| --- | --- | --- |
| `mt decode` | broadcastable hex (bearer) | stdout masked with reveal, never persisted |
| `mt encode` | mt1 strings (bearer) | masked with reveal |
| `me ndef --hex`/`--base64` | an encoded mt1 when the input was mt1 | masked with reveal (always, since the GUI does not classify the input) |
| `me sysw-show` | records, incl. `tx:`/`mt1` in clear | masked with reveal |
| `me seal`, `me sysw-pack` | the generated passphrase, **on stderr, once** | stderr forced visible for these forms (the "show stderr" box cannot hide it), masked with reveal, the form says "write it down now" |
| `ms encode`, `ms decode`, `ms inspect`, `ms repair`, `ms split`, `ms combine` | ms1 strings, the recovered phrase and entropy, the decoded payload (private) | stdout masked with reveal (codex-gui-output-private, 2026-12-03) |
| `ms hashlock` | the preimage card on stderr (text mode) and `preimage_hex` / `preimage_ms1` on stdout (`--json`) | stdout and stderr both masked with reveal (`SecretOutput::StdoutAndStderr`) |
| `mnemonic bundle`, `derive-child`, `electrum-decrypt`, `nostr`, `silent-payment`, `final-word`, `seed-xor split`/`combine`, `seedqr encode`/`decode`, `slip39 split`/`combine`, `ms-shares split`/`combine` | the toolkit's own `PrivateKeyMaterial` class (cards, shares, WIF, spend keys, a decrypted wallet) | stdout masked with reveal (`bundle` and `nostr` also when their output is watch-only: the GUI does not classify the input) |
| `mnemonic convert` | private when a `--to` target is a secret node type (`phrase`, `entropy`, `xprv`, `wif`, `ms1`, `bip38`, `electrum-phrase`, `seedqr`, `minikey`: the toolkit's `SECRET_NODE_TYPES_ARGV`) | stdout masked with reveal when any `--to VALUE` or `--to=VALUE` names one; a public target (`xpub`, `fingerprint`, `path`, `address`) shows at once |
| `mnemonic inspect`, `repair` | a decoded or repaired ms1 card | masked with reveal when `--ms1` is given |
| `mnemonic import-wallet` | entropy when a seed overlay is supplied | masked with reveal when `--ms1` or `--slot` is given |
| `mnemonic verify-nonce` | the nonce | masked with reveal when `--show-nonce` is given |
| every other `mnemonic`, `ms`, `md`, `mk`, `mr` verb | public keys, descriptors, addresses, verdicts, the manual | shown at once, no reveal box (Astra's blanket hide of every run is not taken) |
| binary outputs | — | `--out` required (§3.2), never rendered |

"Masked with reveal" is new output-pane work: a per-form `secret_output`
attribute in the mirror, a reveal toggle, no autosave of the pane, and a
Copy button that warns before writing bearer text to the clipboard (none of
this exists today; the pane has no Copy).

**Files the forms write.** Each CLI creates its own output files through its
own flag (`me … --out`, `--manifest`, `mt encode --out`, `mt repair --out`,
`mr export --heir-file`), owner-only on unix, with its own same-file refusal;
the GUI writes no artifact file and the pane has no Save (`mt decode` has no
`--out` by mt's design). Before Run, for each Save-dialog path row whose path
exists and is not a folder, in form order, the GUI asks `A file already exists
at <path>. Replace it?`: **Replace** goes on, **Go back** does not run (Brian
2026-11-23 Q4; built GUI-wide by §5 item 4a).

### 4.3 What `mr` step 2 needs (for Brian's decisions, not built here)

- `mr`'s secrets arrive on stdin (`--seeds -`, `--passphrase-stdin N`, and
  the parentage prompt) or from files (`--seeds-file`, which `mr` refuses on
  unix unless it is the user's own with no group or other permission, and off
  unix reads with a note that it cannot check; `--passphrase-file N=PATH`,
  which `mr` reads with no permission check). The GUI passes their paths and
  never creates, opens or checks them, and its stdin
  order is **normative** (errata E92: seeds first; spec §5c "Questions on
  stdin"; `--passphrase-stdin N` lines after the seeds, in flag order, each
  read once; seed L's parentage passphrase and step 3's `--passphrase N=-`
  are asked twice).
- The planner cannot do this today: a secret **flag** gives one stdin source
  per row and the planner refuses two stdin sources; `--seeds` takes exactly
  one `-`; `mr` joins seeds itself from lines ended by an empty line or EOF,
  and reads a pipe as plain input.
- So step 2 needs a flag-site group form (one `--seeds -` token, every seed
  in one payload), a measurement for it, `plan.py` and Rust planner changes in
  step (T8 parity), and an `mr` Copy hint.

**Decision A: more than one `mr` secret in one run.**
- **A1 (recommended):** the GUI writes the stdin script in `mr`'s normative
  order (seeds, one per line, ended by an empty line; then one line per
  `--passphrase-stdin N` flag, in the order the flags are given, each read
  once; only the `verify` parentage passphrase and step 3's `--passphrase N=-`
  are asked twice). No `mr`
  change; the order is a published contract, pinned by a GUI test that runs
  the real binary.
- **A2:** `mr` accepts `@env:VAR` on `--seeds`, `--passphrase N=@env:VAR`
  and `--root` (CLI-10's convention). Each secret gets its own variable, but
  it is an `mr` spec round (errata, TRACE, manual pin) and must define the
  several-seed format (newline-joined, which `mr` would then split).
- **A3:** step 2 takes seeds without passphrases; a seed with a passphrase
  stays a CLI task.

**Ruled (Brian 2026-12-02):** A1 for typed secrets (step 2), plus file inputs
(step 1, §3.3) and the CLIs' own file outputs (§4.2).

**Decision B: secret forms on macOS and Windows** (all three CLIs).
Off Linux the existing interim plan puts secrets on argv. For `mr` there is
no override, so no plan exists; for `me seal` the argv channel is "for
fixtures and tests only"; for `mt` a whole transaction on argv can exceed
Windows' 32,767-character command line. For `mt` the CLI itself never
refuses a transaction on argv (it warns), so the GUI's private-channel rule is
the only guard, and the measured channel row must say so.
- **B1 (recommended):** off Linux, every secret field of the three new tabs
  is disabled, with its "Load from file…" (a loaded value would go on argv),
  with "secret input over a private channel is Linux-only in this release; on
  this system, give the file in <flag> instead", <flag> being `--in` (mt, me)
  or, on mr, `--seeds-file` for `--seeds` and `--passphrase-file` for `--passphrase-stdin`. Path rows the CLI reads itself
  are not secret fields and stay enabled; their public forms (`mr` step 1 including file paths, `me bundle`,
  `sysw-show`, `sysw-wipe`, and `ndef`/`mt` with `--in FILE`) work
  everywhere; `ndef`'s text field is secret class, so off Linux it takes a
  file only. Lifting it is the existing macOS/Windows channels FOLLOWUP.
- **B2:** accept the interim argv path for `mt` and `me` as the existing
  tabs do, and B1 for `mr` only.

**Ruled (Brian 2026-12-02):** B1. **Extended (Brian 2026-12-03, Q1):** B1 holds on
every tab, not only the three new ones: off Linux every secret field of every
tab is disabled with its "Load from file…", with B1's text (naming the field's
sibling file flag where it has one, "use the CLI directly" where not).

### 4.2 per-verb output masking (master, kept; codex-gui-output-private)

The result pane masks stdout and stderr per verb from the mirror's
`secret_output` attribute (`src/output_secrecy.rs`); the §4.2 table above
holds the rows, derived from the toolkit's `secret_advisory::OutputClass` per
verb at the pinned tag (`PrivateKeyMaterial` masks; `WatchOnly` and
`Template` do not). A secret-class result shows no stdout (and, for `me seal`
and `me sysw pack`, stderr) until the holder ticks "reveal"; `me seal`'s
one-time passphrase stays forced visible (masked) as before. A new result, a
clear and the exit of the window reset the reveal. Copy stdout and Copy
stderr keep the bearer warning.

**Clear result** (button in the output panel, shown while a result is held):
drops the captured result at once; `RunResult`'s `Drop` zeroizes argv, stdout
and stderr, and the pane also drops any pending Copy buffer and the reveal
state. Nothing in the pane is persisted. No printed text of any CLI changes.

**Not classified.** No other verb's stderr is classified secret beyond the two
passphrase cards and `ms hashlock`: no error path of the pinned CLIs
(`mnemonic`, `ms`) was measured echoing private input (the toolkit refuses a
secret on argv before parsing, and stdin errors name the problem, not the
value). A verb found to echo gets a row and a `StderrBearer` variant.

**Process memory.** At start the GUI sets RLIMIT_CORE to 0 and, on Linux,
PR_SET_DUMPABLE to 0, and on Windows sets the WER no-heap flag, so a crash
dump carries no heap. A failure prints one warning line and the GUI goes on;
it never exits for it (adapted from Astra's platform.rs).

## 5. Prerequisites (order matters)

1. **Toolkit installer** learns `mt` and `me` (release archives exist), and
   `mr` once `w1-bi-13` ships one. The installer pins exact tags, and
   `INSTALLER_SHA` must agree with `pinned-upstream.toml`, so this is two
   steps: the installer code (the first musl archive tags were `mt-cli-v0.3.0` and
   `v0.14.0`), then, after step 4's tags, a pin bump in the installer and a
   new `INSTALLER_SHA` in the same change as the GUI's `[mt] [me]` pins.
   Without it the secret-channel gate goes red the moment `[mt] [me]` are
   pinned (C1).
2. **GUI measurement scripts:** `table_build.py`'s CLI tuple and
   `regen_check.py` take an explicit **measured CLIs** list (in
   `channel_policy.json`) instead of every pinned section. A pinned CLI whose
   schema has no secret source (`mr` in step 1) is listed as unmeasured and
   named in the check's output; one with a secret source must be measured.
   `mr` joins the measured list only with a release archive, because a
   `cargo install` build's sha256 moves with the floating CI toolchain.
3. **CLI `gui-schema` verbs**, each through its repo's own gates (§6). `mr`'s verb
   emits the two file-input path flags (`--seeds-file`, `--passphrase-file`)
   with `secret: false`. The test pins the internal `SECRET_FILE_FLAGS` to exactly those two flags (§3.3).
4. **Tags** of those three (Brian).
4a. **GUI "Replace?" PR** (§4.2; Brian 2026-11-23 Q4): every tab's Save-dialog
   path rows; independent of items 1-4, so it is built in parallel, and the
   tabs PR bases on it.
5. **GUI tabs PR** (§7); it carries the two `mr` path rows (§3.3).

## 6. Changes in each CLI repo

Shape, all three: md's builder plus the toolkit v5 per-flag fields
(`secret`, `default_value`, `global`), `"version": 5`, each subcommand's
`conditional_rules` empty or omitted (the GUI parses that), recursion into
nested verbs with hyphen flattening, a `CLI_ONLY_FLAGS` table, and a test that
every visible verb appears and `gui-schema` does not (for `mr`, `root` and
`child` are also left out: they are never in the GUI, §3.3).

Secret sources are value flags with `secret: true`, plus positionals with a
new per-positional `secret` (toolkit positionals have none; the GUI's gate
learns to read it, §7). A verb that reads a secret from stdin by default carries `stdin_secret: true`
on its subcommand: `mt`'s `encode`, `decode`, `verify` and `inspect`, and
`me`'s `ndef`, `seal` and `sysw-pack`. The GUI sends that input on stdin with
no argv token. Every builder skips hidden args, as md's does (its test
`gui_schema_skips_hidden_args_and_subcommands`), so `mt`'s hidden `-`
positional (it admits only `-`, and stdin is already the default) is not in
the schema, and `sysw pack`'s `-` is spliced inside `[RECORDS]` in code, not
in clap. A schema's secret sources are its `secret: true` flags and
positionals and its `stdin_secret` verbs; `mr` step 1 has none. The GUI's readers ignore
unknown fields, so older GUIs are unaffected.

**Visible or hidden.** Recommended: **hidden** (`#[command(hide = true)]`),
like `mr vectors`. Visible would put a verb in mt's operator-ruled verb list
(`SPEC_mt_v0_1.md` §10 item 10, owned by mnemonic-engrave) and in mr's manual
lint (`ci/toolkit-manual.rev`, `cli-subcommands.list`), for a verb no person
runs. md/mk/ms have it visible; that difference is recorded, not copied.

Per repo, in its own process:
- **mnemonic-engrave (`me`):** `me gui-schema` (hidden) and `me ndef` with
  bare `me` as its alias, tests that `ndef` and bare `me` agree on every
  converter flag; a design note for both; the manual's `me` chapter gets
  `ndef` (a user verb). Also the spec note that `mt gui-schema` exists, since
  engrave owns mt's spec (next item).
- **mnemonic-transaction (`mt`):** after engrave's spec records it (re-sync
  of the spec copy), `mt gui-schema` (hidden).
- **mnemonic-refugium (`mr`):** a spec PR (spec text, errata E-entry, TRACE
  rows, build-impact note, `owed-to-build` FOLLOWUPS), then the build PR in a
  worktree with the phase-close gates and a whole-diff review. Hidden means no
  manual-pin bump; if Brian picks visible, the toolkit manual PR merges first
  and `ci/toolkit-manual.rev` moves before the mr PR is offered.

## 7. Changes in mnemonic-gui (one PR, after step 5's prerequisites)

- `CliTab::{Mr, Mt, Me}` at every site in §1.2, tab order `mnemonic, md, ms,
  mk, mr, mt, me`; `from_bin_name` for persisted `last_cli_tab`.
- **Identity probe before a tab is enabled:** the found binary first must
  answer `--version` with the expected name as its first token (`mt 0.`,
  not `mt-st`; a cheap, side-effect-free probe), and only then `gui-schema`
  with `"cli": "<expected>"`; otherwise the tab is disabled with
  a tooltip naming the path it found ("`/usr/bin/mt` is not mnemonic-transaction's
  `mt`"). This catches the tape tool, `mt.exe` and myrepos, and a binary too
  old to have `gui-schema`. Applied to all seven tabs.
- **Version gate:** extend `cli_version::pinned_version_for` with `mr`, `mt`,
  `me` (their `pinned_version` strings); the existing gate refuses a
  secret-bearing run of an older or differently named binary. There is no
  banner (Brian 2026-12-01): a non-secret run is not version-gated (as for md,
  ms and mk), and an older binary's own clap error is what the user sees. The
  numeric triple only is compared
  (`parse_version` drops `-alpha.N`), so `mr 0.1.0-alpha.1` and `-alpha.2` are
  not told apart.
- `src/schema/{mr,mt,me}.rs`, scoped as §3.
- A new `FlagKind` for `mr --passphrase-file`: a repeating row of a seed position (an integer from 1) and a path
  with a Browse… Open dialog, emitted as ONE token `N=PATH` after the flag (`--passphrase-file 2=/home/u/p2.txt`),
  one flag per row in row order; `gui-render` depicts it with the Open tag; it persists like a Path value.
  `--seeds-file` is a repeating `FlagKind::Path` (Open), one `--seeds-file PATH` per row in row order (`mr` reads
  the files in seed order).
- Path rows declare their dialog: Save for `--out`, `--manifest` and `mr
  export --heir-file`; Open for `--in`, `--keys-file`, `--transaction`, `--seeds-file` and
  `--passphrase-file`. The
  §4.2 question applies to every Save row.
- `pinned-upstream.toml` `[mr] [mt] [me]`, `PinnedRoot` fields, and the
  counts that assume four CLIs (`schema_mirror.rs`'s
  `…_all_true_at_c3`, `readme_pin_coherence.rs`, the workflow's pin loop,
  smoke steps and `*_BIN` envs).
- `schema-mirror.yml`: three `cargo install --git --tag` steps. Add a
  `pull_request` trigger for the mirror job (today no PR runs it), so the
  tabs PR is checked before merge; until the CLI tags exist it uses
  `--git --rev` of the CLI PR heads and stays a draft.
- Secret drift gate parameterised over CLIs, reading flags **and**
  positionals **and** `stdin_secret`, fail closed for each.
- Planner: the multi-line field's one-trailing-newline rule (§4.1); `mt` and
  `me` stdin sources measured and in `channel_table.json` (per prerequisite
  2); T-tests that each secret reaches exactly its input as the exact bytes.
  On a `stdin_secret` verb the secret field and `--in` are one input source
  (`ms_one_input_source`, order field then `--in`, required group): a filled
  field disables `--in`, because `mt` and `me` read `--in` and ignore stdin
  when given both (a persisted `--in` would otherwise win silently).
- Output pane: `secret_output` masking, forced stderr for `seal`/`sysw-pack`,
  Copy with a bearer warning (§4.2).
- **Exit badge:** no per-CLI table is needed. mt, me and mr print the shared
  legend, so `exit_badge` decodes them as Bits (me invalid input is 2; `mr
  repair` is 16, amber "Corrected", never green). The build adds tests that
  the three real binaries' root help is classified Bits.
- `missing_binary_tooltip` uses the URL and tag embedded from `pinned-upstream.toml`
  for each CLI. Use `--features cli-compiler` for md and a complete cargo
  command for mt; for `me`, the release archive (it carries
  the sidecar); for `mr`, that it has no archive yet.
- Forms that wait on a node or on `me-preview` say "the window waits while
  this runs" (a worker thread for runs is a separate follow-up).
- GUI manual (toolkit `docs/manual-gui`): a chapter per tab, same change;
  README and repo description list seven CLIs.

## 8. Tests the GUI PR adds

- schema mirror (names, dropdown values, defaults, `global`) for `mr`, `mt`,
  `me`, incl. hyphenated nested names and `NESTED_PARENTS` un-flattening.
- secret drift gate over the three, flags + positionals + `stdin_secret`.
- identity probe: a fake `mt` on PATH that is not ours disables the tab; a
  binary that fails `gui-schema` disables it.
- version gate with and without a commit suffix, and on a mismatch (a
  secret run is refused; a non-secret run proceeds with no banner), and
  `pinned_version_for` returns Some for the three new names.
- channel plans: `mt` and `me` stdin sources; the trailing-newline rule;
  on each `stdin_secret` form a filled secret field disables `--in` and the run's argv has no `--in`;
  off Linux the secret fields and their "Load from file…" disabled (B1) with
  the text naming the field's <flag>, and the `--in` path rows enabled; the
  §4.2 question on the new tabs' Save rows (the cases themselves are tested in
  §5 item 4a's PR). On `mr verify`, `member`, `address` and `export`, a run with a
  seeds file holding a non-English seed and the `--accept-seed-language N` row set reaches `mr`'s consent warning,
  and without it shows `mr`'s exit-8 refusal (real binary). For `mr` step 1: `--seeds-file` rows emit `--seeds-file A
  --seeds-file B` in row order; a `--passphrase-file` row of 2 and a path emits the one token `2=<path>`; both rows
  are enabled off Linux (forced non-Linux platform in the test); a run never opens the chosen files (a path to a
  mode-000 file still reaches `mr`, whose own refusal shows).
- output: masked stdout for the §4.2 forms; stderr cannot be hidden on
  `seal`/`sysw-pack`; nothing from the pane persists.
- exit badges: each of mt, me and mr is classified Bits; `mr repair` 16 is
  amber, not green.
- persistence: `last_cli_tab` round-trips the three names; each new tab's
  default subcommand; the never-persist sweep covers every new secret field.
- snapshot census and `manual_anchor_coverage` grow with the new forms.

## 9. Order of PRs

1. toolkit: installer learns `mt`, `me` (at today's tags). GUI:
   measured-CLIs list in the measurement scripts (can go in the tabs PR's
   first commit).
2. engrave: `me gui-schema`, `me ndef`, mt spec note. Then mt: `mt
   gui-schema`. mr: spec PR, then build PR. In parallel across repos.
3. Brian merges and tags; then the toolkit installer's pins move to the new
   `mt`/`me` tags (new `INSTALLER_SHA`).
4. GUI tabs PR: `mt` and `me` and `mr` step 1.
5. Later: `mr` step 2 (needs `w1-bi-13`, Decision A1), step 3; macOS/Windows
   channels; `me hash` with stdin.

## 10. In-flight PRs this touches

| PR | effect here |
| --- | --- |
| mnemonic-gui #64 (file picker, card intake, load-from-file), #58, #59 (exit codes), #61, #60, #65 | the tabs PR bases on master after #64 merges, or stacks on #64's branch. |
| mt #33 (exit codes, `--offline`), #36 (`mt repair`), #35 (musl release) | mirror has `--offline`; `repair` per the repair-move ruling; the installer reads the release archives #35 changes. |
| me #69 (exit codes), #71 (musl), #70, #72 | shared exit legend from #69; CLI-10 passphrase renames if they land first. |
| mr #250 (`--template-preset` → `--scheme`), #249 (exit codes), #246 (passphrase on read verbs) | step 1 mirrors `--scheme` (it matters in step 3); #246's prompts are step 2's concern. |
| toolkit repair move (`mnemonic repair`) | decides whether `mr repair` and `mt repair` appear. |

## 11. Open questions for Brian

Answered by Brian 2026-12-02: A (A1, plus file inputs and outputs: §3.3 step
1, §4.2), B (B1, §4.3), and C, D, E as recommended.
D amended by Brian 2026-12-02: file inputs move into step 1.

## 12. R0 findings and where they are folded

| finding | fold |
| --- | --- |
| C1 installer / measurement gate | §5 items 1-2, §9 step 1 |
| I1 no runtime version check | §1.3, §7 version gate |
| I2 PATH name collisions | §2 row, §7 identity probe |
| I3 planner group for a flag | §4.3, `mr` seed files in step 1, direct seed input in step 2 |
| I4 parentage prompt; stdin order normative | §3.3 CLI-only, §4.3, Decision A rewritten |
| I5 converter mt1; sysw classes; `hash` | §4.1 rows, §3.2 `hash` deferred |
| I6 secret/bearer/binary output | §4.2, §3.2 `--out` required |
| I7 exit badge | §1, §7 shared legend and fallback schemes |
| I8 `secret` on paths and positionals | §4.1, §6 shape, §7 gate |
| I9 repo process gates | §6 per repo, Decision E |
| I10 `me-preview` detection | §3.2 not gated |
| I11 argv off Linux for `me`/`mt` | Decision B covers all three |
| M1 nested names | §3.2, §6 |
| M2 global `--network` | §3.3 |
| M3 match sites | §1.2 |
| M4 hard-coded counts | §7 |
| M5 no PR trigger | §7 workflow |
| M6 `seal` has no `-` | §4.1 row |
| M7 `--passphrase-ask` mechanism | §3.2 `CLI_ONLY_FLAGS` |
| M8 synchronous runner | §3.1, §7 |
| M9 fd cap, CR/LF on pastes | §4.1 stdin, newline rule |
| M10 `@env:` format | Decision A2 |
| M11 install tooltip | §7 |
| M12 unverifiable claims | removed |

Re-review (Sonnet, `review-r1-sonnet.md`): 0 Critical, 2 Important (N1 installer order, N2 `sysw pack` stdin), 4 Minor; all six folded in §4.2, §5, §6, §7, §9 and Decision B.
