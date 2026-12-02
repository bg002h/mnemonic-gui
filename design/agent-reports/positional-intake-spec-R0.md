# R0 — SPEC_gui_positional_intake.md (adversarial architect review)

Spec: `design/SPEC_gui_positional_intake.md` @ `0346820` (branch `claude/project-thread-xmm60t`).
Toolkit source read at tag `mnemonic-toolkit-v0.107.1` (`3da05c5`, `Cargo.toml` version 0.107.1).
Binaries: pinned release set (`mnemonic --version` = `mnemonic 0.107.1`). egui source: 0.31.1 (`Cargo.lock`).
PR #61 read at `FETCH_HEAD` of `claude/address-of-seed` (`dbfd583`).

**Verdict: NOT GREEN — 1 Critical, 3 Important, 7 Minor.**

## What the spec gets right (verified, not re-derived further)

- Routing: `classify_hrp_prefix` (`src/repair.rs:111`, lowercased probe, `starts_with` ms1/mk1/md1)
  and merge order "flag values first, then positionals" (`src/repair.rs:317-330`;
  `cmd/verify_bundle.rs:2280-2300`). Appending to the end of each field reproduces the bucket order,
  so the verify-bundle cosigner order (`mk1[i]` = `@i`) is preserved.
- No private channel for the positionals: re-measured `inspect -- -`, `inspect -- @env:XS`,
  `repair -- @env:XS`, and also `verify-bundle -- -` / `-- @env:XS`: all exit 2 "does not begin with a
  recognized HRP prefix". `inspect --ms1 - -- <ms1>` → exit 1 "expected 1 ms1 card, got 2".
- Nothing a positional offers is lost by sorting into flags: a positional can't be `-`, can't be the
  `""` watch-only sentinel (classify refuses it), can't carry a second ms1 on inspect/repair, and is
  classified strictly even under `repair --max-indel` (`src/repair.rs:285-300`). The sort's strict
  prefix rule matches this.
- A sorted ms1 lands in `secret_widgets["--ms1"]`, which the assembler emits as a
  `SourceSite{key:"mnemonic <sub> --ms1", form: Value}` (`src/form/invocation.rs:393-411`). That is the
  same planner input as a typed `--ms1`, so it gets the measured channel (inspect/repair: DashValue;
  verify-bundle: DashValue + EnvRef; `channel_table.json`). Multiple verify-bundle ms1 rows keep argv
  order. Equivalence holds for ms1.
- Rejecting a real `secret: true` positional (§2.1) and the xpub-search WONTFIX (`--ms1` has
  `StdinToggle`; the positional is one ms1 and mutually exclusive with it, `seed_intake.rs:53-150`)
  are both sound.

## Critical

### C1 — A multi-card row puts an ms1 into a public, persisted, unmasked field and onto argv

**Evidence.** The sort looks only at a row's prefix ("trim, lowercase, `starts_with`", §2). But a
row can hold more than one card:
- `SecretLineEdit` is an egui `TextEdit::singleline` (`src/form/secret_widget.rs:197`). In egui 0.31.1
  `Event::Paste` inserts the clipboard text unchanged, newlines included
  (`egui-0.31.1/src/widgets/text_edit/builder.rs:947-951`; only typed `Event::Text` drops `\n`).
  If a user pastes a `mnemonic bundle` output block (`mk1…\nms1…\nmd1…`) or a space-separated line
  into one row, that row starts with `mk1`.
- So the whole row, ms1 included, goes as `FlagValue::Text` to `--mk1` in `state.values` (§3).
- `--mk1`/`--md1` on these three subcommands are not in `PRIVATE_KEY_CONTENT_FIELDS`. On master,
  `text_holds_private_key` also only detects `?prv` (`src/secrets.rs:216-220`). So the value is
  shown unmasked, **persisted** (save is live: `app_window.rs:389`, `:1270`; `redact_for_persistence`
  keeps it), and emitted unmasked into argv, Preview and Copy.
- The toolkit does not save it either. Measured: `mnemonic inspect --mk1 "mk1qqqq\n<ms1>"` goes
  through the argv guard (which matches by flag name), and the error even echoes part of the card
  ("got \"mk1qqqqms\"", exit 2). Whitespace counts as a display separator (`display_grouping.rs:13`),
  so the two cards are glued into one.

