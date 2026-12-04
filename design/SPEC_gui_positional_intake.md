# SPEC — intake for the toolkit's unmirrored card positionals

Status: **GREEN (R0 round 2: 0C/0I/4M, folded in §12).** Round 1
(`design/agent-reports/positional-intake-spec-R0.md`: 1C/3I/7M) is folded in
§11, round 2 (`design/agent-reports/positional-intake-spec-R0-r2.md`) in §12.
It closes `toolkit-secret-capable-positionals-unmirrored` for
inspect/repair/verify-bundle, and proposes `xpub-search-gui-positional-intake`
as WONTFIX (owner to confirm). The owner asked for the intake before PR #61
lands, so it is built on master; only the §3 belt waits for #61 (OQ-5).

**Amended after the whole-diff review** (`design/agent-reports/card-intake-whole-diff-review.md`, 0C/2I/8M, folded in the implementation):
- Rule 5 now refuses an mk1/md1 row in three cases: it is not ASCII, a later group starts with `ms`, or it is longer than the longest card of its kind (mk1 111, md1 96). This is I2.
- A row with no `1` gets its own reason, and a whitespace-only row counts as blank (M2).
- `trim_in_place` reports an out-of-range trim, and the sort checks every range before anything moves (M1).
- The §5 T2/T3' cases are replaced by a plan-equality test (FOLLOWUP `card-intake-t2-t3prime-sorted-cases`).

**Tree.** Citations are at mnemonic-gui `ab23bf7` (branch
`claude/project-thread-xmm60t`, which carries the Browse… commits on top of
master `f901421`). Toolkit citations are at tag `mnemonic-toolkit-v0.107.1`
(`3da05c5`). Re-grep every citation at the implementation base (§8: that base
should include PR #61).

**Pins** (`pinned-upstream.toml`): `mnemonic-toolkit-v0.107.1`,
`descriptor-mnemonic-md-cli-v0.21.0`, `ms-cli-v0.21.0`, `mk-cli-v0.17.0`.
Every CLI fact below was run against the pinned **release** binaries
(installer `5da5c780`, `--no-gui --no-man`; their sha256 equal
`design/measurements/secret-channels/measured_with.json`) on 2026-11-28.

## 1. What is unmirrored (measured)

`mnemonic gui-schema` at v0.107.1 emits positionals on 8 subcommands. The hand
schema mirrors 2 of them. Line numbers below are `src/schema/mnemonic.rs`.

| subcommand | gui-schema positional | GUI today |
|---|---|---|
| `decode-address` | `address` (required) | mirrored, `DECODE_ADDRESS_POSITIONALS` `:3980` |
| `word-card` | `words` (repeating) | mirrored, `WORD_CARD_POSITIONALS` `:4473` (public: word cards carry mk1/md1) |
| `inspect` | `extra_strings` (repeating) | `NO_POSITIONALS` (`:27`), entry `:4812` |
| `repair` | `extra_strings` (repeating) | `NO_POSITIONALS`, entry `:4803` |
| `verify-bundle` | `extra_strings` (repeating) | `NO_POSITIONALS`, entry `:4615` |
| `xpub-search-path-of-xpub` | `positional` (repeating) | `NO_POSITIONALS`, entry `:4839` |
| `xpub-search-account-of-descriptor` | `positional` (repeating) | `NO_POSITIONALS`, entry `:4847` |
| `xpub-search-passphrase-of-xpub` | `positional` (repeating) | `NO_POSITIONALS`, entry `:4863` |

The FOLLOWUP counted 7; `word-card` arrived later and is public and mirrored.
`xpub-search-address-of-xpub` (`:4855`) has no positional. Open draft PR #61
adds `xpub-search-address-of-seed` with `NO_POSITIONALS`, and comments that
its `MS1` positional is deliberately not surfaced (§8).

### 1.1 How the toolkit treats them (v0.107.1)

**`extra_strings`** (`cmd/inspect.rs:60-70`, `cmd/repair.rs:91`,
`cmd/verify_bundle.rs:239-250`):
- Each value routes by a lowercased-copy `starts_with` of `ms1`/`mk1`/`md1`
  (`src/repair.rs:111` `classify_hrp_prefix`). There is no trim: `" ms1…"` is
  UnknownHrp.
- It goes into the SAME bucket as `--ms1`/`--mk1`/`--md1`, flag values first,
  then positionals (`src/repair.rs:317-330`; `cmd/verify_bundle.rs:2280-2300`).
- For `verify-bundle` the order is load-bearing: `mk1[i]` is cosigner `@i`.
- Positionals are classified strictly even under `repair --max-indel`
  (`src/repair.rs:285-300`).

**xpub-search `positional`** (`cmd/xpub_search/seed_intake.rs:53-150`):
exactly one value, ms1 only, mutually exclusive with
`--phrase`/`--phrase-stdin`/`--ms1`/`--ms1-stdin`.

**No private channel exists for any of these positionals.** Measured (also
re-measured by R0):

| command | result |
|---|---|
| `inspect -- -` | exit 2, "positional argument '-' does not begin with a recognized HRP prefix" |
| `inspect -- @env:XS` | exit 2, same |
| `repair -- @env:XS` | exit 2, same |
| `verify-bundle -- -` / `-- @env:XS` | exit 2, same |
| `xpub-search path-of-xpub --target-xpub X -- -` / `-- @env:XS` | exit 1, "neither an ms1 card nor a recognized HRP prefix" |

So a positional ms1 can only ever travel on argv. The planner's rule (never
argv on Linux, DESIGN Part A §A8) can therefore never admit one.

