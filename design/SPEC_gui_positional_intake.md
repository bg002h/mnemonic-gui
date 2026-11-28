# SPEC — intake for the toolkit's unmirrored card positionals

Status: **DRAFT, spec only, not implemented.** Secret handling: needs an R0
review (opus) to 0C/0I before any code. Closes, if built:
`toolkit-secret-capable-positionals-unmirrored`,
`xpub-search-gui-positional-intake` (both `FOLLOWUPS.md`).

Tree: mnemonic-gui `f901421` (master). Pins (`pinned-upstream.toml`):
`mnemonic-toolkit-v0.107.1`, `descriptor-mnemonic-md-cli-v0.21.0`,
`ms-cli-v0.21.0`, `mk-cli-v0.17.0`. Every CLI fact below was run against the
pinned **release** binaries (installer `5da5c780`, `--no-gui --no-man`; their
sha256 equal `design/measurements/secret-channels/measured_with.json`) on
2026-11-28, or read at tag `mnemonic-toolkit-v0.107.1` (`3da05c5`).

## 1. What is unmirrored (measured)

`mnemonic gui-schema` at v0.107.1 emits positionals on 8 subcommands. The
hand schema mirrors 2 of them.

| subcommand | gui-schema positional | GUI today |
|---|---|---|
| `decode-address` | `address` (required) | mirrored, `DECODE_ADDRESS_POSITIONALS` `src/schema/mnemonic.rs:3923` |
| `word-card` | `words` (repeating) | mirrored, `WORD_CARD_POSITIONALS` `:4407` (public: word cards carry mk1/md1) |
| `inspect` | `extra_strings` (repeating) | `NO_POSITIONALS` (`:25`), entry `:4746` |
| `repair` | `extra_strings` (repeating) | `NO_POSITIONALS`, entry `:4737` |
| `verify-bundle` | `extra_strings` (repeating) | `NO_POSITIONALS`, entry `:4549` |
| `xpub-search-path-of-xpub` | `positional` (repeating) | `NO_POSITIONALS`, entry `:4773` |
| `xpub-search-account-of-descriptor` | `positional` (repeating) | `NO_POSITIONALS`, entry `:4781` |
| `xpub-search-passphrase-of-xpub` | `positional` (repeating) | `NO_POSITIONALS`, entry `:4797` |

(The FOLLOWUP counted 7; `word-card` arrived later and is public and
mirrored.) `xpub-search-address-of-xpub` (`:4789`) has no positional. Open
draft PR #61 adds `xpub-search-address-of-seed` with `NO_POSITIONALS` and a
comment that its `MS1` positional is deliberately not surfaced (§8).

### 1.1 How the toolkit treats them (v0.107.1)

- **`extra_strings`** (`cmd/inspect.rs:60-70`, `cmd/repair.rs:91`,
  `cmd/verify_bundle.rs:239-250`): each value self-routes by a
  case-insensitive `ms1`/`mk1`/`md1` prefix (`repair.rs:111`
  `classify_hrp_prefix`) into the SAME bucket as `--ms1`/`--mk1`/`--md1`,
  **flag values first, then positionals** (`repair.rs:317-330`,
  `verify_bundle.rs:2280-2298`). For `verify-bundle` the order is load-bearing:
  `mk1[i]` is cosigner `@i`.
- **xpub-search `positional`** (`cmd/xpub_search/seed_intake.rs:53-150`):
  exactly one value, ms1 only, mutually exclusive with
  `--phrase`/`--phrase-stdin`/`--ms1`/`--ms1-stdin`.
- **No private channel exists for any of these positionals.** Measured:

  | command | result |
  |---|---|
  | `inspect -- -` | exit 2, "positional argument '-' does not begin with a recognized HRP prefix" |
  | `inspect -- @env:XS` | exit 2, same |
  | `repair -- @env:XS` | exit 2, same |
  | `xpub-search path-of-xpub --target-xpub X -- -` / `-- @env:XS` | exit 1, "neither an ms1 card nor a recognized HRP prefix" |

  So a positional ms1 can only ever travel on argv. The planner's rule (never
  argv on Linux, DESIGN Part A §A8) therefore can never admit one.
