# SPEC — "Load from file…" for every secret field

Status: **GREEN r2.** Round 1
(`design/agent-reports/secret-from-file-spec-R0.md`: 0C/4I/13M) is folded,
and §11 maps each finding to its fix. Round 2 (same report, 0C/2I/6M) is
folded, and §12 maps it. Round 3, the check of that fold, came from the
whole-diff review (`agent-reports/secret-from-file-whole-diff-review.md`):
all of N1-N8 folded. That check ran AFTER the implementation (`f357a86`),
so code landed before R0 was GREEN, against the gate order; the R0 report
records it. §13 maps the whole-diff review's findings to their fixes.
The owner chose this as the next piece of PR #64 (branch
`claude/project-thread-xmm60t`).

**Tree.** Every citation is at mnemonic-gui `06d60d7`. The spec commit
`d5b3f43` changes no code. **Pins** (`pinned-upstream.toml`):
`mnemonic-toolkit-v0.107.1`, `descriptor-mnemonic-md-cli-v0.21.0`,
`ms-cli-v0.21.0`, `mk-cli-v0.17.0`. CLI facts were read from, or run
against, the pinned release binaries. The field inventory was taken from
`gui-render --emit-all` at `06d60d7` (66 forms). Crate versions: egui and
eframe 0.31.1 (eframe without the `persistence` feature, `Cargo.toml:47`),
rfd 0.17.2 (`xdg-portal`), zeroize 1.8.2, libc 0.2.186 (in `Cargo.lock`).

## 1. Goal and scope

Every secret field gets a "Load from file…" control. The GUI opens a file
dialog, reads the chosen file into a zeroizing buffer, and the text becomes
the field's value. From there the field's mask, reveal eye, run-confirm,
persistence redaction, exit sweep and private channel apply as they do to a
typed value. The memory-residue class is also the same as for a typed value
(§3.7).

### 1.1 Inventory (measured at `06d60d7`; R0-r1 confirmed it)

| site | storage today | where | count |
|---|---|---|---|
| secret Text flag, scalar | `secret_widgets[flag][0]`, a `SecretLineEdit` (`Zeroizing<Vec<u8>>`, `secret_model.rs:30`) | `widget.rs:103-122` | 37 rows on 29 forms |
| secret Text flag, repeating row | `secret_widgets[flag][i]` | `widget.rs:125-169` | 4 flags: `import-wallet --ms1`, `verify-bundle --ms1`, `slip39 combine --share`, `ms-shares combine --share` |
| secret positional (row) | `secret_widgets["positional:<name>"][i]` | `app_window.rs:814-880` | 6: `ms decode`, `derive`, `hashlock`, `inspect` and `verify` (each `ms1`), plus `ms combine shares` |
| card intake row | `secret_widgets["intake:cards"][i]` | `card_intake_widget.rs` | 3 forms |
| slot value with a secret subkey | `SlotRow.value: String` (`slot_model.rs:103`), masked when `subkey.is_secret_bearing()` (`slot_model.rs:87`: phrase, seedqr, entropy, ms1, wif, xprv) | `slot_editor.rs:46-66` | 4 forms: bundle, export-wallet, import-wallet, verify-bundle |
| composite value on a secret node | `FlagValue::NodeValueComposite { value: String }`, masked when `node_type_is_argv_secret(node)` (`secrets.rs:175`) | `widget.rs:675-715` | 11 flags: `seed-xor combine --share` (a secret flag), and the `--from` of convert, derive-child, final-word, ms-shares split, seed-xor split, seedqr decode, seedqr encode and slip39 split, while a secret node is chosen |

Together these are 34 of the 66 forms.

### 1.2 Out of scope for v1 (OQ-1; default, owner may override)

These are masked by their CONTENT, not by schema, and get no control in v1:

- `restore --from` and `verify-bundle --from`: Text whose value is
  `node=value` (`ms1=…`, `phrase=…`; `widget.rs:513`,
  `secrets::text_value_is_secret_source`);
- the md positionals masked by `field_masks_private_key_content` while they
  hold a private key (`app_window.rs:870`);
- the build-descriptor tree `key` / `keys[i]` cells, masked by
  `is_xprv_like` (FOLLOWUPS:866).

Test 18 pins that none of them shows the control.

## 2. The alternative: pass the path to the CLI's own file flag

### 2.1 GUI fields with a same-value CLI file flag (`SIBLING_FILE_FLAGS`)

The 13 fields in this table are the ones the hover/inline note (§4.9) and
test 20 use. The table is one constant in code, `SIBLING_FILE_FLAGS`.

| # | GUI secret field | CLI file flag (a mirrored Path field with Browse…) | how the flag reads the file |
|---|---|---|---|
| 1 | `mnemonic nostr --secret` | `--secret-file` | `.trim()`: all edge whitespace (`nostr.rs:206-211`); a BOM is refused (measured). The CLI trims the `--secret` value on every channel too, so a loaded value and the file flag AGREE, a trailing space included (measured by test 20) |
| 2 | `mnemonic silent-payment --secret` | `--secret-file` | trims all edge whitespace, CRLF included, and the CLI trims `--secret` too, so `\n`, `\r\n` and a trailing space all AGREE (measured by test 20) |
| 3 | `mnemonic electrum-decrypt --decrypt-password` | `--decrypt-password-file` | `strip_suffix('\n')` only (`electrum_decrypt.rs:131`): a CRLF file leaves `pw\r` |
| 4 | `mnemonic import-wallet --decrypt-password` | `--decrypt-password-file` | as #3 |
| 5-8 | `ms decode`, `derive`, `inspect` and `verify`: `ms1` (positional) | `--in` | "Read the ms1 string from FILE" |
| 9 | `ms repair --ms1` | `--in` | as #5 |
| 10 | `ms hashlock ms1` (positional) | `--in` | as #5 |
| 11 | `ms encode --phrase` | `--in` | the PHRASE only, never hex |
| 12 | `ms split --phrase` | `--in` | as #11 |
| 13 | `ms combine shares` | `--in` | one share per line, display separators stripped |