**The toolkit's argv-secret gate deliberately skips positionals.** This is
the known toolkit item **F-352** (`argv_guard.rs:58-67`, "A positional `ms1`
(`inspect`, `repair`) … deliberately outside"; CHANGELOG: "A positional `ms1`
on `inspect` / `repair` is unchanged (F-352)"). Measured: `inspect --ms1 <ms1>`
is refused before parsing, while positional ms1s get through:

| invocation | advisory | result |
|---|---|---|
| `inspect -- <ms1>`, `repair -- <ms1>` (also with `--allow-argv-secret`) | "secret material on argv (positional ms1)" | runs: `repair` exits 0 on a valid card, 4 on a corrected one |
| `verify-bundle -- <ms1>` | none (`emit_secret_in_argv_advisories`, `verify_bundle.rs:2103-2120`, covers only `--slot` and the passphrase) | runs |
| xpub-search positional ms1 (`seed_intake.rs`) | none | runs (exit 4 "no match" on the fixture) |

So F-352's real scope is wider than "inspect/repair". This is a CLI-user
exposure only; the GUI must never emit a positional ms1, including off
Linux (where no secret plan exists at all since policy P1/P3).

`inspect`/`repair` take ONE ms1: `inspect --ms1 - -- <ms1>` → exit 1
"expected 1 ms1 card, got 2". `verify-bundle --ms1` is repeating.

## 2. Decision: sort pasted cards into the existing flag fields (no positional on argv)

Every capability the three `extra_strings` positionals offer already exists
in the GUI as the mirrored `--ms1`/`--mk1`/`--md1` fields (`INSPECT_FLAGS`
`:2674`, `REPAIR_FLAGS` `:2569`, `VERIFY_BUNDLE_FLAGS` `:958`). Those fields
already have measured channels in `channel_table.json`:

| key | channels |
|---|---|
| `mnemonic inspect --ms1` | DashValue |
| `mnemonic repair --ms1` | DashValue |
| `mnemonic verify-bundle --ms1` | DashValue, EnvRef |

Nothing a positional can express is lost: it cannot be `-`, cannot be the
`""` watch-only sentinel, and cannot carry a second ms1 on inspect/repair.
What the positional adds is the "paste any card, it finds its kind"
convenience, and the GUI provides that **client-side**.

- **Where.** A "Cards (any kind)" intake on `inspect`, `repair` and
  `verify-bundle`.
- **What it is.** Repeating masked rows, one card per row, rendered with
  `SecretLineEdit::show` directly (as secret positionals are, `app_window.rs`
  `:815` loop). It does not use `render_with_dispatch`, which would need a
  synthetic `FlagSchema` and invite a `flag_is_secret` mismatch. A
  **"Sort into fields"** button sits under the rows.
- **Row acceptance (the one-card rule, R0 C1).** Every non-empty row (row
  text `!is_empty()`) is checked against the trimmed text `t`, and the whole
  batch is refused if any row fails. The row:
  1. must not contain CR or LF. egui's `Event::Paste` inserts newlines into a
     singleline `TextEdit` unchanged (egui 0.31.1
     `widgets/text_edit/builder.rs:947-951`), so a pasted `bundle` output
     block lands in one row;
  2. must contain exactly one `1`. The bech32/codex32 data charset has no
     `1`, so one card has exactly one separator. A display-grouped card
     (`ms10e ntrs …`) still passes; `mk1… ms1…`, `mk1…,ms1…` do not;
  3. must not contain `ms1` (case-insensitive) anywhere except offset 0;
  4. must classify by the toolkit rule: lowercase a COPY of `t`, then
     `starts_with("ms1"|"mk1"|"md1")`.
- **Stored text (R0 I3).** The text written to the target is `t`: the row
  trimmed of edge whitespace, in its ORIGINAL case. It is never lowercased.
  This follows the toolkit's own rule: "only a lowercased COPY is probed …
  never normalize-at-intake" (`src/repair.rs:105-110`). A mixed-case card
  therefore still reaches the codec, which judges it.
  - One deliberate divergence: the GUI accepts edge whitespace, which the CLI
    positional refuses (UnknownHrp). The trimmed value is what a typed flag
    would carry; untrimmed, `validate_flag_hrp` would refuse it
    (`src/repair.rs:161-205`) and the planner's `is_clean`
    (`src/form/channels/mod.rs:429`) would refuse an ms1 with edge
    whitespace.
- **Placement.** Each accepted row goes to the END of the matching field's
  rows: the toolkit's "flags first, then positionals" order. Argv, cosigner
  order and output are then what the positional would give, apart from the
  §2.2 differences.
- **Scalar `--ms1` (inspect, repair; R0 I2).** The rule is: fill only if
  empty, else refuse. Write into `secret_widgets["--ms1"][0]`, seeding the
  vec if it is absent, only when `rows[0].is_empty()`. Refuse when it holds
  anything (`is_empty()` is false for whitespace, so whitespace counts as
  filled), or when the batch holds two ms1 rows.
  - The sort never `push`es behind `rows[0]`: the scalar render shows only
    `rows[0]`, while the assembler emits every non-empty row
    (`src/form/invocation.rs:393-411`), so a pushed row would be invisible
    and emitted.
  - `ms1_already` = the number of target rows with `!is_empty()`.
  - The intake's `SecretLineEdit` is MOVED (taken out of the intake vec and
    placed), never copied. If the row's text had edge whitespace, the moved
    widget is trimmed with the new `SecretLineEdit::trim_in_place`, which
    shifts `t` to the front of the same buffer and zeroizes the vacated tail
    before truncating (R0-r2 N2: the type had no setter; `from_text` plus a
    zeroize of the original would be the alternative, but it makes a second
    live buffer for a moment).