- **The toolkit's argv-secret gate does not cover positionals.** Measured:
  `mnemonic inspect --ms1 <ms1>` is refused before parsing (F-679 gate), but
  `mnemonic repair <ms1>` and `mnemonic repair --allow-argv-secret -- <ms1>`
  both RUN (warning "secret material on argv (positional ms1)", exit 4, the
  corrected card on stdout), and `inspect -- <ms1>` reaches the codex32
  parser. This is a toolkit gap, owed upstream (§9 R1), and it is why the GUI
  must never emit a positional ms1 even on the interim (non-Linux) path.
- `inspect`/`repair` take ONE ms1: `inspect --ms1 - -- <ms1>` → exit 1
  "expected 1 ms1 card, got 2". `verify-bundle --ms1` is repeating.

## 2. Decision: sort pasted cards into the existing flag fields (no positional on argv)

Every capability the three `extra_strings` positionals offer already exists
in the GUI as the mirrored `--ms1` / `--mk1` / `--md1` fields
(`INSPECT_FLAGS` `:2644`, `REPAIR_FLAGS` `:2539`, `VERIFY_BUNDLE_FLAGS`
`:953`), and those fields already have measured channels
(`channel_table.json`: `mnemonic inspect --ms1` DashValue;
`mnemonic repair --ms1` DashValue; `mnemonic verify-bundle --ms1` DashValue +
EnvRef). What the positional adds is the "paste any card, it finds its kind"
convenience. The GUI provides that convenience **client-side**:

- A **"Cards (any kind)" intake** on `inspect`, `repair`, `verify-bundle`:
  repeating masked rows (one card per row, `SecretLineEdit`, the
  repeating-secret widget of `widget.rs` `render_with_dispatch`) plus a
  **"Sort into fields"** button.
- Sort classifies each non-empty row by the toolkit's own rule
  (trim, lowercase, `starts_with("ms1"|"mk1"|"md1")`) and APPENDS it to the
  end of the matching field's rows — exactly the toolkit's "flags first, then
  positionals" merge order, so argv, cosigner order and output are what the
  CLI's positional would have produced.
- All-or-nothing: if any row has no known prefix, or the sort would give
  `inspect`/`repair` a second ms1 (field already filled, or two ms1 rows),
  nothing moves and a refusal names the ROW NUMBER and the reason only —
  never the row's text.
- After a successful sort the intake rows are zeroized and removed.
- **No positional is ever emitted** for these subcommands; the schema keeps
  `NO_POSITIONALS`. The intake is not a `PositionalArgSchema` and not a
  `FlagSchema` (it never reaches argv), so `schema_mirror` (flag-name set),
  `gui_schema_conditional_drift`, the planner (`plan_sources`,
  `src/form/channels/mod.rs:445`), `channel_table.json`, `plan.py` and every
  measurement file are UNCHANGED.

**xpub-search positionals: not mirrored (WONTFIX, documented).** The
positional is one ms1, mutually exclusive with `--ms1`/`--ms1-stdin`, and has
no channel of its own; the mirrored `--ms1` field (channel StdinToggle
`--ms1-stdin`) is the same input over a private channel. An intake there
would only move an ms1 into `--ms1`. Recommendation: close
`xpub-search-gui-positional-intake` with this measurement, and say in the
`--ms1` help that it is also where a positional ms1 goes. (OQ-2.)

### 2.1 Rejected alternative: a real positional (`secret: true`) on argv

