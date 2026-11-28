# SPEC — "Load from file…" for every secret field

Status: **DRAFT, for R0.** No code before R0 is GREEN (0C/0I). The owner
chose this as the next piece of PR #64 (branch `claude/project-thread-xmm60t`).

**Tree.** Every citation is at mnemonic-gui `06d60d7` (the round-2 card-intake
fold). **Pins** (`pinned-upstream.toml`): `mnemonic-toolkit-v0.107.1`,
`descriptor-mnemonic-md-cli-v0.21.0`, `ms-cli-v0.21.0`, `mk-cli-v0.17.0`.
CLI facts were read from, or run against, the pinned release binaries (the
same set the card-intake work used). The field inventory was taken from
`gui-render --emit-all` at `06d60d7` (66 forms).

## 1. Goal and scope

Every secret field gets a "Load from file…" control. The GUI opens a file
dialog, reads the chosen file into a zeroizing buffer, and the text becomes
the field's value. From there nothing is new: the field's mask, reveal eye,
run-confirm, persistence redaction, exit sweep and private channel all apply,
exactly as if the user had typed the value.

### 1.1 Inventory (measured at `06d60d7`)

| site | storage today | where | count |
|---|---|---|---|
| secret Text flag, scalar | `secret_widgets[flag][0]`, a `SecretLineEdit` (`Zeroizing<Vec<u8>>`, `secret_model.rs:30`) | `widget.rs:103-122` | 37 rows on 29 forms |
| secret Text flag, repeating row | `secret_widgets[flag][i]` | `widget.rs:125-169` | 4 flags: `import-wallet --ms1`, `verify-bundle --ms1`, `slip39 combine --share`, `ms-shares combine --share` |
| secret positional (row) | `secret_widgets["positional:<name>"][i]` | `app_window.rs:814-880` | 6: `ms decode/derive/hashlock/inspect/verify ms1`, `ms combine shares` |
| card intake row | `secret_widgets["intake:cards"][i]` | `card_intake_widget.rs` | 3 forms |
| slot value with a secret subkey | `SlotRow.value: String` (`slot_model.rs:103`); masked when `subkey.is_secret_bearing()` (`slot_model.rs:87`: phrase, seedqr, entropy, ms1, wif, xprv) | `slot_editor.rs:46-66` | 4 forms (bundle, export-wallet, import-wallet, verify-bundle) |
| composite value on a secret node | `FlagValue::NodeValueComposite { value: String }`; masked when `node_type_is_argv_secret(node)` (`secrets.rs:175`) | `widget.rs:675-715` | 11 flags: `seed-xor combine --share` (secret flag) and the `--from` of convert, derive-child, final-word, ms-shares split, seed-xor split, seedqr decode, seedqr encode and slip39 split, while a secret node is chosen |

Together these are 34 of the 66 forms.

**Out of scope (OQ-1):** a NON-secret Text flag whose value is masked by
content (`restore --from ms1=…`, `verify-bundle --from ms1=…`; `widget.rs:513`).
Its value is `node=value`, so a "load" would have to choose between loading
the whole `node=value` and loading only the value after a chosen node. v1
does not offer the control there. The user types the node, or uses the
composite form where one exists.

## 2. The alternative: pass the path to the CLI's own file flag

### 2.1 Which secret inputs have a CLI file flag (pinned `--help`)

| GUI secret field | CLI file flag | already in the GUI schema? | the flag's own rule |
|---|---|---|---|
| `nostr --secret` | `--secret-file` | yes, a Path field with Browse… | measured: edge whitespace of every kind is ignored (`\n`, `\r\n`, `\n\n`, a lone `\r` and a trailing space all give the same output); a BOM is refused |
| `silent-payment --secret` | `--secret-file` | yes | not measured |
| `electrum-decrypt --decrypt-password`, `import-wallet --decrypt-password` | `--decrypt-password-file` | yes | `--help` says "trailing newline stripped" (how many is not said) |
| `ms decode/derive/inspect/verify ms1` (positional), `ms repair --ms1`, `ms hashlock ms1` | `--in <FILE>` | yes (Path, Browse…) | "Read the ms1 string from FILE" |
| `ms encode --phrase`, `ms split --phrase` | `--in <FILE>` | yes | the PHRASE only, never hex |
| `ms combine shares` | `--in <FILE>` | yes | one share per line, display separators stripped |
| `xpub-search passphrase-of-xpub --passphrase` | `--passphrase-candidates-file` | yes | a different input (a candidate list), not the same value |