`xpub-search passphrase-of-xpub --passphrase-candidates-file` is a different
input (a candidate list), so it is not a sibling. No CLI file flag exists for
the rest:
- the 13 `--passphrase` flags (only `-` and `@env:VAR`);
- `--ms1` on `mnemonic inspect`, `repair`, `verify-bundle`, `import-wallet`
  and xpub-search;
- `--phrase` on xpub-search;
- `ms derive --phrase`, `--hex` and `--passphrase`;
- `ms encode --hex` and `ms split --hex`;
- the slip39 and ms-shares `--share`;
- `--hashlock-phrase`, `--digits` and `--bip38-passphrase`;
- every slot value, every composite value and the intake.

### 2.2 Recommendation

**Read the file in the GUI (this spec), at every site.** Keep the CLI file
flags as they are.

1. **Coverage.** The flags cover 13 of roughly 60 sites.
2. **One rule.** Each flag strips differently (rows 1, 3 and 13 above). A
   GUI read applies one rule (§3.4), and the planner's existing refusals hold
   for it as for a typed value.
3. **Same delivery.** The value takes the field's existing measured channel.
   No new argv shape, measurement or channel-table row is needed.

A sibling flag is still the better choice on macOS and Windows: there only
its path goes on argv (§4.9). The GUI does NOT fill the sibling flag for the
user (OQ-2; default, owner may override). Its strip rules differ (§2.1), and
filling it would flip the form's conditionals.

## 3. Design

### 3.1 Ids and the pending-load registry

Every site gets a stable id, **`LoadKey = (bin, sub, field, row)`**, where:
- `field` is the flag name, `positional:<name>`, `intake:cards`, `slot` or
  the composite flag name;
- `row` is the row's position (0 for a scalar).

The same key gives:
- the field's egui `Id`: `egui::Id::new(("secret_load_field", key))`. Every
  site renders its `TextEdit` with this explicit Id. Scalar, repeating and
  positional sites move from `SecretLineEdit::show` (internal
  `ui.unique_id()`, `secret_widget.rs:174, 214`) to `show_with_id`, as the
  intake did (R0-r1 M9). Slot and composite sites pass `.id(..)`.
- the pending slot: `egui::Id::new(("secret_load", key))`.

The pending slot is its own type, `SecretLoad`. It is never `PickSlot` and
never under Browse…'s `field_id("path_browse", …)` namespace, so
`flag_has_waiting_dialog` (`path_picker.rs:181`) and the load control never
see each other's slots (R0-r1 M10).

The pending slots are also registered in a per-app registry,
`LoadRegistry(Arc<Mutex<Vec<Weak<SecretLoadInner>>>>)`. The registry is
owned by `MnemonicGuiApp` and shared through the ctx, so:
- Run can ask "is a load pending on this form" (§3.6);
- `on_exit`, which has no ctx (`app_window.rs:1265`), can drain it (§4.7).

### 3.2 The control and what it locks