- **Repeating `--ms1` (verify-bundle).** Accepted ms1 rows are appended in
  row order.
- **Targets must be live (R0 I1; per kind, R0-r2 N1).** Liveness is computed
  per card kind (ms1, mk1, md1) from the same `sub.conditional` evaluation the
  form uses: a kind's target is live unless it is `Disabled` or `Hidden`. Sort
  refuses only when the batch routes at least one card to a kind whose target
  is not live; a batch that holds no card of a dead kind is unaffected. Today
  the three fields disable together, but the rule does not depend on that. Example: verify-bundle with
  `--bundle-json` set disables `--ms1`/`--mk1`/`--md1`
  (`src/form/conditional.rs:419-422`), and the refusal reads "clear
  --bundle-json first; cards and a bundle file are exclusive". Otherwise the
  cards would go into fields the assembler drops (`invocation.rs:271-275`),
  silently. The toolkit refuses the same input (`extra_strings` has
  `conflicts_with = "bundle_json"`, `verify_bundle.rs:244-250`).
- **All-or-nothing refusal.** Nothing moves on any refusal, and the message
  names the ROW NUMBER and the reason only, never row text.
- **After a successful sort.** The moved widgets leave the intake. Any
  intake row left behind (blank rows) is zeroized and removed, and
  `clear_revealed_field` is called so a revealed intake row leaves no stale
  reveal latch (`src/form/secret_widget.rs:92`).
- **egui's per-Id TextEdit memory (R0-r2 N2).** Moving the buffer does not
  move egui's `TextEditState`, whose undo ring holds `String` snapshots of what
  was typed. It stays with the row's widget Id, so a later intake row at the
  same index could Ctrl+Z the old text back. The intake rows therefore render
  through `SecretLineEdit::show_with_id` with an explicit Id per (form, row
  index), and on Sort and on ✕ the `TextEditState` of every affected row Id is
  removed from egui memory. That drops the undo ring; it does not scrub the
  freed `String`s, which is the residue class already recorded as
  `gui-secret-buffer-allocator-residue`. "Zeroized and removed" above means
  the primary buffers; the undo snapshots are dropped, not zeroized. They are
  masked on screen and never persisted (eframe's `persistence` feature is
  off, and `undoer` is `serde(skip)` in egui 0.31.1 `text_edit/state.rs`).