No CLI file flag exists for:
- the 13 `--passphrase` flags (only `-` stdin and `@env:VAR`);
- `--ms1` on `mnemonic inspect/repair/verify-bundle/import-wallet/xpub-search`;
- `--phrase` on xpub-search, `ms derive --phrase/--hex/--passphrase`, and `ms encode/split --hex` (`--in` refuses hex);
- `--share` on slip39 and ms-shares combine;
- `--hashlock-phrase`, `--digits` and `--bip38-passphrase`;
- every slot value, every composite value and the intake.

So the CLI file flags cover about 14 of the roughly 60 secret sites.

### 2.2 Recommendation

**Read the file in the GUI (this spec), for every site.** Keep the existing
CLI file flags as they are. They are already mirrored Path fields with a
Browse… button, and stay the better choice on macOS and Windows (§4.9).

Reasons:
1. **Coverage.** The CLI flags cover about a quarter of the sites. Two designs
   would give the user two behaviours for one button.
2. **One set of rules.** Each CLI flag strips differently: measured, `nostr`
   ignores all edge whitespace; `ms combine --in` strips per line. A GUI read
   applies one rule (§3.4) everywhere, and the existing planner refusals
   (`value-ends-in-newline`, NUL, channel lookalike) then hold for loaded
   values exactly as for typed ones.
3. **Same delivery as typed.** The value takes the field's existing
   measured channel. No new argv shape, no new measurement and no new
   channel-table row.

What the CLI flags give that this does not: on macOS and Windows a path on
argv keeps the secret off argv, where a loaded value does not (§4.9). The
control's hover text names the sibling flag on the seven fields that have one
(OQ-2).

## 3. Design

### 3.1 The control

A small "Load from file…" button sits on the same row as the field, after
the reveal eye (with the ✕ on a repeating row). It is drawn only where §1.1
lists a site. For a slot row or a composite it is drawn only while the
current subkey or node is secret-bearing; when it switches to a public one,
the button goes and any pending load is dropped (§3.5). The button is
disabled while its field is disabled (`ui.is_enabled()`) and while its own
load is pending, when it reads "Loading…" with a Cancel ✕ next to it. While
any row of a repeating flag, positional or intake has a load pending, that
flag's "+ add" and ✕ are disabled, as Browse… does today
(`path_picker.rs:181`).

### 3.2 The seam

The dialog is the existing `PathPicker` (`path_picker.rs:59`, Context-installed
by `install_path_picker`, `SystemPicker` = `rfd` on its own thread), with
`PathDialog::Open`. Two differences from Browse…:

- **No start folder and no file name from the field.** Browse… derives them
  from the field's text (`start_from`, `path_picker.rs:202`). For a secret
  field that text is the secret, so `PickRequest { start_dir: None,
  file_name: None }`. The title is `Choose the file holding <flag>`.
- **Never a copy of the value.** Browse… keeps `asked_with: Arc<String>`, a
  clone of the field's text (`path_picker.rs:155`, `:305`), to drop a stale
  answer. That clone is forbidden here. Instead, each field keeps an **edit
  generation**: a `u64` in egui temp data, keyed by the field, incremented on
  every `response.changed()` and on every load applied. The pending load
  records the generation at the click, and the answer applies only if the
  generation is unchanged and the field is enabled (§3.5).

The new module is `src/form/secret_file.rs`, behind the `gui` feature, plus
an egui-free reader `src/form/secret_file_read.rs` that tests drive directly.

### 3.3 Reading (off the UI thread, never hanging the GUI)

The picker's reply only records the path. A stub may call the reply inside
`pick`, on the UI thread. A **dedicated reader thread**
(`mnemonic-gui-secret-read`) then runs `read_secret_file(path)`. Its
`Result<Zeroizing<Vec<u8>>, LoadError>` goes into the field's pending slot,
and the reply requests a repaint. The `PathBuf` is dropped on that thread as
soon as the file is open. It is never stored in form state, egui data or any
`String` the GUI keeps.