Mirroring `extra_strings` as `PositionalArgSchema { secret: true, repeating:
true }` would route it through `SourceForm::Group`
(`src/form/invocation.rs:497`), and T4's schema coverage
(`regen_check.py`, `enumerate_sources.rs:38`) would demand a channel-table
row for `mnemonic inspect <extra_strings>`. The measured row is "no channel"
(§1.1), so `plan_sources` would refuse every run carrying an ms1 positional
on Linux, and on macOS/Windows the interim plan would put the ms1 on argv
past a toolkit gate that does not check positionals. Mixed rows
(mk1 public, ms1 secret) also break the per-positional `secret` bit: the
whole group would be masked and planned as secret. Net: the same capability
as §2 with a refusal where §2 has a working run. Rejected unless the toolkit
first gives positionals a channel (OQ-1).

## 3. Schema and model

- No `src/schema/*` change. The three subcommands keep `NO_POSITIONALS`;
  the xpub-search entries too.
- New egui-free table `src/form/card_intake.rs` (not gated):
  `CARD_INTAKE: &[(&str /* "mnemonic <sub>" */, IntakeTargets)]` with
  `IntakeTargets { ms1: "--ms1", mk1: "--mk1", md1: "--md1", ms1_single: bool }`
  for `inspect` (single), `repair` (single), `verify-bundle` (repeating). A
  pure `sort_cards(rows: &[&str], ms1_already: usize, t: &IntakeTargets) ->
  Result<Sorted, IntakeRefusal>` (row indices only in the refusal).
- Rows live in `state.secret_widgets["intake:cards"]` — a NEW reserved key
  next to `"positional:<name>"`. `secret_widgets` is `#[serde(skip)]`
  (`src/schema/mod.rs:337-339`), so never-persist is type-level; the exit
  sweep (`secrets::zeroize_form_state`) already walks every `secret_widgets`
  row. Every row is treated as secret regardless of prefix (fail-closed: a
  half-typed `ms1…` must be masked before its prefix is complete).
- Writes into the targets: ms1 → the `--ms1` field's `SecretLineEdit`
  row(s) in `secret_widgets["--ms1"]` (the field's own storage; it is a secret
  flag); mk1/md1 → appended `FlagValue::Text` rows in `state.values` under
  `--mk1`/`--md1` (the repeating non-secret path). From there every existing
  rule applies unchanged: the private-key-content masking of public fields
  (`secrets::field_masks_private_key_content`), argv masks, planner, Preview,
  Copy, conditionals (`conditional::inspect`/`repair`, the 3-way
  at-least-one rule, `src/form/conditional.rs:999-1010`; `verify_bundle`
  `:384`).

## 4. Rendering, Run, Preview, Copy, persistence

- Render (`app_window.rs`, beside the flag grid on the three forms): header
  "Cards (any kind)" + `?` + "+ add", masked rows with reveal eye and ✕
  (the repeating-secret widget), "Sort into fields". Refusal text in red
  under the button.
- **Run while the intake holds unsorted rows: Run disabled** with the hint
  "sort the cards into their fields first". Never auto-sort at Run (the user
  must see where each card went before it is used; a silent move is how a
  card lands in the wrong cosigner slot). Copy and Preview likewise show a
  one-line note "N unsorted cards are not part of this command" and are
  otherwise computed from the fields only (they never read the intake).
- `should_confirm_run` (`src/secrets.rs:263`): unchanged; a sorted ms1 is in
  `--ms1` and already confirms. An unsorted intake cannot run (above).
- Persistence: nothing new persisted. `redact_for_persistence` already drops
  every positional (`src/persistence.rs:148`) and never sees
  `secret_widgets`. The I3 never-persist harness gains the intake key (test
  below).
- Paste-warn: rows reuse the secret widget, so the long-paste warning fires
  as on `--ms1`.