- **No positional is ever emitted** for these subcommands. The schema keeps
  `NO_POSITIONALS`. The intake is neither a `PositionalArgSchema` nor a
  `FlagSchema`, because it never reaches argv. So these are all UNCHANGED:
  `schema_mirror` (the flag-name set), `gui_schema_conditional_drift`, the
  planner (`plan_sources`, `src/form/channels/mod.rs:445`),
  `channel_table.json`, `plan.py` and every measurement file.

### 2.1 Rejected alternative: a real positional (`secret: true`) on argv

Mirroring `extra_strings` as `PositionalArgSchema { secret: true, repeating:
true }` would route it through `SourceForm::Group`
(`src/form/invocation.rs:497`). T4's schema coverage (`regen_check.py`,
`enumerate_sources.rs:38`) would then demand a channel-table row for
`mnemonic inspect <extra_strings>`. The measured row is "no channel" (§1.1),
so `plan_sources` would refuse every run carrying an ms1 positional on Linux.
On macOS/Windows (before policy P1/P3 deleted the interim plan) that plan would have put the ms1 on argv past F-352. Mixed
rows (mk1 public, ms1 secret) also break the per-positional `secret` bit: the
whole group would be masked and planned as secret. The net result is the
capability of §2, with a refusal where §2 has a working run. Rejected unless
the toolkit first gives positionals a channel (OQ-1).

### 2.2 Where the sort differs from the positional (measured or read)

| case | positional | sorted into flag |
|---|---|---|
| edge whitespace | UnknownHrp | accepted, trimmed (§2, I3) |
| display-grouped card on `verify-bundle` | not stripped, fails: verify-bundle strips separators from flag values (`verify_bundle.rs:394-407`) BEFORE merging the positionals (`:453`) | succeeds, as a typed flag would |
| display-grouped card on inspect/repair | identical: both strip after the merge (`src/repair.rs:364-373`) | identical |
| two cards in one row | the CLI sees one argv word, and fails | refused by the one-card rule |
| a grouped valid mk1/md1 with a later group starting `ms` (about 2-3% of max-length cards in groups of 4) | accepted | refused by rule 5 (b), fail-closed; the message says to remove the spaces |
| a valid md1/mk1 grouped with a non-breaking space | accepted (the codec skips `is_whitespace()`) | refused by rule 5 (a), fail-closed; the message says to use plain spaces |
| a max-length chunk with one inserted character (a `repair --max-indel` input) | accepted, repaired | refused by rule 5 (c), fail-closed; the message says to type it into its field |

None of these differences is unsafe. Each sorted result equals what the user
would get by typing the card into the flag. The last three rows are deliberate
fail-closed refusals of valid input (whole-diff review round 2, N2), and
typing the card into its field still works.

**xpub-search positionals: not mirrored (WONTFIX, documented).** The
positional is one ms1, mutually exclusive with `--ms1`/`--ms1-stdin`, and has
no channel of its own. The mirrored `--ms1` field (channel StdinToggle
`--ms1-stdin`) is the same input over a private channel, so an intake there
would only move an ms1 into `--ms1`. Recommendation: close
`xpub-search-gui-positional-intake` with this measurement, and say in the
`--ms1` help that it is also where a positional ms1 goes (OQ-2).

## 3. Schema and model

- No `src/schema/*` change. The three subcommands keep `NO_POSITIONALS`, and
  so do the xpub-search entries.
- New egui-free table in `src/form/card_intake.rs` (not gated):
  - `CARD_INTAKE: &[(&str /* "mnemonic <sub>" */, IntakeTargets)]`, with
    `IntakeTargets { ms1: "--ms1", mk1: "--mk1", md1: "--md1", ms1_single: bool }`
    for `inspect` (single), `repair` (single) and `verify-bundle`
    (repeating).
  - A pure `plan_sort(rows: &[&str], ms1_filled: usize, live: Live,
    t: &IntakeTargets) -> Result<SortPlan, IntakeRefusal>`, where `Live` holds
    one bool per `CardKind` (R0-r2 N1).
  - `SortPlan` holds `(row_index, CardKind, trim range)` triples: the byte
    range of `t` inside the row, not a copy of it, so planning makes no second
    copy of a secret. The refusal holds the row index and reason only; its
    `Display` never contains row text.
  - Applying the plan (`sort_into_fields`) is egui-free too: it moves widgets
    and writes `state.values` (§2). The egui side only clears the reveal latch
    and the rows' `TextEditState`.