`read_secret_file`:

1. `symlink_metadata(path)`: refuse a symbolic link (on Windows, any reparse
   point) and anything that is not a regular file (`NotRegular`). Folder
   symlinks earlier in the path are allowed.
2. Open it.
   - **Unix:** read-only with `O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC`, via
     `OpenOptionsExt::custom_flags`. This needs `libc` as a direct
     `cfg(unix)` dependency; `libc 0.2.186` is already in `Cargo.lock`, so
     no new crate. `O_NOFOLLOW` closes the swap-to-symlink race between
     steps 1 and 2. `O_NONBLOCK` means a FIFO swapped in cannot block the
     open.
   - **Windows:** a plain read-only open.
   - On the opened handle, `file.metadata()` must say `is_file()`. A FIFO,
     socket, character or block device (`/dev/stdin`, `/dev/zero`,
     `/dev/tty`) or a Windows named pipe is refused as `NotRegular`, after
     the open and before any read.
3. Refuse when the handle's length is over `SECRET_FILE_MAX_BYTES` (§3.4)
   (`TooLarge`).
4. Allocate ONE buffer, `Zeroizing::new(vec![0u8; SECRET_FILE_MAX_BYTES +
   1])`. Read into its slices with `read` until EOF or until the buffer is
   full, then `truncate` to the bytes read. The `Vec` never grows, so no
   reallocation leaves a copy behind. Reading `MAX + 1` bytes means the file
   grew after step 3, and it is refused `TooLarge`. The buffer is zeroized
   on drop in every error path.
5. Apply §3.4 in place (truncation zeroizes the tail first, as
   `trim_in_place` does in `card_intake.rs`).

A read error (`EACCES`, `EIO`, a vanished file) is `ReadFailed`. The message
says what kind of error it is (from `io::ErrorKind`), never the path and
never any bytes.

A regular file on a stalled network or FUSE mount (including the Flatpak
document portal) can block the reader thread. The UI does not wait for it:
"Loading…" stays until the thread answers or the user presses Cancel. Cancel
drops the slot, and a late answer is dropped (zeroized) when it arrives.

### 3.4 What the bytes must be

The cap and the decoding rules, in this order:

| rule | decision | why |
|---|---|---|
| size | `SECRET_FILE_MAX_BYTES = 4096`, the trailing newline included | The longest real secret here is a 24-word BIP-39 phrase in a 3-byte-per-character language (Japanese, with ideographic spaces): about 600 bytes. A share or `xprv` is under 200. 4 KiB leaves room for long passphrases, and keeps a wrong pick (a photo, a log) from becoming a 1 MB masked `TextEdit`. |
| encoding | strict UTF-8 (`std::str::from_utf8`); else `NotUtf8` | Every field is UTF-8 text. argv, env and the channel table are measured for UTF-8 values only. |
| BOM | a leading U+FEFF is refused, never stripped (`HasBom`; the message says to save without a byte-order mark) | Silent stripping would make the GUI and the CLI's own file flags read one file two ways; measured, `nostr --secret-file` refuses a BOM. |
| NUL | any U+0000 is refused (`HasNul`) | The planner refuses NUL on every path (`channels/mod.rs:460`); refuse at load with a clearer message. |
| trailing newline | strip exactly ONE trailing `\n` or `\r\n`, nothing else | This matches the toolkit's stdin rule ("strips a single trailing `\r?\n`", `--passphrase-stdin` help), which is the most common way a value written by `echo` or an editor arrives. |
| left-over line ends | after that strip, ANY `\r` or `\n` left anywhere is refused (`MultiLine`, or `EndsInNewline` for a trailing one) | Every site is a single-line field. The planner refuses a trailing CR/LF on every path (`channels/mod.rs:478`, policy `refuse_trailing_cr_lf`, `channel_policy.json:25`), so a value ending `\n\n` or a lone `\r` would load and then refuse at Run. Refusing at load tells the user what is wrong with the file. Multi-line files for repeating fields are OQ-3. |
| other whitespace | kept exactly: leading and trailing spaces and tabs are part of the value | A passphrase may begin or end with a space; a typed one keeps it too. The planner's lenient-cell rule (`is_clean`, `channels/mod.rs:429`) then applies as for a typed value. |
| empty | refused (`Empty`) after the newline strip | An empty value is not "nothing": `verify-bundle --ms1 ""` is the watch-only sentinel. A load must never create it. |
| channel lookalike | refused (`LooksLikeChannel`): the value is `-`, starts with `@env:`, or `looks_like_channel` (`channels/lookalike.rs:381`) says so | A typed `@env:VAR` is RESOLVED by the GUI (C1). A file holding `@env:HOME` must not quietly turn into an environment read. |