A small "Load from file…" button sits on the same row as the field, after
the reveal eye (and before a repeating row's ✕). It is drawn only on the
§1.1 sites. On a slot row or a composite it is drawn only while the subkey or
node is secret-bearing.

While a load is pending on a field:
- the button reads "Loading…", with a Cancel ✕ next to it;
- the field itself stays editable; an edit voids the answer (§3.5).

**Pending, defined once (N1).** A field's load is *pending* when it is not
`cancelled` and its state is `Waiting`, or `Read` and not yet applied or
dropped. A cancelled load whose reader thread has not returned is *parked*.
Parked disables only that field's Load button (below), nothing else. One
function, `secret_file::pending_on_form(ctx, bin, sub)`, computes this, and
every lock and the Run/Copy block use it.

While ANY load is pending on a form, these are disabled on that form:
- every repeating flag's, positional's and the intake's "+ add" and ✕
  (as Browse… does, `path_picker.rs:181`);
- the slot editor's ✕, "+ Add slot" and the `@N` DragValue
  (`slot_editor.rs:37, 84-88`);
- the intake's "Sort into fields" (`card_intake_widget.rs:117`);
- Run and both Copy buttons (§3.6).

A row's pending slot is `forget`-ed if the row is removed by any other path,
as `path_picker::forget` does (`path_picker.rs:191`). `forget` cancels the
load and frees the row's key at once, parked or not: the reader thread keeps
its own handle and its late answer is dropped, so the row that moves into
that index (or a new row there) gets an enabled Load button.

The button is disabled while its field is disabled (`ui.is_enabled()`). It
also stays disabled while a reader thread for that field is still parked
after a Cancel (M8): the hover says "an earlier read of this field has not
returned yet". So at most one reader per field is outstanding while the
row exists. A removed row's parked reader leaves the key (above) but still
counts against its form: once `PARKED_CAP` (3) cancelled reads on a form
have not returned, every Load on that form is disabled, with the hover
"earlier reads on this form have not returned yet; wait for them before
loading again", until they return. So repeating load, Cancel, ✕ on a stalled
mount leaves at most 3 reader threads (and open fds) per form.

### 3.3 The seam: picker, reader, and no path in egui data

**Picker.** The existing `PathPicker` (`path_picker.rs:59`) with
`PathDialog::Open`. `PickRequest` gains one field,
`purpose: PickPurpose { Browse, SecretLoad }`. `dialog_title`
(`path_picker.rs:92`) gives "Choose the file holding <flag>" for
`SecretLoad`. Browse…'s tests are updated in the same change. No
`PathDialog` variant is added: that is a schema type (M10).

For a secret load:
- `start_dir: None` and `file_name: None`. Browse… derives both from the
  field's text (`start_from`, `path_picker.rs:202`), which here is the
  secret.
- No copy of the value: §3.5 uses a fingerprint instead of Browse…'s
  `asked_with` clone (`path_picker.rs:155, 305`).

**Reader.** A ctx-installed `SecretReader`, `Arc<dyn Fn(PathBuf) ->
Result<Zeroizing<Vec<u8>>, LoadError> + Send + Sync>`, is installed like the
picker (`install_secret_reader`). It returns RAW bytes only. The default is
`read_secret_file` (§3.4). Tests install a synchronous fake, or a fake that
blocks on a channel. The §3.5 rules are NOT part of the seam (N2). The GUI
applies them after the reader returns, in `validate_loaded(Zeroizing<Vec<u8>>)
-> Result<ValidatedSecret, LoadError>`. `ValidatedSecret(Zeroizing<String>)`
has a private constructor that only `validate_loaded` calls. A swapped
reader therefore cannot skip the rules, and the widget tests exercise the
real ones.

**The reply moves the path into a reader thread (M1).** The picker's reply
does three things:
1. checks `cancelled` (an `AtomicBool` shared with the slot), and if it is
   set, drops the path and stops;
2. otherwise spawns a `mnemonic-gui-secret-read` thread with the `PathBuf`
   MOVED into it;
3. if the spawn fails, sets the slot to `ReadFailed`, as `on_thread`
   answers `None` (`path_picker.rs:116`).

The reader thread checks `cancelled` again before opening the file, then
calls the reader and stores the result. The `PathBuf` drops on that thread.

The slot only ever holds `Waiting | Read(Result<Zeroizing<Vec<u8>>,
LoadError>)`, plus the fingerprint and the `cancelled` flag. It never holds
the path. The GUI keeps the path in no `FormState`, no egui data and no
`String`. The OS dialog and the portal hold their own copies, outside our
control (§6 R4, R15).

### 3.4 Reading the file

The reader is two functions, each tested on its own (I4):

**`read_secret_file(path)`** first refuses on `symlink_metadata`: a symlink
gives `Symlink`, and anything not a regular file gives `NotRegular` (N6). So
the common non-regular pick opens nothing, and opening a device node has no
side effect (a tape rewind, a serial line, a watchdog). Then it calls the two
functions below, which are the race defence and are tested directly.

**`open_regular_nofollow(&Path) -> Result<File, LoadError>`** does no
`lstat` of its own; the open itself is the check.
- **Unix:** a read-only open with `custom_flags(O_NOFOLLOW | O_NONBLOCK)`
  (std already sets `O_CLOEXEC`), using a direct `cfg(unix)` `libc = "0.2"`
  dependency. libc resolves to the locked 0.2.186, so no new crate.
  - A final-component symlink fails with `ELOOP`, which is `Symlink`.
  - A FIFO with no writer opens at once, because of `O_NONBLOCK`.
  - Then `file.metadata()` on the handle must be `is_file()`; otherwise
    `NotRegular`. This covers a FIFO, socket, char or block device
    (`/dev/stdin`, `/dev/zero`, `/dev/tty`) and a directory.
  - Folder symlinks earlier in the path are followed.
- **Windows:** `custom_flags(FILE_FLAG_OPEN_REPARSE_POINT /* 0x0020_0000 */)`
  opens a reparse point itself, not its target (M7).
  - Only NAME-SURROGATE reparse points are refused (N5): symlinks and
    junctions. On Windows, std's `File::metadata()` reads the reparse tag
    for a handle opened this way, and `file_type().is_symlink()` is true
    exactly for name-surrogate tags. So `meta.file_type().is_symlink()`
    gives `Symlink`, with no new crate. Other reparse points (OneDrive
    cloud files, dedup files) are read normally. Whether a OneDrive
    placeholder that is not yet downloaded blocks or fails is UNMEASURED
    (FOLLOWUP); Cancel covers a block.
  - `is_file()` on the handle; otherwise `NotRegular` (named pipes,
    devices). A failed handle `metadata()` call is also `NotRegular` (it
    happens on `\\.\NUL`).

**`read_capped(impl Read) -> Result<Zeroizing<Vec<u8>>, LoadError>`**
- It allocates ONE buffer, `Zeroizing::new(vec![0u8; FILE_MAX + 1])` with
  `FILE_MAX = 4096`.
- It reads into its slices until EOF or until the buffer is full, then
  truncates to the bytes read (zeroizing the tail first).
- If it read `FILE_MAX + 1` bytes, the file is over the cap: `TooLarge`.
  No pre-read length check is needed; a file that grows during the read is
  bounded the same way.
- The `Vec` never grows, and every error path drops it zeroized.
- `read_secret_file(path)` is the `symlink_metadata` refusal, then
  `open_regular_nofollow`, then `read_capped`. It returns raw bytes; §3.5
  runs after the seam.

An I/O error is `ReadFailed(io::ErrorKind)`. Its message names the kind,
never the path or any bytes. A regular file on a stalled mount (NFS, FUSE,
the Flatpak document portal, an iCloud "dataless" file) can block the
reader thread. The UI never waits for it: Cancel drops the slot, and a late
answer is zeroized when it is dropped (§3.2 keeps it to one parked reader per
field while its row exists, and at most `PARKED_CAP` per form).

### 3.5 What the bytes must be

The rules apply in this order, all in place on the one buffer:

| rule | decision | why |
|---|---|---|
| file size | at most `FILE_MAX = 4096` bytes, the trailing newline included (`TooLarge`) | A 24-word phrase in a 3-byte-per-character language is about 600 bytes; shares and xprvs are under 200. A wrong pick (a photo, a log) never becomes a 1 MB masked field. |
| encoding | strict UTF-8 (`std::str::from_utf8` on a borrow); else `NotUtf8` | argv, env and the channel table are measured for UTF-8 only. |
| BOM | a leading U+FEFF is refused, never stripped (`HasBom`: "save it without a byte-order mark") | Stripping would read one file two ways in the GUI and the CLI flags (measured: `nostr --secret-file` refuses a BOM). |
| NUL | any U+0000 is refused (`HasNul`) | The planner refuses NUL on every path (`channels/mod.rs:460`). |
| trailing newline | strip exactly ONE trailing `\n` or `\r\n` | This equals the toolkit's stdin and `@env` rule (`--passphrase-stdin`: "strips a single trailing `\r?\n`"; ms-cli `passphrase_input.rs:9-11`), so a loaded passphrase equals what `--passphrase -` reads from the same bytes. |
| line ends left | any `\r` or `\n` left after that strip is refused: `EndsInNewline` if trailing, otherwise `MultiLine` ("put one card or share per row") | Every site is single-line. The planner refuses a trailing CR/LF (`channels/mod.rs:478`, `channel_policy.json:25`), so a load never accepts what Run must refuse. Multi-line files are refused in v1 (OQ-3; default, owner may override). |
| value size | at most `VALUE_MAX = 4094` bytes after the strip (`TooLarge`) | `pipe_payload_max` is 4096 and counts the value plus its terminator (`channel_policy.json:30`, checked at `channels/mod.rs:684`). The longest terminator in `channel_table.json` is `\r\n` (2 bytes; N3), so 4094 always fits. A repeating group shares that 4096, so a group of loaded rows can still refuse at Run (`payload-too-large`), as typed rows can (OQ-5; default, owner may override). |
| other whitespace | kept exactly | A passphrase may begin or end with a space, and a typed one keeps it. The lenient-cell rule (`is_clean`, `channels/mod.rs:429`) then applies as for a typed value. |
| empty | refused after the strip (`Empty`) | `verify-bundle --ms1 ""` is the watch-only sentinel; a load must never create it. |
| channel lookalike | refused (`LooksLikeChannel`): the value is `-`, starts with `@env:`, or `looks_like_channel` (`lookalike.rs:381`) says so | A typed `@env:VAR` is resolved by the GUI (C1). A file must not turn into an environment read. |

Per-field content (word count, HRP, hex length) is not checked; the CLI
checks it, as for a typed value.

**Lookalike intermediates are zeroized (I3).** `normalize_for_lookalike`
(`lookalike.rs:373-376`) builds an NFKC copy and a casefold copy in plain
`String`s. Both become `Zeroizing<String>` (the function returns
`Zeroizing<String>`). This change applies to every caller, including the
planner's check on typed values.

### 3.6 Run and Copy wait for a pending load (I2)

A pending load on the active form blocks Run and Copy, with the reason "a
secret is still loading from a file; wait, or cancel it". This mirrors the
intake's unsorted-rows gate. Without the block, a run started before the
answer would use the field's OLD value: a wrong BIP-39 passphrase is a valid,
different wallet, and the masked run-confirm (`secrets.rs:263`) cannot show
it.

`run_blocker` (`conditional.rs:1262`) is a pure function of the form state,
and pending loads live in the registry. So `app_window` computes
`run_block = pending_load_block(ctx, bin, sub).or(run_blocker(..))`, and
disables the Copy buttons on the same condition. Beside the
"Run disabled — …" line a load block shows a "Cancel loading" button that
cancels every load on the form (`cancel_on_form`), so the way out is visible
even when the pending field is not.

**The run-confirm window.** A confirm opened before a load would run the
old plan. So the confirm records its form and that form's load activity (a
count of loads started or applied there). It is dropped when a load starts
or applies on that form, when a load is pending there, or when the form's
plan is no longer the one it shows (an edit typed while it is open). While a
load is pending on its form, its Run is disabled, the reason shows, and it
offers "Cancel loading". When a load closes the confirm, the form says so in
one line ("The run confirmation closed: a secret was loading from a file.
Press Run again.") until Run is pressed again or the form is left.

### 3.7 Applying a load, and the honest residue story (I1, I3)

**Fingerprint at click time (I1).** The click records a `LoadFingerprint`,
which holds no copy of the value:
- the `LoadKey` (bin, sub, field, row);
- for a slot row: its `@N` index and subkey;
- for a composite: its node;
- the value's length in bytes;
- a 64-bit keyed hash of the value bytes, `RandomState::new()` (a SipHash
  with a random per-process key), built once per app and kept in the
  registry.

The fingerprint stays in process memory, where the secret itself already
is. Its key is never written anywhere.

**Apply.** The answer is applied in the field's own render, in the frame it
is polled, and only if all of these hold:
- the row at that key still exists;
- the fingerprint recomputed now equals the recorded one;
- the field is enabled;
- for a slot or composite, the subkey or node is secret-bearing.

This catches every way a field can change: its own edit, a slot ✕ that
shifted rows, an `@N` change, a phrase→ms1 subkey or node switch, an intake
sort, a programmatic change. §3.2's locks make most of these impossible
anyway. Otherwise the answer is dropped (zeroized), with a note: "the field
changed while the file was loading; load it again".

**Where the bytes go.**
- **`SecretLineEdit` sites:** a new `SecretLineEdit::replace_with(buf:
  Zeroizing<Vec<u8>>)` zeroizes the old buffer and moves the new one in.
- **`String` sites** (slot, composite): the old value is zeroized, then the
  `ValidatedSecret`'s `String` is moved in (`ValidatedSecret::into_string`,
  which takes the `String` out of its `Zeroizing` wrapper without a copy).
  `validate_loaded` built that `String` with the safe `String::from_utf8`.
  On `Err`, which the validation before it makes unreachable, it zeroizes
  `e.into_bytes()`. There is no `unsafe` anywhere on this path (N2).