- Rows live in `state.secret_widgets["intake:cards"]`, a NEW reserved key
  next to `"positional:<name>"`.
  - `secret_widgets` is `#[serde(skip)]` (`src/schema/mod.rs:369`), so the
    rows are never persisted, by type.
  - The exit sweep `secrets::zeroize_form_state` (`src/secrets.rs:349`)
    already walks every `secret_widgets` row.
  - Every row is masked regardless of prefix (fail-closed: a half-typed
    `ms1…` must be masked before its prefix is complete).
- **Targets.**
  - ms1 → `secret_widgets["--ms1"]` (the secret flag's own storage).
  - mk1/md1 → appended `FlagValue::Text` rows in `state.values` under
    `--mk1`/`--md1` (the repeating non-secret path).
  - From there the existing rules apply: argv masks, the planner, Preview,
    Copy, and the 3-way at-least-one conditional (`conditional::inspect`
    `:1008`, `repair` `:999`; `verify_bundle` `:384`).
- **Belt for public targets (after PR #61; R0 C1 fix 2).** Add
  `("mnemonic inspect"|"mnemonic repair"|"mnemonic verify-bundle", "--mk1"|"--md1")`
  to `PRIVATE_KEY_CONTENT_FIELDS` (`src/secrets.rs:199`).
  - On #61, `text_holds_private_key` flags any `ms1` word, and #61's
    `refuse_private_key_in_public_field` refuses Run, masks the value and
    blocks persistence.
  - With this belt, an ms1 hand-pasted straight into `--mk1` (no intake
    involved) is covered too.
  - On master these three subcommands' fields are not in the list, and
    `text_holds_private_key` (`:216`) detects only `?prv`. That is why the
    belt waits for #61, and why the one-card rule is the primary defence.

## 4. Rendering, Run, Preview, Copy, persistence

- **Render** (`app_window.rs`, beside the flag grid on the three forms): a
  header "Cards (any kind)" + `?` (hover help only until the manual-gui
  companion adds an anchor) + "+ add", then masked rows
  (`SecretLineEdit::show`, with reveal eye and paste-warn, both raised inside
  `show`, `secret_widget.rs:197-224`) each with a ✕, then "Sort into
  fields". Refusal text is shown in red under the button.
- **Run with unsorted rows: Run disabled.** "Unsorted" means any intake row
  with `!is_empty()`; a blank "+ add" row does not block.
  - Implement it through the existing `run_blocker` / `run_block` path
    (`src/form/conditional.rs`, used at `app_window.rs:1018`, `:1090-1108`).
    The hover text and the "Run disabled —" line then come for free.
    Message: "sort the cards into their fields first".
  - Never auto-sort at Run. The user must see where each card went before it
    is used; a silent move is how a card lands in the wrong cosigner slot.
- **Copy and Preview.** Preview shows a one-line note "N unsorted cards are
  not part of this command" and is computed from the fields only. Copy is
  disabled while rows are unsorted, because `copy_commands` already applies
  `run_blocker` ("Copy is gated exactly as Run is", review M1 of the secret
  channels work), and the disabled tooltip names the reason. Neither reads the
  intake.
- **`should_confirm_run`** (`src/secrets.rs:263`): unchanged. A sorted ms1 is
  in `--ms1` and already triggers confirmation, and an unsorted intake cannot
  run.
- **Persistence.** The intake itself is never persisted (§3). What CAN reach
  disk is the public `--mk1`/`--md1` rows a sort writes. The one-card rule,
  plus the #61 belt, keeps ms1 content out of them, and test 16 checks it on
  the redacted persisted state after a sort. `redact_for_persistence` already
  drops every positional (`src/persistence.rs:148`).
- **`gui-render`.** One placeholder line `  [ card intake: 0 rows ]` on the
  three forms, like the slot editor's, so the manual's `.gui` renders and the
  faithfulness gate see it. The gate models the header label's presence.

## 5. Channels and measurements

- **No channel-table row is added or changed** under §2. The intake never
  reaches argv, and each sorted card travels in a field whose channel is
  already measured (§2 table). `--mk1`/`--md1` are public.
- **What must still be verified, in the existing gates:**
  - `secret_sources.txt` / T4 schema coverage: unchanged, because no schema
    source is added. `regen_check.py` must stay green untouched.
  - T2/T3' (`tests/secret_channels_t2.rs`, `t3prime`) gain cases where
    `--ms1` is filled BY a sort and `--mk1` rows were appended by it. The
    keys are the same, so no new data rows.
  - The real-binary leg (§6 test 14) proves argv equivalence against the
    binary.
- **Binaries.** The four pinned release binaries. They install here with
  `curl … mnemonic-toolkit/5da5c780…/scripts/install.sh | sh -s -- --no-gui
  --no-man --root DIR`; all four sha256 match `measured_with.json` (verified
  2026-11-28).
  - A source build from the sibling clones does NOT do. The clones carry no
    tags (`git fetch origin tag <t> --no-tags` works), and a source build's
    sha256 differs from `measured_with.json`, which T4 checks.
  - The md archive on the md repo's own release page is not the file the
    installer ships either: its sha256 is `ef04e916…`, the installer's is
    `52c462aa…`. Use the installer.
- **If OQ-1 is ever taken** (a positional channel upstream), that is a new
  toolkit pin, and the regeneration is the existing pipeline: add the keys to
  `cases*.py`, then run
  `BIN_DIR=<pinned bin> python3 design/measurements/secret-channels/regen_check.py --plans`.
  Never hand-edit the JSON.

## 6. Tests (named; RED first)

**Model** (egui-free, `tests/card_intake.rs`):
1. `sort_appends_in_toolkit_merge_order` — existing `--mk1` rows stay
   first, and sorted mk1s follow in row order. The same holds for md1 and for
   verify-bundle ms1s.
2. `sort_matches_classify_hrp_prefix_case_insensitively` — `MS1…` and `Mk1…`
   classify correctly.
3. `sort_refuses_unknown_prefix_whole_batch_without_echo` — nothing moves,
   and the refusal's `Display` holds the row number and NOT the row text
   (probed with a distinctive word).
4. `sort_refuses_second_ms1_on_inspect_and_repair` — two cases: the field is
   filled and there is one ms1 row; there are two ms1 rows. verify-bundle
   accepts both.
5. `empty_rows_are_ignored`.
6. `sort_refuses_multi_card_row_without_echo` (C1) — cases: newline-joined,
   CR-joined, space-joined, comma-joined, ms1 as the second card, a
   `mk1…ms1…` row glued with no separator, and the same glued row in
   uppercase (`MK1…MS1…`, R0-r2 N3). A display-grouped single card is
   accepted.
7. `sort_stores_trimmed_original_case_bytes` (I3) — a `  MS1…  ` row arrives
   as `MS1…`, and a mixed-case row arrives un-normalised.
8. `sort_refuses_while_bundle_json_is_set` (I1) — on the real verify-bundle
   conditional. Per-kind liveness (R0-r2 N1, N4) is covered by direct
   `plan_sort` cases: a dead ms1 target refuses a batch holding an ms1 and
   accepts an mk1/md1-only batch. No conditional hides these fields today, so
   no "Hidden" case is driven through a conditional; the `plan_sort` cases
   cover Hidden and Disabled alike, since both mark the kind not live.

**Widget/kittest** (`tests/card_intake_widget.rs`):
9. `intake_rows_render_masked_with_reveal_eye`.
10. `sort_into_scalar_ms1_fills_row0_never_adds_a_row` (I2) — after the sort,
    `secret_widgets["--ms1"].len() == 1`; a whitespace-only `rows[0]` makes
    the sort refuse.
11. `sort_moves_the_ms1_widget_and_clears_the_reveal_latch` — the intake
    widget is moved (the intake is now empty), and `revealed_field` is
    `None`.
12. `run_is_disabled_while_the_intake_holds_rows` — through `run_blocker`;
    a blank row does not block.
13. `preview_and_copy_never_read_the_intake` — a distinctive ms1 in an
    unsorted row is absent from Preview, Copy and argv.
14. `intake_never_emits_a_positional` — for every intake subcommand, argv
    after a sort has no `--` end-of-options marker and no positional token.

**Hygiene:**
15. `exit_sweep_zeroizes_intake_rows` (in the style of
    `tests/run_holder_zeroize.rs`).
16. `sorted_public_fields_never_hold_ms1_content` (C1; replaces the old
    I3-net test, which was near-vacuous because `secret_widgets` is
    `serde(skip)` by type) — drive a paste of a multi-card block and a
    one-card batch through kittest, sort, then assert on
    `redact_for_persistence(state)` that no persisted value contains `ms1`
    under `to_ascii_lowercase` (R0-r2 N3), so an uppercase `MS1` regression
    is caught too.

**Emit/faithfulness:**
17. A `gui_render_emit` exact pin for `mnemonic inspect` with the
    `[ card intake: 0 rows ]` line; the faithfulness gate models it.

**Real binary** (in the style of `tests/ui_harness_i4_realcli.rs`;
env-gated, skips when `MNEMONIC_BIN` is unset; CI's schema-mirror job runs
it):
18. `sorted_intake_equals_toolkit_positional_output` — runs the GUI's argv and
    the toolkit's own positional invocation and compares stdout and exit, on
    UNBROKEN fixture cards (§2.2: grouped cards differ on verify-bundle by
    design):
    - inspect, repair and verify-bundle with fixture mk1/md1 cards, against
      `mnemonic <sub> -- <cards…>`;
    - a pre-filled `--mk1 A` plus a sorted `B`, against
      `mnemonic <sub> --mk1 A -- B` (this pins the merge order against the
      binary);
    - an uppercase card;
    - two verify-bundle ms1s whose order matters;
    - the ms1 legs, which use fixture ms1s over the planned channel, against
      the toolkit's positional run (never a real secret).

## 7. Conditionals

- No new conditional. The 3-way at-least-one rule already reads the fields
  the sort fills.
- `verify-bundle`'s `--bundle-json` exclusion is enforced by the sort itself
  (§2, targets must be live), not only by argv suppression.
- The `--in`-style alternatives on the md/ms/mk tabs (`ms inspect <ms1>` vs
  `--in`) are not touched: those positionals are already mirrored with their
  measured `PosDash`/`InFile` channels.

## 8. Overlap with open PRs

- **PR #61** (`claude/address-of-seed`, which contains PR #58):
  - It covers **no positional**: `xpub-search-address-of-seed` keeps
    `NO_POSITIONALS`, and that mode's positional falls under the §2.2
    xpub-search WONTFIX (same `seed_intake.rs` shape; re-check it on the
    toolkit PR #230 build).
  - It re-measures `channel_table.json`, `plans*.json` and
    `secret_sources.txt`, and moves the toolkit sha256 in
    `measured_with.json` to a PR #230 build; the tag is unchanged. This spec
    adds no file under `design/measurements/secret-channels/` and no schema
    source, so no data conflict.
  - The code overlap is larger than a textual one, and it helps. #61 changes:
    - `src/secrets.rs`: `text_holds_private_key` flags ms1 words and WIF
      shapes, and `PRIVATE_KEY_CONTENT_FIELDS` grows;
    - `src/form/channels/mod.rs`: it adds `refuse_private_key_in_public_field`;
    - `src/form/channels/copy.rs`: the Windows Copy blocks CR/LF;
    - also `invocation.rs`, `persistence.rs`, `widget.rs`, `app_window.rs`
      (~24 lines), CHANGELOG, FOLLOWUPS, and the form census in
      `tests/gui_render_faithfulness.rs` (66 → 67).
  - The §3 belt builds on #61's machinery. The owner asked for the intake
    now, so it is built on master and the belt is a FOLLOWUP
    (`card-intake-public-field-ms1-belt`): whichever of this PR and #61 merges
    second adds the three subcommands' `--mk1`/`--md1` rows to
    `PRIVATE_KEY_CONTENT_FIELDS`.
- **PR #58** (`claude/project-thread-utm1aa`, G1-G5):
  - G1 (`cli_version` refuses a secret-bearing run on an older CLI) applies
    to sorted runs as it does to any run.
  - G3 (0600 `state.json`) and G4 (the paste warning names the channel) are
    orthogonal.

## 9. Risks

- **R1 (toolkit, cross-repo; already upstream as F-352).** A positional ms1
  is outside the toolkit's argv-secret gate. Measured, it is wider than F-352
  states: verify-bundle and xpub-search run a positional ms1 with no advisory
  at all (§1.1). It is not a GUI leak under §2, because the GUI never emits
  one. Add a companion line here citing F-352, and ask upstream to widen it
  to verify-bundle and xpub-search; do not file it as new.
- **R2 (order).** A sort that inserted rather than appended would silently
  reassign verify-bundle cosigner slots. Tests 1 and 18 pin append, and the
  UI shows where each card went before Run is enabled.
- **R3 (misclassification).** The GUI classifies exactly as
  `classify_hrp_prefix` does (lowercased copy, `starts_with`) and stores the
  trimmed original. The only deliberate divergences are the §2.2 ones. If the
  toolkit's rule changes, the GUI could route a card the CLI would refuse;
  test 18 catches that at each pin bump.
- **R4 (echo).** Refusal text must never carry row text (tests 3 and 6). The
  intake rows are masked from the first keystroke (fail-closed, §3).
- **R5 (multi-card row into a public field; R0 C1).** This is the one way the
  sort could move a secret into persisted, unmasked, argv-bound storage.
  Primary defence: the one-card rule (§2). Belt: the post-#61
  `PRIVATE_KEY_CONTENT_FIELDS` entries (§3). Tests 6 and 16.
- **R6 (stale intake).** Rows typed and never sorted stay in memory until
  they are sorted or removed, or the app exits. They are never persisted, and
  the exit sweep zeroizes them (test 15). A tab or subcommand switch keeps
  them, like other secret rows.
- **R7 (scope creep).** An intake on `restore`/`bundle` (which take `--md1`
  etc.) is out of scope; the toolkit has no positional there.
- **R8 (couplings).** None moved: no pin bump, no toolkit library change.

## 10. Open questions for the owner

1. **OQ-1: a real positional, or sort-into-fields?** I recommend
   sort-into-fields (§2). A true positional needs a toolkit change first (a
   positional that accepts a channel), and even then mixed public/secret rows
   plan badly.
2. **OQ-2: the xpub-search positional.** I recommend WONTFIX:
   `--ms1`/`--ms1-stdin` is the same input over a private channel. Add one
   help line instead.
3. **OQ-3: Run with unsorted rows.** I recommend keeping Run disabled with a
   hint, with no auto-sort, so every card's destination is seen before use.
4. **OQ-4: F-352's scope.** I recommend asking upstream to widen F-352 to
   verify-bundle and xpub-search (no advisory there today); it is
   independent of the GUI work.
5. **OQ-5: sequencing.** Decided by the owner: build on master now; the §3
   belt is added by whichever of this PR and #61 merges second. A minor
   release, with the manual-gui companion for the new intake rows.

## 11. R0 round 1 fold (`agent-reports/positional-intake-spec-R0.md`)

| finding | fold |
|---|---|
| C1 multi-card row leaks an ms1 into a public field | §2 one-card rule (CR/LF, exactly one `1`, `ms1` only at offset 0); §3 post-#61 `PRIVATE_KEY_CONTENT_FIELDS` belt; R5; tests 6 and 16 |
| I1 sort into Disabled/Hidden fields | §2 "targets must be live", §7; test 8 |
| I2 scalar `--ms1` append | §2: fill `rows[0]` only if empty, else refuse; never push; move the widget; test 10 |
| I3 stored text unpinned | §2: classify on a lowercased copy, store trimmed original case; edge-whitespace divergence named (§2.2); test 7 |
| M1 R1 is F-352, wider scope | §1.1 table, §9 R1, OQ-4; `repair` on a valid card exits 0 |
| M2 grouped cards on verify-bundle | §2.2 table; test 18 uses unbroken fixtures |
| M3 #61 overlap understated | §8 rewritten; build on #61 |
| M4 citation drift | re-cited at `ab23bf7`; `src/repair.rs` vs `cmd/repair.rs` fixed; re-grep at the implementation base |
| M5 render path | §2/§4: `SecretLineEdit::show` directly, not `render_with_dispatch` |
| M6 Run gate, reveal latch | §4 `run_blocker` path, "unsorted" = `!is_empty()`; §2 `clear_revealed_field` on Sort; test 11 |
| M7 test sufficiency | old test 11 replaced by test 16 (persisted state after a sort); test 18 gains the pre-filled `--mk1`, uppercase and verify-bundle ms1-order cases; tests for C1/I1/I2/I3 added |

## 12. R0 round 2 fold (`agent-reports/positional-intake-spec-R0-r2.md`)

| finding | fold |
|---|---|
| N1 `targets_live: bool` bakes in that the fields disable together | §2 and §3: `Live` holds one bool per kind; refuse only a kind the batch routes to a dead target |
| N2 no setter; egui undo ring stays with the row Id | §2: new zeroizing `SecretLineEdit::trim_in_place`; intake rows use `show_with_id`, and Sort/✕ remove the rows' `TextEditState`; undo snapshots are dropped, not zeroized (`gui-secret-buffer-allocator-residue`) |
| N3 test 16 probe case-sensitive | test 16 probes under `to_ascii_lowercase`; test 6 gains `MK1…MS1…` |
| N4 test 8's Hidden case has no producer | test 8 drives only the real `--bundle-json` case; Hidden/Disabled per kind are `plan_sort` cases |

Also recorded while folding: the plan holds trim ranges rather than copies
(§3), Copy is disabled rather than annotated while rows are unsorted (§4, the
existing `run_blocker` gate), and the `?` is hover help until the manual-gui
anchor exists.