Per-field content rules (word count, HRP, hex length) are NOT checked at
load. The CLI checks them, as it does for typed values.

### 3.5 Applying a load

The answer is applied inside the field's own render, in the frame it is
polled, so the field's egui `Id` is in hand. It is applied only if:
- the field's edit generation is the one recorded at the click;
- the field is enabled;
- for a slot row or composite, the subkey or node is still secret-bearing.

Otherwise it is dropped (zeroized), and a short note says "the field changed
while the file was loading; load it again".

Where the bytes go:
- **`SecretLineEdit` sites:** a new `SecretLineEdit::replace_with(buf:
  Zeroizing<Vec<u8>>)` zeroizes the old buffer and MOVES the new one in. No
  copy.
- **`String` sites** (slot value, composite value): the old `String` is
  zeroized, then `String::from_utf8(std::mem::take(&mut *buf))` moves the
  `Vec` into it without a copy. From then on it lives as a typed slot or
  composite value does: plain `String` storage, swept by
  `secrets::zeroize_form_state` (`secrets.rs:349`), redacted from
  persistence, and copied by egui when the user edits it. This storage class
  is not new. Moving the value into the field is a strict improvement on
  typing, which reallocates on every keystroke.

Then, on every applied load:
- the field's egui `TextEditState` is removed (its undo ring holds the
  previous text; R0-r2 N2 precedent in `card_intake_widget.rs`);
- the reveal latch is cleared if this field held it;
- the edit generation is bumped;
- on an intake row, the shown sort refusal is cleared.

A loaded value shows masked, like any secret.

### 3.6 What is never remembered

- The path: not in `FormState`, not in `state.json`, not in egui persisted
  memory (only `insert_temp` is used, which eframe never writes), and not in
  any log line.
- The last folder: the GUI passes no `start_dir`. The OS dialog may keep its
  own history; §6 R4 says what that means.
- After a load, the field shows no path or file name, only a transient note
  ("loaded from a file") until the field is next edited.

## 4. Interactions

1. **Preview, Copy, the run log, the result pane, `tracing`.** Loaded
   values travel the same way as typed values: masked in Preview
   (`assemble_argv_with_secret_mask`), and Copy is subject to the same
   reveal/disabled rules. The GUI has no `tracing`/`log` calls on these
   paths. `LoadError`'s `Display` is fixed text plus an `io::ErrorKind`
   name, never a path or bytes.
2. **state.json.** `SecretLineEdit` storage is `serde(skip)`. Slot and
   composite secrets are dropped by `redact_for_persistence`. Nothing new
   persists.
3. **Reveal eye.** The eye works on a loaded value as on a typed one. A
   load clears a latch held by that field, so a value never appears
   revealed without a click after it arrives.
4. **Paste-warn.** NOT raised. That warning is about clipboard residue
   (`PASTE_WARN_THRESHOLD`, `secrets.rs:252`), and a file load does not touch
   the clipboard. OQ-4 asks whether the owner wants a "the file is still on
   disk" note instead.
5. **Run-confirm.** No change: `should_confirm_run` (`secrets.rs:263`)
   already triggers on any non-empty secret, loaded or typed.
6. **Conditionals.** A load fills the field. It does not toggle a `-stdin`
   checkbox or a sibling `--X-file` flag. The form's conditional then greys
   whatever conflicts, as it would for a typed value.