This is the very leak the spec says cannot happen ("never persisted", "Preview/Copy never read the
intake"): the intake moves secret bytes out of a type-level never-persist store into a persisted
public one.

**Fix.**
1. A row is accepted only if it is ONE card. After trimming, refuse the whole batch (row number
   only, no text) if the row contains CR or LF, or more than one `1`. The bech32/codex32 data charset
   has no `1`, so a single card has exactly one separator, and a display-grouped card such as
   `ms10e ntrs …` still passes. Also refuse any row that contains `ms1` (case-insensitive) anywhere
   except at offset 0.
2. Belt (after PR #61): add `("mnemonic inspect"|"mnemonic repair"|"mnemonic verify-bundle", "--mk1"|"--md1")`
   to `PRIVATE_KEY_CONTENT_FIELDS`. #61's `text_holds_private_key` flags any `ms1` word, and its
   `refuse_private_key_in_public_field` refuses Run, masks the value and blocks persistence, so a
   hand-pasted ms1 in those fields is covered too.
3. Tests:
   - `sort_refuses_multi_card_row_without_echo`: cases newline-joined, space-joined, comma-joined,
     ms1 as the second card, and a grouped single card accepted.
   - `sorted_public_fields_never_hold_ms1_content`: drive a paste through kittest, then assert on
     `redact_persisted_state`.

## Important

### I1 — With `--bundle-json` set, sorted cards go into Disabled fields and are silently dropped

**Evidence.**
- When `--bundle-json` has a value, `conditional::verify_bundle` sets `--ms1`/`--mk1`/`--md1` to
  `Disabled` (`src/form/conditional.rs:419-422`).
- Disabled flags are left out of argv (`src/form/invocation.rs:271-275`).
- After a sort the intake is empty, so Run enables. The run uses only the bundle JSON, and the cards
  the user just sorted are ignored without a word.
- The toolkit refuses the same input: `extra_strings` has `conflicts_with = "bundle_json"`
  (`verify_bundle.rs:244-250`).

§7's "satisfied by construction" holds only for argv. The user cannot see the destination
(contrary to OQ-3's rationale), and the ms1 sits in a widget that is disabled.

**Fix.** The sort refuses when any target field it would write is `Disabled` or `Hidden` under the
current visibility. Example message: "clear --bundle-json first; cards and a bundle file are
exclusive". Add test `sort_refuses_while_bundle_json_is_set`.

### I2 — "Append" into the scalar `--ms1` (inspect/repair) is unspecified and can create an invisible second row

**Evidence.**
- On inspect/repair `--ms1` is `repeating: false` (`src/schema/mnemonic.rs`, REPAIR_FLAGS /
  INSPECT_FLAGS).
- The scalar render shows only `rows[0]` (`src/form/widget.rs` scalar branch, after
  `render_with_dispatch`).
- The assembler emits every non-empty row of `secret_widgets[flag]` (`invocation.rs:393-411`).
- §3 says the sort writes to "the `--ms1` field's `SecretLineEdit` row(s)", and §2 says APPENDS. A
  literal append (`push`) behind an empty `rows[0]` would create `rows[1]`: never shown, impossible
  to clear except at exit, emitted as a second `--ms1`. The planner then refuses it as two-stdin, or
  the CLI refuses a repeated option.
- The count `ms1_already` also depends on whether a whitespace-only `rows[0]` counts as filled.
  `is_empty()` is false for whitespace, so it does count.

**Fix.**
- Spec: for a `ms1_single` target, write into `rows[0]` (seed it if absent) iff `rows[0].is_empty()`,
  else refuse. Define `ms1_already` as the number of rows with `!is_empty()`.
- Prefer MOVING the intake's `SecretLineEdit` object (`Vec::remove`, then place it) over copying its
  bytes and zeroizing.
- Test `sort_into_scalar_ms1_fills_row0_never_adds_a_row`.

### I3 — The stored text is not pinned; §2 (trim) contradicts R3 ("byte for byte"); lowercasing would case-launder

**Evidence.**
- `classify_hrp_prefix` does not trim: a positional `" ms1…"` is UnknownHrp. The spec's sort trims.
- The spec never says what text is written to the target:
  - If it writes the untrimmed text, `validate_flag_hrp(" mk1…")` returns HrpMismatch
    (`src/repair.rs:161-205`, no trim before the check), and the planner's lenient channel refuses
    an ms1 with edge whitespace (`is_clean`, `channels/mod.rs:429-431`).
  - If it writes the probe it classified (lowercased), it launders case. The toolkit forbids this:
    "only a lowercased COPY is probed … never normalize-at-intake" (`src/repair.rs:105-110`). A
    mixed-case card the codec would reject as a transcription error would then be accepted.
- R3's "byte for byte" claim is therefore false as written.

**Fix.**
- State the rule: classify on a lowercased copy of the trimmed row, then store the trimmed row in
  its original case.
- Name the one deliberate divergence: the GUI accepts edge whitespace that the CLI positional refuses.
- Test `sort_stores_trimmed_original_case_bytes`: a `MS1…` row arrives as `MS1…`, and a mixed-case
  row is not normalised.

## Minor

- **M1 — R1 is true but not new, and its scope is too narrow.**
  - The gap is already recorded upstream as **F-352**: `argv_guard.rs:58-67` ("A positional `ms1`
    (`inspect`, `repair`) … deliberately outside") and CHANGELOG ("A positional `ms1` on `inspect` /
    `repair` is unchanged (F-352)"). Cite F-352 and add a companion entry; do not file it as new.
  - Measured, worse than the spec says: `inspect`/`repair` positional ms1 at least print "secret
    material on argv (positional ms1)". The **`verify-bundle` positional ms1 and the `xpub-search`
    positional ms1 run with no advisory at all**: `emit_secret_in_argv_advisories` covers only
    `--slot` and the passphrase (`verify_bundle.rs:2103-2120`), and the `seed_intake.rs` positional
    branch never warns. A valid xpub-search positional ran to exit 4 "no match" silently.
  - Severity: a CLI-user exposure only, never a GUI one under §2. Medium upstream.
  - Correction: with a valid card, `repair <ms1>` exits 0. Exit 4 applies only to a corrected card.
- **M2 — "Output identical to the positional" is false for grouped cards on verify-bundle.**
  verify-bundle strips display separators from the flag values before merging the positionals
  (`verify_bundle.rs:394-407` runs before `:453`), so a grouped positional is not stripped and fails,
  while the same card sorted into a flag succeeds. inspect/repair strip after the merge, so they are
  identical. Not a safety issue (the result matches a typed flag), but say so, and keep test 14 on
  unbroken fixtures or let it expect the difference.
- **M3 — §8 understates the overlap with #61.**
  - #61 also changes `src/secrets.rs`: `text_holds_private_key` now flags ms1 words and WIF shapes,
    and `PRIVATE_KEY_CONTENT_FIELDS` grows.
  - It also adds `refuse_private_key_in_public_field` to `src/form/channels/mod.rs`, and touches
    `invocation.rs`, `persistence.rs`, `widget.rs` and `copy.rs` (Windows-Copy blocker for CR/LF).
  - §3 leans on `field_masks_private_key_content` "unchanged", but on both master and #61 it lists
    none of these three subcommands' fields.
  - Build on #61's machinery (C1 fix 2). The toolkit tag is unchanged in #61; only the
    `measured_with.json` sha moves.
- **M4 — The citations have drifted.**
  - The spec says "Tree f901421", but the branch carries `541cf45` (Browse…). At HEAD the line
    numbers are INSPECT_FLAGS 2674, REPAIR_FLAGS 2569, VERIFY_BUNDLE_FLAGS 958, `NO_POSITIONALS` 27,
    `DECODE_ADDRESS_POSITIONALS` 3980, `WORD_CARD_POSITIONALS` 4473, `secret_widgets` `serde(skip)`
    369.
  - "`repair.rs:111`" is `src/repair.rs`, not `cmd/repair.rs`.
  - Re-grep everything at the implementation base.
- **M5 — Rendering.** `render_with_dispatch` needs a `FlagSchema`. Using it with a synthetic one
  invites a schema or `flag_is_secret` mismatch. Render the rows with `SecretLineEdit::show`
  directly, as secret positionals do (`app_window.rs:813-840`). Paste-warn is raised inside
  `SecretLineEdit::show` (`secret_widget.rs:203-224`), so it still fires.
- **M6 — The Run gate and the reveal state.**
  - Implement "Run disabled" through the existing `run_block` path (`app_window.rs:1087-1099`), so
    the hover text and the "Run disabled —" line come for free.
  - Define unsorted as "any row with `!is_empty()`", so a blank "+ add" row does not block Run.
  - Call `clear_revealed_field` on Sort, so a revealed intake row does not leave a stale reveal latch.
- **M7 — Test sufficiency.**
  - Test 11 is close to vacuous: `secret_widgets` is `serde(skip)` by type. The leak that can really
    happen is C1, through `state.values`, so test persistence after a sort.
  - Test 14 (env-gated: it skips when `MNEMONIC_BIN` is unset and runs in CI's schema-mirror job)
    should add these cases:
    - a pre-filled `--mk1` followed by a sorted mk1, compared against
      `mnemonic <sub> --mk1 A -- B` (this pins merge order against the binary, not only test 1);
    - an uppercase card;
    - two verify-bundle ms1s whose order matters.
  - Add the tests named under C1, I1, I2 and I3.
  - Tests 1-10, 12 and 13 are otherwise adequate and non-vacuous as described.

## Answers to the brief's questions

- **Is the sort semantically identical to the positional?** Yes for order, HRP autodetect (case),
  mixed kinds, duplicates (the toolkit keeps duplicates, and so does the append) and multi-chunk
  md1/mk1 given one chunk per row. It differs in three places:
  - grouped cards on verify-bundle (M2, the GUI is more lenient);
  - edge whitespace (I3);
  - multi-card rows (C1). The CLI never sees a positional as two cards in one argv word either, but
    the GUI's flaw is where it routes the secret.
- **Is anything lost?** Nothing a positional can express (no `-`, no `""` sentinel, no extra ms1).
- **Does a sorted ms1 ride the private channel?** Yes, the same site key and planner path as a typed
  `--ms1`. The exceptions are the I2 hidden-row case and the I1 disabled-field case.
- **Wrong field, persisted, unmasked, or reaching Preview/Copy?** Yes, through C1. A wrong or
  invisible field through I1 and I2.
- **Is R1 true?** Yes. It is already F-352 upstream and is broader than the spec states (M1).
- **Overlap with #61?** Larger than §8 says, and helpful: it supplies the C1 belt (M3).