**Composite writeback is fixed (I3; also fixes typed values).**
`render_with_dispatch` clones `state.values[i].1` every frame
(`widget.rs:220-223`), renders the clone, then assigns it back
(`widget.rs:225-228`). That assignment drops the previous `FlagValue`
without zeroizing it, so every frame frees one un-scrubbed copy of a
composite or slot-adjacent secret. The fix:
`let mut old = std::mem::replace(&mut state.values[i].1, value);`, then
zeroize `old`'s `Text`, `Dropdown`, `Path` and `NodeValueComposite` arms.
This is the chosen route (N7). `FlagValue` gets no `Drop` impl: that would
forbid moving fields out of it by pattern across the crate. The helper is
`widget::write_back(slot, new) -> FlagValue`, and it returns the zeroized old
value so test 22 can check its bytes BEFORE they are freed. The slot editor
edits `SlotRow.value` in place and needs no change.

**After an applied load:**
- the field's `TextEditState` (cursor and undo ring) is removed for its
  explicit Id;
- the reveal latch is cleared if this field held it;
- an intake sort refusal is cleared;
- the transient post-load note shows (§3.8).

The value shows masked.

**Residue, stated plainly.** The move saves one copy at apply time, and
that is all. After that the value is like any typed value in that field:
- egui copies a `TextEdit`'s text every frame it is drawn, masked or not:
  `prev_text` (egui `text_edit/builder.rs:507`) and two
  `undoer.feed_state` snapshots (`:905-908`, `:1116-1119`);