7. **Tab and subcommand switches.** The pending slot is keyed by
   (bin, subcommand, field, row). A switch leaves the slot in place, and
   an answer that arrives while the form is not drawn is applied (or dropped
   by §3.5) when the form is drawn again. The app's exit sweep also clears
   every pending slot (the late answer is zeroized when it is dropped).
8. **Card intake.** A loaded row is an ordinary intake row. It is sorted by
   the same rules, and a loaded multi-card file is refused at load
   (`MultiLine`) before the intake rules ever see it.
9. **macOS and Windows.** `private_channels_on` is `["linux"]`
   (`channel_policy.json:3`), so on macOS and Windows Run takes the interim
   path: the loaded value goes ON ARGV with `--allow-argv-secret`, exactly as
   a typed value does. "Load from file" does not make those platforms
   private. The button's hover says so on those OSes, and on the seven
   fields with a CLI file flag it names that flag ("to keep it off the
   command line here, use --secret-file").

## 5. gui-render and faithfulness

Each site gains ` [load]` after its ` [reveal]` marker. The ASCII renderer
depicts it, and `project_form` reports it per row. `gui_render_faithfulness`
checks it against the real render, in both directions: present exactly on
the §1.1 sites, absent on public slot and composite choices.

## 6. Risks

| # | risk | mitigation / residual |
|---|---|---|
| R1 | A FIFO, device or `/dev/stdin` hangs the GUI | Refused after an `O_NONBLOCK` open, before any read. The read always runs off the UI thread. |
| R2 | A stalled mount blocks the reader thread forever | The UI never waits; Cancel drops the answer. The residual is one parked thread. |
| R3 | A symlink is swapped in between check and open | `O_NOFOLLOW` (Unix). On Windows the window is closed by the post-open handle check only for type, not for target; the residual is accepted (the user chose the path). |
| R4 | The OS remembers the file in "recent files" (GTK `recently-used.xbel` through the portal, the Windows dialog MRU, macOS Recents) | The GUI cannot stop it: rfd 0.17.2 exposes no "don't add to recent" option. Documented in the hover text and the manual; FOLLOWUP to ask rfd for `FOS_DONTADDTORECENT` / portal options. |
| R5 | The secret file itself stays on disk | Out of scope: it is the user's file. The hover says the GUI only reads it. |
| R6 | A copy of the secret is left in memory | One `Vec`, never grown, zeroized on drop. `String` sites live as typed ones do. Kernel page cache and the reader's stack are the residual, which FOLLOWUP `gui-secret-buffer-allocator-residue` already accepts. |
| R7 | A stale answer lands in a field that changed, moved or was disabled | Edit generation plus enabled and secret-node checks (§3.5); "+ add"/✕ are disabled while waiting. |
| R8 | The secret goes to a dialog via `start_dir`/`file_name` | Forbidden (§3.2); a test pins `PickRequest` fields to `None`. |
| R9 | Newline handling differs from a CLI file flag | Accepted and stated (§2.2): the GUI rule is stricter, and it refuses rather than guess. |
| R10 | An empty file creates the watch-only `""` sentinel | `Empty` is refused. |
| R11 | Loaded `@env:X` or `-` becomes a channel | `LooksLikeChannel` is refused. |
| R12 | A user thinks a loaded value is private on macOS/Windows | Hover note (§4.9). |
| R13 | Many snapshots change | All 34 forms gain a button: their form PNGs, the `.gui` transcripts and the tutorial shots that show those forms change. They are re-rendered on a wgpu runner (as `card-intake-form-snapshots-rerender`), and the manual-gui companion is owed. |
| R14 | A path that is not UTF-8 | Not a problem: the path is never shown or sent; the reader opens the `PathBuf` as is. |

## 7. Tests (named; RED first)

egui-free (`tests/secret_file_read.rs`), on files written to a temp dir:
1. `reads_a_regular_file_exactly` — no newline; one `\n`; one `\r\n` (each stripped once).
2. `refuses_left_over_line_ends` — `\n\n`, `\r\n\r\n`, a lone trailing `\r`, an inner `\n`: `EndsInNewline` / `MultiLine`.
3. `keeps_edge_spaces` — `" pw "` and `"pw\t"` load unchanged.
4. `refuses_empty_bom_nul_non_utf8` — `""`, `"\n"`, BOM + text, an inner NUL, `0xff`.
5. `refuses_channel_lookalikes` — `-`, `-\n`, `@env:HOME`, a lookalike from the lookalike corpus.
6. `cap_boundary` — 4096 bytes load; 4097 refuse; 4095 + `\n` loads; 4096 + `\n` refuses.
7. `refuses_non_regular_files` (Unix) — a directory, a symlink to a good file, `/dev/null`, `/dev/zero`, a FIFO made by `mkfifo`, with no writer (it must return at once: run it under a 5 s watchdog thread).
8. `read_error_names_no_path` — an unreadable file (mode 000; skipped as root); the message holds neither the path nor the file name.
9. `buffer_never_reallocates` — the returned `Vec`'s pointer equals the one allocated at the start (a test hook returns it), and its capacity is `MAX + 1`.

Widget (kittest, a stub `PathPicker` that answers a temp file path):
10. `load_fills_every_site_kind` — scalar secret Text, a repeating row, a positional row, an intake row, a secret slot row and a secret composite: each holds the file's text, is masked, and the planned argv for it equals the plan for the same value typed (`RunPlan` equality, as card-intake test M5).
11. `request_carries_no_secret` — the stub records `PickRequest`: `start_dir` and `file_name` are `None` while the field already holds a secret.
12. `stale_answer_is_dropped` — the field is edited, disabled, or switched to a public node while waiting: nothing is applied, and the note shows.
13. `load_clears_reveal_latch_and_undo_state` — with the latch on the field and an undo point planted, after the load: no latch, and no `TextEditState` for its `Id`.
14. `add_and_remove_wait_for_a_pending_load` — "+ add" and ✕ are disabled while a row's load is pending.
15. `cancel_drops_a_late_answer` — a stub that answers after Cancel: the field is unchanged.
16. `no_paste_warn_on_load` and `run_confirm_still_fires`.
17. `nothing_persists` — after a load into every site kind, `redact_for_persistence` JSON holds neither the value nor the path or file name; egui's persisted memory has no entry for any field `Id`.
18. `public_choices_have_no_load_button` — a slot on `xpub`, a composite on `xpub`, every non-secret Text flag.

Real binary (`MNEMONIC_BIN` and siblings; skip when unset):
19. `loaded_equals_typed_against_the_binary` — for `ms decode` (positional), `ms encode --phrase`, `mnemonic convert --from phrase=` and a `--passphrase` on `restore`: a file with `\n`, with `\r\n` and with none gives the same exit and stdout as the same value typed, on the Linux plan. Public test vectors only.
20. `loaded_matches_the_cli_file_flag_where_one_exists` — `nostr --secret` loaded vs `nostr --secret-file`, and `ms decode` loaded vs `ms decode --in`, on the same file with one `\n`.

Render:
21. `gui_render_emit` pins one secret row with ` [load]`; `gui_render_faithfulness` gains the `[load]` axis plus a non-vacuity test.

## 8. Changes outside `src/form`

- `Cargo.toml`: `[target.'cfg(unix)'.dependencies] libc = "0.2"`. It resolves to the locked 0.2.186.
- `CHANGELOG.md`, and a FOLLOWUP for the manual-gui companion: a form-widgets line on the control, and re-renders of the `.gui` transcripts and the figures.
- FOLLOWUP for R4: ask rfd for a "don't add to recent" option.

## 9. Open questions for the owner

- **OQ-1.** Content-masked Text values (`restore --from ms1=…`): leave without the control (recommended for v1), load the whole `node=value`, or load only the value after the typed node?
- **OQ-2.** On the seven fields with a CLI file flag, should the control instead offer to fill that flag's path (private on every OS), or only point to it in the hover (recommended)?
- **OQ-3.** Multi-line files on repeating fields and the intake: one row per line (handy for a cards file, or SLIP-39 shares), or refuse (recommended for v1, matching the "one card per row" rule)?
- **OQ-4.** A note after load ("the file is still on disk")?
- **OQ-5.** The size cap: is 4 KiB right?