- `gui-render`: one placeholder line `  [ card intake: 0 rows ]` on the three
  forms (like the slot editor's), so the manual's `.gui` renders and the
  faithfulness gate see it; the gate models the header label presence.

## 5. Channels and measurements

- **No channel-table row is added or changed** under §2: the intake never
  reaches argv; each sorted card travels in a field whose channel is already
  measured (`mnemonic inspect --ms1`, `mnemonic repair --ms1`,
  `mnemonic verify-bundle --ms1`; `--mk1`/`--md1` are public).
- What must still be (re)verified, in the existing gates:
  - `secret_sources.txt` / T4 schema coverage: unchanged, because no
    schema source is added; `regen_check.py` must stay green untouched.
  - T2/T3' (`tests/secret_channels_t2.rs`, `t3prime`) gain cases where
    `--ms1` is filled BY a sort and `--mk1` rows were appended by it (same
    keys, so no new data rows).
  - A new real-binary leg (§6, `i4`) proves argv equivalence: the sorted
    form's run gives byte-identical stdout/exit to the toolkit's own
    positional invocation (fixture cards only).
- Binaries: the four pinned release binaries. They install here with
  `curl … mnemonic-toolkit/5da5c780…/scripts/install.sh | sh -s -- --no-gui
  --no-man --root DIR` (sha256 all match `measured_with.json`; verified
  2026-11-28). A source build from the sibling clones does NOT do: the clones
  carry no tags (`git fetch origin tag <t> --no-tags` works), and a source
  build's sha256 differs from `measured_with.json`, which T4 checks. (The md
  release archive on the md repo's own release page is not the file the
  installer ships either: its sha256 is `ef04e916…`, the installer's is
  `52c462aa…`; use the installer.)
- If OQ-1 is ever taken (a positional channel upstream), that is a new
  toolkit pin, and the regeneration is the existing pipeline:
  `BIN_DIR=<pinned bin> python3 design/measurements/secret-channels/regen_check.py --plans`
  after adding the keys to `cases*.py`; never hand-edit the JSON.

## 6. Tests (named; RED first)

Model (egui-free, `tests/card_intake.rs`):
1. `sort_appends_in_toolkit_merge_order` — existing `--mk1` rows stay first,
   sorted mk1s follow in row order; same for md1; verify-bundle ms1s too.
2. `sort_matches_classify_hrp_prefix_case_insensitively` — `MS1…`, `Mk1…`.
3. `sort_refuses_unknown_prefix_whole_batch_without_echo` — nothing moves;
   the refusal's `Display` contains the row number and NOT the row text
   (probe with a distinctive word).
4. `sort_refuses_second_ms1_on_inspect_and_repair` — field filled + one ms1
   row; two ms1 rows; verify-bundle accepts both.
5. `empty_rows_are_ignored`.
Widget/kittest (`tests/card_intake_widget.rs`):
6. `intake_rows_render_masked_with_reveal_eye`.
7. `sort_moves_ms1_into_the_ms1_secret_widget_and_zeroizes_the_intake`.
8. `run_is_disabled_while_the_intake_holds_rows`.
9. `preview_and_copy_never_read_the_intake` — a distinctive ms1 in an
   unsorted row is absent from Preview, Copy and argv.
10. `intake_never_emits_a_positional` — for every intake subcommand, argv
    after a sort has no `--` end-of-options marker and no positional token.
Hygiene:
11. `ui_harness_i3_secret_nopersist::intake_rows_never_persist` (extend the
    I3 net with the `intake:cards` key).
12. `exit_sweep_zeroizes_intake_rows` (`tests/run_holder_zeroize.rs` style).
Emit/faithfulness:
13. `gui_render_emit` exact pin for `mnemonic inspect` with the
    `[ card intake: 0 rows ]` line; faithfulness models it.
Real binary (`tests/ui_harness_i4_realcli.rs` style, `MNEMONIC_BIN`):
14. `sorted_intake_equals_toolkit_positional_output` — for inspect, repair,
    verify-bundle with fixture mk1/md1 (public) cards: GUI argv run vs
    `mnemonic <sub> -- <cards…>`: same stdout and exit. ms1 legs use the
    fixture ms1 over the planned channel vs the toolkit's positional run on
    a throwaway fixture (never a real secret).

## 7. Conditionals