- `SecretLineEdit` copies its buffer into a transient `String` each frame
  (`secret_widget.rs:222`, zeroized after);
- the reader's kernel page cache and stack;
- the channel-lookalike check's NFKC step (`normalize_for_lookalike`, run on
  every secret value every frame): our own buffers are pre-sized
  `Zeroizing` and never regrow unscrubbed, but unicode-normalization 0.1.25
  keeps its reorder buffers in `TinyVec`s of 4 `char`s that spill to the
  heap, and free unscrubbed, when more than 4 chars are pending. Only
  unusual input reaches it: a long NFKC expansion (U+FDFA gives 18 chars) or
  more than 4 combining marks in a row. ASCII, every BIP-39 wordlist's
  words, hex and bech32 stay inline. `tests/lookalike_residue.rs` pins this
  as an expected residue (its U+FDFA row must see a freed `char` copy), so a
  library change shows up.

This is the accepted `gui-secret-buffer-allocator-residue` class
(FOLLOWUPS:866-868). A loaded value is no better and no worse than a typed
one. The one-buffer claim is about the reader alone.

### 3.8 What is shown and what is never remembered

- **After a load**, one transient line under the field (OQ-4; default, owner
  may override): "Loaded. The file is still on disk, and your system may
  list it under recent files." It stays until the field is next edited or
  the form is left. It shows no path and no file name. This line, not the
  hover, carries R4 and R5, so keyboard and assistive-technology users get it
  too.
- **The path** is never in `FormState`, `state.json`, egui data or any
  `String` the GUI keeps (§3.3). eframe is built without `persistence`
  (`Cargo.toml:47`), so egui memory is never written to disk at all. The
  code also never calls `insert_persisted` for a load slot; test 17 pins
  both.
- **The last folder:** the GUI passes no `start_dir`. The OS dialog may keep
  its own history (§6 R4).
- **Logs.** The GUI logs nothing about a load: no path, no length, no
  error text with bytes. With `RUST_LOG` raised (`main.rs:76`), a
  dependency (zbus, for the portal) may log D-Bus traffic that carries the
  chosen file's URI. That is unverified, applies equally to Browse…, and is
  outside this claim (R15).

## 4. Interactions

1. **Preview, Copy, the run log, the result pane.** A loaded value is
   masked in Preview, as a typed one is. Copy waits for a pending load
   (§3.6), then follows the same reveal and disabled rules. `LoadError`'s
   `Display` is fixed text plus an `io::ErrorKind` name.
2. **state.json.** `SecretLineEdit` storage is `serde(skip)`, and secret
   slot and composite values are dropped by `redact_for_persistence`.
   Nothing new persists.
3. **Reveal eye.** It works on a loaded value as on a typed one. A load
   clears this field's latch, so a value never appears revealed without a
   click after it arrives.
4. **Paste-warn.** Not raised: it is about the clipboard
   (`PASTE_WARN_THRESHOLD`, `secrets.rs:252`). The post-load note (§3.8)
   covers the file.
5. **Run-confirm.** No change: `should_confirm_run` (`secrets.rs:263`)
   triggers on any non-empty secret.
6. **Conditionals.** A load fills the field only. It never toggles a
   `-stdin` checkbox or a sibling file flag. The conditional then greys
   whatever conflicts, as for a typed value.
7. **Tab or subcommand switch, and exit.** A pending slot stays keyed by
   its `LoadKey`, and the Run block applies to that form only. An answer
   that arrives while the form is not drawn is applied, or dropped by §3.7,
   when it is drawn again. `on_exit` drains the registry (§3.1): each
   pending slot's buffer is zeroized and its `cancelled` flag is set (M3).
8. **Card intake.** A loaded intake row is an ordinary row, sorted by the
   same rules. A multi-card file is refused at load (`MultiLine`). Sort is
   disabled while a load is pending.
9. **macOS and Windows.** `private_channels_on` is `["linux"]`
   (`channel_policy.json:3`). Since codex-gui-child-argv-env (policy P1/P3,
   Brian Q1 2026-12-03) a secret never goes on argv, on any OS, so on macOS
   and Windows the secret field is disabled together with its "Load from
   file…" control (Decision B1 of `SPEC_gui_mr_mt_me_tabs.md`), and the
   control shows a VISIBLE inline line, not only a hover: "secret input over a
   private channel is Linux-only in this release; on this system, give the
   file in <flag> instead" on a `SIBLING_FILE_FLAGS` field, "…; on this
   system, use the CLI directly" on every other secret field. (This replaces
   the earlier line "On this system the value still goes on the command
   line.")

## 5. gui-render and faithfulness

The emit writes ` [load]` after ` [reveal]`, each from its own rule:
` [reveal]` on every value-bearing secret row, ` [load]` on every secret
`Text` flag (scalar or repeating) and every secret positional
(`flag_rows_have_load_control`, `positional_has_load_control`).
`gui_render_emit` checks both markers on every row of every form against
the schema. `project_form` reports the load control for scalar secret `Text`
flags and positionals, and `gui_render_faithfulness` checks those against
the real render in both directions. It does not cover repeating rows, slot
rows or composites: their control is per row or per chosen node, and the
kittest cells (test 18, `secret_file_widget`) cover them, including its
absence on public slot subkeys and composite nodes and on the §1.2 fields.

## 6. Risks

