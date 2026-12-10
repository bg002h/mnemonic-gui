# FIX seed-visible (gui): a typed seed is shown, never masked by default; passphrase fields unchanged

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-09. Track: small. Class: A (holder-visible behaviour and text, §11).
Base: mnemonic-gui `origin/master` 35a0762. Toolkit (GUI manual) citations: mnemonic-toolkit `origin/master` 3484cc22.
Source: Brian 2026-12-09, verbatim: "A user must be able to see a seed they type anywhere and everywhere. Otherwise
they will make a mistake." Coordinator rulings (coordinator `memory/seed-input-always-visible-1209.md`): Q1 the ms
hashlock phrase counts (shown); Q2 a pasted xprv counts (shown); Q6 mnemonic-gui seed fields show typed text by
default, a hide toggle may stay (holder's choice), never masked by default. Passphrase fields are not covered and stay
exactly as they are. Recon: coordinator `agent-reports/recon-seed-visible-1209.md` §A rows 7-9, §E, §F.

**Status: three open product points (§3, S1-S3) block parts of this document.** Everything not marked PENDING is
decided. The build may start on the decided core (§4.1, RED rows SV-1..SV-12, pins SV-P1..SV-P3); the PENDING texts
and tests are filled in when the coordinator rules on S1-S3.

## 1. What a holder sees today (35a0762)

Every secret-class input in the GUI is an egui password field (dots) on load. Seed fields and passphrase fields use the
same widget, so a typed BIP-39 phrase, an ms1 card or a share is masked exactly like a passphrase. The reveal eye
(v0.57.0) unmasks one field only while it is held (pointer) or latched (keyboard/AccessKit), and re-masks on blur,
window-focus loss, Run and tab/subcommand switch. Fields that mask a private key by content (a pasted xprv in a public
field) mask without an eye.

## 2. Sites (re-measured at 35a0762 by `git grep -n '\.password(' -- src`: 6 sites, 7 lines)

The recon listed 3 (H1-H3). The grep finds 3 more (H4-H6); all of them can mask a typed seed or key.

| Hide point | Line @35a0762 | What it masks | Callers |
|---|---|---|---|
| H1 `SecretLineEdit::show_inner` | `src/form/secret_widget.rs:272` `.password(!reveal)` | every value-bearing secret flag (25 seed flags, 18 passphrase flags, 2 `--secret`, below), secret positionals, the `stdin_secret` multi-line field (mt, me), card-intake rows | `widget.rs:123` (scalar flag), `:176` (repeating rows), `:325` (secret positional), `stdin_field.rs:60`, `card_intake_widget.rs:116` |
| H2 slot value | `src/form/slot_editor.rs:133` `.password(!reveal)` when `row.subkey.is_secret_bearing()` (`:115`) | `@N.phrase`, `seedqr`, `entropy`, `ms1`, `xprv`, `wif` | slot editor (mnemonic tab) |
| H3 md positional | `src/app_window.rs:978` `.password(masked)` | a private key (xprv, ms1, WIF shape: `secrets.rs:249` `text_holds_private_key`) pasted into `md decompose` `descriptors` | app window positional row |
| H4 Text flag by content | `src/form/widget.rs:661` `.password(is_secret_value && !reveal)` | a plain Text flag whose value is `<secret node>=...` (`restore --from ms1=...`) or holds a private key in a `PRIVATE_KEY_CONTENT_FIELDS` field (`md descriptor --key`, `md shape-key --descriptor`, xpub-search fields) | `widget::render` Text arm |
| H5 composite value | `src/form/widget.rs:846` `.password(is_secret_node && !reveal)` | the value cell of `--from <node>=` / `--share phrase=` when the node is in `SECRET_NODE_TYPES_ARGV` (phrase, entropy, xprv, wif, ms1, bip38, electrum-phrase, seedqr, minikey) | `widget::render` NodeValueComposite arm |
| H6 tree key | `src/form/tree_form.rs:717`, `:741` `.password(key_is_xprv)` / `.password(k_is_xprv)` | an xprv-shaped key in the build-descriptor tree `pk`/`pkh` key and `multi` key rows | tree form |

Census of value-bearing secret flags (SV-12 / SV-P1 print it; `flag_is_secret && FlagKind::Text` over
`render_emit::all_forms()`): 25 seed flags (`mnemonic` `--ms1` on verify-bundle, repair, inspect, import-wallet and
four xpub-search verbs; `--phrase` on four xpub-search verbs; `--digits` on seedqr-decode; `--share` on slip39-combine
and ms-shares-combine; `ms` `--phrase` on encode, verify, derive, split; `--hex` on encode, derive, split, hashlock;
`--ms1` on repair; `--hashlock-phrase` on hashlock), 18 passphrase flags (`--passphrase`, `--bip38-passphrase`,
`--decrypt-password`), and 2 `mnemonic --secret` (open point S1).

## 3. Open product points (STOP; for the coordinator)

- **S1 — single private keys other than xprv: WIF, Casascius minikey, BIP-38.** Q2 rules a pasted xprv is shown. The
  same hide points also mask a WIF (H2 `@N.wif`, H3/H4 by WIF shape, H5 `wif=`), a `minikey=` and a `bip38=` value,
  and `mnemonic --secret` (two verbs) takes "BIP-39 phrase, ms1, xprv, WIF, BIP-38, etc." in one field. Shown like
  an xprv, or masked like a passphrase? If masked, `--secret` must switch by content (as H4 does), which is new
  behaviour. Affected: SV rows for these nodes, tests `t5_secret_composite_minikey_renders_as_password_field`,
  `aos_cosigner_widget_renders_a_private_key_masked` (its WIF case), manual sentences on `--secret` (silent-payment,
  nostr, addresses pages).
- **S2 — the `mt` stdin field.** `mt encode`, `decode`, `verify`, `inspect` type a transaction or an mt1 string
  (bearer text, not a seed, not a passphrase) into the same multi-line field as `me ndef`, `seal`, `sysw-pack` (whose
  input is seed records: shown, decided). Does the mt field stay masked (unchanged) or show like me's? The field's
  hover text ("It is masked, never saved, and never on the command line.") is shared by both tabs today. Affected: test
  `the_stdin_field_is_a_masked_password_input` (it drives `mt decode`), manual `14-secret-handling.md:568`, `73-mt/*`.
- **S3 — the eye on seed fields.** Q6: "a hide toggle may stay (holder's choice)". Options: (a) seed fields have no
  eye (plain text field, no toggle); (b) seed fields keep a toggle that now HIDES (shown by default; holding or
  latching it masks), with new hover text. Passphrase fields keep today's reveal eye in both. Affected: the
  `[reveal]` marker in every seed row of the form renders (`render_emit.rs:675-679`, `:806`) and so 31 of the 86 tk
  `transcripts/gui/*.gui` files, the form snapshot PNGs if the eye goes, tests `cell3`, `cell4b`, `cell4c`, `cell5`,
  `cell8a`, `cell8b` (secret_reveal_toggle), `intake_rows_render_masked_with_reveal_eye`,
  `sort_moves_the_ms1_widget_and_clears_the_reveal_latch`, `load_clears_reveal_latch_and_undo_state`, and the manual's
  reveal-toggle section (`14-secret-handling.md:458-505`, `750-overview.md:22,31`, `84-secrets-and-os.md:6-7`).

## 4. Spec delta

### 4.1 Rules (decided)

- R1. A field where the holder types or pastes a seed shows the typed text on load and while typing: its AccessKit
  role is `TextInput` (single line) or `MultilineTextInput` (the stdin field), never `PasswordInput`, and its value is
  the typed text. Seed fields are: the 25 seed flags of §2; every secret positional (`PositionalArgSchema.secret`, the ms tab:
  ms1 cards and shares); the card-intake rows; the `me` stdin field; slot values `@N.phrase`,
  `seedqr`, `entropy`, `ms1`, `xprv`; composite values `phrase=`, `entropy=`, `ms1=`, `xprv=`, `electrum-phrase=`,
  `seedqr=`; a Text flag whose value is one of those nodes (`restore --from ms1=...`); a pasted xprv or ms1 in a
  public field (H3, H4); an xprv-shaped tree key (H6). (WIF, minikey, BIP-38, `--secret`: S1. mt stdin: S2.)
- R2. Passphrase fields are unchanged: `--passphrase` (all verbs, all tabs), `--bip38-passphrase`,
  `--decrypt-password` stay `PasswordInput` on load with today's reveal eye, hold/latch and auto-hide.
- R3. Nothing else changes for a seed field: never persisted, undo history scrubbed every frame, paste-warn modal,
  "Load from file...", off-Linux read-only and cleared, argv mask (`••••`) in the run-confirm modal, the `argv:`
  echo and the copy-command text, the copy buttons' "reveals secret" labels, output masking, on-exit zeroize.
- R4 (technical, the builder's): the masking decision moves from "is secret" to "is a passphrase". One predicate in
  `src/secrets.rs` names the passphrase-class flags (the three of R2); `SecretLineEdit`'s show functions take the
  decision from their caller; H2-H6 stop masking seed and xprv content. A prototype of exactly this (passphrase test
  by flag name inside H1; H2-H6 plain; eye kept) passes all 15 SV rows (§6).

### 4.2 Holder-visible texts in this repo

- T1 (`src/form/stdin_field.rs:63-64`, the stdin field's hover text). Old:

      The verb reads this from stdin when no --in file is named. It is masked, never saved, and never on the command line.

  New, for `me` (decided):

      The verb reads this from stdin when no --in file is named. It shows what you type, is never saved, and is never on the command line.

  For `mt`: PENDING S2 (unchanged if mt stays masked; the me text if it is shown).
- T2 (`src/form/render_emit.rs`, the structural form render): a seed row's value sentinel. Old (every secret row):
  `-> <masked>`. New for a seed row (R1): `-> <shown>`; passphrase rows keep `-> <masked>` (`MASKED`, `:39`). The
  `(secret)` marker stays on both (the value is still never saved). The ` [reveal]` marker on seed rows: PENDING S3.
  `ControlClass::Secret` (`:389`) is predicted only for passphrase rows; seed rows predict `TextInput`.
- T3 (`src/form/secret_widget.rs:166`, the eye's hover text "Hold to reveal (masked by default; keyboard/AT: click
  to latch)"): unchanged on passphrase fields; seed fields PENDING S3.
- T4 (`CHANGELOG.md`, a new `## Unreleased` section above `## mnemonic-gui [0.70.0]`, `:6`), decided part:

      ## Unreleased

      - **Typed seeds are shown** (Brian 2026-12-09: "A user must be able to see a seed they type anywhere and everywhere. Otherwise they will make a mistake."). Every field where you type or paste a seed shows what you type: BIP-39 words, an `ms1` card or share, entropy hex, a SeedQR digit string, the `ms hashlock` phrase or preimage, the `me` stdin field, and an xprv pasted into a public field or a tree key. Passphrase fields (`--passphrase`, `--bip38-passphrase`, `--decrypt-password`) stay masked with the hold-to-reveal eye. Nothing else changes: a seed is still never saved, never on the command line on Linux, never shown in the run-confirm modal, the `argv:` echo or a copied command, and is wiped on exit.

  A sentence per S1-S3 ruling is appended when ruled.
- Code comments that state the old rule (`secret_widget.rs:1-14`, `:46-66`, `:145`, `:254-256`;
  `stdin_field.rs:1-5`; `render_emit.rs:20-24`, `:670-674`, `:804-805`; `widget.rs:636-643`, `:800-815`;
  `tree_form.rs:713-716`, `:737-738`; `app_window.rs:971-972`) are rewritten by the builder (not holder-visible).
  `README.md:44-51` is about masked OUTPUT and stays (recon §E).

## 5. Tests that change (36, by name)

Found by running the whole suite on master and on the R4 prototype (`cargo +stable nextest run --locked`, wrapped,
`XDG_CONFIG_HOME` empty, logs `/scratch/cache/fix-seed-visible-1209/{master,proto}-all.log`): master 1110 pass / 17
fail, prototype 1085 / 42. The 11 SV rows fail on master only; 6 fail on both only because `*_BIN` was unset
(`b_real_every_new_form_runs_at_exit_zero`, two `t2_*`, `t3prime_*`, `t6_*`, `t9_*`: with `*_BIN` set to the pinned
versions in `~/.cargo/bin` all 6 pass on both, `env6-{master,proto}.log`). 42 - 6 = 36 change. Each changes from
"seed field is `PasswordInput`" to R1 (`TextInput`, typed value shown), or, for paste/focus helpers, from focusing
the `PasswordInput` to focusing the `TextInput`:

- `card_intake_widget`: `a_stale_refusal_clears_when_the_rows_change`, `intake_rows_render_masked_with_reveal_eye`
  (S3), `pasted_public_first_block_never_reaches_a_public_field`, `removing_a_row_drops_the_moved_rows_undo_state`,
  `sort_moves_the_ms1_widget_and_clears_the_reveal_latch` (S3).
- `fold1_review`: `m2_window_labels_copy_and_confirms_run_without_claiming_privacy` (xprv in `md shape-key`).
- `gui_render_faithfulness`: `gui_render_emit_is_faithful_to_real_form_for_all_61_forms`,
  `load_control_faithfulness_is_non_vacuous` (T2 control class).
- `paste_warn_wiring_v0_40_0`: `t_b2_over_threshold_paste_into_focused_secret_sets_bus_flag`,
  `t_b2b_under_threshold_paste_does_not_set_bus_flag`.
- `repeating_secret_rows`: `cell_live_path_import_wallet_two_typed_ms1_rows_reach_argv_in_row_order`,
  `cell_live_path_slip39_share_required_seed_typed_reaches_argv`.
- `restore_from_secret_node`: `site4_secret_node_value_renders_as_password_field`,
  `site4_typing_into_the_mask_keeps_focus_and_every_character`.
- `secmn_gui_1`: `gui_slot_field_paste_warn_uncovered_over_threshold_paste_raises_flag`,
  `gui_slot_field_paste_warn_uncovered_under_threshold_paste_no_flag`.
- `secret_file_widget`: `codex_gui_child_argv_env_off_linux_every_secret_field_is_disabled_with_its_load`,
  `load_clears_reveal_latch_and_undo_state` (S3), `load_fills_every_site_kind`, `no_load_button_off_scope`.
- `secret_reveal_toggle`: `cell1_masking_is_the_unactuated_default` (becomes: a passphrase field is masked on load,
  a seed field is not), `cell3_single_revealed_field_invariant`, `cell4b_auto_hide_on_field_blur`,
  `cell4c_auto_hide_on_window_focus_loss`, `cell5_accesskit_latches_pointer_tap_does_not`,
  `cell8a_slot_secret_arm_has_eye_path_arm_does_not`, `cell8b_composite_eye_tracks_is_secret_node_and_clears_stale_latch`
  (all S3: they drive the eye on a seed field; on a passphrase field they keep their meaning).
- `slot_secret_mask_v0_38_0`: `t2_secret_slot_value_renders_as_password_field`.
- `stdin_field_ui`: `the_stdin_field_is_a_masked_password_input` (drives `mt decode`: S2).
- `widget_secret_mask_cycle15g`: `t5_secret_composite_value_renders_as_password_field`,
  `t5_secret_composite_minikey_renders_as_password_field` (S1), `t5b_secret_composite_paste_warn_still_co_fires_after_mask_swap`,
  `t6_composite_masking_gate_is_a_single_hoisted_source_with_paste_warn`, `t7_tree_key_field_masks_when_xprv_shaped`,
  `t7_tree_keyquorum_field_masks_when_xprv_shaped`.
- `xpub_search_address_of_seed`: `aos_cosigner_widget_renders_a_private_key_masked` (xprv and ms1 cases: shown; WIF
  case: S1).

Not run here (CI jobs `snapshots` and `tutorial-snapshots`, software rasterizer): `gui_form_snapshots` (86 PNGs,
`tests/snapshots/forms`) and `gui_tutorial_snapshots` (50 PNGs, `tests/snapshots/tutorial`; it also asserts
`Role::PasswordInput` for secret value editors at `tests/gui_tutorial_snapshots.rs:956-967` and `:1267-1271`). The
build regenerates both sets (`UPDATE_SNAPSHOTS=1`, as `build.yml:202`) and the tk manual copies them
(`docs/manual-gui/figures/{gui,tutorial}`). Tutorial steps that type the public demo phrase will now show its words.

## 6. RED rows (run on 35a0762)

The test file is `design/FIX_seed_visible.red.patch` (adds `tests/seed_visible.rs`; the builder applies it first).
Command (`/scratch/cache/fix-seed-visible-1209/run-sv.sh`): from the worktree, `PATH=$HOME/.cargo/bin:...`,
`TMPDIR=/scratch/cache/tmp/fix-seed-visible-gui-1209`, the standard `CARGO_*` set, `. ~/bin/jobserver-env && env -u
DISPLAY -u WAYLAND_DISPLAY build-at-const-path cargo +stable nextest run --locked --build-jobs 6 -j 6 --no-fail-fast
--success-output immediate --failure-output immediate --test seed_visible`. Vectors: BIP-39 all-`abandon`, BIP-93
ms1 entropy vector, BIP-32 test vector 1 master xprv/xpub, passphrase `TREZOR`. Each row prints
`<what>: masked=<n> shown=[<values of every plain text input>]`.

| Row (test fn) | Field | RED output at 35a0762 (expected after fix) |
|---|---|---|
| SV-1 `sv_1_secret_flag_phrase_shows_typed_text` | ms encode `--phrase` | `masked=1 shown=[]` FAIL (`masked=0 shown=["abandon ... about"]`) |
| SV-2 `sv_2_repeating_ms1_rows_show_typed_text` | mnemonic verify-bundle `--ms1`, 2 rows | `masked=2 shown=[]` FAIL (`masked=0`, both ms1 shown) |
| SV-3 `sv_3_secret_positional_shows_typed_text` | ms decode positional | `masked=1 shown=[]` FAIL |
| SV-4 `sv_4_me_stdin_field_shows_typed_text` | me seal stdin field | `masked=1 shown=[]` FAIL |
| SV-5 `sv_5_card_intake_row_shows_typed_text` | mnemonic inspect card row | `masked=1 shown=[]` FAIL |
| SV-6 `sv_6_slot_seed_values_show_typed_text` | slot `@0.phrase`, `ms1`, `entropy`, `xprv` | `slot @0.phrase: masked=1 shown=[]` FAIL |
| SV-7 `sv_7_composite_seed_nodes_show_typed_text` | convert `--from` phrase, ms1, entropy, xprv | `convert --from phrase=: masked=1 shown=[]` FAIL |
| SV-8 `sv_8_text_flag_seed_content_shows_typed_text` | restore `--from ms1=...`; md descriptor `--key @0=xprv...` | `restore --from: masked=1 shown=[]` FAIL |
| SV-9 `sv_9_md_positional_pasted_xprv_shows_typed_text` | md decompose positional (full app) | `masked=1 shown_has_typed=false` FAIL |
| SV-10 `sv_10_tree_key_pasted_xprv_shows_typed_text` | tree `pk` key | `masked=1 shown=[]` FAIL |
| SV-11 `sv_11_ms_hashlock_inputs_show_typed_text` | ms hashlock `--hashlock-phrase`, `--hex` | `masked=1 shown=[]` FAIL |
| SV-12 `sv_12_every_seed_flag_shows_typed_text` | the 25 seed flags (§2) | `seed flags: 25` / `masked seed flags: 25: [...]` FAIL (`masked seed flags: 0: []`) |
| SV-P1 `sv_p1_every_passphrase_flag_stays_masked` (pin, §C) | the 18 passphrase flags | `passphrase flags: 18` / `unmasked passphrase flags: 0: []` PASS, stays PASS |
| SV-P2 `sv_p2_mnemonic_bundle_passphrase_stays_masked` (pin, §C) | mnemonic bundle `--passphrase` | `masked=1 shown=[]` PASS, stays PASS |
| SV-P3 `sv_p3_public_xpub_composite_stays_plain` (pin, §B) | convert `--from xpub=` | `masked=0 shown=["xpub661My...cet8"]` PASS, stays PASS |

Run: `Summary 15 tests run: 3 passed, 12 failed` (`/scratch/cache/fix-seed-visible-1209/red2.log`; first run of
SV-1..SV-11 plus three narrower pins, `red1.log`: 3 passed, 11 failed). The oracle bites both ways: with every
`.password(...)` forced to `false` the 11 seed rows pass with the typed text as the AccessKit value and the passphrase
pins fail with `masked=0 shown=["TREZOR"]` (`proto-allvisible.log`); with the R4 prototype all 15 pass
(`proto2-sv.log`: `masked seed flags: 0: []`, `unmasked passphrase flags: 0: []`). Source reverted after each.

Pins outside this file that already hold §B/§C and must keep passing: `surface_iii_negative_control_xpub_paste_does_not_raise_warn`,
`surface_i_negative_control_xpub_composite_value_token_is_not_masked` (public composite plain); every persistence,
argv-mask, run-confirm and output-masking test (they passed under the prototype).

PENDING rows: S1 (WIF slot, `wif=`/`minikey=`/`bip38=` composite, `--secret`), S2 (`mt decode` stdin field), S3 (eye
present/absent/inverted on a seed field).

## 7. GREEN rows and gate

- G1: SV-1..SV-12 pass; SV-P1..SV-P3 pass. G2: the 36 tests of §5 pass as rewritten. G3: `git grep -n '\.password('
  -- src` shows only the passphrase decision (H1) and any S1 outcome. G4: regenerated snapshot sets committed; tk
  manual figures updated in the lockstep PR.
- Gate: every job of `build.yml` and `schema-mirror.yml`, as `FIX_gui_deadcode_g3.md` §5 (clippy `-D warnings`,
  headless build and clippy, `cargo +1.88.0 check --locked`, `GUI_SNAPSHOTS=1` snapshots, whole `cargo nextest run
  --locked` with `XDG_CONFIG_HOME` empty and the pinned `*_BIN` set, `cargo test --locked --test schema_mirror`);
  `tutorial-snapshots` as green CI on the head. Use `cargo +stable` (the machine's rustup default is nightly).

## 8. Manual lockstep (mnemonic-toolkit `docs/manual-gui`, a separate tk PR)

Decided texts (each old text occurs once):

- M1 `src/10-foundations/14-secret-handling.md:150`. Old: `The undo history of a masked secret field` New:
  `The undo history of every secret field`
- M2 `src/10-foundations/12-relation-to-cli.md:34-35`. Old: ``Secrets enter through the GUI's `SecretLineEdit` widget (a masked
  text field).`` New: ``Secrets enter through the GUI's `SecretLineEdit` widget (a text field that shows a typed seed
  and masks a passphrase).``

Owed after S1-S3 (the recon's §E list is incomplete): `git grep -n -i mask` over `docs/manual-gui/src` at 3484cc22
gives 240 lines outside `14-secret-handling.md`; most are output, argv or copy masking (unchanged). The input-field
mentions are 39 lines (`masked SecretLineEdit`, `masked field`, `masked rows`, `[reveal]`, `field masks`) in 21 pages,
e.g. `40-mnemonic/4h-inspect.md:38,55,98`, `4i-repair.md:71,212`, `60-ms/63-encode.md:81`, `65-verify.md:30`,
`67-split.md:78`, `50-md/5F-decompose.md:119`, `75-gui-forms/750-overview.md:22,31`, `80-troubleshooting/84-secrets-and-os.md:6`,
plus `14-secret-handling.md:373,458-505,566-570,603-613`, the 7 `75-gui-forms/75[1-7]-*.md` pages and 31
`transcripts/gui/*.gui` regenerated by `gui-render --emit-all`. Rule for each: a seed field's "masked
`SecretLineEdit`" becomes "`SecretLineEdit` (shows what you type)"; a passphrase field's text stays. The tk PR author
gives each exact text once S1-S3 are ruled. List: `/scratch/cache/tmp/fix-seed-visible-gui-1209/input-mentions.txt`.

## 9. WORDING_REVIEW rows (proposed)

- **SEEDVIS-W1** (`src/form/stdin_field.rs:63-64` me hover text; status: PROPOSED): T1 new text.
- **SEEDVIS-W2** (`src/form/render_emit.rs` seed-row sentinel; status: PROPOSED): `<shown>` (T2).
- **SEEDVIS-W3** (`CHANGELOG.md` Unreleased; status: PROPOSED): T4 text.
- **SEEDVIS-W4** (tk `docs/manual-gui` M1, M2; status: PROPOSED): §8 texts.

## 10. FOLLOWUPS lines (proposed; direct-pushed after merge, not in the PR)

    - [gui-seed-visible-manual-lockstep] status=open grade=M kind=docs owner=seed-visible filed=2026-12-09 src=design/FIX_seed_visible.md#8 repo=mnemonic-toolkit :: tk docs/manual-gui still says seed fields are masked (39 input-field lines in 21 pages, 14-secret-handling.md reveal section, 31 .gui transcripts, figures); exact texts owed after S1-S3.
    - [gui-phrase-in-public-text-field] status=open grade=M kind=secret owner=none filed=2026-12-03 src=coordinator/agent-reports/review-gui92-s1-1203.md refs=codex-gui-child-argv-env repo=mnemonic-gui :: a BIP-39 phrase typed bare into a public Text field is saved and sent on argv; no phrase detector exists (2026-12-09: the seed-visible ruling removes "mask" from the options; no persist and refuse at Run remain).

## 11. Review class and SECRET

A: holder-visible behaviour (what a seed field shows) and texts. Review: one Opus slice on R1-R3 against the ruling
(every seed path shown, every passphrase path unchanged, no other surface widened) and a Sonnet tests-can-fail slice
(SV rows bite both ways). `.github/`: no change.

SECRET none (the change shows seeds on screen by the holder's ruling; it widens no stored, logged or argv surface).