No new conditional. The 3-way at-least-one rule already reads the fields the
sort fills. `verify-bundle`'s `--bundle-json` conflict
(`conflicts_with = "bundle_json"` on `extra_strings`) is satisfied by
construction: sorted cards are `--ms1/--mk1/--md1` values, which already
conflict with `--bundle-json` in the GUI conditional (`conditional::verify_bundle`).
The `--in`-style alternatives the md/ms/mk tabs have (`ms inspect <ms1>` vs
`--in`) are not touched: those positionals are already mirrored with their
measured `PosDash`/`InFile` channels.

## 8. Overlap with open PRs

- **PR #61** (`claude/address-of-seed`, contains PR #58): adds
  `xpub-search-address-of-seed` with `positional_args: NO_POSITIONALS` and
  re-measures `channel_table.json`, `measured_with.json` (toolkit sha256
  moves to a PR #230 build), `plans*.json`, `secret_sources.txt`. It covers
  **no positional**. This spec adds no file under
  `design/measurements/secret-channels/` and no schema source, so it does not
  conflict with #61's data. Textual overlap: `src/app_window.rs` (#61 changes
  ~24 lines there), `CHANGELOG.md`, `FOLLOWUPS.md`, and
  `tests/gui_render_faithfulness.rs` (#61 moves the form census 66 → 67;
  this spec's new placeholder line adds no form). Land after #61, or rebase
  onto it; the address-of-seed positional falls under §2's xpub-search
  WONTFIX (same `seed_intake.rs` shape, to be re-checked on the #230 build).
- **PR #58** (`claude/project-thread-utm1aa`, G1-G5): G1 (`cli_version`
  refuses a secret-bearing run on an older CLI) applies to sorted runs as to
  any run; G3 (0600 state.json) and G4 (paste warning names the channel) are
  orthogonal. No conflict beyond the shared files above.

## 9. Risks

- **R1 (toolkit, cross-repo):** a positional ms1 bypasses the toolkit's
  argv-secret gate (§1.1, measured). Not a GUI leak under §2 (the GUI never
  emits one), but the CLI is exposed to users typing it. File a toolkit
  FOLLOWUP (`positional-ms1-bypasses-argv-secret-gate`) with a companion
  here.
- **R2 order:** a sort that inserted rather than appended would reassign
  verify-bundle cosigner slots silently. Test 1 pins append; the UI shows
  where each card went before Run is enabled.
- **R3 misclassification:** the GUI rule must equal `classify_hrp_prefix`
  byte for byte (lowercase `starts_with`). If the toolkit's rule changes, the
  GUI could route a card the CLI would refuse. Test 14 (real binary) catches
  divergence at each pin bump.
- **R4 echo:** refusal text must not carry row text (test 3); the intake
  rows are masked from the first keystroke (fail-closed, §3).
- **R5 stale intake:** rows typed and never sorted stay in memory until
  sorted, removed or exit; they are never persisted and the exit sweep
  zeroizes them (test 12). Tab/subcommand switch keeps them, like other
  secret rows.
- **R6 scope creep:** an intake on `restore`/`bundle` (which take `--md1`
  etc.) is out of scope; the toolkit has no positional there.
- **R7 two couplings:** none moved; no pin bump, no toolkit lib change.

## 10. Open questions for the owner

1. **OQ-1 Real positional vs sort-into-fields.** Recommend sort-into-fields
   (§2). A true positional needs a toolkit change first (a positional that
   accepts a channel), and even then mixed public/secret rows plan badly.
2. **OQ-2 xpub-search positional.** Recommend WONTFIX: `--ms1`/`--ms1-stdin`
   is the same input over a private channel; add one help line instead.
3. **OQ-3 Run with unsorted rows.** Recommend Run disabled with a hint (no
   auto-sort), so every card's destination is seen before use.
4. **OQ-4 Toolkit gate gap (R1).** Recommend filing it upstream now; it is
   independent of the GUI work and is a real argv exposure in the CLI.
5. **OQ-5 Sequencing.** Recommend building after PR #61 merges (shared
   `app_window.rs`, census test), as a minor release with the manual-gui
   companion for the new intake rows.