| # | risk | mitigation / residual |
|---|---|---|
| R1 | A FIFO, device or `/dev/stdin` hangs the GUI | `O_NONBLOCK` open, then a handle type check before any read; the read is off the UI thread (tests 7a, 7b). |
| R2 | A stalled mount blocks a reader | The UI never waits; Cancel; one parked reader per field while its row exists, and at most `PARKED_CAP` (3) per form (§3.2; tests 15b, `parked_readers_are_capped_per_form`). |
| R3 | A symlink or reparse point is swapped in | `O_NOFOLLOW` on Unix; `FILE_FLAG_OPEN_REPARSE_POINT` plus the attribute check on Windows. No residual beyond the user's own directory being writable by an attacker, which already lets them change the file. |
| R4 | The OS lists the file under recent files (GTK `recently-used.xbel` via the portal, the Windows dialog MRU and Quick Access; macOS unmeasured) | It discloses the path and name, not the contents. The post-load note says so (§3.8). FOLLOWUPS: ask rfd for a no-recent option, and as a bounded alternative on Windows, a direct `IFileOpenDialog` with `FOS_DONTADDTORECENT` (the GUI already links `windows-rs`). |
| R5 | The secret file stays on disk | The user's file; the post-load note says so. |
| R6 | Copies of the secret stay in memory | The reader uses one never-grown `Zeroizing` buffer. The field afterwards has the typed-value residue (§3.7). The composite writeback and the lookalike intermediates are fixed, for typed values too. |
| R7 | A stale answer lands in the wrong field or row | Fingerprint (§3.7) plus the locks (§3.2); tests 12a-12f. |
| R8 | The secret reaches the dialog through `start_dir`/`file_name` | Forbidden (§3.3); test 11. |
| R9 | The CLI file flags read files differently | Stated per flag (§2.1). Test 20 pins the differences as expected-difference rows. The GUI does not fill those flags (OQ-2). |
| R10 | An empty file creates the watch-only `""` | `Empty` is refused. |
| R11 | A loaded `@env:X` or `-` becomes a channel | `LooksLikeChannel` is refused. |
| R12 | A user thinks a loaded value is private on macOS or Windows | A visible inline line (§4.9). |
| R13 | Many snapshots change | 34 forms gain a button: their form PNGs, `.gui` transcripts and the tutorial shots of those forms are re-rendered on a wgpu runner. That is a merge blocker, as with `card-intake-form-snapshots-rerender`. The manual-gui companion is owed. |
| R14 | Run uses the old value while a load is pending | Run and Copy blocked (§3.6); test 23. |
| R15 | Dependencies log the chosen file's URI under `RUST_LOG` | Unverified; outside the GUI's claim (§3.8); a FOLLOWUP to measure it. |
| R16 | Cancel while the dialog is open still reads the file (atime, cloud hydration) | The `cancelled` flag is checked in the reply and in the reader (§3.3); test 15a. |

## 7. Tests (named; RED first)

**Reader, egui-free (`tests/secret_file_read.rs`)**, on files in a temp
dir. Each case targets the defence it names, so removing that defence fails
it.
1. `reads_one_trailing_newline_exactly`: no newline, one `\n` and one
   `\r\n` are each stripped once.
2. `refuses_left_over_line_ends`: `\n\n`, `\r\n\r\n`, a lone trailing `\r`
   and an inner `\n` give `EndsInNewline` or `MultiLine`.
3. `keeps_edge_spaces`: `" pw "` and `"pw\t"` load unchanged.
4. `refuses_empty_bom_nul_non_utf8`: `""`, `"\n"`, BOM + text, an inner NUL
   and a `0xff` byte.
5. `refuses_channel_lookalikes`: `-`, `-\n`, `@env:HOME`, and one case from
   the lookalike corpus.
6. `caps_file_and_value`, on `read_capped` with an in-memory reader:
   - 4096 raw bytes pass the read;
   - 4097 give `TooLarge`;
   - a 4094-byte value plus `\n` loads (`validate_loaded`);
   - a 4095-byte value with no newline gives `TooLarge` at the value cap.
7. `open_refuses_non_regular` (Unix), on `open_regular_nofollow` directly,
   which has no pre-lstat of its own (`read_secret_file`'s pre-refusal is
   tested by 7e):
   - **7a** a FIFO from `mkfifo` with no writer returns `NotRegular`, under
     a 5 s watchdog. Without `O_NONBLOCK` this test hangs and fails.
   - **7b** `/dev/zero`, `/dev/null` and a directory give `NotRegular`.
     Without the handle check, `/dev/zero` reads and the result differs.
   - **7c** a symlink to a good file gives `Symlink`. Without `O_NOFOLLOW`
     it loads.
   - **7d (Windows, `cfg(windows)`), MANUAL ONLY (N4):** no CI job runs
     tests on Windows (build.yml's windows row only builds). A symlink, or a
     junction if symlink creation is not allowed, gives `Symlink`;
     `\\.\NUL` gives `NotRegular`. FOLLOWUP
     `secret-file-windows-ci-test-step` adds a
     `cargo test --test secret_file_read` step to the windows row; until
     then this is not CI coverage.
   - **7e** `read_secret_file` refuses a FIFO and a symlink on
     `symlink_metadata`, before any open (a counting open hook stays at
     0).
8. `read_error_names_no_path`: a nonexistent path (works as root) gives
   `ReadFailed(NotFound)`. A reader that fails with `Other` gives
   `ReadFailed(Other)`. Neither message holds the path, the file name or any
   byte.
9. `buffer_never_reallocates`: on `read_capped`, the returned `Vec`'s
   pointer is the one allocated at entry (a test hook exposes it), and the
   capacity is `FILE_MAX + 1`.
22. `lookalike_normalization_is_zeroizing` and
    `composite_writeback_zeroizes_old_value`. The second is a unit test of
    the writeback helper: the replaced `NodeValueComposite` value's buffer
    is zeroed. It fails against the plain assignment at
    `widget.rs:225-228`.

**Widget (kittest)**, with a stub `PathPicker` and a ctx-installed fake
reader (synchronous unless stated).
10. `load_fills_every_site_kind`: scalar secret Text, a repeating row, a
    positional row, an intake row, a secret slot row and a secret composite
    each hold the text masked. Each `RunPlan` equals the plan for the same
    value typed (as card-intake M5 does).
11. `request_carries_no_secret`: the stub records the `PickRequest`;
    `start_dir` and `file_name` are `None` while the field holds a secret,
    and `purpose` is `SecretLoad`.
12. `stale_answer_is_dropped`, with a fake reader that waits on a channel.
    Each case below drops the answer and shows the note:
    - **12a** the field is edited;
    - **12b** the field becomes disabled;
    - **12c** a slot ✕ on an earlier row (the fingerprint catches it even
      when the lock is bypassed in the test);
    - **12d** `@N` is changed;
    - **12e** a secret→secret switch, phrase→ms1 on a slot and
      phrase→xprv on a composite;
    - **12f** an intake sort.
13. `load_clears_reveal_latch_and_undo_state`: with the latch on the field
    and an undo point planted, after the load there is no latch and no
    `TextEditState` for the field's Id.
14. `locks_while_pending`: every "+ add"/✕, slot ✕, "+ Add slot", `@N` and
    Sort is disabled while any row on the form waits.
15. Cancel:
    - **15a** `cancel_before_the_dialog_answers_never_reads`: the fake
      reader counts its calls and stays at 0.
    - **15b** `a_blocked_read_leaves_the_ui_live`: with a blocking fake,
      frames keep running and Cancel works; Load stays disabled with the
      "earlier read" hover until the fake is released; the late answer is
      dropped. After the Cancel, with the reader still blocked (parked),
      Run, Copy, "+ add" and ✕ are ENABLED (N1).
16. `no_paste_warn_on_load` and `run_confirm_still_fires`.
17. `nothing_persists`:
    - after a load into each site kind, the `redact_for_persistence` JSON
      holds neither the value, nor the path, nor the file name;
    - a source-grep test: no `insert_persisted` in `secret_file*.rs`;
    - a `Cargo.toml` assertion that eframe's features exclude
      `persistence`.
18. `no_load_button_off_scope`: none on a slot on `xpub`, a composite on
    `xpub`, any non-secret Text flag, or the §1.2 fields
    (`restore --from ms1=…`, an md positional holding an xprv, a tree key
    cell).
23. `run_and_copy_wait_for_a_pending_load`, on the app window: with a
    blocking fake, Run and both Copy buttons are disabled and the reason
    shows; after the answer is applied, they are enabled. An answer that
    has arrived but not been applied (the form was not drawn) still blocks
    Run (N1).
24. `exit_drains_pending_loads`: `on_exit` with a pending answer zeroizes it
    and sets `cancelled`.

**Real binary** (`MNEMONIC_BIN` and its siblings; CI sets them,
`schema-mirror.yml:192-199`; skip when unset).
19. `loaded_equals_typed_against_the_binary`: `ms decode` (positional),
    `ms encode --phrase`, `mnemonic convert --from phrase=` and
    `restore --passphrase`. Files with `\n`, with `\r\n` and with none give
    the same exit and stdout as the value typed, on the Linux plan. Public
    vectors only.
20. `sibling_file_flags_against_the_binary`, over `SIBLING_FILE_FLAGS`:
    - `nostr --secret`, `ms decode` and `electrum-decrypt
      --decrypt-password` (on a public test ciphertext) loaded, against the
      sibling flag on the same file;
    - one `\n` must be EQUAL;
    - `\r\n` on #3 is an EXPECTED-DIFFERENCE row: the test asserts they
      differ, so a CLI change shows up;
    - a trailing space on #1 is EQUAL (measured: the CLI trims `--secret` on
      every channel), and #2 is measured with `\n`, `\r\n` and a trailing
      space, all EQUAL.

**Render.**
21. `gui_render_emit` pins one secret row with ` [load]`.
    `gui_render_faithfulness` gains the `[load]` axis and a non-vacuity
    test.

## 8. Changes outside the new modules

- `Cargo.toml`: `[target.'cfg(unix)'.dependencies] libc = "0.2"`, which
  resolves to the locked 0.2.186. Windows needs no new crate (std
  `OpenOptionsExt` and `MetadataExt`).
- `src/form/widget.rs`: the zeroizing composite writeback (§3.7). The
  scalar, repeating and positional secret sites move to `show_with_id`.
- `src/form/channels/lookalike.rs`: `normalize_for_lookalike` returns
  `Zeroizing<String>`.
- `src/form/path_picker.rs`: `PickRequest.purpose` and the title.
- `src/app_window.rs`: the registry, the Run/Copy block, the positional
  sites, `on_exit`.
- `CHANGELOG.md`. FOLLOWUPS: the manual-gui companion (the control, the
  post-load note, the `.gui` and figure re-renders); the snapshot re-render
  merge blocker; rfd no-recent / `FOS_DONTADDTORECENT` (R4); measuring zbus
  logging (R15).

## 9. Open questions (defaults adopted; owner may override)

- **OQ-1.** The content-masked fields in §1.2 are out of v1. *Default.*
- **OQ-2.** No auto-fill of a sibling file flag. On macOS and Windows a
  visible inline line names the sibling, not just a hover. *Default.*
- **OQ-3.** Multi-line files are refused ("one card or share per row"). A
  later split must feed each line through §3.5 and, on the intake, through
  the sort. *Default.*
- **OQ-4.** The transient post-load note ("still on disk / recent files")
  is shown. *Default.*
- **OQ-5.** The raw file is capped at 4096 bytes and the value at 4094
  after the strip. *Default.*

## 10. Owed elsewhere

The manual-gui companion is owed (`docs/manual-gui` in mnemonic-toolkit;
not edited from here). So is the re-render of every form PNG, `.gui`
transcript and tutorial shot on the 34 forms.

## 11. R0 round 1 fold (`agent-reports/secret-from-file-spec-R0.md`)

| finding | fix |
|---|---|
| I1 edit generation misses non-TextEdit mutations; unstable key | Click-time fingerprint (key, `@N`, subkey/node, length, keyed hash; §3.7). Slot ✕/+Add/`@N` and Sort locked while pending (§3.2). `forget` on removal. Everything keyed by `LoadKey` (§3.1). Tests 12c-12f, 14. |
| I2 Run during a pending load uses the old value | Run and Copy blocked (§3.6); test 23. |
| I3 residue over-claims; composite writeback | Zeroizing writeback at `widget.rs:225-228`, which also fixes typed values. `normalize_for_lookalike` is zeroizing. §3.7 states the residue plainly. Safe `from_utf8` in `validate_loaded`, no `unsafe` (round 2 N2 superseded the round-1 `from_utf8_unchecked`). Test 22. |
| I4 tests that cannot fail; test 17 | `open_regular_nofollow` + `read_capped`, a ctx-injectable reader. Tests 6-9 rewritten, 7d added for Windows. Test 17 now a source grep + a Cargo.toml check. Test 8 works as root. 15a/15b added. |
| M1 path in the slot | The reply moves the path into the reader thread; the slot never holds it (§3.3). |
| M2 Cancel before the answer still reads | `cancelled` flag checked in the reply and the reader (§3.3); test 15a. |
| M3 exit sweep not implementable | `LoadRegistry` on the app, drained in `on_exit` (§3.1, §4.7); test 24. |
| M4 cap vs `pipe_payload_max` | Value cap 4095 after the strip (4094 since round 2, N3); groups may still refuse at Run (§3.5, OQ-5). |
| M5 "seven fields" | `SIBLING_FILE_FLAGS`, 13 fields, one table (§2.1). |
| M6 R9 wording | Per-flag strip rules in §2.1; expected-difference rows in test 20. |
| M7 Windows no-follow | `FILE_FLAG_OPEN_REPARSE_POINT` and the reparse attribute check; OneDrive message; test 7d. |
| M8 parked readers | One outstanding reader per field while its row exists, and at most `PARKED_CAP` per form across removed rows (§3.2, whole-diff review R2-m2); tests 15b and `parked_readers_are_capped_per_form`. |
| M9 `show()` sites | Moved to `show_with_id` with the `LoadKey` Id (§3.1). |
| M10 title / namespace | `PickRequest.purpose`; own `SecretLoad` type and `"secret_load"` namespace (§3.1, §3.3). |
| M11 out-of-scope list | §1.2 names every content-masked field; test 18. |
| M12 R4 not delivered at ship | The post-load note carries it (§3.8); `FOS_DONTADDTORECENT` FOLLOWUP (R4). |
| M13 log claim | Scoped to the GUI's own logging; R15 and a FOLLOWUP (§3.8). |

## 12. R0 round 2 fold (same report, "Round 2")

| finding | fix |
|---|---|
| N1 "pending" undefined | Defined once in §3.2 (not cancelled, and `Waiting` or `Read`-unapplied); "parked" disables only that field's Load. Tests 15b and 23 extended. |
| N2 `from_utf8_unchecked` on a swappable seam | The seam returns raw bytes; `validate_loaded` applies §3.5 after it and builds `ValidatedSecret` (private constructor) with safe `from_utf8`, zeroizing on `Err`. No `unsafe` (§3.3, §3.7). |
| N3 two-byte terminator | `VALUE_MAX = 4094`; test 6 boundary updated. |
| N4 7d has no CI | 7d is manual-only; FOLLOWUP `secret-file-windows-ci-test-step`. |
| N5 reparse check too wide | Only name-surrogate tags (symlink, junction) via std `is_symlink()` on the handle; OneDrive behaviour unmeasured (FOLLOWUP); failed handle metadata is `NotRegular`. |
| N6 opening device nodes | `read_secret_file` keeps a `symlink_metadata` pre-refusal; test 7e. |
| N7 writeback route | `mem::replace` + zeroize via `write_back`, which returns the zeroized old value for test 22; no `Drop` on `FlagValue`. |
| N8 growth bullet | Dropped. |

## 13. Whole-diff review fold (`agent-reports/secret-from-file-whole-diff-review.md`)

| finding | fix |
|---|---|
| I1 confirm runs a stale plan | The confirm is dropped when a load starts or applies on its form, a load is pending there, or its plan changed; its Run waits for a pending load, with "Cancel loading" (§3.6). Tests `confirm_is_dropped_when_a_load_starts_or_the_plan_changes`, `confirm_run_waits_for_a_load_pending_on_its_form`. |
| I2 lookalike regrow residue | Pre-sized `Zeroizing` buffers; a regrow moves into a bigger `Zeroizing` buffer, so the old one is scrubbed. `tests/lookalike_residue.rs` (counting allocator: no realloc, no freed block holding the value). |
| I3 no 7d, Windows imports | `windows_refuses_reparse_points_and_devices` (file symlink, junction, `\\.\NUL`); imports gated; cross-compiled and clippy-clean for `x86_64-pc-windows-gnu`, never run (FOLLOWUP `secret-file-windows-ci-test-step`). |
| M1 22b misses the call sites | `per_frame_writebacks_use_write_back` (source tripwire). |
| M2 hash untested | `stale_answer_is_dropped_on_a_same_length_edit`. |
| M3 reader-thread cancel untested | A test hook at the reader thread's start; `cancel_after_the_dialog_answers_never_reads`. |
| M4 assertions that cannot fail | Separate reveal and load rules in the emit, checked against the schema on every form (§5); refusal messages checked as ASCII without a path separator; 22a reworded. |
| M5 parked slot inherited | `forget` frees the key (§3.2); `removing_a_parked_row_frees_its_index`. |
| M6 no visible Cancel | "Cancel loading" beside the block (§3.6); `run_block_offers_cancel_loading`. |
| M7 spec drift | §2.1, §5, §7 test 20 and §11 corrected. |
| M8 stale message | Reworded. |
| M9 argv line unexercised | A test OS override for `note`; `off_linux_line_names_the_sibling_file_flag`. |
| M10 gate order | Status line above, and the R0 report's round 3. |
| R2-m1 (round 2) residue test blind to `char` buffers | The test also scans freed blocks for the value as 4-byte `char` units (`[char]` and `[(u8, char)]` layouts). The library's spilled NFKC buffer is admitted in §3.7, pinned as an expected-residue row. |
| R2-m2 (round 2) unbounded parked readers | `PARKED_CAP` per form (§3.2, R2, §11 M8); `parked_readers_are_capped_per_form`. |
| round 2 observations | A one-line note when a load closes the confirm (§3.6). The three test hooks (`hold_pending`, `install_reader_start_hook`, `install_os_override`) compile only under the `test-hooks` feature, which the integration tests enable through a self dev-dependency; shipped builds do not have them. |
