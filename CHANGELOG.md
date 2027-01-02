# Changelog

All notable changes to `mnemonic-gui` are recorded here. Follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) format.

## Unreleased

Upgrading the GUI alone is not enough: before every Run the GUI refuses a `mnemonic` older than 0.119.0, an `md` older than 0.30.0, an `ms` older than 0.29.0, an `mk` older than 0.27.0, an `mr` older than 0.1.0-alpha.11, an `mt` older than 0.7.0 or an `me` older than 0.20.0.

- Use `--passphrase-exact` to keep spaces at the ends of a passphrase during recovery. The box is available on `mnemonic restore`, `slip39 combine`, `verify-bundle`, `verify-nonce` and the four `xpub-search` forms that take a passphrase. On `mr verify`, `member`, `address` and `export` it applies to every passphrase file. Changing it clears any approval to proceed with mismatched or unconfirmed keys. The box starts unchecked and is never saved.
- Clear form asks first, removes entries and the result, and immediately updates the saved draft when saving is enabled.
- Name the md1 policy cards on the md address form.
- Expand Field help on the form to read the field descriptions offline.
- Warn when all --ms1 rows are blank and omitted from a wallet command.
- Check the ms1 prefix before using seed cards for wallet import, bundle verification or key searches.
- Explain how to remove a copied ms1 card from clipboard history in the RAM folder instructions.
- Allow validated extended public keys containing mt1 without weakening the other clipboard and draft checks.

## mnemonic-gui [0.78.0] — 2027-01-01

Upgrading the GUI alone is not enough: before every Run the GUI refuses a `mnemonic` older than 0.118.0, an `md` older than 0.29.0, an `ms` older than 0.28.0, an `mk` older than 0.26.0, an `mr` older than 0.1.0-alpha.9, an `mt` older than 0.7.0 or an `me` older than 0.19.0 (the floors of `mk`, `mt` and `me` move). Install all seven pinned CLI versions: they are listed in the README's "Install" section. `mr` has no release archive, so the constellation installer does not install it: use the `cargo install` line in that section.

### New and changed

- The form of `mk encode` has a new box, `--short-path`. It writes the path in its short form where it has one, so there are fewer characters to engrave. Read the card with each program you will use before you rely on it. The box is never saved.
- The form of `mt verify` asks a node about the signatures, and has the fields `--bitcoin-cli` and `--offline`. The window says that it is waiting while the node is asked.
- `mt encode` makes no strings when no node can check the signatures, unless `--offline` is ticked. Then nobody checks them. So in this form the `--offline` tick is never saved; in `mt verify`, `mt decode` and `mt inspect` it is saved as before. While the tick of `mt encode` is off, a line at the box says that Run gives the whole signed transaction to your Bitcoin node.
- The forms of `mt encode` and `me sysw-pack` have a new field, `--parent`: the file of a transaction that made a coin which the payment spends. It is needed for a payment that spends a pay-to-anchor output of a transaction that is not sent yet.
- The form of `me sysw-pack` no longer has the box `--allow-unsigned-inputs`.

## mnemonic-gui [0.77.0] — 2026-12-31

Upgrading the GUI alone is not enough: before every Run the GUI refuses a `mnemonic` older than 0.118.0, an `md` older than 0.29.0, an `ms` older than 0.28.0, an `mk` older than 0.25.0, an `mr` older than 0.1.0-alpha.9, an `mt` older than 0.6.0 or an `me` older than 0.18.0 (the floors of `mnemonic`, `md`, `mk` and `mr` move). Install all seven pinned CLI versions: they are listed in the README's "Install" section. `mr` has no release archive, so the constellation installer does not install it: use the `cargo install` line in that section.

### New and changed

- When Run uses a program newer than the one this window was made for, a line under the exit code says so. The forms leave out values that equal a default, and a newer program can have another one.
- Build descriptor's named schemes say how long a wait is, or which day or block it means, as the tree builder does. More than 65535 blocks, or an `--after` above 2147483647, gets a warning, because the program refuses it.
- When the window cannot hand everything over to a program, a line under the exit code says so. "Make the wallet" then stops.
- On Linux, when `mnemonic` needs more than one secret, one goes to its standard input, where the program allows it, and each other one to a descriptor of its own (`@fd:3`, `@fd:4` in the preview). They no longer go through its environment. This needs `mnemonic` 0.118.0. "Copy command" is unchanged.
- On Linux, a program gets a secret on its standard input through a socket and no longer through a pipe.
- A secret field refuses a value that starts with `@fd:`, as it does one that starts with `@env`.
- The `md1` card of a bundle can be a template with the master fingerprint of each key (`--md1-form`, `template-with-fingerprints`), for one wallet of two or more keys.
- `md1` cards with keys hold the parent fingerprint of each key. The programs that this window names do not read such cards made by earlier releases, and earlier releases do not read the new ones.
- The result of "Make the wallet" names the entry to take in Sparrow's Import Wallet list, "Sparrow", and its "Import File..." button.
- A press of "Make the wallet" that makes no cards, for example because the wallet files are there already, no longer takes the earlier result off the screen. The new error stands above it.
- The tab of `mr` needs the `mr` that this window pins. Its tick for cards of another wallet is now `--accept-tie-mismatch`.
- When `mr` or `mnemonic verify-bundle` warns that two xpub texts of one key state different parent fingerprints, the line stands above the output, and the exit line says that there is a warning on the key cards.
- The window reads key cards (`mk1`) whose path is in the short form. Earlier releases refuse such a card.
- Refused now: an `mk1` card with a path of the 14 standard ones written out, a number written in more bytes than it needs, a string without content, or a key that breaks a BIP 32 rule. `mk` and `mnemonic` never made one of version 1.

## mnemonic-gui [0.76.0] — 2026-12-31

**Check these if you used 0.75.0 or an earlier version:**

- **You exported a taproot multisig wallet (`tr-multi-a` or `tr-sortedmulti-a`) with a key in `--taproot-internal-key`.** With `@0`, `@1` and so on, the person who holds that key can spend everything alone, whatever the threshold. The form did not say so; it does now. Look at the descriptor: `tr(50929b74` at its start means that nobody can spend alone (unless the threshold is 1); with any other key there, one person can. A list of addresses does not show it: export the list again with `nums` and the other entries unchanged (if you left `--threshold` empty then, enter the number of all keys). If the addresses are the same, the wallet is one of `nums`. If they differ, treat it as one that one person can spend. If the group was meant to sign, make the wallet again with `nums`, the value that "Set" puts there, and move the coins. The formats `coldcard-edge`, `bip388` and `specter` cannot hold a wallet with `nums`; take another one.
- **You pressed "Edit as tree…" while a field for a public key held a private key.** For a moment that key stood on a command line, where other programs on the computer can read it, and some keep what they read. Run refused such a key, this button did not. If other people or programs that you do not trust use that computer, move the coins of that key to a new one.
- **You ran `ms decode` or `ms derive` on an `ms1` card made from words that are not English.** The form sent `--language english` although nobody had chosen it, and so the program did not say that the fingerprint and the keys depend on the word list. If the result is not the wallet that you know, choose the language of your words and run it again. The English words that `ms decode` showed are not a backup of your wallet then. A card that names its language itself was always read right. **A form that an earlier version saved still holds `english`: set `--language` to `(none)` once.**
- **You changed to another form while a question ("Run", "Replace it?") was open.** The question stayed, its button ran the command of the form that had asked, and the result stood under the other form. If you made cards just after such a change, check them with Verify bundle.
- **You started the program with `RUST_LOG` set to `trace` (for everything, or for `egui` or `egui_winit`), or with `WAYLAND_DEBUG` set.** Every letter that you typed went to the terminal, seed words too, and into a file if you kept the output. A program that was started from the desktop's menu often writes to the system's journal instead. Delete that record, and move the coins of a seed that you typed then if somebody else could read it. If you set neither of the two, you are not affected.

`mnemonic` 0.117.0, which this version needs, has a list of its own: [read its top](https://github.com/bg002h/mnemonic-toolkit/blob/mnemonic-toolkit-v0.117.0/CHANGELOG.md) if you exported or imported a wallet file, made cards from one, used Build descriptor or a descriptor of your own, or used an Electrum passphrase. It holds for what was made in this window too.

Upgrading the GUI alone is not enough: before every Run the GUI refuses a `mnemonic` older than 0.117.0, an `md` older than 0.28.0, an `ms` older than 0.28.0, an `mk` older than 0.24.0, an `mr` older than 0.1.0-alpha.7, an `mt` older than 0.6.0 or an `me` older than 0.18.0 (the floor of `mnemonic` moves). Install all seven pinned CLI versions: they are listed in the README's "Install" section. `mr` has no release archive, so the constellation installer does not install it: use the `cargo install` line in that section.

### New and changed

- **New on Linux: "Make the wallet" on the Bundle form.** One click reads a seed from /run/seed/seed.txt and makes a mainnet, native segwit, single-signature wallet (account 0, no passphrase): the three kinds of card strings, checked, and a wallet file each for Bitcoin Core and Sparrow. A button copies the command that gives the Core file to Bitcoin Core's console, and the window shows the line for a terminal. The ? button beside "Make the wallet" says how to keep the seed file in an encrypted folder in RAM, and what to clear before you close it.
- On Linux the program asks systemd to run it without swap, so that a seed in its memory does not reach the disk. It says so beside the button when that did not work.
- A question that is open in the window goes when you leave its form.
- "Edit as tree..." and Validate take only keys that are public in the fields for keys. They check the version of `mnemonic` as Run does, and use its answer only when it ended well. A verdict goes when the network or an allow box changes.
- The tree builder says what a wait number means (blocks, time or a date), and says when a key alone can spend.
- A new form sends no `--language` when you chose none. A form that an earlier version saved still holds `english`: set it to `(none)` once.
- The help texts of several fields now say what the programs do. `--dice-sides` is grey unless the application is dice.
- A typed account 0 is sent.
- Some number fields have the limits of the programs. A file name without a folder shows where the file goes. When "show stderr" is off, the window says that there are warnings or errors.
- In "Copy command (POSIX)" the note lines paste into a shell without errors.
- An exit code that the window does not know is shown in red.
- The window logs less.
- On Linux a program that is still running ends with the window.
- The macOS Gatekeeper walkthrough gives the steps for macOS 15.
- Export wallet has the box `--path-exact`: it takes a key path whose hardening marks are missing, which `mnemonic` now refuses there too. The box is not saved.
- `--range` of Export wallet has no fixed default any more. Left empty, a wallet that came from a Bitcoin Core file keeps its own range; a `0,999` that you typed, or that was saved with the form, is now sent.
- `--electrum-version` of Convert is grey unless an Electrum phrase is made. `--electrum-language` is grey where no conversion reads it.
- The `decaying-multisig` scheme says that its first quorum waits too. From `--after` on, the final key alone can spend at once.

## mnemonic-gui [0.75.0] — 2026-12-26

Upgrading the GUI alone is not enough: before every Run the GUI refuses a `mnemonic` older than 0.116.0, an `md` older than 0.28.0, an `ms` older than 0.28.0, an `mk` older than 0.24.0, an `mr` older than 0.1.0-alpha.7, an `mt` older than 0.6.0 or an `me` older than 0.18.0 (the floors of `mnemonic`, `md`, `mk` and `me` move). Install all seven pinned CLI versions: they are listed in the README's "Install" section. `mr` has no release archive, so the constellation installer does not install it: use the `cargo install` line in that section.

- **Key cards (`mk1`) made by earlier releases are not read any more.** Every key card now names the wallet that it belongs to, so a card of another wallet shows. Make your key cards again from the seeds or the public keys; keep the old cards and the old programs until the new ones are made and checked. The `mr` forms still take the old cards.
- `mk encode` asks which wallet the card names: `--tie` with the 8 characters that a program printed, or the policy card that holds every key in `--from-md1` or `--from-md1-set`. `--untied` makes a shorter card that names none. `--policy-id-stub` is gone, and an old draft's value of it is not sent. `mk verify` takes `--tie`, `--untied` and `--from-md1-set` too, and Bundle takes `--untied`.
- When no key card names the wallet that the keys make, Restore, `md address` and `md descriptor` refuse. `--accept-tie-mismatch` goes on with a warning. Compare the first two addresses with ones you know: two wallets of the same keys can share one. None of these boxes is saved.
- Boxes and fields by which you accept a risk or a refusal (`--accept-...`, `--allow-...`, `--experimental`, `--open-slot`, `--no-passphrase` and others) are no longer saved: after a restart you set them again.
- A run that ends with 0 but warns about a key card, or could not compare the wallet it names, no longer reads "done" alone. The line is amber, and what the program said stands under it, also with "show stdout" and "show stderr" off.
- A box by which you accept key cards of another wallet, or cards that name none, goes off when a card, key, seed, slot, network or file changes, and a line under it says so.

## mnemonic-gui [0.74.0] — 2026-12-25

What a form shows is now what its command says, and the program is made for the newest releases of the seven tools.

### Money: check these first

- Bundle with a plain descriptor sends the account the form shows. It used to send `--account 0` under any number, so the cards were those of account 0. Beside a descriptor with places for its keys (`@0`) `mnemonic` refuses another account and says why: write the account into the key's path. Beside a descriptor that holds its keys, or an import envelope, the form stops Run and says that the account, or a slot, is not used; with `--descriptor-file` the form cannot see this, so leave the account at 0. If you made a bundle that way with an account other than 0, compare its first address with your wallet.
- The slot editor and the archetype forms state the number of keys. Run stops if the command leaves one out. If you made a multisig with an earlier version, compare its number of keys with what you meant.
- A slot whose seed is not saved stays in the form after a restart, empty and marked `enter again`; it used to disappear, and the same form then made a wallet with one key fewer. A public repeating field comes back with as many rows as it had. The rows of a secret field, such as `--share` or `--ms1`, do not come back: the form says that they were not saved, so enter every one of them again. The same line stands at an empty passphrase. A draft of an earlier version has already lost its seed slots; the program says so when it reads one.
- An empty row no longer drops out of a command without a word: a slot, or a row of any repeating field, stops Run and Copy and is named, `Slot @2.phrase is empty: fill it in or remove it.` A 2-of-3 form with an empty third slot used to make a 2-of-2. The same holds for a `mr` seat row without its file or language, and for a file field that holds `-` where the tool takes no `-`.
- **Changed addresses: the `tiered-recovery` scheme of Build descriptor makes another wallet from the same keys.** `mnemonic` 0.115.0 keeps the primary keys in the order you enter them (`multi`); the earlier releases sorted them (`sortedmulti`). For a wallet made with an earlier release, keep its descriptor, its cards and every seed; do not make it again from its keys.

### New refusals, and what to type instead

Upgrading the GUI alone is not enough: before every Run the GUI refuses a `mnemonic` older than 0.115.0, an `md` older than 0.27.0, an `ms` older than 0.28.0, an `mk` older than 0.23.0, an `mr` older than 0.1.0-alpha.7, an `mt` older than 0.6.0 or an `me` older than 0.17.0 (all seven floors move). Install all seven pinned CLI versions: they are listed in the README's "Install" section. `mr` has no release archive, so the constellation installer does not install it: use the `cargo install` line in that section.

- The version check now runs before every Run, not only before one that carries a secret: an old `md`, `mk`, `mr` or `mnemonic` is refused on public runs too. Install the pinned releases.
- `mnemonic` refuses a passphrase with a space at either end, and a path in which a hardening mark looks forgotten. When you mean it, tick `--passphrase-exact` or `--path-exact`. The boxes are not saved: tick them again for the next session. A tab or a letter outside ASCII in a passphrase is refused by every command that makes something; restore and verify bundle still take it. So: type the passphrase without the space, and write a path with `h` as the hardening mark (`m/84h/1h/0h`), or tick the box. For a tab or a letter outside ASCII there is no box: a new wallet takes a passphrase of printable ASCII characters.
- A path of the other network's coin type is refused by `mnemonic`, `md`, `mk` and `me`. The GUI has no control for the override. Type the coin type of the chosen network (`0h` on mainnet, `1h` on a test network), or choose the network the path belongs to.
- `mk encode` stops Run until one of its three policy-binding fields is filled: fill in `--policy-id-stub`, `--from-md1` or `--from-md1-set`.

### Changed

- The tip of a greyed tab gives the whole install command, with the release this version is made for. For `me` it names the release archive.
- Convert offers the script type `p2pkh`.
- `ms hashlock` can make a new phrase with `--random-phrase`. It is shown once, masked until you press reveal, also with "show stderr" off. Neither it nor `--random` ever replaces a file.
- `mr member` takes `--next`, and Import wallet names the accounts of a Coldcard file (`bip44`, `bip49`, `bip84`, `bip86`) for `--select-descriptor`.
- The `mt` forms no longer hold fields that their command only refused.
- A revealed secret result can no longer be selected with the mouse. Ctrl+C on it asks the question the Copy button asks. The public mk1 and md1 lines of such a result can still be selected.
- A result goes away once the form changes or the next run is cancelled, and a line says so. The addresses of one passphrase used to stay on the screen after another was typed, with nothing to tell them apart. Write down what a result shows before you change the form.

### Fixed

- Verify bundle and Import wallet send an empty `--ms1` row that stands beside a filled one: it marks the key at that place as watch-only. It used to be left out, so Verify bundle called a correct multisig backup a mismatch when the first key had no seed card. The rows now name their key. In Verify bundle, seed cards sorted from "Cards (any kind)" go to the rows of the keys whose seed the form holds.
- Convert takes a `--path` for the targets `xpub` and `xprv`. It was greyed out, and a path that was already typed was left out of the command.
- The window that asks before a run with a secret scrolls its command, so Run and Cancel are always in reach. With the cards of a multisig they lay below the screen.
- "More signatures than keys" counts the keys, not the rows of the slots.
- The message of a stopped run goes away when you change the tab or the form.
- A `--xpub` field takes the `account_xpub:` line as `ms derive` prints it.
- "Edit as tree" and Validate in the descriptor builder pass the form's network to the toolkit, so they work on the test networks.

## mnemonic-gui [0.73.1] — 2026-12-24

Fixes from a second walk through the program as a new holder.

Upgrading the GUI alone is not enough: before a secret-bearing Run the GUI refuses a `mnemonic` older than 0.113.0, an `md` older than 0.25.0, an `ms` older than 0.26.0, an `mk` older than 0.21.0, an `mr` older than 0.1.0-alpha.4, an `mt` older than 0.5.0 or an `me` older than 0.16.0 (no floor moves in this release).

### Changed

- No form presets the network any more. On 22 forms of the `mnemonic`, `md`, `ms` and `mk` tabs the list starts at `(choose)`, Run is off with `Choose the network first.`, and the chosen network always stands in the command, `--network mainnet` included.
- Bundle and Verify bundle no longer preset a scheme. Without a descriptor, Run is off until you choose one. The other scheme lists and Restore's `--format` start empty.
- A settings file saved by an earlier version loses once the values that version preset: `mainnet`, `--scheme bip44` (and `bip84` on Bundle), Restore's and Import wallet's `--format bitcoin-core`, the path family `bip48`, the threshold 2, the address type `p2pkh` of `mk address`, the script type `p2wpkh` of `convert`, the origin path `bip44` of `ms derive`, `--as descriptor` of `sysw-pack`, and `tr` and `tap` on the `md` forms. If you had chosen one of these yourself, choose it once more. Other saved values stay.

### Fixed

- Verify bundle no longer reports a mismatch because the form preset the scheme `bip44` for a bundle that was made with another one.
- The exit line no longer says "every check passed". Exit 0 reads `exit: 0 — done`; when the output holds an `UNVERIFIED:` line it says so in amber and the error output is shown.
- In Build descriptor's tree mode the two command copies now wait for the network, as Run does. Copy spec JSON stays on.
- `mk address` no longer presets the address type `p2pkh`, which showed the wrong addresses for a card of another type. `convert` no longer presets the script type `p2wpkh` over a chosen scheme. `ms derive` no longer presets an origin path, `import-wallet` a format, or `sysw-pack` `--as`: the tool gets each only when chosen.
- Bundle with an import envelope no longer asks for a scheme, and sends none.
- Choosing a multisig scheme no longer fills in the path family `bip48` and the threshold 2. Verify bundle reported a mismatch for a correct `bip87` bundle. Bundle, Verify bundle and Export wallet wait for the path family; Bundle and Export wallet wait for the threshold.
- A threshold above the number of key rows stays as you entered it, and the form says so. It used to be lowered to the number of rows without a word, so a 3-of-3 wallet could become 1-of-3. If you made a wallet of several keys with an earlier version, check how many signatures it needs.
- Beside a threshold of 1 with more than one key, Bundle, Export wallet and Build descriptor now say `Any one of these keys alone can spend.`
- `md compose`, `md compile` and `md encode` from a policy no longer preset taproot. Run waits for the script wrapper or the script context.
- Bundle and Verify bundle no longer send the scheme beside a descriptor file. `mnemonic` refused the two together.
- With no preset, Restore without a `--format` gives the text form instead of the Bitcoin Core descriptors.

## mnemonic-gui [0.73.0] — 2026-12-23

Upgrading the GUI alone is not enough: before a secret-bearing Run the GUI refuses a `mnemonic` older than 0.113.0, an `md` older than 0.25.0, an `ms` older than 0.26.0, an `mk` older than 0.21.0, an `mr` older than 0.1.0-alpha.4, an `mt` older than 0.5.0 or an `me` older than 0.16.0 (all seven floors move). It checks a version only before a Run that carries a secret. The `md`, `mk` and `mr` forms never carry one, so they are never checked, and neither is a watch-only `mnemonic` run: an old `mnemonic`, `md` or `mr` still runs from this GUI and makes `md1` or `mr1` cards that the new releases do not read. Install all seven pinned CLI versions before you make any card: they are listed in the README's "Install" section. `mr` has no release archive, so the constellation installer does not install it: use the `cargo install` line in that section.

New releases of all seven tools, a set of fixes to what the program accepts and saves, and fixes from a walk through the program as a new holder.

### Breaking

- **Breaking: `md1` and `mr1` cards made by earlier releases are not read any more.** The new `mnemonic`, `md` and `me` refuse an old `md1` card with `md1 version N is not one this release reads (it reads 1)`, and the new `mr` refuses an old `mr1` card with `mr1 version 0 is not one this release reads (it reads 1)`. The number after "version" is not a release number. `mk1`, `ms1` and `mt1` strings are still read. A word card made from an `mk1` card is still read; a word card made from an old `md1` card is refused. There is no converter: keep the old card and the old program until the new card is made and checked. The steps are in the mnemonic-toolkit 0.113.0 changelog. Installing the new tools replaces the old programs, so copy your old `mnemonic`, `md` and `me` to another folder first.
- **Breaking: no released SeedHammer II firmware supports the new `md1` and `mr1` cards yet.** It cannot read the new `md1` cards, and it does not refuse the new `mr1` cards but counts each chunk of a split card as a separate card, so do not load new `mr1` cards on it.
- **Breaking: the output file field of Export wallet and Restore is now `--out`** (it was `--output`). A value saved under the old name moves to the new one. These two forms never replace a file.
- **Breaking: the `ms` forms no longer replace an output file unless you tick `--replace`.** Encode, Repair and Hashlock (from a phrase) used to replace it. A `--random` preimage is never written over a file, ticked or not. Without the tick, answering Replace to the "A file already exists" question passes `--replace` for that run. The tick is not kept between sessions.
- **"A file already exists at PATH. Replace it?" does what it says.** On an `ms` form, Replace passes `--replace` for that run; the command line shown and copied for it holds the flag, the box stays unticked, and with the box already ticked there is no question. A form whose command never replaces a file (Export wallet, Restore, the two split forms of `mnemonic`, `ms split`, `ms hashlock --random`) no longer asks: the run is stopped before it starts, with "A file already exists at PATH. This command never replaces a file. Choose another file name." The other forms ask as before.

### Changed results

- **Restore of a template card uses the path the card carries (funds).** `mnemonic` 0.59.0 through 0.112.0 ignored it and could show the wallet at account 0 instead, with no warning; multisig template cards were affected too, because your key was derived at the cosigners' path family, not at the path the card gives for it. If you restored from a template card with an earlier release, read the mnemonic-toolkit 0.113.0 changelog for how to check the address you were shown.

### Secrets

- A seed typed without `phrase=` into a "kind=value" field used to be shown in the preview, saved in the settings file and put on the command line. A field now takes as public only what has the form of its own values. Anything else is masked, not saved and not run, and the field asks what it is. A settings file that holds such a value is cleaned when it is loaded, and you are told.
- 12 to 24 seed words typed into a public text field are refused: they are not run, copied or saved. While you type a word card, 11 to 20 words are refused with a line that says to go on.
- Spellings of a public node label in capitals or with spaces no longer pass as public.
- A settings file that cannot be read is now left as it is and saving is turned off, with a line that names the file and says what to do. Versions before 0.68.0 saved some secret values in it.
- A result, its staged copy and "reveal" now go away together on a new run and on a change of form or tab. A refused run used to leave the old "Copy anyway" question, which still copied the old secret.

### Fixed

- Verify bundle works for wallets with one key. It always sent `--multisig-path-family`, and `mnemonic` refused (exit 64).
- The `mr` tab no longer assumes mainnet. You choose the network once, the choice is saved and always stands in the command. Until you choose, Run is off, except on `procedure` and `units`.
- A descriptor with a checksum no longer shows a false line about a default account path.
- A tool whose version is a prerelease below the pinned one is now refused on a Run that carries a secret.
- The `me` form says that generated passphrases have 2 to 24 words.

### Changed

- The window says first that the program is for experts, and names Refugium Wallet for making, using or restoring a wallet.
- Run, the Copy buttons and the preview stay in the window at every size. The result takes the height that is left and can be resized. Public results have a Copy button, and Copy leaves out the final line break.
- Several pasted card lines become several rows.
- Text boxes keep the keyboard. The `md` template and keys show an example. A greyed tab says why. The notice after a pasted secret is rewritten.
- The `ms` Decode and Combine forms have `--out`, to write the result to a new file.

### Pins

- mnemonic-toolkit v0.113.0 (was v0.111.0), md-cli v0.25.0 (was v0.24.0), ms-cli v0.26.0 (was v0.24.0), mk-cli v0.21.0 (was v0.20.0), mr-cli v0.1.0-alpha.4 (was alpha.3), mt-cli v0.5.0 (was v0.4.0), me v0.16.0 (was v0.15.0). What else each tool prints or refuses now is in its release notes.
- Secret channels measured again on the released binaries of the six tools that take a secret.

## mnemonic-gui [0.72.0] — 2026-12-14

Upgrading the GUI alone is not enough: before a secret-bearing Run the GUI refuses a `mnemonic` older than 0.111.0, an `md` older than 0.24.0, an `ms` older than 0.24.0, an `mk` older than 0.20.0, an `mr` older than 0.1.0-alpha.3, an `mt` older than 0.4.0 or an `me` older than 0.15.0 (the `md` floor moves from 0.23.0 to 0.24.0 and the `mk` floor from 0.19.0 to 0.20.0; the other five are unchanged from 0.71.0). Install the pinned CLI versions listed in the README's "Install" section. `mr` has no public install: mnemonic-refugium is a private repository with no release archive, so neither the constellation installer nor a public `cargo install` gets it, and the `mr` tab stays disabled until an `mr` that passes the identity probe is on `PATH`.

Pin move to md-cli v0.24.0 and mk-cli v0.20.0. Every other pin in `pinned-upstream.toml` is as in 0.71.0.

- **Pin md-cli v0.24.0 (was v0.23.0) and mk-cli v0.20.0 (was v0.19.0).** mnemonic-toolkit v0.111.0 and ms-cli v0.24.0 stay. `md gui-schema` is byte-identical to 0.23.0 (6739 bytes) and `mk gui-schema` to 0.19.0 (3357 bytes), so no form, flag or default changes. The GUI's `Pinned:` labels and its version gate for a secret-bearing Run now name `md 0.24.0` and `mk 0.20.0`. The help text of the four `--path` fields (`md encode`, `md verify`, `md descriptor`, `md address`) now says which coin type the named paths use: `0'` on mainnet and `1'` on testnet, signet and regtest.
- **What a holder sees with the new `md` and `mk`.** Outputs that change include these; the full list is in the md-cli v0.24.0 and mk-cli v0.20.0 release notes. A named `--path` (`bip44`, `bip48`, `bip49`, `bip84`, `bip86`) now records coin type `1'` on testnet, signet and regtest, and `0'` on mainnet; `md verify` of a card made with an older `md` for one of those networks ends its MISMATCH message with a note naming the coin-type-0 path to pass instead. `md encode` now also refuses `older(4194304)`, a relative lock that waits no time (exit 8); the other zero-wait spellings were already refused (exit 2). Replacing an existing `--out` file prints `md: replaced FILE` on stderr. `md descriptor` with `--emit md1`, `--out` and `--verify-against` writes nothing to the `--out` file when the verdict is NOT spend-equal (it says so, exit 1). Errors name a file by its flag (`the --in file`) and no longer print a rejected `--key` or `--fingerprint` value. `mk verify --from-md1 --json` gains a `membership` entry for each policy. `mk` no longer prints an unreadable `--xpub` or `--origin-path` value (`invalid xpub (not echoed)`), and names a missing `--keys` or `--in` file by its flag. Command-line-only changes (for example `-` as standard input) are in the md-cli v0.24.0 and mk-cli v0.20.0 release notes.
- **Secret channels re-measured** on the installer's binaries (mnemonic 0.111.0, md 0.24.0, ms 0.24.0, mk 0.20.0). The check (`regen_check.py --plans`) is GREEN: no cell moved and no secret reached a new channel.
- **CI.** `schema-mirror.yml` INSTALLER_SHA is now 2752a4e6, the toolkit branch `pins/install-md024-mk020`, whose installer ships md 0.24.0 and mk 0.20.0; every other CLI pin in that installer is unchanged.

## mnemonic-gui [0.71.0] — 2026-12-09

Upgrading the GUI alone is not enough: before a secret-bearing Run the GUI refuses a `mnemonic` older than 0.111.0, an `md` older than 0.23.0, an `ms` older than 0.24.0, an `mk` older than 0.19.0, an `mr` older than 0.1.0-alpha.3, an `mt` older than 0.4.0 or an `me` older than 0.15.0 (all seven floors are unchanged from 0.70.0). Install the pinned CLI versions listed in the README's "Install" section. `mr` has no public install: mnemonic-refugium is a private repository with no release archive, so neither the constellation installer nor a public `cargo install` gets it, and the `mr` tab stays disabled until an `mr` that passes the identity probe is on `PATH`.

No pin changes: every pin in `pinned-upstream.toml` is as in 0.70.0.

- **Typed seeds are shown** (Brian 2026-12-09: "A user must be able to see a seed they type anywhere and everywhere. Otherwise they will make a mistake."). Every field where you type or paste a seed shows what you type: BIP-39 words, an `ms1` card or share, entropy hex, a SeedQR digit string, the `ms hashlock` phrase or preimage, a WIF, a minikey, a BIP-38 string, the `--secret` field of `mnemonic nostr` and `silent-payment`, the `me` and `mt` stdin fields, and an xprv or WIF pasted into a public field or a tree key. Seed fields have no reveal button. Passphrase fields (`--passphrase`, `--bip38-passphrase`, `--decrypt-password`) stay masked with the hold-to-reveal eye. Nothing else changes: a seed is still never saved, never on the command line on Linux, never shown in the run-confirm modal, the `argv:` echo or a copied command, and is wiped on exit; a private key pasted into a public field still refuses Run.

## mnemonic-gui [0.70.0] — 2026-12-07

Upgrading the GUI alone is not enough: before a secret-bearing Run the GUI refuses a `mnemonic` older than 0.111.0, an `md` older than 0.23.0, an `ms` older than 0.24.0, an `mk` older than 0.19.0, an `mr` older than 0.1.0-alpha.3, an `mt` older than 0.4.0 or an `me` older than 0.15.0 (the `mnemonic` floor moves from 0.110.0 to 0.111.0; the other six are unchanged from 0.69.0). Install the pinned CLI versions listed in the README's "Install" section. `mr` has no public install: mnemonic-refugium is a private repository with no release archive, so neither the constellation installer nor a public `cargo install` gets it, and the `mr` tab stays disabled until an `mr` that passes the identity probe is on `PATH`.

Pin move to mnemonic-toolkit v0.111.0. Only the `mnemonic` pin changes; every other pin in `pinned-upstream.toml` is as in 0.69.0.

- **Pin mnemonic-toolkit v0.111.0 (was v0.110.0).** md-cli v0.23.0, ms-cli v0.24.0 and mk-cli v0.19.0 stay. `mnemonic gui-schema` is byte-identical to 0.110.0 (54638 bytes), so no form, flag or default changes. The GUI's `Pinned:` label and its version gate for a secret-bearing Run now name `mnemonic 0.111.0`.
- **What a holder sees with the new `mnemonic`.** The forms run as before except these outputs. A file the Run would overwrite is refused (exit 32): the `--output` field of the Restore and Export wallet forms and the `--json-out` field of the Seed XOR split and SLIP-39 split forms take a new file name only, and a new file is written owner-only. A wallet id that nothing can check is refused: `--expect-wallet-id` or `--search-address` on a restore without the matching keyless template `md1` fails at exit 64, as does `--expect-wallet-id` on a Verify bundle whose `md1` is not a keyless template. Restore's JSON gains `verification.checks`. The single-sig `restore with:` line of a template bundle now carries `--from phrase=-` and `--network`. Inspect's `--ms1` field now reads `@env:VAR` (0.110.0 refused it). The measured list is the toolkit GUI manual, section "When the installer is ahead of the GUI".
- **Share sampler.** The GUI source never calls the ms-shares share sampler. The toolkit library the GUI links now resolves `ms-codec` 0.10.3, and the `mnemonic` binary the installer pins is 0.111.0, which carries the fix: the ms-shares split form there draws every share symbol uniformly (the 0.110.0 shares leaked part of a bit of the secret).
- **Secret channels re-measured** on the installer's binaries (mnemonic 0.111.0, md 0.23.0, ms 0.24.0, mk 0.19.0). `mnemonic inspect --ms1` now takes `@env:VAR` (fails closed -> OK, rule None -> verbatim; one more EnvRef cell, 195 channel cells). `channels.json` also moves for `ms hashlock --hashlock-phrase -` (no -> OK), which the 0.23.0 and 0.24.0 re-pins had not regenerated.
- **CI.** `schema-mirror.yml` INSTALLER_SHA is now f34e2443, the toolkit merge commit (tk#300) whose installer ships mnemonic 0.111.0; every other installer pin is unchanged.

## mnemonic-gui [0.69.0] — 2026-12-07

Upgrading the GUI alone is not enough: before a secret-bearing Run the GUI refuses a `mnemonic` older than 0.110.0, an `md` older than 0.23.0, an `ms` older than 0.24.0, an `mk` older than 0.19.0, an `mr` older than 0.1.0-alpha.3, an `mt` older than 0.4.0 or an `me` older than 0.15.0 (the `ms` floor moves from 0.23.0 to 0.24.0; the other six are unchanged from 0.68.0). Install the pinned CLI versions listed in the README's "Install" section. `mr` has no public install: mnemonic-refugium is a private repository with no release archive, so neither the constellation installer nor a public `cargo install` gets it, and the `mr` tab stays disabled until an `mr` that passes the identity probe is on `PATH`.

Pin move to ms-cli v0.24.0, and a dependency security bump. Only the `ms` pin changes; every other pin in `pinned-upstream.toml` is as in 0.68.0.

- **Dependency advisory fix.** `serde_json` is now 1.0.157 (RUSTSEC-2026-0649 and RUSTSEC-2026-0650). Nothing else in the dependency lock moved.
- **Pin ms-cli v0.24.0 (was v0.23.0).** mnemonic-toolkit v0.110.0, md-cli v0.23.0 and mk-cli v0.19.0 stay. `ms gui-schema` is byte-identical to 0.23.0, so no form, flag or default changes. The schema's `pinned_version` floor moves with the tag: a secret-bearing Run now refuses an `ms` older than 0.24.0. The README install line and the secret-channel identity files (`measured_with.json` with the new sha256, `reinterpret.json`) move too. The one output change the GUI shows is the `ms hashlock` card, which now names ms-cli 0.24.0.
- **Secret channels re-measured** against ms 0.24.0 on the installer's binaries: no row, plan or Copy recipe changed, only the version strings and the identity file.
- **CI.** `schema-mirror.yml` INSTALLER_SHA is now da9863a5, the toolkit merge commit (tk#297) whose installer ships ms 0.24.0; every other installer pin is unchanged.

## mnemonic-gui [0.68.0] — 2026-12-03

Upgrading the GUI alone is not enough: before a secret-bearing Run the GUI refuses a `mnemonic` older than 0.110.0, an `md` older than 0.23.0, an `ms` older than 0.23.0, an `mk` older than 0.19.0, an `mr` older than 0.1.0-alpha.3, an `mt` older than 0.4.0 or an `me` older than 0.15.0 (all seven floors are unchanged from 0.67.0). Install the pinned CLI versions listed in the README's "Install" section. `mr` has no public install: mnemonic-refugium is a private repository with no release archive, so neither the constellation installer nor a public `cargo install` gets it, and the `mr` tab stays disabled until an `mr` that passes the identity probe is on `PATH`.

Security fixes from the Codex/Astra register (2026-12-03). No pin changes: every pin in `pinned-upstream.toml` is as in 0.67.0.

- **No secret on any child's command line, on any OS** (codex-gui-child-argv-env; Brian's rulings P1-P3 and Q1). The interim argv path and its `--allow-argv-secret` are gone. On Linux a secret goes by stdin, else a pipe fd, else a child-only environment entry (the fd is now tried before the environment); off Linux every secret field of every tab is disabled with its "Load from file…" (as the new tabs already were), and a run that still carries one is refused (`secret-field-linux-only`, `stdin-field-linux-only`). `md` fields that hold a private key now refuse like `mnemonic`'s (`private-key-in-public-field`). The Windows Copy keeps the environment-first command (cmd.exe has no pipe fd). Secret holders print no value in debug output; the version probe and the child drop inherited secrets.
- **A phrase typed under a public label never reaches `state.json`, argv or the Copy preview** (codex-gui-slot-persist, codex-gui-conv-persist). Slot rows and node composites keep a typed value only while their label is a secret one; the editor state of a removed slot row no longer shifts onto the next row, and the undo state is scrubbed.
- **Old-tab private output is masked and can be cleared** (codex-gui-output-private). `ms encode`/`decode`/`inspect`/`repair`/`split`/`combine` and the mnemonic verbs whose output the toolkit calls private (bundle, derive-child, electrum-decrypt, nostr, silent-payment, final-word, seed-xor, seedqr, slip39, ms-shares, convert to a secret node type, and the flag-conditional rows of inspect, repair, import-wallet, verify-nonce) show masked stdout until "reveal". A new "Clear result" button drops the captured streams at once; a clear, a new result and the exit of the window reset "reveal". The GUI also sets RLIMIT_CORE to 0 (and PR_SET_DUMPABLE to 0 on Linux, the WER no-heap flag on Windows) at start, so a crash leaves no heap dump; a failure only warns.
- **Review fold.** `md decompose` refuses a private key typed in its positional argument, as `mnemonic` does (`private-key-in-public-field`). The undo history of a masked secret field is scrubbed on every frame. `ms hashlock` masks both stdout and stderr until "reveal". A phrase typed after a public prefix (`xpub=`, `fingerprint=`, `path=`, `mk1=`, `address=`) in a `mnemonic --from` value is refused at plan (`invalid-public-input`) and is not saved to `state.json`; `@env:NAME` still passes.

## mnemonic-gui [0.67.0] — 2026-12-03

Upgrading the GUI alone is not enough: before a secret-bearing Run the GUI refuses a `mnemonic` older than 0.110.0, an `md` older than 0.23.0, an `ms` older than 0.23.0, an `mk` older than 0.19.0, an `mr` older than 0.1.0-alpha.3, an `mt` older than 0.4.0 or an `me` older than 0.15.0 (`mr`, `mt` and `me` are new floors; the first four are unchanged). Install the pinned CLI versions listed in the README's "Install" section. `mr` has no public install: mnemonic-refugium is a private repository with no release archive, so neither the constellation installer nor a public `cargo install` gets it, and the `mr` tab stays disabled until an `mr` that passes the identity probe is on `PATH`.

- **Three new tabs: `mr` (step 1), `mt` and `me`.** `mr` is mr-cli v0.1.0-alpha.3, step 1 only (the public verbs: decode, units, current, procedure, verify, member, address, export, lost-or-stolen, repair), with seat rows for `--passphrase-file`, `--seed-language` and `--accept-seed-language` and file rows for `--seeds-file`. `mt` is mt-cli v0.4.0 (encode, decode, verify, inspect); `me` is mnemonic-engrave v0.15.0 (ndef, seal, bundle, sysw pack/show/wipe, and the rest of its verbs); `me ndef --echo` is hidden in the form because it echoes the bearer mt1 input to stderr. README and the Cargo description list seven CLIs. `pinned-upstream.toml` gains `[mr]`, `[mt]`, `[me]`.
- **A secret input field for the `stdin_secret` verbs** (`mt` encode, decode, verify, inspect; `me` ndef, seal, sysw pack): one multi-line masked field, sent on the child's stdin, never persisted. One trailing line end is dropped, a second refuses. A filled field disables `--in`. Off Linux the field is disabled and says to give the file in `--in`. The secret-channel planner, `plan.py`, the measurement scripts and `channel_table.json` learn a `StdinDefault` channel (7 new rows; `mt` and `me` join `measured_clis`, `mr` is `unmeasured_clis` until it has a release archive).
- **Output pane masking.** The stdout of `mt encode` and `mt decode`, of `me ndef` with `--hex` or `--base64`, and of `me sysw show` is masked with a Reveal box; `me seal` and `me sysw pack` print their passphrase on stderr, which is shown (never hidden) with a write-it-down note; Copy asks first. Nothing in the pane is saved.
- **Identity probe at launch for all seven tabs:** a binary named `mt` that is not mnemonic-transaction's (for example the tape tool) disables the tab, and the tooltip names the path it found. Forms that wait on a node or on `me-preview` say "the window waits while this runs".
- **`mt --bitcoin-cli` is a named exception** (`BITCOIN_CLI_GUI_EMPTY_DEFAULT`): the mirror's default is empty and any text, even `bitcoin-cli`, is sent, because naming the flag makes the node required.
- **CI.** `schema-mirror.yml` also runs on pull requests and installs, smokes and mirrors `mt` and `me`. It does not install `mr` (mnemonic-refugium is private): the local gate runs the `mr` tests with `MR_BIN`, and CI prints a SKIP line.

## mnemonic-gui [0.66.0] — 2026-12-03

Upgrading the GUI alone is not enough: before a secret-bearing Run the GUI refuses a `mnemonic` older than 0.110.0, an `md` older than 0.23.0, an `ms` older than 0.23.0 or an `mk` older than 0.19.0 (`ms` moved from 0.22.0). Install the pinned CLI versions listed in the README's "Install" section.

- **Pin ms-cli v0.23.0 (was v0.22.0).** mnemonic-toolkit v0.110.0, md-cli v0.23.0 and mk-cli v0.19.0 stay. `ms gui-schema` is byte-identical to 0.22.0, so no form, flag or default changes; the schema's `pinned_version` floor, the README install line and the secret-channel identity file (`measured_with.json`, new sha256) move with the tag. The only `--help` change is `ms hashlock --hashlock-phrase`, whose upstream text now says `-` reads the phrase from stdin; the GUI's own help for that field is unchanged. The GUI now refuses an `ms` older than 0.23.0 before a run that carries a secret.
- **Secret channels re-measured** against ms 0.23.0: `ms hashlock --hashlock-phrase` now measures a `-` (stdin) cell, byte-exact with `\r\n` terminator, as `--hashlock-phrase-stdin` does; the planner's plans, the Copy recipes and every other row are unchanged, and the GUI still sends the phrase over `--hashlock-phrase-stdin`.
- **CI.** `schema-mirror.yml` INSTALLER_SHA is now 77ba678f, the toolkit merge commit whose installer ships mnemonic 0.110.0, md 0.23.0, ms 0.23.0, mk 0.19.0, mt 0.4.0 and me 0.15.0.
- **"Replace?" question at Run** (Brian 2026-11-23 Q4; tabs spec section 5 item 4a). On every tab, at Run, for each output-file row (a Save-dialog path row such as `--out`) whose path exists and is not a folder, in form order, the GUI asks `A file already exists at <path>. Replace it?` with **Replace** (go on to the next such row, then the secret-bearing confirm if one is due, then run) and **Go back** (does not run). It asks every Run, even if the native Save dialog already asked, because a typed path bypasses the dialog. A path that does not exist, or is a folder (the CLI handles it), or a stdout `-`, asks nothing; an Open or folder row never asks. The CLI still writes the file.
- **"Load from file…" beside every secret field** (SPEC `design/SPEC_gui_secret_from_file.md`). On 36 of the 66 forms: every secret text field, every row of a repeating secret flag and of a secret positional, each "Cards (any kind)" row, a slot row while its subkey is secret (phrase, seedqr, entropy, ms1, wif, xprv), and a composite value while a secret node is chosen. The GUI opens the file dialog, reads the chosen file on its own thread into one zeroizing buffer, and the text becomes the field's value; from there the mask, reveal eye, run-confirm, persistence redaction, exit sweep and private channel apply as to a typed value. The file must be a regular file (a symlink, FIFO, device or folder is refused before it is opened, and again on the open handle: `O_NOFOLLOW | O_NONBLOCK` on Unix, the reparse point itself on Windows), at most 4096 bytes, strict UTF-8 with no byte-order mark and no NUL. Exactly one trailing `\n` or `\r\n` is removed (the toolkit's own stdin rule); any other line break is refused ("one card or share per row"), and so are an empty value, more than 4094 bytes, and a value that reads as a channel (`-`, `@env:…`). Other whitespace is kept. A message never names the path or shows a byte. The answer applies only if the field is as it was at the click (a keyed fingerprint: no copy of the value) and still enabled and secret; otherwise it is dropped with a note. While a load is pending on a form, Run, both Copy buttons, every row "+ add"/✕, the slot editor's ✕/"+ Add slot"/`@N` and the intake's Sort are disabled; Cancel stops it (the file is never read if the dialog had not answered yet), and a "Cancel loading" button beside the "Run disabled" line cancels every load on the form. An open run-confirm closes when a load starts or applies on its form, or when the form's command changes under it (an edit typed while it is open), and its Run waits for a load pending there; a line on the form says when a load closed it. Once three cancelled reads on a form have not returned (a stalled mount), Load on that form waits until they do. After a load the field's undo history and reveal latch are cleared and a line says "Loaded. The file is still on disk, and your system may list it under recent files." until the field is edited or the form is left. The path is kept nowhere: not in the form state, `state.json`, egui memory or the logs. On macOS and Windows a visible line says the value still goes on the command line, and on the 13 fields with a CLI file flag it names that flag. `gui-render` marks those rows ` [load]` after ` [reveal]`, each from its own rule, and the faithfulness gate checks it in both directions on the scalar fields and positionals. Also, for typed values too: a composite or other flag value replaced each frame is now zeroized instead of freed as is (`widget::write_back`), and the channel-lookalike check's normalized copies are zeroizing, in buffers that never regrow unscrubbed (a counting-allocator test watches it). The form snapshots and tutorial shots that gain the button are re-rendered (lavapipe, as the `snapshots` and `tutorial-snapshots` jobs do). New direct dependency on Unix: `libc` 0.2 (already locked at 0.2.186).
- **A "Browse…" button beside every path field** (all 65 `FlagKind::Path` flags across `mnemonic`, `md`, `ms` and `mk`; FOLLOWUP `gui-path-flag-no-file-picker`). It opens the native dialog and writes the chosen path into the same field, which stays editable; it never opens or reads the file. Which dialog is declared per flag in the schema (`FlagKind::Path { dialog }`): a save dialog for the 18 output files the CLI writes (`--out`, `--output`, `--json-out`), a folder dialog for the six directories (`gen-man --out` on `mnemonic`, `md` and `mk`; `md vectors --out` and `mk vectors --out`; `convert --phrase-out-dir`), an open dialog for the 41 inputs. A test checks the folder/file split against the pinned binaries' own `--help`. The dialog runs on its own thread (`rfd` 0.17.2, the xdg-desktop portal on Linux, no GTK), so on Linux and Windows the window keeps repainting; on macOS the panel is app-modal. The button is disabled while its dialog is open, and so are a repeating flag's "+ add" and ✕, so no row moves under a pending answer. An answer is dropped if the field's text changed since the click, or the field is disabled. A path that is not valid UTF-8 is refused with a note (type it instead).
- **`mk vectors --out` help** now says it is an output directory (the pinned `mk` 0.19.0 wording; the old text said "PATH"). `rfd` is under the `gui` feature, so the headless `--no-default-features` build stays dialog-free.
- **"Cards (any kind)" on `inspect`, `repair` and `verify-bundle`** (SPEC `design/SPEC_gui_positional_intake.md`; FOLLOWUP `toolkit-secret-capable-positionals-unmirrored`). The toolkit takes these cards as positional arguments that find their own kind, but a positional has no private channel, so the GUI never emits one. Instead, paste cards into the masked rows (one card per row) and press "Sort into fields": each card goes to the END of its `--ms1`, `--mk1` or `--md1` field, after the cards already there, which is the toolkit's own order (on `verify-bundle` the order of the cards is the cosigner order). From there the field's own channel, mask and conditionals apply, so a sorted ms1 travels over a private channel as a typed one does. The sort is all or nothing, and a refusal names the row number, never the text. It refuses a row with a line break, more than one card or an unknown prefix; a second ms1 on `inspect`/`repair`, or an `--ms1` that already holds one; and any card while its field is disabled (on `verify-bundle`, while `--bundle-json` is set). A row with an mk1 or md1 is also refused if it is not plain ASCII, if a later group starts with `ms` (an ms1 whose `1` was misread as `l` or `I`), or if it is longer than any card of its kind (111 characters for mk1, 96 for md1). That stops a damaged ms1 riding along into the public field. A row with no `1` says so, and a whitespace-only row counts as blank. A refusal clears when the rows change. It keeps each card's case and trims only the edge whitespace. Run and Copy are disabled while rows are unsorted, and Preview notes how many there are. The rows are never saved, and the exit sweep zeroizes them; on Sort and on ✕ the rows' egui edit state (cursor and undo history) is dropped. `gui-render` shows one `[ card intake: N rows ]` line on those three forms, and the faithfulness gate checks it against the real render. The three form snapshots `mnemonic-inspect.png`, `mnemonic-repair.png` and `mnemonic-verify-bundle.png` gain the intake rows (re-rendered).
- **The xpub-search positional ms1 is not mirrored** (won't fix, owner's ruling 2026-11-29; FOLLOWUP `xpub-search-gui-positional-intake`): `--ms1`/`--ms1-stdin` is the same input over a private channel.
- **`gui-render`** depicts the button as ` [browse:open]`, ` [browse:save]` or ` [browse:dir]` on each scalar path row, and the faithfulness gate checks it against the real render (the button is there, and a click asks for exactly that dialog). The manual's `.gui` form renders change on every form with a path field.

## mnemonic-gui [0.65.0] — 2026-12-01

Internal cleanup removed unused code (#75) and revised documentation (#78).

Upgrading the GUI alone is not enough: before a secret-bearing Run the GUI refuses a `mnemonic` older than 0.110.0, an `md` older than 0.23.0 or an `mk` older than 0.19.0 (`ms` stays at 0.22.0). Install the pinned CLI versions listed in the README's "Install" section.

Pin mnemonic-toolkit v0.110.0 (was v0.109.0). md-cli v0.23.0, ms-cli v0.22.0 and mk-cli v0.19.0 stay.

- **`mnemonic export-wallet --language` removed from the form** (toolkit tk-6: the flag is hidden upstream, and `gui-schema` now omits hidden subcommand-local flags). It did nothing for a watch-only export. The form count stays 66.
- **CI.** `schema-mirror.yml` INSTALLER_SHA is now 6182e900, the toolkit installer commit on `release-pins-0.110.0` that ships mnemonic 0.110.0, md 0.23.0, ms 0.22.0 and mk 0.19.0.
- **Secret channels re-measured** against mnemonic 0.110.0: no row changed, only the identity file (`measured_with.json`) moved.
- **Snapshots.** `mnemonic-export-wallet.png` and the 18 tutorial PNGs of the nine export-wallet steps lose the `--language` row; the other 32 tutorial PNGs change only in the 26 x 19 pixel version label.

Pin md-cli v0.23.0 (was v0.22.1) and mk-cli v0.19.0 (was v0.18.0). mnemonic-toolkit v0.109.0 and ms-cli v0.22.0 stay.

- **`md repair` and `mk repair` forms removed.** Both CLIs hide the verb now (md#81, mk#47); the schema mirror and the gate follow the visible surface. 68 forms become 66 (md 14 to 13, mk 9 to 8), and the form-snapshot, render-faithfulness and sweep census counts say 66. `mnemonic repair` and `ms repair` are unchanged.
- **`md encode --force-long-code` removed** (md#91: hidden and refused). `md encode --force-chunked` stays. This closes the stale help text on that flag.
- **`mk encode --force-chunked` and `--force-long-code` removed** (mk#51: hidden and refused).
- **`md compose --path` is now `--spend-path`** (md-8). Same repeatable field, same label and help. An autosave written with `--path` is moved to `--spend-path` on load (`LEGACY_FLAG_RENAMES`), as the 2026-11-26 renames are.
- **Snapshots.** `md-repair.png` and `mk-repair.png` are deleted; `md-compose.png`, `md-encode.png` and `mk-encode.png` are regenerated. The tutorial PNGs are unchanged.
- **Secret channels re-measured** against md 0.23.0 and mk 0.19.0: no row changed, only the identity file (`measured_with.json`) moved. md and mk were measured on the GitHub release binaries when this pin landed (#79), because the installer then pinned in `schema-mirror.yml` still shipped md 0.22.1 and mk 0.18.0; the INSTALLER_SHA bullet under CI above moved it to an installer that ships md 0.23.0 and mk 0.19.0.

Pin mnemonic-toolkit v0.109.0 (was v0.108.0). md-cli v0.22.1, ms-cli v0.22.0 and mk-cli v0.18.0 stay.

- **`mnemonic repair` form.** Mirrors the seven flags 0.109.0 added: `--in`, `--out` (help warns it OVERWRITES an existing file), `--mt1`, `--elide-prefix`, `--group-size`, `--separator` and `--allow-world-readable`; the form name now lists mt1. The positional strings and the bare `--ms1` stay unmirrored (30 forms deliberately carry no positionals).
- **Secret channels re-measured.** `mnemonic repair --ms1` now takes `@env:` and `--in` (an inherited pipe, never a disk file) beside `-`; the planner uses the env channel on Linux. The CLI's `@env:` rule for it measures verbatim: `run_bytes.py` gained a second rule-search pass that forgives only an argv-fails/channel-ok ending, so argv leniency no longer reads as an unknown rule. The 0.109.0 argv secret warning replaces the refusal; the GUI never relied on the refusal. DESIGN tables, the section A2 table and the measurement caches are regenerated.
- **CI.** `schema-mirror.yml` INSTALLER_SHA is now 7b74b107 (the v0.109.0 tag commit).
- **`--accept-search-time` help** (`restore`, `verify-bundle`) now says the flag is deprecated and ignored since toolkit v0.99.0, as the toolkit's own `--help` does; it said it overrode a 1-hour search-time ceiling that no longer exists. The field stays, so the form still mirrors the CLI (dead-code sweep tk-3g).
- **The schema-mirror gate fails when `gui-schema` fails.** It no longer falls back to a regex over `--help`, which let a broken or incomplete `gui-schema` pass; the unused `gui-schema-capable` key is gone from `pinned-upstream.toml` (dead-code sweep G6).
- **Snapshots.** `mnemonic-repair.png` and the 50 tutorial PNGs are regenerated.

## mnemonic-gui [0.64.0] — 2026-12-01

Constellation exit codes (`SPEC_constellation_exit_codes.md` rev 5, in mnemonic-engrave's `design/`; R12 and §7j).

- **The exit badge decodes bits.** The CLIs move to one exit-code table: 0 done, 64 usage, 101 internal, 130 stopped, and otherwise a sum (1 to 63) of 1 NO, 2 INVALID, 4 UNVERIFIED, 8 REFUSED, 16 REPAIRED, 32 IO. For a CLI that speaks it, the output panel's badge names every bit set (`exit: 20 = 4 + 16 — verify the result before trusting it; a correction was applied: re-engrave the damaged plate`), keys on a whole number only for 0, 64, 101 and 130 (130 amber, "stopped by the operator"), shows any other status as "ended abnormally (a bug: please report)", and shows a child killed by a signal as "killed by signal N" (the runner now keeps the signal). Red for 1, 2, 8, 32, 64, 101 and abnormal ends; amber for 4 and for 16 alone (`a correction was applied — verified, or verifiable only once the whole set is read; re-engrave the damaged plate`: under decision 7 a lone corrected chunk of a set also exits 16). It does not depend on which command ran and never claims output exists (`src/exit_badge.rs`, `src/exit_code.rs`).
- **Which codes a CLI speaks is read from the CLI.** Every old code is a valid new sum with another meaning, and version numbers cannot tell the two apart (`mk 0.18.0-dev` is both). The GUI reads the CLI's root `--help` (spec R11), three-way: last paragraph exactly the exit-code legend → new codes; no `Exit status:` paragraph at all → old codes; an `Exit status:` paragraph that is not the exact legend at the end → not decoded. It asks each binary once, with a 5 s timeout, and caches the answer per path, modification time and size (`cli_version::scheme_from_help`, `exit_scheme_cached`, `runner::run_plan_decoded`). The binary is resolved once per Run, and the G1 `--version` probe, the `--help` probe and the run all use that file. A CLI with the old codes (every pinned release today) keeps the old per-command badge: `md descriptor --verify-against` 5 red NOT spend-equal, `mk`/`ms verify` 4 red MISMATCH, other 4 amber VERIFY-ME, 5 from a `repair` verb or the toolkit's auto-repair (`inspect`, `convert`, `verify-bundle`) green Repair Applied, any other 5 a plain number. A CLI that cannot be asked shows its number undecoded. The G1 `--version` probe is unchanged except that it now times out too.
- **The GUI's own exit status.** A bad command line exits 64 (was clap's 2); a window that cannot open exits 32 (was 1); `--help` or `--version` that cannot write stdout exits 32 (EPIPE keeps 0); `--help` lists the codes. The 130 after a signal whose clean shutdown times out is kept.
- **Tooltips** state both: `md descriptor --verify-against` NOT spend-equal (1; 5 before), `restore --cosigner` mismatch (1; 4 before), `export-wallet --bsms-token` MAC failure and `--bsms-verify-strict` (1; 2 before), `ms --out` existing file (8; 64 before).
- **Tests and measurement scripts** decide whether a run produced a result from its output, and whether a baseline succeeded from its output plus the absence of a failure bit (old 0/4, new codes without 1, 2, 8, 32), not from `0 | 4` (R12): `secret_channels_t2`, `secret_channels_t3prime`, and the secret-channels scripts (`channels.py` now records `base_has_output`).

Bug hunt 2026-11-25 fixes (G1–G5).

- **G1 — version gate before a secret-bearing Run.** The GUI spawns whatever `mnemonic`/`md`/`ms`/`mk` is first on `$PATH`, and sends a secret as `@env:MNEMONIC_GUI_S<i>`, `-`/`--X-stdin` or `/dev/fd/N`, a table measured against the pinned binaries. An older CLI could take `@env:MNEMONIC_GUI_S0` literally as the passphrase and exit 0 with a different wallet. Now every Run that carries a secret first asks the binary for `--version` and is refused, with a message, unless the binary names itself as the expected CLI at the schema's `pinned_version` or newer (`src/cli_version.rs`, called from `spawn_and_capture`). An admitted run is unchanged; a run with no secret is not probed. `pinned_version` is therefore functional now: bump it with the tag. **Upgrading the GUI alone is not enough:** secret-bearing Runs need the CLI versions pinned in `pinned-upstream.toml` (or newer) installed too (README, "Install"). The refusal names the channel the OS's Run really uses (private channels on Linux, argv with `--allow-argv-secret` elsewhere) and warns that the copied command is not safe with that binary either; a secret-bearing Copy now starts with a comment line saying it needs the pinned version or newer (review m5, F-M1, r2-m1).
- **G2 — Windows Copy and `cmd.exe`.** The Windows Copy quotes for `CommandLineToArgvW`, but it is pasted into `cmd.exe`, which does not know `\"` and expands `%NAME%` inside quotes. The Windows Copy button is now disabled (tooltip says why) for a value holding `"`, `%`, `!`, CR or LF; other shell metacharacters are inert inside cmd's quotes. The POSIX Copy and Run are unchanged.
- **G3 — `state.json` is owner-only (0600) on Unix.** It holds descriptors, xpubs, fingerprints and paths (secrets are stripped). The temp file is created 0600, so the rename also replaces an older 0644 file.
- **G4 — paste warning matches the OS's channel path.** On an OS in `private_channels_on` (Linux) the warning no longer says the pasted value goes on the command line.
- **G5 — pin comments.** `pinned-upstream.toml`'s header no longer describes a runtime soft-check or banner that did not exist; the `[md]`/`[mk]` comments describe the current pins. No pin moved (md-cli v0.21.1 waits for the toolkit installer; mk has no newer tag).

Flag renames (2026-11-26, `--scheme` / `--origin-path`). The GUI invokes and mirrors the new spellings of the sibling CLIs (toolkit, `md` and `ms` branches `claude/project-thread-0jg5n7`). Toolkit 0.108.0, `md` 0.22.1 and `ms` 0.22.0 are the first releases that carry the rename; the re-pin below moves the pins to them.

- **`mnemonic`:** `bundle`, `verify-bundle`, `convert`, `export-wallet` and `restore` emit `--scheme` (was `--template`); `build-descriptor` emits `--scheme` (was `--archetype`), including the tree-mode "load from scheme" run (`--scheme … --emit-spec`). Same values; help says "named wallet scheme". The build-descriptor mode selector reads "Scheme" (was "Archetype").
- **`md compose`:** `--scheme` (was `--preset`). `md`'s other `--template` flags are BIP 388 template text and are unchanged.
- **`ms derive`:** `--origin-path` (was `--template`); help calls its names derivation schemes.
- **Saved forms keep their choice.** `state.json` stores form values by flag name, so an autosave from an earlier GUI carries the old names. On load the old key is renamed to the new one for exactly those eight forms (`persistence::LEGACY_FLAG_RENAMES`); a value under the new name wins over one under the old. `md`'s `--template` is untouched. The migration is forward-only: once this GUI has saved, an older GUI no longer finds its old key and falls back to the dropdown's first option.
- **Template-aware seed scoped.** The hook that seeds `--threshold`/`--multisig-path-family` when a multisig scheme is picked now fires only on the five toolkit wallet-scheme forms. `build-descriptor --scheme` shares the flag name but not the value set, and seeding `--threshold 2` there would have changed its argv. (`ms derive` no longer triggers it either; there it only pushed values for flags the form does not have.)
- **Tests:** flag strings follow the rename; `design/measurements/secret-channels/shapes.py` (live input to the T1/T3'/T6–T8 tests) types `--scheme`. The older measurement scripts (`cases*.py`, `*.sh`) are left as recorded; they run through the hidden aliases.
- **`convert` gains `--phrase-out-dir DIR` (a directory picker) and `--name-with-passphrase-fp`** (toolkit PR 232, `SPEC_convert_phrase_out_dir`). The phrase is saved to a new owner-only file instead of printed. `--phrase-out-dir` is greyed out unless `--to` includes `phrase`; `--name-with-passphrase-fp` is greyed out until `--phrase-out-dir` is set. Toolkit 0.108.0 ships the flags.

### Linux packaging and startup

- **No more musl GUI archives.** The `*-linux-musl.tar.gz` assets shipped since 0.51.0 built and packaged, but could not open a window: a static-pie musl binary cannot `dlopen`, and winit loads Xlib, xkbcommon and Wayland that way (measured on the 0.63.1 x86_64 asset under Xvfb: `XNotSupported(LibraryOpenError(... "Dynamic loading not supported"))`). The two musl rows are dropped from `build.yml`, and the 0.51.0 entry's "fully-static, dependency-free Linux GUI" claim no longer holds. On a musl system (Alpine, Void musl), build the GUI from source; the toolkit installer already does this. The gnu archives are unchanged.
- **Start-up smoke test in CI.** `scripts/gui-start-smoke.sh` runs the x86_64 gnu release build under Xvfb and fails unless a window opens within 30 s, so an archive that cannot start fails the build instead of shipping. It passes on the 0.63.1 gnu asset and fails on the 0.63.1 musl asset.

### Tree fields and schema checks

- **Tree key fields: the persist allowlist and the xprv mask see past `]` (#47).** A tree `key`/`keys[i]` value is judged as a whole, not only after its last `]`: a private key anywhere in it (`tprv…]tpub…`, `tpub… tprv…`, `[origin]tprv…]tpub…`) is masked on screen, gets the amber hint and is no longer written to `state.json`. A key being typed (any prefix of an honest key, a half-typed origin) still persists.
- **Tree key fields: a persisted key must have the shape of a public key (#54).** Before it is saved, a `key`/`keys[i]` value must be one base58 run of at most 111 characters plus path characters (`0-9 / h H ' < > ; *`, digit runs of at most 10), and must hold no WIF and no 64-character hex run; otherwise the saved copy is blank. Leading and trailing whitespace is ignored for the judgement. The on-screen field is never changed. A line under each key field now says why: `⚠ not an extended public key: this value will not be saved`, `incomplete: …` (origin, fingerprint, `{n} of 111 key characters`) or `⚠ checksum fails: a character is wrong or swapped`.
- **The secret-drift gate fails instead of skipping (#49).** `tests/schema_mirror_secret_drift.rs` skips only when `MNEMONIC_BIN` is unset and no `mnemonic` is on `PATH`; a binary that cannot run or gives bad `gui-schema` output fails the gate. Test-only.

### Re-pin (prepared 2026-11-22)

**SemVer-MINOR — re-pin to the current CLIs: `mnemonic` 0.105.1 → 0.107.1, `md` 0.20.3 → 0.21.0, `ms` 0.20.1 → 0.21.0, `mk` 0.13.0 → 0.17.0.** The toolkit dependency tag moves the same way (`mnemonic-toolkit-v0.105.1 → v0.107.1`; 0.107.1 changes no `mnemonic` behaviour from 0.107.0), and CI installs the pinned release binaries with toolkit installer 5da5c780 (the commit of tag `mnemonic-toolkit-v0.107.1`).

- **Each md1, ms1 and mk1 string is printed once** (`md` 0.21.0, `ms` 0.21.0, `mk` 0.17.0). On the `md encode`, `md descriptor`, `ms encode` and `mk encode` forms, `--group-size` defaults to `0` (unbroken) and groups stdout when set, and the help says so; `--separator` is the separator for that grouping. `ms encode --no-engraving-card` drops only the word count, language and passphrase lines; `md encode --out` writes exactly what stdout would; `ms hashlock --emit-record` puts the record in the JSON object under `--json`. The `mk` `--in` help no longer mentions an engraving card.
- **New flags surfaced on `mk`** (all path pickers): `--in FILE` on `inspect`, `decode`, `verify`, `repair`, `address` and `derive` (read mk1 strings from a file, instead of or in addition to the positional arguments); on `encode`, `--in FILE` (key records, one `[fingerprint/path]xpub` per line), `--out FILE` (write the artifact, created 0600, overwriting) and repeatable `--from-md1-set FILE` (bind stubs from the md1 strings in a file). `encode --in` greys out `--xpub`, `--origin-path`, `--origin-fingerprint` and `--privacy-preserving` (and they grey it out), as `mk` refuses the combinations. `mk encode --keys` is not in `mk`'s `gui-schema`, so it is not surfaced.
- **`mk encode --separator` offers `space` only.** `mk` 0.16.0 refuses `hyphen` and `comma` ("display grouping is whitespace-only"), so the dropdown now has one value, like `mnemonic`, `md` and `ms`. The help text says so.
- **`ms split --out` help** now says it refuses an existing file (`ms` 0.20.4; it used to overwrite).
- **Secret channels re-measured** on the four new binaries (`measured_with.json` now names the new tags and sha256s). The channel table changes in one cell only: `ms hashlock --hashlock-phrase` given as `--flag=VALUE` is now byte-exact on ms 0.21.0 (`argv_eq_exact` true in `channel_table.json` and `bytes.json`); no source's channel changes. Differences: five argv-refusal rows now read "refused" (`verify-bundle --ms1`, `seed-xor combine --share phrase=`, `slip39 combine --share`, `ms-shares combine --share`, `import-wallet --ms1`), and one byte-fidelity cell (`mnemonic inspect --ms1`, suffix `\nX`) no longer differs between argv and channel. No secret reaches a channel it did not reach before.
- **Tutorial:** all 50 shots re-rendered for the `Pinned: mnemonic 0.107.1` label. 47 differ only in that label. Three run shots (`tut-j3-09-build-descriptor-refusal-run`, `tut-j3-12-engrave-run`, `tut-j4-16-engrave-run`) also show the toolkit's own changed output text, and nine run transcripts under `tests/snapshots/tutorial` changed with it. The seven `mk` form snapshots grew by the new `--in` row.
- **Docs:** Updated the DESIGN secret-channels generated blocks and stale pin text.

### Re-pin (prepared 2026-11-30)

**SemVer-MINOR — re-pin to the next CLIs: `mnemonic` 0.107.1 → 0.108.0, `md` 0.21.0 → 0.22.1, `ms` 0.21.0 → 0.22.0, `mk` 0.17.0 → 0.18.0.** The toolkit dependency tag moves the same way (`mnemonic-toolkit-v0.107.1 → v0.108.0`; `Cargo.lock` also takes md-codec 0.49.0, mnemonic-io-lib 0.1.3, zeroize 1.9.2 and zeroize_derive 1.5.0, all within the 1.88 MSRV), and CI installs the pinned release binaries with toolkit installer fff5d32a (the commit of tag `mnemonic-toolkit-v0.108.0`; it was 5da5c780).

- **Two new forms.** `mnemonic xpub-search address-of-seed` and `mnemonic verify-nonce` take the form count from 66 to 68 (`build.yml` step `census-68`; the unit-test census, the render-faithfulness check, the sweep and the secret-persistence counts follow). `verify-nonce --from` takes a test seed. It stays a secret source by content: a `phrase=`, `entropy=`, `seedqr=` or `ms1=` value is masked, never saved and sent over a private channel, like `--from` on `restore`.
- **`export-wallet` and `restore` `--format` offer `coldcard-edge`.** `--accept-coin-type-mismatch` on the toolkit forms that take it is managed by the GUI: it is never shown and never put on the command line.
- **`md address` and `md descriptor` gain `--allow-invalid-miniscript`** (`md` 0.22.1), a checkbox that renders a card whose policy is not valid miniscript (md refuses it otherwise; funds sent to such a wallet may be unspendable, or spendable without a signature). Ticking it opens a dialog, **Allow invalid miniscript?**, that says so; only its **Allow invalid miniscript** button ticks the box, and **Cancel**, Escape, Enter or a click outside leave it unticked (Cancel has focus). The tick is never saved or restored, clears when Run is clicked with it set, and a run that carries it shows md's stderr (its WARNING) even with **show stderr** off. Valid cards and `--template` are unaffected.
- **Secret channels re-measured** on the four new binaries (`measured_with.json` names the new tags and sha256s). New rows: `verify-nonce --from` `phrase=`, `entropy=`, `seedqr=`, `ms1=` and `--passphrase`, each over `-` and `@env:` (`--passphrase` also `--passphrase-stdin`); `--from` `xprv=`, `wif=`, `bip38=`, `electrum-phrase=` and `minikey=` are not seed sources for verify-nonce and the GUI refuses them before Run. Before this, `verify-nonce` with a secret `--from` had no table row, so the plan refused it ("input not measured") and the form could not run on Linux. `mnemonic convert --from minikey=` now also resolves `@env:` on the CLI side. The generated DESIGN blocks and the measurement fixtures (`fixtures/verify-nonce.psbt`, `verify-nonce-pw.psbt`) follow.
- **Snapshots:** two new form PNGs, and ten form PNGs re-rendered (the renames, `convert`'s new flags and the new `md` checkbox). All 50 tutorial shots are re-rendered for the `Pinned: mnemonic 0.108.0` label. Two run transcripts change with the toolkit's own text: `tut-j4-17-restore.stderr.txt` gains a note that cosigner @0 is the internal key and can spend alone by key path, and `tut-j4-19-bsms-unsupported.stderr.txt` now points to `--format descriptor` for a taproot watch-only setup.
- **Tests:** `xpub_search_schema_mirror` fails if a subcommand was not checked, instead of passing with none checked.
- **Docs:** README pins and the DESIGN secret-channels text follow the new pins.

## mnemonic-gui [0.63.1] — 2026-11-04

First signed release: its `SHA256SUMS` is signed with minisign key
EF2B8D34D8409754 (the signing workflow landed after v0.63.0). No functional
change since 0.63.0; the toolkit, `ms`, `md` and `mk` pins are unchanged.

## mnemonic-gui [0.63.0] — 2026-09-25

**SemVer-MINOR — every secret goes to the CLI privately on Linux, five new forms, and a re-pin to the CLIs that implement F-687: `mnemonic` 0.104.0 → 0.105.1 and `ms` 0.19.1 → 0.20.1** (`md` 0.20.3 and `mk` 0.13.0 unchanged). The toolkit dependency tag moves to `mnemonic-toolkit-v0.105.1`. Its `secret_taxonomy` API and the copied rust-miniscript `[patch]` rev are unchanged.

- **Secret channels (DESIGN `secret_channels_and_new_forms` Part A).** On Linux, no secret reaches the command line:
  - each secret source goes over the CLI's own `@env:` (a GUI-owned `MNEMONIC_GUI_S<i>` variable), stdin, or a pipe fd;
  - the channel for each source comes from **measured** data (`channel_table.json`), and CI re-derives that data against the pinned release binaries (sha256-checked);
  - macOS and Windows keep the interim argv path (`--allow-argv-secret`) until their CI job exists.
- **What you type, on every OS:**
  - Typed `@env:VAR` is read by the GUI itself.
  - Typed `-` is refused, because the GUI has no stdin of its own to forward.
  - A value that reads like a channel (`-` or `@env…` after Unicode normalization, whitespace strip and case-folding) is refused.
  - A value ending in CR or LF is refused.
- **What Preview and Copy show:** Preview lists each binding with its provenance. Copy never contains a secret. It prints a recipe instead: your own `@env:VAR`, a `printf … |` pipeline, or a `read -rs` line.
- **Five new forms (Part B):** `md compose`, `md shape-key`, `md descriptor`, `md decompose`, and `ms hashlock`. The hashlock phrase is byte-verbatim over `--hashlock-phrase-stdin`, and Run stays disabled until `--kind` is chosen.
- **`restore --from <secret-node>=…` is now treated as secret everywhere.** `restore --from` is a plain Text flag (`secret: false`; its secrecy depends on the node typed), so `--from ms1=<card>` (or `phrase=`, `wif=`, `xprv=`, any `SECRET_NODE_TYPES_ARGV` node) showed in cleartext in Preview and the field, skipped the run-confirm modal, and was written to `state.json`. One classifier, `secrets::text_value_is_secret_node_token`, now drives all four sites: the argv mask (Preview / confirm body), `should_confirm_run`, `redact_for_persistence`, and a `.password` mask with the reveal eye on the Text field. A public node (`xpub=…`) and a private-channel sentinel (`ms1=-`, `ms1=@env:VAR`) stay plain. Closes FOLLOWUP `restore-from-secret-node-unmasked-and-persisted`.
- **CHANGELOG:** 0.60.0 and 0.61.0 entries reconstructed (F-685).
- **Re-pin effects (F-687 in the CLIs, measured):**
  - `--passphrase -` and `--passphrase @env:VAR` now mean stdin and the environment on every password flag. All 17 cells the GUI previously measured as taking the spelling literally (a different wallet at exit 0 or 4) are now OK. The `--decrypt-password` `-`/`@env:` cells work too (they used to fail closed).
  - The CLI's own `@env:` strips exactly one trailing newline on the 13 `--passphrase` inputs, on `--bip38-passphrase` and on both `--decrypt-password`s. The GUI's per-input rule is re-derived to match.
  - As a result, some plans change. Where your passphrase comes from `$VAR`, Copy now spells the CLI's own `@env:VAR` instead of a `printf` pipe. A passphrase with edge whitespace now takes stdin rather than an environment variable. Preview shows the plan.
  - `ms derive --passphrase=VALUE` is now byte-exact on the interim path.
- **The CLIs' new interactive behaviour does not reach the GUI:** the terminal prompt, and draining leftover paste with a masked preview. The GUI never runs a CLI on a terminal: stdin is either piped or `/dev/null`. The GUI never sends an empty secret (an empty field is omitted, and an empty `@env:` target is refused `C1-env-empty`). If an empty value did arrive, the CLI's one-line `warning: … is empty; proceeding with the EMPTY passphrase` appears in the stderr pane as-is.
- **Schema mirror:** `ms` now reports `--separator` as a `["space"]` dropdown on `encode`, `split` and `hashlock`. The mirror already offered exactly that, and the choices drift gate now covers it.
- **Tutorial:** the 50 shots re-rendered for the `Pinned: mnemonic 0.105.1` label. That label is the only change, the same pixel box in every shot.

## mnemonic-gui [0.62.0] — 2026-09-24

**SemVer-MINOR — pinned to, and exercised against, today's CLIs (F-679): `mnemonic` 0.104.0, `md` 0.20.3, `ms` 0.19.1, `mk` 0.13.0.** Toolkit dependency tag `mnemonic-toolkit-v0.97.0 → v0.104.0` (the load-bearing pin; `Cargo.toml` now also carries the toolkit's `[patch.crates-io]` rust-miniscript rev, without which md-codec 0.47.0 does not compile); `pinned-upstream.toml` md `v0.11.0 → v0.20.3`, ms `v0.16.0 → v0.19.1`, mk and toolkit as above.

- **Secret material on argv — the Run path opts in, the Copy path does not.** `mnemonic` and `ms` now REFUSE a secret on the command line unless `--allow-argv-secret` is given, so every secret-bearing GUI run (a `--slot @0.phrase=`, a `--passphrase`, an ms1 positional, `restore --from ms1=`…) was refused. `--allow-argv-secret` is mirrored on all 32 `mnemonic` and 8 `ms` subcommands for schema parity but is **GUI-managed**: no widget, never emitted from form state. `Run` inserts it right after the subcommand when the argv carries secret material (the confirm modal shows it); `Copy command` never does, so a pasted command still meets the CLI's refusal in a shell whose history would keep the secret. See FOLLOWUPS `argv-secret-via-private-channels` for the stdin/`--in` end state.
- **New flags surfaced:** `export-wallet --allow` (repeatable; only `sigless-branch` is enforced there) and `--count` (default 20) with `--format bitcoin-core-addresses`; `restore --recalibrate-threads`; `md` `--in` on inspect/encode/decode/verify/bytecode/repair, `encode --out`, `--experimental` on encode/verify/address, `--path` on verify/address, `address --from-mk1 / --from-mk1-file / --seat`; `ms` `--in` on all 8 material verbs and `--out` on encode/repair/split; `ms derive --template` gains `bip48-p2tr`, `bg002h-tr`, `bg002h-wsh`. Conditionals: `ms encode --in` joins the phrase/hex one-of; `md encode --in` counts as the template input; `md address --from-mk1` and `--template` exclude each other.
- **Defaults and values that moved:** `--group-size` defaults to `0` (unbroken) on `bundle` / `convert` / `ms-shares split|combine`; `--separator` offers `space` only on `mnemonic`, `md` and `ms` (hyphen/comma are refused there now; `mk` 0.13.0 still takes all three). `ms repair --ms1` and the md1-string positionals are no longer marked required (`--in` is the alternative).
- **`--` before positionals, always.** Every command the GUI builds (Run, Copy, Preview, confirm modal — one argv) now ends its options with `--` when it carries positionals. Without it `md address --from-mk1 <mk1>… <md1>` let the multi-value `--from-mk1` swallow the policy card (md exit 1). Every mirrored subcommand that takes positionals was measured to accept `--` with identical output.
- **ms input-source exclusivity:** `inspect`/`decode`/`verify`/`derive`/`repair`/`combine` get conditionals so `--in` cannot be sent alongside the positional (or `--ms1`, `--phrase`, `--hex`) that clap refuses it with; the first filled source wins and later flag sources grey out. `md address` marks the policy-card positional Required when only `--from-mk1` is given.
- **ms 0.19.1, not 0.19.0:** 0.19.0 took an `--allow-argv-secret`-admitted value for a stdin read, so the GUI's `ms verify` with an ms1 card and `--phrase` failed with "cannot read both ms1 and --phrase from stdin". 0.19.1 fixes it (verify, derive, combine); its `gui-schema` is byte-identical to 0.19.0, so no mirror change. A real-binary test pins it.
- **Deliberately NOT surfaced yet:** md `compose`, `shape-key`, `descriptor`, `decompose`; ms `hashlock` (FOLLOWUPS `md-ms-new-subcommands-unsurfaced`).
- **Tutorial:** J4 step 14 no longer refuses — toolkit v0.104.0 exports a depth-2 taptree — so the step becomes `tut-j4-14-depth2-export` (renamed so the GUI manual's include of the old refusal fails loudly). Transcripts re-captured for the new card grouping (unbroken) and the restore descriptors' corrected xpub headers (toolkit v0.102.0; addresses unchanged).
- **Snapshots:** 17 form PNGs re-pinned — exactly the forms whose flag rows changed.
- **Release build:** the x86_64-linux-gnu asset is now built with `cross` (old-glibc image) instead of natively on ubuntu-latest, whose glibc 2.39 made v0.59.0–v0.61.0 refuse to start on Debian 12, Ubuntu 22.04 and RHEL 9.

## mnemonic-gui [0.61.0] — 2026-08-09

*Entry reconstructed 2026-09-25 (F-685) from the `mnemonic-gui-v0.61.0` tag message and `git log mnemonic-gui-v0.60.0..mnemonic-gui-v0.61.0` (one commit, `82fc3f8`, PR #38); the release shipped without one.*

**Currency re-pin: `mnemonic-toolkit` v0.91.0 → v0.97.0, plus a tutorial-corpus refresh.** No GUI behavior change; everything between the two toolkit tags is test/docs/hygiene (the BIP-322 security fix landed in 0.60.0).

- **Toolkit deltas picked up:** v0.92.0 P2WSH binding oracle; v0.93.0/v0.94.0 secret hygiene (ms1 payload husks moved, not copied); v0.95.0 md1-card refusal on `verify-bundle`/`compare-cost`; v0.96.0 parity 5-shape coverage; v0.97.0 `verify-bundle` descriptor INPUT errors exit 2 (was 4).
- **All four pin sites bumped:** `Cargo.toml`, `pinned-upstream.toml`, README, and `schema/mnemonic.rs`'s `pinned_version`. Only the first two are gated (`pin_coherence`).
- **Tutorial corpus:** the 50 shots re-rendered on CI's lavapipe recipe, because the window's `Pinned:` label shows `pinned_version`. The diff was uniform across all 50 shots; the 33 run transcripts were unchanged.

## mnemonic-gui [0.60.0] — 2026-08-02

*Entry reconstructed 2026-09-25 (F-685) from the `mnemonic-gui-v0.60.0` tag message and `git log mnemonic-gui-v0.59.0..mnemonic-gui-v0.60.0` (`939d170`, PR #37, and `2b0e54e`); the release shipped without one.*

**SECURITY — re-pin `mnemonic-toolkit` v0.75.0 → v0.91.0.** The GUI embeds the toolkit and was exposed transitively to its BIP-322 key-binding forgery: `verify-message` reported VALID (exit 0) for a signature made by a key that does not control the challenged address, for every P2WPKH and every P2SH address under the default `--format auto` (P2TR was never affected). Drops the vulnerable `bip322` 0.0.10 (yanked upstream) for 0.0.11. The same tag also brings md-codec 0.40.0 → 0.42.0 and wc-codec 0.1.0 → 0.1.1.

- **Pin sites:** `Cargo.toml`, `pinned-upstream.toml`, README (whose prose had claimed v0.89.0 while the real pin was v0.75.0), and `schema/mnemonic.rs`'s `pinned_version` — the fourth site, found when the tutorial gate failed on the PR.
- **`canonicity_drift` fixtures:** the BIP-388 `@N/**` shorthand now parses upstream, so `pkh(@0/**)`, `wpkh(@0/**)` and `tr([deadbeef/86'/0'/0']@0/**)` are Canonical rather than ParseFails; re-captured against the v0.91.0 binary. The GUI's regex already classed them canonical, so GUI and toolkit now agree.
- **Tutorial corpus:** the 50 shots re-rendered for the new `Pinned:` label (uniform diff, transcripts unchanged; the J1 bundle transcript was reproduced by hand against v0.91.0).
- **Docs:** README Status section rewritten from v0.3.0 to the then-current v0.59.0 state (`2b0e54e`).

## mnemonic-gui [0.59.0] — 2026-07-12

**SemVer-MINOR — a distinct amber VERIFY-ME badge for the toolkit's exit-4 class (the pathless/dead-card partial-decode verdict + every other exit-4), plus test-hardening. Pin-NEUTRAL for the sibling CLIs (no clap-surface change; `schema_mirror` flag-names unchanged); no toolkit-pin bump.**

- **Distinct exit-4 "VERIFY-ME" badge (#35).** `render_exit_badge()` (`src/app_window.rs`) gains a `Some(4)` arm rendering an amber `exit: 4 — VERIFY-ME (confirm the result out-of-band before trusting)` badge — matching the toolkit's project-wide exit-4 class (SPEC §4: a bundle/seed mismatch, a bounded-distance BCH repair candidate, or — new in `mnemonic-toolkit` v0.88.0 — a pathless/dead-card PARTIAL decode whose origin is unspecified). Amber (220,165,0) distinguishes it from success (default label) and exit-5 Repair-Applied (green); the specific `result: partial`/`mismatch` verdict + note still render verbatim in the stdout/stderr panes below (no fragile `--json` wire-shape parsing). The GUI already surfaced exit 4 safely (non-zero exits are `Ok(RunResult)` rendered verbatim — never a false "verified OK"); this adds the distinct visual state. Closes the paired FOLLOWUP `verify-bundle-json-partial-result`.
- **Test-hardening — h-notation canonicity + bundle→restore oracle (#33, constellation-eval §2 #14/#15)** and **the md/ms/mk `gui-schema` choices-drift gate + suffix-origin h-fixture (#34).** Test-only; no runtime behavior change.
- **FOLLOWUP docs:** companion entry for `canonical-origin-sh-wpkh-toolkit-mirror-divergence` (mirrors the toolkit v0.87.0 sh(wpkh) canonical flip).

No clap flag/schema change → `schema_mirror` (flag-NAME parity) unaffected. `cargo test` green (default + `--no-default-features`); clippy `-D warnings` clean.

## mnemonic-gui [0.58.0] — 2026-07-10

**SemVer-MINOR — funds-safety fixes for the recovery-form run surface (constellation-eval F5 + F6). Pin-NEUTRAL for the sibling CLIs (no clap-surface change; `schema_mirror` unchanged); no toolkit-pin bump.**

- **F5 — nested recovery subcommands are now runnable/copyable.** The GUI pushed the flattened `SubcommandSchema.name` (e.g. `seed-xor-combine`) as one argv token, but the toolkit CLI is nested — so all 12 nested-mode recovery forms (`seed-xor`/`slip39`/`ms-shares` split+combine, `seedqr` encode/decode, all 4 `xpub-search` modes) emitted a command clap rejects (`exit 64`), breaking both **Run** and **Copy command**. The assembler now splits the name into its nested tokens via the closed 5-parent-prefix set (`seed-xor, seedqr, slip39, ms-shares, xpub-search`) — flat subcommands (`import-wallet`, `export-wallet`, …) pass through unchanged (no flat name begins with a nested-parent prefix).
- **F6 — `xpub-search address-of-xpub` no longer emits a false-negative ownership verdict.** A virgin form materialized `--address-type p2pkh --network mainnet` (the first option of two `default_value:None` dropdowns), overriding the toolkit's SLIP-0132/version-byte inference → an exit-0 `p2wpkh` MATCH became exit-4 "no match" (a user could read "not my key" and discard the correct backup). The two dropdowns now prepend a `(none)` inference sentinel at `opts[0]`, so a virgin form emits neither flag and the toolkit infers. **A load-time migration** also resets already-persisted `p2pkh`/`mainnet` values on that form (from any prior ≤ v0.57.0 session) to inference, so upgraded users are protected too (a deliberately-chosen non-default is preserved).
- **schema defaults/choices drift gate** (eval §2 #13): a new `schema_mirror_defaults_drift` test asserts the hand-mirror's per-flag `default_value`/`choices` match the pinned toolkit's `gui-schema` JSON — closing the drift class that made F6's silent flag materialization possible (the existing `schema_mirror` gates flag NAMES only).

Full R0 pipeline GREEN (recon + Fable SPEC ×2, plan ×2, post-impl whole-diff — the split rule proven collision-free across all 4 tab schemas, the migration proven to fully close the false-negative for already-affected users, the drift gate mutation-proven). `cargo test` 684/0; clippy `-D warnings` clean (default + `--no-default-features`). Follow-up: `gui-dropdown-none-opts0-materialization-audit` (the broader `Dropdown+None` class; top target `verify-bundle --template`).

## mnemonic-gui [0.57.0] — 2026-07-05

**SemVer-MINOR — two tutorial-surfaced fixes + the combined tutorial re-drive (Leg 1 of the batched `tutorial_surfaced_fixes_batch` cycle).** Driving the `gui_example.pdf` tutorial as a usability-testing instrument surfaced two real defects; both are fixed here and the tutorial is re-driven to demonstrate the *fixed* flows (replacing the workarounds). **Pin-NEUTRAL** for the sibling CLIs (no `--help`/flag-name/enum change; `schema_mirror` + `gui_schema_conditional_drift` unchanged).

- **Secret-field reveal (👁) toggle** — secret fields were hardcoded `.password(true)` with no way to see what you typed (a seed you can't verify is a footgun; and the tutorial couldn't show the reader what to enter). A reveal affordance is added beside every on-load-masked secret field (sites #1 `secret_widget.rs`, #2 `slot_editor.rs` secret arm, #3 `widget.rs` composite; build-descriptor tree-key sites #4/#5 deferred). **Hygiene model (load-bearing):** hold-to-reveal (pointer) primary + a bounded latch (keyboard/AccessKit/capture) fallback, both feeding one per-frame `.password(!reveal)`; a single Context-transient revealed-field `Id` (never a `FormState` field → the never-persist net is structurally unaffected); auto-hide on Run / field-blur / window-focus-loss / tab-or-subcommand switch; no timeout in v1; a pointer tap does **not** latch. **Display-ONLY:** the run-confirm modal, argv echo / copy-command, paste-warn, persistence, and exit-sweep all stay masked/redacted **unconditionally**, regardless of reveal state. +12 hygiene TDD cells; the faithfulness gate models the 👁 `Role::Button` non-vacuously.
- **restore `--template` `(none)` unset** — the restore form materialized a single-sig `--template=bip44` default that the `mnemonic` CLI **rejects in multisig `--md1` mode** (exit 2), with no escape. A `(none)` sentinel is now APPENDED (new `RESTORE_TEMPLATES` const; `opts[0]` stays `bip44`, `default_value` stays `None`; the shared `TEMPLATES` and its bundle/verify-bundle/convert consumers untouched) so the user can clear the template and complete the md1 restore. Render-scoped (F1 mirror); the md1-mode mutex projection is deferred as a paired cross-repo follow-up.
- **Combined tutorial re-drive** — the 50-shot corpus is regenerated once: the 6 md1-restore steps now drive the clean `(none)` path (dropping the multisig-template workaround); the 4 rule-derived secret steps (`Drive::secret_value().is_some()`: j1-01, j2-02, j2-03, j2-07) **reveal their public demo phrase** so the reader sees exactly what to type; every other secret shot gains the 👁 chrome but stays masked. The `assert_no_plaintext` filled-form checkpoint is allowlist-bounded (only the 3 public demo phrases, revealed); the confirm-modal and populated-pane checkpoints stay unconditionally strict. Transcripts byte-identical; corpus byte-deterministic (27.1 MiB ≤ 32).
- **Gallery:** the 61-form structural corpus gains the 👁 on 32 secret-bearing figures (28 `.gui`-emit forms — the eye is emitted as an ASCII ` [reveal]` marker — ∪ 4 composite-default-secret forms, visual only). New FOLLOWUP `tutorial-assert-no-plaintext-value-equality-skip` filed (a latent, inert test-oracle hardening).
- **Gates:** full suite green; clippy both configs; I3 never-persist / `schema_mirror` / `conditional_drift` all unchanged.

## mnemonic-gui [0.56.0] — 2026-07-05

**SemVer-MINOR — the `gui_example.pdf` tutorial capture harness + a 50-shot whole-window corpus (Leg 1 of the GUI-tutorial cycle).** Adds a headless capture harness (`tests/gui_tutorial_snapshots.rs` + the `tutorial/` manifest) that drives the REAL full window — tab bar, subcommand list, filled form, and the output panel POPULATED by a genuine pinned-CLI run — to produce a gated, byte-deterministic corpus of **50 whole-window screenshots** (25 shot-bearing steps across Ch-0 + the 5 Examples journeys: single-sig → 2-of-3 multisig → the pathological 4-tier wsh vault → its taproot twin → watch-only export). The downstream toolkit book (Leg 2) embeds byte-verified copies into `gui_example.pdf` (release-attach-only). App behavior is unchanged except the one F1 fix below; **pin-NEUTRAL** for the sibling CLIs.

- **App-shell extraction:** `MnemonicGuiApp` lifted from `src/main.rs` into a `gui`-gated lib module `src/app_window.rs` (pure relocation, `new_headless`/`ui` seams for the harness); `main.rs` is now an 82-line bootstrap. Behavior-preserving (the `update`→`ui` body diffs empty).
- **F1 — export-wallet `--template` `(none)` unset affordance:** the template dropdown auto-materialized `bip44` and the mutex locked `--descriptor` unreachable; a `(none)` sentinel is now APPENDED (opts[0] stays `bip44`, virgin default unchanged) so a user can clear the template to reach the descriptor path — the tutorial's watch-only-export step needs it. GUI-render-scoped (no shared-`TEMPLATES` edit, no toolkit-projection divergence — mini-R0 A1-APPEND ruling); `schema_mirror`/`gui_schema_conditional_drift` inert; the 61-form corpus byte-stable.
- **Named gates:** `pinned-tier-version-gate` (hard-fails a wrong-tier local regen before any render) + `SAME-FRAME-COMPLETION` (per-run single-`step()` tripwire; the synchronous runner makes the populated pane deterministic) — both with suite-pinned negatives. Secret fields render `••••` end-to-end (masking proven real on a live secret); the demo data is the 3 world-known test phrases + watch-only material, machine-allowlisted.
- **`tutorial-snapshots` CI job** (lavapipe recipe + pinned `mnemonic` install + a manifest-derived dual census: 50 shots / 33 runs). Toolkit pin bumped `v0.74.0 → v0.75.0` (verified zero-flag delta). Corpus budget: HARD ≤ 32 MiB (user decision — keep all shots; 27.1 MiB actual).
- New FOLLOWUP filed (not fixed): `restore-form-single-sig-template-leaks-in-md1-mode` (a restore-`--template` papercut the build surfaced; routed around).
- **Gates:** full suite green; clippy both configs; all 14 checks green on the merge commit.

## mnemonic-gui [0.55.0] — 2026-07-02

**SemVer-MINOR (UX) — defaulted Text/Path fields now show their default as a `hint_text` GHOST instead of pre-filled editable text: typing REPLACES, never appends.** Fixes `gui-prefilled-default-text-appends-on-type` (the one usability defect the UI-harness sweep found): previously `--feerate` `1.0`+typing `5` yielded `1.05`, `--output` `-`+a path yielded `-/path`. Surface = exactly the **6** defaulted Text/Path flags (`compare-cost --feerate`, `import-wallet --select-descriptor`, `nostr --timestamp`, `ms derive --account`, `export-wallet --output`, `restore --output`); Dropdown/Number/Range/Timestamp defaults unchanged (Number's DragValue select-alls on edit — no papercut there).

- **Zero argv change:** at-default values were ALREADY suppressed from argv (v0.10.0 D33), so an untouched field emitted nothing before and emits nothing now; typing the literal default is suppressed identically. Verified by census: emission changed for zero flags.
- **One-resolver fix:** the `default_flag_value_for_flag` Text/Path arms stop seeding — the widget seed, `gui-render`'s `seeded_fixture`, and the `.gui` value column (now `-> <hint:DEFAULT>`) update atomically; the faithfulness gate is unaffected by charter.
- **Persistence migration (load-time, in-memory, fail-open):** pre-fix autosaves carrying the seeded defaults are normalized on load (Text/Path-scoped; unknown sub/flag kept verbatim; `Text("")`/`Path("")` survive; no new write path).
- **Snapshot corpus re-pinned:** exactly the 6 forms' PNGs changed — the required `snapshots` gate's first intentional-change arbitration, green at 0.6 on lavapipe.
- **Harness hardened:** the sweep's `Text("")` seeding workaround removed — every Text/Path I1 round-trip is now a permanent append-regression tripwire. +11 tests (all red-proven against the pre-fix tree, incl. the literal `1.05` reproduction).
- New FOLLOWUP filed (not fixed, argv-affecting → its own cycle): `gui-number-set-affordance-ignores-schema-default` (the Number `Set` affordance seeds `min`, not the schema default — e.g. `--gap-limit` 0 vs 20).
- Pin-NEUTRAL for the toolkit + 4 sibling CLIs. Gates: suite 635/0 (73 binaries); clippy both configs clean; 12/12 checks.

## mnemonic-gui [0.54.0] — 2026-07-02

**SemVer-MINOR — a committed 61-form PNG snapshot corpus + the `snapshots` CI gate (Leg 1 of the visual/screenshot track).** Every GUI subcommand form now has a pixel-faithful PNG snapshot (dark theme — the on-launch default; `fit_contents()` @ `pixels_per_point 2.0`; secret fields masked/empty) committed under `tests/snapshots/forms/` (61 files, ~2.12 MiB, plain storage — no LFS), gated by a new **required** `snapshots` CI job: `egui_kittest` wgpu offscreen rendering on a **software rasterizer** (lavapipe-Vulkan via plain `apt mesa-vulkan-drivers` — no GPU), comparing all 61 forms against the committed corpus at kittest's default dify threshold (0.6) on every PR, master push, and tag push, plus a ran-at-all census (61 × `.new.png`). The downstream GUI manual (Leg 2, mnemonic-toolkit) embeds byte-verified copies of these PNGs. GUI app behavior unchanged; **pin-NEUTRAL** for the toolkit + 4 sibling CLIs.

- **Corpus provenance:** the committed PNGs are the P0-spike corpus proven on the GitHub fleet — 6 distinct runner instances, 558/558 threshold comparisons incl. full GL↔Vulkan backend swaps at 0 diff pixels; same-env renders byte-identical.
- **`tests/gui_form_snapshots.rs`:** all-61 enumeration over the blank canonical fixture; per-form Run-node assertion (no-clipping bar); an adapter guard (`device_type == Cpu` under `GUI_SNAPSHOTS=1`; backend vs `WGPU_BACKEND` when set — lavapipe self-reports as "llvmpipe", so names are never matched); env-gated early-return-skip off-CI; an ALWAYS-RUN secret-hygiene assertion (`secret ⇒ no schema default_value`, all 4 tabs).
- **Refactor:** the positionals/action-bar render helpers promoted from `tests/gui_render_faithfulness.rs` into the shared `tests/ui_harness/mod.rs` (proven behavior-identical: old-vs-new renders 61/61 byte-identical); the faithfulness gate's assertions byte-for-byte unchanged.
- **Dev-graph only:** `egui_kittest` gains `wgpu`+`snapshot` features (+12 dev-graph packages, incl. dify); the shipped binary graph is untouched; MSRV 1.88 verified incl. dev-deps (`cargo +1.88.0 check --locked --all-targets`).
- **Repo governance:** master now carries a branch-protection rule requiring the `snapshots` check (scope: only this context — see `gui-branch-protection-scope` in FOLLOWUPS.md for the deferred broader discussion).
- **Gates:** suite 624/0/4; clippy `--all-targets` + `--no-default-features` clean; all 13 checks green on the merge commit. Regeneration UX: `UPDATE_SNAPSHOTS=1` locally on any software rasterizer — CI's pinned threshold gate arbitrates.

## mnemonic-gui [0.53.0] — 2026-06-29

**SemVer-MINOR — a headless `gui-render` binary + an egui_kittest faithfulness gate (Leg 1 of the GUI-manual form-renders cycle).** Adds `gui-render`, a headless binary that emits a deterministic ASCII **structural render** of every one of the 61 GUI subcommand forms (flag grid + positionals + action bar + sub-surface placeholders), derived from the GUI's own `schema/` + `conditional()` — so the downstream GUI manual (`mnemonic-toolkit/docs/manual-gui`) can regenerate + gate generated GUI output the way it gates CLI transcripts. The GUI app itself is **behavior-preserving** (`main.rs`/`app.rs`/`runner.rs` unchanged). **Pin-NEUTRAL** for the toolkit + four sibling CLIs (`gui-render` adds no clap-flag surface to the `mnemonic` CLI → `schema_mirror` unaffected).

- **A default-on `gui` feature** gates the 5 egui form modules (`widget`/`tree_form`/`slot_editor`/`archetype_form`/`secret_widget`) + the GUI bin (`[[bin]] mnemonic-gui` gains `required-features = ["gui"]`). The form *model* is now **egui-free**: extracted `Slot{State,Subkey,Row}` → `slot_model`, `SecretLineEdit` (data + egui-free methods) → `secret_model`, `default_flag_value_for(_flag)` → `flag_defaults`, the 4 mode-predicates → `mode_predicates`, plus `render_fixture`/`render_emit`. `cargo build --bin gui-render --no-default-features` pulls **none** of eframe/egui/wgpu/winit.
- **`gui-render`** (`--form <tab> <sub>` / `--emit-all <dir>`): the ASCII render seeds flag defaults via a render-gated monotone fixed point mirroring the GUI's on-load auto-seed, so it depicts the screen the user actually sees (a single-sig `--template` greys the multisig-only flags). Secret fields render `<masked>` (value never sourced from form state).
- **Faithfulness gate** (`tests/gui_render_faithfulness.rs`): for all 61 forms, the emit's tree-observable projection (presence / control-class / secret-masking / positionals / action bar / disabled) is asserted against the *real* egui-rendered AccessKit tree — non-tautological (a Boolean→TextInput mutation fires 103 divergences).
- **CI:** a new `headless` job (`build --no-default-features` + `clippy --no-default-features -D warnings`) guards the egui-free gate.
- **Gates:** full `cargo test` GREEN (622/0/4); `clippy --all-targets` + `clippy --no-default-features` clean; `schema_mirror`, `secret_taxonomy_pin`, `persist_redaction`, `pin_coherence`, `readme_pin_coherence` GREEN. No `cargo fmt` (GUI has no fmt gate).

## mnemonic-gui [0.52.0] — 2026-06-26

**SemVer-MINOR — schema-mirror lockstep for the toolkit `word-card` release.** `mnemonic-toolkit-v0.74.0` shipped a new VISIBLE `word-card` subcommand (encode a BIP-39 mnemonic into a steel-engravable word-card via the new `wc-codec` engine, or decode one back). The lagging `schema_mirror` gate would FAIL the moment the GUI bumps its toolkit pin to `v0.74.0` until the hand-maintained clap-flag schema mirror adds `word-card`. This cycle adds it + bumps the toolkit pin in lockstep. New subcommand surface → MINOR (the concrete version is assigned at tag time).

This cycle is **pin-NEUTRAL for the three sibling CLIs** (`md-cli` / `ms-cli` / `mk-cli`): only the `mnemonic-toolkit` pin moves (`v0.73.0 → v0.74.0`). `word-card` is the SOLE accumulated `schema_mirror` delta since the schema was last synced at v0.73.0 — a full subcommand-by-subcommand diff of the v0.74.0 `gui-schema` against the GUI mirror found NO other flag drift (the v0.71–v0.73 surface was already mirrored).

- **`word-card` SubcommandSchema added** (`src/schema/mnemonic.rs`). Nine flags, NO dropdown value-enums (every flag `choices: null`): `--decode` (bool), `--decode-plate` (text), `--from` (text), `--integrity-bits` (number, default 44), `--json` (bool), `--parity-pct` (number), `--parity-words` (number), `--raid` (number, default 0), plus the global `--no-auto-repair`. The decode path takes a repeating positional `<WORD>...` (`words`), mirrored in `WORD_CARD_POSITIONALS`. The toolkit's `gui-schema` emits `--from` and the `words` positional WITHOUT a `secret` bit (== false), so the GUI mirrors `secret: false` for both — strict-equality against the `schema_mirror_secret_drift` gate (flags) and the frozen `t4_secret_positional_census` (positionals, still exactly the 5 ms.rs entries). No conditional rules.
- **Pin bump:** `mnemonic-toolkit-v0.73.0 → v0.74.0` across `pinned-upstream.toml`, the Cargo.toml toolkit dep tag + Cargo.lock, the README install line, and the schema `pinned_version` display string (`mnemonic 0.73.0 → 0.74.0`). Cargo.lock re-resolves to add the toolkit's new transitive `wc-codec 0.1.0`.
- **Gates:** `schema_mirror` (mnemonic, against the v0.74.0 binary via `MNEMONIC_BIN`) GREEN incl. the new `word-card`; `schema_mirror_secret_drift`, `pin_coherence`, `readme_pin_coherence`, `gui_schema_conditional_drift`, `wire_shape_snapshot`, full `cargo test` GREEN; `cargo clippy --all-targets` clean. No `cargo fmt` (GUI has no fmt CI gate).

## mnemonic-gui [0.51.0] — 2026-06-23

The fully static claim below was withdrawn. Version 0.64.0 discontinued the musl GUI archives.

**SemVer-MINOR — fully-static musl GUI release binaries + a combined `SHA256SUMS` integrity asset.** The `build.yml` release matrix gains `x86_64-unknown-linux-musl` (native on `ubuntu-latest`) and `aarch64-unknown-linux-musl` (via `cross`) rows, so each `mnemonic-gui-v*` tag now also ships fully-static, dependency-free Linux GUI tarballs for air-gapped / Alpine / musl deployments alongside the existing gnu/darwin/windows assets. A new combined `SHA256SUMS` asset (emitted in the `release` job between artifact download and the GitHub-release publish) lets an air-gapped user verify any downloaded blob out-of-band. New user-visible release assets → MINOR.

This cycle is **pin-NEUTRAL for the four sibling CLIs**: `pinned-upstream.toml`, the `README.md` sibling `--tag` install lines, and the `Cargo.toml` toolkit git-dep tag are left UNCHANGED. The lockstep CLI PATCH bumps (`mnemonic-toolkit` 0.73.2 / `md-cli` 0.11.2 / `ms-cli` 0.13.2 / `mk-cli` 0.11.2) are binary-asset + CI only and add NO clap-flag surface, so `gui-schema` output is byte-identical — bumping any sibling pin would either RED `readme_pin_coherence` / `pin_coherence` or force `schema_mirror` to install/run against unreleased tags. The GUI bumps ONLY its own four version sites.

### Added

- **musl release-binary rows** (`.github/workflows/build.yml`). `x86_64-unknown-linux-musl` builds natively with `musl-tools` (`musl-gcc`) + `CC_x86_64_unknown_linux_musl=musl-gcc` (so cc-rs compiles the only C dep — the vendored libsecp256k1 in `secp256k1-sys` — against musl); `aarch64-unknown-linux-musl` reuses the existing `cross: true` machinery. `artifact_suffix` `*-linux-musl.tar.gz` avoids colliding with the gnu `*-linux.tar.gz` names. `crt-static` is left at its musl default (ON) — the binaries are fully static (`file` → "static-pie linked", `ldd` → "statically linked"); `-Ctarget-feature=-crt-static` is never set (per `rust#135244` it would silently link host glibc). Toolchain stays `@stable` (matching the GUI's existing `build.yml` discipline).
- **Combined `SHA256SUMS` release asset** (`.github/workflows/build.yml` `release` job). One `SHA256SUMS` over every release asset — both `*.tar.gz` (musl + gnu + darwin) and `*.zip` (windows) — emitted after `download-artifacts` and before the softprops `github-release` step, written under `artifacts/` so the existing `files: artifacts/**/*` glob uploads it. The step `-type f`-filters (matching `*.tar.gz` or `*.zip`) and `cd`s into each asset's directory so the checksum lines carry the published basenames (`actions/download-artifact@v5` nests each artifact under `artifacts/<artifact-name>/` and the artifact name ends in `.tar.gz` / `.zip`), so `sha256sum -c SHA256SUMS` passes against a flat downloaded asset. The shipped guarantee is *static + checksummed*, not bit-for-bit reproducible.

## mnemonic-gui [0.50.0] — 2026-06-23

**SemVer-MINOR — schema-mirror lockstep for the constellation man-pages release.** The toolkit + the three sibling CLIs each shipped a new VISIBLE `gen-man` subcommand (emit roff man pages for the whole CLI tree into `--out <DIR>`). The lagging `schema_mirror` gate would FAIL the moment the GUI bumps its toolkit pin to `v0.73.0` until the hand-maintained clap-flag schema mirror adds `gen-man`. This cycle adds it across all four CLIs + bumps the four upstream pins in lockstep. New subcommand surface → MINOR (the concrete version is assigned at tag time).

- **`gen-man` SubcommandSchema added to all four schema files** (`src/schema/{mnemonic,md,ms,mk}.rs`). One required directory-path flag `--out`. The toolkit's `mnemonic gen-man` ALSO carries the global `--no-auto-repair` flag (clap-derive propagates it to every `mnemonic` subcommand; `gui-schema` emits both), so the `mnemonic` `GEN_MAN_FLAGS` includes `NO_AUTO_REPAIR_FLAG` — the sibling CLIs have no global flags, so their `gen-man` exposes `--out` only. `--out` is modeled `FlagKind::Path` for mnemonic/md/mk and `FlagKind::Text` for ms (mirroring each CLI's `gui-schema` `kind` emission; the gate compares flag-NAME sets only). No conditional rules.
- **Pin bump:** `mnemonic-toolkit-v0.70.0 → v0.73.0`, `descriptor-mnemonic-md-cli-v0.7.0 → v0.11.0`, `ms-cli-v0.8.0 → v0.13.0`, `mk-cli-v0.9.0 → v0.11.0` — across `pinned-upstream.toml`, the Cargo.toml toolkit dep tag + Cargo.lock, the README install lines, and the four schema `pinned_version` display strings. Cargo.lock re-resolves the toolkit's transitive `ms-codec 0.6.0 → 0.7.0` and adds the man-page deps `clap_mangen` + `roff` (codex32 dropped from the toolkit's dep set; recompile-only — the GUI consumes neither's changed surface).
- **Gates:** `schema_mirror` (4 CLIs, 21 subtests) GREEN against the v0.73.0 / md-v0.11.0 / ms-v0.13.0 / mk-v0.11.0 binaries (`MNEMONIC_BIN`/`MD_BIN`/`MS_BIN`/`MK_BIN`); `pin_coherence`, `readme_pin_coherence`, `gui_schema_conditional_drift`, `wire_shape_snapshot`, full `cargo test` (547 tests) GREEN; `cargo clippy --all-targets` clean. No `cargo fmt` (GUI has no fmt CI gate).

## mnemonic-gui [0.49.0] — 2026-06-22

**SemVer-MINOR — Wave-3 W3-1 keystone: per-consumer `--json` WIRE-SHAPE golden-snapshot regression tests (+ a tiny W3-3 mk-help prose mirror).** Closes the option-(b) residual of FOLLOWUP `schema-mirror-flag-name-vs-wire-shape-conceptual-clarification`: the `schema_mirror` gate enforces clap flag-NAME parity but NOT the runtime `--json` wire-shape of the subcommands the GUI consumes. The new `tests/wire_shape_snapshot.rs` (8 live-capture cells) pins the wire SHAPE — top-level + nested key SETS, the match-vs-no_match conditional-key drift class, and stable scalar values — for `xpub-search` (path/account/passphrase modes) + `import-wallet` (bsms multisig + coldcard single-sig), keyed to the `mnemonic-toolkit-v0.70.0` toolkit pin. `export-wallet` is DESCOPED (it has NO `--json` envelope — its wire-shape is per-`--format` file output; tracked as a follow-on). New test surface + prose → MINOR. No toolkit pin change.

- **`tests/wire_shape_snapshot.rs` (NEW).** 8 cells capture each `--json` envelope FROM the v0.70.0 binary (NOT hand-written; NOT copied from the retired stale v0.27.0 vendored fixtures, which encoded the OLD shape — e.g. `path/template/account: null` on a `no_match`, since corrected to key OMISSION). A full-recursive key-path extractor pins import-wallet envelope shape so a key add/remove ANYWHERE fails; the xpub-search cells pin top-level + matched-cosigner key sets plus the no_match key-omission drift class and the `roundtrip.status` key. CI `schema-mirror.yml` `cargo-test-full-suite` installs the toolkit via `cargo install --tag mnemonic-toolkit-v0.70.0` and runs with `MNEMONIC_BIN=mnemonic`, so the cells RUN against that exact binary; a dev laptop with no binary SKIPS (skip-when-absent, mirroring `schema_mirror.rs`). Maintenance contract: every future toolkit-pin bump MUST re-verify these 8 goldens in lockstep — the LEADING drift gate the slug wants.
- **Retired `tests/cli_envelope_smoke.rs` + its stale v0.27.0 vendored fixtures** (`tests/fixtures/v0_27_0_envelopes/*`, `tests/fixtures/wallet_import/envelope_v0_27_0.json`). The loose presence-checks over stale fixtures never ran the binary and never asserted full shape — superseded by the live-capture module (grep-confirmed sole consumer before delete).
- **Vendored `tests/fixtures/wallet_import/bsms-2line-multi-2of3.txt`** (from `mnemonic-toolkit-v0.70.0`) for the bsms-multisig import cell; SOURCE.md provenance row added.
- **W3-3 mk-help prose mirror (`src/schema/mk.rs`):** the `mk vectors --pretty` help string + adjacent comment were corrected from "Silently ignored when --out is set" to "Also honored when --out is set (each per-fixture file is pretty-printed)" — mk-cli source actually honors `--pretty` under `--out`. GUI `help:` prose is free-form and ungated (`schema_mirror` compares flag-NAME sets only), so this is non-drifting; the mk-cli source reword + manual edits are SEPARATE repo cycles (deferred). No flag added/removed/renamed.
- **Gates:** `schema_mirror` (flag-NAME parity), `readme_pin_coherence` (README self-tag bumped to `mnemonic-gui-v0.49.0` in lockstep with Cargo.toml), full `cargo test --workspace` (the 8 new cells run against the cargo-installed v0.70.0 binary), `cargo clippy --all-targets -- -D warnings` — all GREEN. No `cargo fmt` (GUI has no fmt CI gate). R0-GREEN (0C/0I).

## mnemonic-gui [0.48.1] — 2026-06-22

**SemVer-PATCH — Wave-2 secret-hygiene G2: extend the on-disk persist redaction to the tree `hex`/`w` free-text fields.** The persistence-redaction walk `blank_non_extended_public_keys` (`src/form/tree_model.rs`) swept `key`/`keys[i]` only (positive `is_extended_public_like` allowlist, v0.34.0 audit I6) — the `hex` (hashlock digest) and `w` (wrapper) free-text widgets accept arbitrary paste, so a private key fat-fingered into either persisted to `~/.config/mnemonic-gui/state.json` verbatim. Pure internal redaction-coverage widening; no clap-flag / dropdown / `schema_mirror` surface, no wire-shape change, no `pub`-struct/Drop change → PATCH. No toolkit pin change.

- **`blank_non_extended_public_keys` gains a NARROW `is_xprv_like` DENY-list arm** for `node.hex` + `node.w` (`src/form/tree_model.rs`): an xprv-SHAPED mis-paste in either is blanked; legitimate 64-hex hashlock digests and wrap strings (`"sv"` etc.) SURVIVE. Asymmetric to the key/keys ALLOWLIST on purpose — key/keys have no legitimate non-key shape, `hex`/`w` do, so a fail-closed allowlist would destroy valid data. The survival is structurally guaranteed (a 64-hex digest can never carry `prv` at bytes 1..4 — p/r/v ∉ the hex alphabet). On-disk persist walk ONLY; the in-RAM `zeroize_keys` twin is unchanged (the durable on-disk leg is the higher-value exposure). `redacted_for_persistence` doc-comment amended.
- **Closes FOLLOWUP:** `tree-xprv-heuristic-only-covers-key-fields` (G2). Also flips `gui-run-confirm-modal-secret-redaction` → resolved (G1-A; the modal-redaction core ask shipped at v0.39.0 and was never flipped — followup-status-discipline), dispositions `gui-tree-key-egui-undo-ring-residue` → documented-caveat (G3; upstream-egui-blocked — `clear_undoer` drops-but-doesn't-scrub = no net gain), and refreshes the deferred `tree-mode-posix-pipeline-spec-json-unmasked` citations (G4; no live leak — secret node-types disjoint from build-descriptor node-kinds, auto-re-armed by the compile-time drift assert). Test: `tests/persist_redaction_v0_34_0.rs` (T6 — xprv→blanks in `hex`/`w` incl. recursion; legit digest + wrap SURVIVE). R0-GREEN (0C/0I). Paired cross-repo: the toolkit `docs/manual-gui` prose revert + `pinned-upstream.toml` bump to `mnemonic-gui-v0.48.1` (Wave-2 G1-B) ships in lockstep.

## mnemonic-gui [0.48.0] — 2026-06-22

**SemVer-MINOR — schema-mirror lockstep catch-up for the toolkit `v0.60.0 → v0.70.0` pin bump (own-account subset-search).** The GUI pin had fallen 10 toolkit versions behind (the v0.60→v0.69.1 constellation bug-hunt burndown never re-pinned the GUI). A 4-agent recon (`cycle-prep-recon-gui-v0.70.0-catchup.md`), each verified against the live v0.70.0 binary + toolkit source + GUI consuming code, established the COMPLETE accumulated GUI-affecting delta: **exactly 3 new `mnemonic` clap flag-NAMES + one refuse→search behavior flip**. The intervening 9 releases (mostly secret-memory-hygiene + funds-safety bug-fixes) added no other gated CLI surface — dropdown VALUE enums are byte-identical, and the only two `--json` wire-VALUE corrections (M7 `bundle` threshold, M1 `import-wallet` account, both v0.66.0) land on subcommands the GUI renders as raw text (it deserializes only `build-descriptor --json`), so no consumer-code change is owed.

- **`restore` gains 1 flag** in `RESTORE_FLAGS` (`src/schema/mnemonic.rs`): `--search-cosigner-subset` (`FlagKind::Boolean`, non-secret) — opt-in bounded over-supplied-cosigner search (default OFF; cosigners matched exactly).
- **`verify-bundle` gains 2 flags** in `VERIFY_BUNDLE_FLAGS`: `--own-account-max` (`FlagKind::Number`, mirrors `restore --own-account-max`) + `--search-cosigner-subset` (`Boolean`) — the verify mirror, threaded into the same shared `complete_multisig_template` engine.
- **`restore --own-account-max` help + comment rewritten refuse→subset-search.** v0.70.0 flipped this flag from "reserved/refused this cycle" (the v0.44.0-era state) to an active own-anchored k-permutation subset-search. The GUI help string previously read "NOT SUPPORTED YET — refused"; it is now an accurate description of the live search behavior + the `--account` mutex. GUI `help` strings are free-form and ungated, but a flatly-wrong (funds-misleading) string is a real user-visible defect.
- **`--own-account-max ⊕ --account` mutex NOT modeled GUI-side.** The toolkit carries the clap `conflicts_with`, but does NOT project it into `gui-schema conditional_rules` (restore stays 1 rule, verify-bundle 10 — pinned in `tests/gui_schema_conditional_drift.rs`). Adding a GUI conditional rule would BREAK the drift-gate count; the mutex stays a runtime-only concern (documented in the schema comments).
- **Pin bump:** `mnemonic-toolkit-v0.60.0` → `v0.70.0` (Cargo.toml dep tag + Cargo.lock + `pinned-upstream.toml` `[mnemonic].tag` + README install line + schema module-doc header). Cargo.lock also re-resolves the toolkit's transitive `md-codec` 0.37.0 → 0.39.0 and `ms-codec` 0.4.4 → 0.6.0 (recompile-only; GUI consumes neither's changed surface — full suite green).
- **Gates:** `schema_mirror` (4 CLIs, 21 subtests) GREEN against the v0.70.0 binary (`MNEMONIC_BIN`); `pin_coherence`, `readme_pin_coherence`, `archetype_schema_mirror`, `gui_schema_conditional_drift`, `xpub_search_schema_mirror`, `schema_mirror_secret_drift`, `canonicity_drift` green; full suite green. No `cargo fmt` (GUI has no fmt CI gate). Toolkit-only flags → no sibling-codec lockstep.
- **Concurrency note:** authored as v0.47.0 but **retargeted to v0.48.0 and rebased** atop the concurrently-shipped cycle-15 Lane G **v0.47.0** (secret-residue zeroize, PR #15) which took the v0.47.0 slot mid-cycle. That release is GUI-internal secret hygiene, orthogonal to the schema mirror / toolkit pin — no interaction; the catch-up substance is unchanged. Full suite re-run GREEN against the rebased base.

## mnemonic-gui [0.47.0] — 2026-06-21

**SemVer-MINOR — secret-residue zeroize + on-screen masking (cycle-15 Lane G).** Four GUI-local secret-hygiene gaps in surfaces NEITHER the M9 tree-model sweep nor the on-disk redactor reaches: two app-level run holders that sit OUTSIDE `FormState` (so the on-exit `zeroize_form_state` sweep never visits them) and two secret-input widgets that rendered cleartext on screen. GUI-only; no toolkit pin change (`mnemonic-toolkit-v0.60.0` unchanged). No clap-flag / dropdown-value change → no `schema_mirror` impact. No behavior change beyond on-screen masking + RAM scrubbing (input still accepted; secrets still flow to the same form-state/run paths).

- **Run holders now zeroize-on-drop (P1).** `src/runner.rs`: `RunResult` (the captured assembled argv + stdout/stderr) gains `impl Zeroize + Drop` (whole-holder scrub — argv/mask/stdout/stderr; `exit_code` left, non-secret). `PendingConfirm` (the real cleartext argv + tree `--spec -` stdin held while the run-confirm modal is open) is promoted from a bare tuple to a `Zeroize + Drop` struct in the `runner` lib module. The run-confirm modal consume site (`main.rs`) is rewritten E0509-safe (a `Drop` type cannot be field-destructured): it binds the whole `pending` struct, reads its fields by-ref, and passes owned clones on the Run path; the cloned transient drops scrubbed on every frame. `on_exit` scrubs both app-level holders in its post-save sweep block via the new pure `secrets::scrub_app_run_holders` seam (they sit outside `FormState`, so the `form_state` sweep never reached them). In-RAM only; neither holder is serialized.
- **Secret-input widgets now render `.password`-masked (P2).** `src/form/widget.rs`: the `NodeValueComposite` value field (`convert --from phrase=… / minikey=…` etc.) masks gated on a single hoisted `secrets::node_type_is_argv_secret(node)` boolean that also drives the existing paste-warn condition (no double-eval, no render-mask/paste-warn split-brain; the `ui.add(TextEdit::singleline(..).password(..))` form preserves the paste-warn `Response`). `src/form/tree_form.rs`: the build-descriptor tree `key` / `keys[i]` fields mask gated on `tree_model::is_xprv_like(..)` — the same predicate the amber `xprv_hint` keys off, so a mis-pasted xprv-shaped private key masks while watch-only xpubs stay readable.
- **Closes FOLLOWUPs:** `gui-last-run-result-argv-stdout-not-zeroized`, `gui-pending-confirm-argv-not-zeroized`, `gui-composite-secret-value-rendered-cleartext-onscreen`, `gui-tree-key-field-rendered-cleartext-onscreen`. Tests: `tests/run_holder_zeroize.rs` (holder scrub + exit-sweep seam), `tests/widget_secret_mask_cycle15g.rs` (`Role::PasswordInput` masking + paste-warn co-fire + source split-brain pin). R0-gated per-phase + whole-diff review (`mnemonic-toolkit/design/agent-reports/cycle15g-*`).

## mnemonic-gui [0.45.0] — 2026-06-21

**SemVer-MINOR — two funds-safety secret-leak fixes (constellation bug-hunt cycle-3, H2 + H3).** GUI-only; no toolkit pin change (consumes `SECRET_NODE_TYPES_ARGV`, already present at the pinned `mnemonic-toolkit-v0.60.0`). No clap-flag / dropdown-value change → no `schema_mirror` impact.

- **H2 — runner no longer logs cleartext argv.** `src/runner.rs` previously `debug!`-logged the entire spawn argv (`argv = ?argv`); under `--debug` / `RUST_LOG=…=debug` this printed secret-bearing tokens (BIP-39 phrase / entropy / WIF / minikey) verbatim to stderr (terminal / journald / file). The spawn log now emits only `program = %argv[0]` (the resolved binary, never secret) + `argv_len` + `stdin`. No signature/behavior change to `run_with_stdin`.
- **H3 — minikey (Casascius mini PRIVATE KEY) now classified secret across all four GUI surfaces.** The GUI classified composite-node secrecy via the narrow `SECRET_NODE_TYPES` (which omits `minikey`), so `convert --from minikey=<key>` leaked: unmasked in the argv Preview / last-run line, no run-confirm modal, no paste-warn, and **written plaintext to `~/.config/mnemonic-gui/state.json`**. New `secrets::node_type_is_argv_secret` predicate (backed by the wider `SECRET_NODE_TYPES_ARGV` = narrow + minikey) now routes argv-mask (`form/invocation.rs`), run-confirm (`secrets::should_confirm_run`), and persistence-redaction (`persistence::redact_for_persistence`, both autosave + on-exit paths). The composite value widget gains node-aware paste detection (closes FOLLOWUP `composite-paste-warn-parity` for all 9 composite nodes — the warn fires only for secret-class nodes). Two false `// per-row paste-warn fires` schema comments corrected (`convert --from`, `seedqr decode --from`); `secret: false` unchanged → no schema-mirror delta.
- **Drift-guards:** a new sibling compile-time fallback mod (`argv_canonical_fallback`) snapshots `SECRET_NODE_TYPES_ARGV`, and `tests/secret_taxonomy_pin.rs` pins `minikey ∈ wide ∧ ∉ narrow` — a future toolkit-side widening the GUI fails to track becomes a test failure, not a silent leak.

## mnemonic-gui [0.44.0] — 2026-06-20

**SemVer-MINOR — schema-mirror lockstep for `mnemonic-toolkit-v0.60.0`'s `#28` phase-2 multisig / general-policy keyless TEMPLATE-completion flags.** The toolkit added new clap flags across `restore` + `verify-bundle` for completing a keyless, fingerprint-stripped, canonical-origin-elided MULTISIG / general-policy template bundle (`bundle --md1-form=template`, n≥2) by supplying the operator's own seed + the cosigner keys plus a key→slot disambiguation input; this release mirrors them into the GUI clap-flag schema and bumps the toolkit pin.

- **`restore` gains 6 flags** in `RESTORE_FLAGS` (`src/schema/mnemonic.rs`): `--own-account-max` (`FlagKind::Number`, reserved/refused this cycle — the subset-search engine is deferred, FOLLOWUP `template-multisig-own-account-range-subset-search` — but it IS a clap flag so it is mirrored), `--search-address` (`Text`), `--search-addr-min` (`Number`, default 0), `--search-addr-max` (`Number`, default 20), `--search-chain` (**value-enum dropdown**, new `SEARCH_CHAINS` const = `["receive", "change", "both"]`, `default_value: Some("receive")`), `--accept-search-time` (`Text`). All non-secret.
- **`verify-bundle` gains 7 flags** in `VERIFY_BUNDLE_FLAGS`: `--from` (`Text`, **non-secret — mirrors `restore --from`'s classification**; the seed source supports `@env:VAR` / `-` stdin for secret values), `--cosigner` (`Text`, repeating, watch-only/non-secret), `--search-address`, `--search-addr-min` (default 0), `--search-addr-max` (default 20), `--search-chain` (`SEARCH_CHAINS` dropdown, default `receive`), `--accept-search-time` — the verify/recompose mirror of the same-named `restore` flags.
- **`restore --account` widened in help text** to the `#28` phase-2 comma-list (`Vec<u32>`, one own account per multisig slot, e.g. `0,1,2,3`). The toolkit's `gui-schema` still reports `kind: number` (clap value-shape is not on the wire), so the GUI keeps `FlagKind::Number` (the Number widget does not model multiplicity) and documents the comma-list in the tooltip only. No gate impact (`schema_mirror` gates flag NAMES).
- **Paired-PR discipline:** `schema_mirror` gates flag NAMES only — the new `--search-chain` dropdown VALUE list (`receive`/`change`/`both`) is mirrored for the paired-PR convention (measured clean vs the v0.60.0 `gui-schema`), same precedent as `--md1-form`/`--separator`/`--archetype`.
- **Pin bump:** `mnemonic-toolkit-v0.59.0` → `v0.60.0` (Cargo.toml dep tag + Cargo.lock rev `2654ba33` + `pinned-upstream.toml` `[mnemonic].tag` + README install line + schema module-doc header). The GUI `Cargo.lock` delta is exactly the two `mnemonic-gui` / `mnemonic-toolkit` version+source lines (the toolkit's transitive `md-codec` 0.37.0 / `mk-codec` 0.4.0 resolve unchanged in the GUI lock).
- **Gates:** `schema_mirror` (4 CLIs) GREEN against the v0.60.0 binary (`MNEMONIC_BIN`) + the unchanged md/ms/mk pins; `archetype_schema_mirror`, `build_descriptor_schema`, `gui_schema_conditional_drift`, `xpub_search_schema_mirror`, `schema_mirror_secret_drift`, `readme_pin_coherence` green; full suite green.

## mnemonic-gui [0.43.0] — 2026-06-19

**SemVer-MINOR — schema-mirror lockstep for `mnemonic-toolkit-v0.59.0`'s `#28` keyless single-sig template flags.** The toolkit added three new clap flags across `bundle` / `restore` / `verify-bundle` for keyless, fingerprint-stripped, canonical-origin-elided single-sig template md1 cards; this release mirrors them into the GUI clap-flag schema and bumps the toolkit pin.

- **`bundle --md1-form <policy|template>`** added to `BUNDLE_FLAGS` (`src/schema/mnemonic.rs`) as a **value-enum dropdown** (new `MD1_FORMS` const = `["policy", "template"]`, mirroring `Md1Form::Policy`/`Template`), `default_value: Some("policy")`. `policy` (default) = the pre-#28 full wallet-policy md1; `template` = the keyless single-sig template (requires `descriptor.n == 1` + a single-leaf shape; account/origin supplied at restore). `schema_mirror` gates flag NAMES only — the new dropdown VALUE list is the paired-PR discipline (measured clean vs the v0.59.0 `gui-schema`), same precedent as `--network`/`--template`/`--archetype`.
- **`restore --origin <ORIGIN>` + `restore --expect-wallet-id <PREFIX>`** added to `RESTORE_FLAGS` (both `FlagKind::Text`, non-secret): `--origin` supplies the derivation path the template elided for keyless single-sig template restore; `--expect-wallet-id` recomputes the `WalletPolicyId` from the completed fully-keyed explicit-origin descriptor and refuses on prefix mismatch (skipped when `--origin` overrides the canonical account path).
- **`verify-bundle --origin <ORIGIN>` + `verify-bundle --expect-wallet-id <PREFIX>`** added to `VERIFY_BUNDLE_FLAGS` (both `FlagKind::Text`, non-secret) — the verify/recompose mirror of the `restore` pair for a keyless template bundle.
- **Pin bump:** `mnemonic-toolkit-v0.58.0` → `v0.59.0` (Cargo.toml dep tag + Cargo.lock rev `d72856f1` + `pinned-upstream.toml` `[mnemonic].tag` + README install line + schema module-doc header + `pinned_version` string). The intervening toolkit releases v0.58.1 (convert mk1 SLIP-0132 hint) + v0.58.2 (faithful non-taproot per-cosigner use-site restore) added no clap flag NAMES, so the pin jump v0.58.0→v0.59.0 surfaces exactly the three #28 flags — no accumulated lagging-gate drift. The toolkit's transitive `md-codec` dep moved 0.36.0 → 0.37.0 in `Cargo.lock` as a consequence of the pin bump; the `secrets` `secret_taxonomy` compile-time guard recompiled clean.
- **Gates:** `schema_mirror` (4 CLIs) GREEN against the v0.59.0 binary (`MNEMONIC_BIN`) + the unchanged md/ms/mk pins; `pin_coherence` + `readme_pin_coherence` green; full suite green.

## mnemonic-gui [0.42.0] — 2026-06-17

**SemVer-MINOR — schema-mirror catch-up for `import-wallet --format descriptor` (toolkit v0.58.0, Tier-2 C5).** The toolkit added a new `descriptor` value to `import-wallet --format` (a generic commented-descriptor intake — reads a watch-only descriptor from text, tolerating `#`-comments; singlesig + multisig; explicit-only); this release mirrors it into the GUI dropdown and bumps the toolkit pin.

- **`IMPORT_WALLET_FORMATS` gains `"descriptor"`** (`src/schema/mnemonic.rs`, alphabetically after `coldcard-multisig`). The GUI import-wallet `--format` dropdown now offers all 9 toolkit formats. Note: `schema_mirror` gates flag-NAMES only (not dropdown VALUES), so this value addition is the **paired-PR discipline**, not a gate-caught drift — measured clean against the v0.58.0 `gui-schema`.
- **Pin bump:** `mnemonic-toolkit-v0.56.0` → `v0.58.0` (Cargo.toml dep tag + Cargo.lock rev + `pinned-upstream.toml` + README install line + schema module-doc + `pinned_version` string). The intervening toolkit releases v0.57.0 (verify-bundle BIP-388 intake) + v0.57.1 (unrestorable-shape advisory) added no clap flag NAMES, so the pin jump v0.56.0→v0.58.0 surfaces only the new `descriptor` value — `schema_mirror` (flag-name parity) stays green. The v0.56.0→v0.58.0 toolkit jump recompiled the `secrets` `secret_taxonomy` compile-time guard clean.

## mnemonic-gui [0.41.0] — 2026-06-15

**SemVer-MINOR — schema-mirror catch-up for the cross-repo mstring display-grouping cycle.** The four constellation CLIs gained uniform display-grouping flags (`--group-size <u16>`, `--separator <space|hyphen|comma>`) on their emit subcommands; this release mirrors them into the GUI clap-flag schema and bumps all four upstream pins to the grouping-enabled releases (final phase, P5).

- **Flags added to `src/schema/{mnemonic,md,ms,mk}.rs`** on exactly the subcommands that gained them upstream: `mnemonic` {bundle, convert, ms-shares-split, ms-shares-combine}; `md` {encode}; `ms` {encode, split}; `mk` {encode}. `--group-size` is a `Number{0..=65535}` (default 5; 0 = unbroken); `--separator` is an **I7 keyword dropdown** (`space|hyphen|comma`, default space). The delta was measured empirically against the v0.56.0 / 0.7.0 / 0.8.0 / 0.9.0 binaries via the `gui-schema` JSON path — purely additive, with no accumulated lagging-gate drift on any other declared subcommand.
- **I7 (SPEC §I7):** the toolkit reports `--separator` as kind `text` (its `value_parser` accepts keyword OR literal). The GUI deliberately narrows it to a keyword `Dropdown` so the GUI→argv path never emits a literal space (whitespace ambiguity). `schema_mirror` gates flag NAMES only, so the Dropdown-vs-text kind divergence is invariant-safe (same precedent as the archetype/build-format dropdowns). `default_value: Some("space")`/`Some("5")` suppress the flags from argv when left at default (`is_at_default`), so no `""` sentinel is needed.
- **Pin bumps (six edit categories, lockstep):** `mnemonic-toolkit-v0.53.1`→`v0.56.0` (Cargo.toml dep tag + Cargo.lock rev `a1dcff82` + `pinned-upstream.toml` + README), `descriptor-mnemonic-md-cli-v0.6.2`→`v0.7.0`, `ms-cli-v0.7.0`→`v0.8.0`, `mk-cli-v0.7.0`→`v0.9.0`; module-doc + `pinned_version` strings updated to each binary's `--version`. The v0.53.1→v0.56.0 toolkit jump recompiled the `secrets` `secret_taxonomy` compile-time guard clean (grouping touched no secret taxonomy).
- **Gates:** `schema_mirror` (4 CLIs) GREEN against the new binaries; `pin_coherence`, `readme_pin_coherence`, `secret_taxonomy_pin`, `schema_mirror_secret_drift`, `gui_schema_conditional_drift`, `archetype_schema_mirror` all green; `clippy -D warnings` clean. R0 plan-review GREEN (0C/0I); review persisted to `design/agent-reports/`.

## mnemonic-gui [0.40.0] — 2026-06-11

**SemVer-MINOR — the paste-warn modal is WIRED: pasting secret-length material into a secret field now fires an informational warning.**

- `should_warn_on_paste` + `PASTE_WARN_MODAL_TEXT` + `PASTE_WARN_THRESHOLD` had been DEAD code since v0.2 (no `src/` caller; `SecretLineEdit::show` did no paste detection) — the documented mitigation did not exist. Now `SecretLineEdit::show` detects an over-threshold (`>= 8` chars) `egui::Event::Paste` into the FOCUSED field and raises a signal; `update()` reads it once per frame and shows an informational, non-blocking modal (`PASTE_WARN_MODAL_TEXT` — clipboard-manager / paste-history caveats) with a Dismiss button. Resolves `paste-warn-modal-dead-code` + `paste-warn-live-wiring-untested`. Last item of the GUI secret-exposure cluster (Item 2 = v0.38.0, Item 1 = v0.39.0).
- **Signal routing = an egui Context-data bus, NOT a per-call-site return.** `show` sets a `ctx.data_mut` temp flag (`secret_widget::paste_warn_id()`); `update()` `remove_temp`s it (read-AND-clear, so no leak into the next frame). Because the flag is set INSIDE `show`, `show` is the single chokepoint covering all 3 direct call sites (`widget.rs` scalar + repeating, `main.rs` positional) AND every transitive archetype-form path — no signature change, no forgotten site. `Event::Paste` stays in `input.events` after the TextEdit reads it (egui 0.31 `filtered_events` clones), confirmed from source.
- **Attribution via `response.changed()`:** a paste only changes the focused field's buffer, so only the recipient field raises the flag — no false-positive from a paste into a non-secret field, no multi-row double-trigger. Benign false-negative: pasting text identical to the field's current content doesn't `changed()` → no warn.
- Tests: `tests/paste_warn_wiring_v0_40_0.rs` (4 — T-B2 live kittest `Event::Paste` injection ≥/< threshold [RED-proven via scratch-revert], T-B3 read-once+clear no-leak, T-B4 3-direct-site chokepoint pin). SPEC + R0 ×2 GREEN: `design/SPEC_gui_v0_40_0_paste_warn_wiring.md`, `design/agent-reports/gui-v0-40-0-paste-warn-r0-round{1,2}-review.md`.
- **Scope honesty:** the warn fires on **`SecretLineEdit`** paste events. Secret `NodeValueComposite` value fields (`--from phrase=…`) and secret SLOT fields (`@N.phrase=…`) use different widgets and are NOT yet covered — tracked as `composite-paste-warn-parity` + `slot-field-paste-warn-uncovered`. No clap flag / secret-bit / schema_mirror / manual / toolkit-pin change.

## mnemonic-gui [0.39.0] — 2026-06-11

**SemVer-MINOR — secret values are masked in every on-screen command display (preview / run-confirm modal / last-run argv); copying the real runnable command is a deliberate, labeled action.**

- `assemble_argv` pushed real secret VALUES into argv, and `render_copy_command` shell-quoted them verbatim — so the always-on-screen `Preview:` label, the run-confirm modal's token list (the modal that exists *because* a secret is present printed it cleartext), and the last-run `argv:` line (under "show command-line") all leaked secrets. Now a parallel secret-mask, computed at argv-assembly time, drives a masked display: every secret value token renders as a fixed `••••` sentinel (un-quoted; never run). Resolves `run-confirm-and-preview-show-secrets-cleartext` (user decision (d): mask the display, reveal on deliberate copy).
- **Four secret-value sources covered** — the same four `should_confirm_run` classifies: (1) secret Text flag values (`--passphrase`), (2) secret-bearing slot value tokens (`@N.phrase=…`), (3) secret positionals (`ms combine <shares>`), (4) value-dependent `NodeValueComposite` values — both the secret flag `--share` and the secrecy-by-node `--from phrase=<seed>` (while `--from xpub=…` is correctly NOT masked). The mask is correct-by-construction: every `argv.push` pairs exactly one `mask.push` (`mask.len() == argv.len()`, debug-asserted), set `true` iff the token is a secret value.
- **The copy buttons still copy the REAL runnable command** (the masked display is never copied or run) — when a secret is present the button relabels `Copy command (POSIX/Windows) — reveals secret` so the reveal is an informed click. Run / the run-confirm "Run" spawn the real argv unchanged.
- New: `assemble_argv_with_secret_mask`, `render_copy_command_masked`, `SECRET_MASK`, `SlotState::to_slot_argv_masked` (the old `to_slot_argv` now thin-delegates); `RunResult` gains a mask field (the runner layer stays mask-oblivious — `spawn_and_capture` attaches the assembly-time mask). No clap flag / secret-bit / schema_mirror / manual / toolkit-pin change.
- **Anti-split-brain pin (T-A3):** every state where a token is masked also gates the run-confirm modal (`mask.any() ⟹ should_confirm_run`) — a secret can never render masked while the run skips the confirm. The safe asymmetry (a greyed `*-stdin` toggle confirms but emits no token) is documented, not falsely asserted.
- Tests: `tests/secret_mask_preview_v0_39_0.rs` (11; per-source mask correctness, masked-render-hides / real-render-reveals, dangerous-direction, preview string — composite + slot RED-proven via scratch-revert). Second of the GUI secret-exposure cluster; Item 3 (paste-warn wiring) is v0.40.0. SPEC + R0 ×3 + impl review: `design/SPEC_gui_v0_39_0_mask_preview_paste_warn.md`, `design/agent-reports/gui-v0-39-0-mask-{paste-warn-r0-round1,r0-round2,r0-round3,impl}-review.md`.

## mnemonic-gui [0.38.0] — 2026-06-10

**SemVer-MINOR — secret-bearing slot values render masked, and zeroize on row removal.**

- The SlotEditor's value field rendered every subkey in plaintext (`slot_editor.rs` branched only on the Path hint). Secret-bearing subkeys (Phrase / Seedqr / Entropy / Ms1 / Wif / Xprv) now render as masked password fields (`.password(true)`, gated on `is_secret_bearing()` FIRST — Path is never secret, so masking never combines with the path hint). Watch-only subkeys (Xpub / MasterXpub / Fingerprint / Path) are unchanged.
- Removing a slot row now zeroizes a secret-bearing value first (`SlotRow::zeroize_if_secret` + a free `remove_row` seam) — previously the plain `String` was dropped without scrubbing. Best-effort (current heap buffer only; the allocator-residue limit is the same one `SecretLineEdit` documents). Secret slot values already never persisted (`redact_for_persistence` drops secret-subkey rows) — this is the render-side + in-memory residue half.
- **Split-brain pin:** the new render/zeroize gate (`is_secret_bearing()`) and the persistence gate (the toolkit-imported `SECRET_SLOT_SUBKEYS`) are now asserted EQUAL for all 10 `SlotSubkey` variants (T3) — no prior test pinned them across all variants (the closest omitted Seedqr+Ms1), so a future variant could have rendered plaintext while being persist-redacted.
- Tests: `tests/slot_secret_mask_v0_38_0.rs` (T1 zeroize-on-remove, T2 kittest `Role::PasswordInput` positive+negative — verified RED without the mask, T3 the split-brain pin). First of the GUI secret-exposure cluster (preview/copy/modal masking + paste-warn wiring follow). Resolves `slot-secret-values-rendered-unmasked`. SPEC + R0 ×2: `design/SPEC_gui_v0_38_0_slot_secret_mask.md`, `design/agent-reports/gui-v0-38-0-slot-mask-r0-round{1,2}-review.md`.

## mnemonic-gui [0.37.0] — 2026-06-10

**SemVer-MINOR — the suppressed `*-stdin` secret toggles render disabled (greyed), so the dead checkbox isn't a lie.**

- The 6 `*-stdin` secret toggle names (24 sites: `--passphrase-stdin`, `--secret-stdin`, `--decrypt-password-stdin`, `--bip38-passphrase-stdin`, `--phrase-stdin`, `--ms1-stdin`) rendered as live checkboxes whose checked state never reached argv (the GUI runner has no stdin channel to feed them — `assemble_argv`'s secret branch suppresses them). A user could check a control that did nothing. Per the user's decision (grey out, not emit), `render_with_dispatch` now renders these disabled with a tooltip ("stdin toggles can't be driven from the GUI — type the value in the inline field, or run the CLI directly").
- **Predicate-mirror, no drift:** the grey-out condition (`flag_is_secret && FlagKind::Boolean`) is EXACTLY the assembler's suppressed set — verified by a converse-closure invariant test that fails RED if any future secret non-Text/non-Composite flag (e.g. a secret `Path`) is added that would be suppressed but not greyed. No state.values writeback (early return), so the flag stays absent from argv.
- Tests: `tests/greyout_stdin_toggles_v0_37_0.rs` — T1 (predicate==suppression across all 4 schemas + the converse-closure), T2 (kittest: the `--passphrase-stdin` checkbox renders disabled; verified RED without the branch). No schema/secret-bit change → `schema_mirror` + drift gates byte-unaffected; `assemble_argv` byte-identical. Resolves `boolean-stdin-secret-toggles-never-emit`. SPEC + R0: `design/SPEC_gui_v0_37_0_greyout_stdin_toggles.md`, `design/agent-reports/gui-v0-37-0-greyout-r0-round1-review.md`.

## mnemonic-gui [0.36.0] — 2026-06-10

**SemVer-MINOR — debounced autosave + atomic `state.json` writes (closes v0.35.0's two recorded gaps: crash session-loss + signal-torn writes).**

- **Atomic `save()`:** writes a per-PID sibling temp (`state.json.<pid>.tmp`) then `fs::rename`s over the destination. The PID suffix is load-bearing — a shared fixed-name temp lets two instances interleave writes and atomically install TORN content (the rename is atomic, the bytes aren't), which the malformed→`.bak` recovery would then convert into silent session resets; per-process names reduce two-instance contention to plain last-writer-wins. `fs::rename` replace-on-existing is the documented std contract on both Unix and Windows — no remove-then-rename fallback (it would recreate a destination-absent window). Power loss before the rename leaves the old file intact; the `.bak` leg recovers a torn post-rename file.
- **Change-gated autosave every ~30 s:** new `persistence::save_if_changed` serializes the redacted state once and skips byte-identical content (debounce-by-content, zero dirty-flag plumbing; correctness rides the `BTreeMap` fields' deterministic serialization — do not refactor them to `HashMap`); the cache updates only after a successful write so failures retry next interval. The timer rides `update()` after the geometry snapshot (the 1 Hz keepalive guarantees evaluation even when idle); the construction reuses the borrow-side `build_persisted_state()` extraction (never `mem::take` — the v0.35.0 invariants and their comments move verbatim); the final `on_exit` save stays unconditional with the load-bearing save-then-zeroize order untouched.
- Tests: `tests/persistence_autosave_v0_36_0.rs` (4 cells, TDD red-first: PID-temp consumption + no-stray-siblings, rename-over-existing, write/skip/write-on-change with the deleted-file no-recreate pin, failed-write-does-not-poison-the-cache). Resolves `gui-persistence-autosave-debounce`. SPEC + R0 ×3 + impl review: `design/SPEC_gui_v0_36_0_autosave_atomic.md`, `design/agent-reports/gui-v0-36-0-autosave-*.md`.

## mnemonic-gui [0.35.0] — 2026-06-10

**SemVer-MINOR — Phase-8 persistence WIRED: session restore via `state.json` (window geometry, tab/subcommand selections, output toggles, non-secret form values), saved on exit.**

- The feature-complete persistence module (built Phase 8, hardened v0.31.1→v0.34.0, previously ZERO callers) is wired into the app lifecycle per the converged §10 design: `main()` loads `state.json` before `run_native` (restored geometry seeds the `ViewportBuilder`); `new()` restores tab (validated + availability-fallback via the new `CliTab::from_bin_name`), per-tab subcommand (schema-validated, fallback to defaults — the new lib `persistence::restore_selections` helper), the form-state map (direct move; the demo seed applies only when its key is absent), and the 3 output toggles; `update()` snapshots geometry per frame (`Some`-guarded — egui sets the rects `None` while minimized and the keepalive thread keeps frames firing); `on_exit()` saves FIRST then runs the zeroize sweep (order is LOAD-BEARING: the sweep blanks every string-bearing value, not just secrets) with the `PersistedState` built borrow-side via `redact_for_persistence` (NOT `mem::take`, which would silently no-op the sweep).
- Robustness: a malformed `state.json` is now renamed `.json.bak` like a version mismatch (corrupt files preserved for diagnosis — also gracefully covers a signal-torn write); `MNEMONIC_GUI_STATE_PATH` overrides the path (documented; also the test seam — env-mutating cells isolated to a dedicated test binary); state path resolved ONCE and stored. Restored fresh-start toggles fixed against the `Default`-vs-serde-default trap (`unwrap_or_default` would have flipped them off).
- Secrets: nothing changes — `secret_widgets` is `#[serde(skip)]` (cannot round-trip, by type), and the end-to-end cell re-pins it at the wiring layer. Stale flag names in restored values are inert (schema-driven render/argv); stale tab/subcommand fall back safely.
- Tests: `tests/persistence_wiring_v0_35_0.rs` (10 cells: from_bin_name, restore validation ×5, `.bak`-on-malformed (RED-first ×1 + 2 symmetry/missing-file re-pins), end-to-end six-group round-trip + secret non-survival) + `tests/persistence_env_seam.rs` (the sole env-mutating cell). Resolves `persistence-unwired-redaction-never-runs`. SPEC + R0 ×2 + impl review: `design/SPEC_gui_v0_35_0_persistence_wiring.md`, `design/agent-reports/gui-v0-35-0-persistence-wiring-*.md`; recon `cycle-prep-recon-phase8-persistence-wiring.md`.

## mnemonic-gui [0.34.0] — 2026-06-10

**SemVer-MINOR — persistence-redaction hardening (audit I5 + I6): secret POSITIONALS never persist (by type) and the tree persist walk flips to a positive extended-public allowlist.**

- **`PositionalArgSchema.secret: bool`** (+ all 20 literal sites; census: exactly 5 secret, all ms.rs — `inspect`/`decode`/`verify`/`derive` bare `ms1` + `combine shares` — pinned by a frozen non-circular census cell). Secret positionals render as per-row masked `SecretLineEdit`s stored under the `secret_widgets["positional:<name>"]` reserved key (`#[serde(skip)]` — never-persist holds by TYPE; the `positional:` prefix cannot collide with `--`-prefixed flag keys), with the v0.31.1 add/remove row chrome for the repeating `shares`. The assembler emits them at argv end from the widget rows; stale `state.positionals` content is ignored for them. `should_confirm_run` gains a secret-positional loop. NEW INVARIANT: `has_positional` is permanently false for secret positionals (its only two callers are the non-secret md template/phrases conditionals — verified).
- **Redaction belt:** `redact_for_persistence` now drops ALL `state.positionals` content — the layer has no subcommand context, so the belt is unconditional/fail-closed (non-secret positionals are cheap re-pastes; persistence is still unwired and no `state.json` exists in the wild — no schema-version bump needed). Resolves `positional-secrets-not-redacted-at-persist` (audit I5).
- **Tree persist walk: deny-list → POSITIVE allowlist.** `blank_xprv_keys` (xprv-prefix-only — WIF / raw-hex private keys survived in cleartext) is replaced by `blank_non_extended_public_keys`: a key/keys entry survives persist ONLY if origin-stripped it starts with one of the 10 SLIP-132 extended-public prefixes (`xpub/tpub/ypub/Ypub/zpub/Zpub/upub/Upub/vpub/Vpub` — full 4-byte literals: a bare "`pub` at 1..4" probe would keep `Kpub…`-form WIFs). Documented fail-closed cost: raw-hex PUBLIC keys (shape-indistinguishable from hex private keys; no `from_str` backstop on this path) blank too. `is_xprv_like` stays for the render-side amber hint only. Resolves audit I6 `tree-wif-hex-privkey-in-key-fields-unredacted`.
- **Doc corrections:** the `SubcommandSchema.positional_args` doc claimed "mnemonic-toolkit's subcommands have zero positionals" — FALSE: the v0.53.1 `gui-schema` emits positionals for 7 subcommands, 6 secret-capable (everything except `decode-address`); this hand schema deliberately mirrors only `decode-address`. Filed `toolkit-secret-capable-positionals-unmirrored`.
- Tests: `tests/persist_redaction_v0_34_0.rs` (8 cells, TDD-red-first: redaction belt + serialized-absence, widget-row emission/row-order/blank-rows, stale-positional no-emit, non-secret path regression, run-confirm, frozen census, 14-row allowlist table incl. the `Kpub…` false-accept class). SPEC + R0 ×2 + impl review: `design/SPEC_gui_v0_34_0_persist_redaction_hardening.md`, `design/agent-reports/gui-v0-34-0-persist-redaction-*.md`.

## mnemonic-gui [0.33.0] — 2026-06-10

**SemVer-MINOR — toolkit pin v0.52.0 → v0.53.1 + the master-phrase secret flips (audit I4 GUI half): `xpub-search --phrase` finally renders MASKED with run-confirm.**

- **Toolkit pin bump v0.52.0 → v0.53.1** (the 6 lockstep sites: Cargo.toml + Cargo.lock + `pinned-upstream.toml` + README install line + `pinned_version` banner + module-doc). The bump carries toolkit v0.53.0 (multisig mk1 csi slot-unique — card bytes only, no schema surface) + v0.53.1 (the secret classifications). Measured pre-edit: the only gui-schema delta v0.52.0 → v0.53.1 is the 9 secret bits below; flag-NAME/conditional/archetype gates all green.
- **9 `FlagSchema.secret` flips** (`src/schema/mnemonic.rs`): `--phrase` / `--phrase-stdin` / `--ms1-stdin` × the three xpub-search modes (`path-of-xpub`, `account-of-descriptor`, `passphrase-of-xpub`). A raw master BIP-39 phrase typed into the GUI now renders as a masked `SecretLineEdit` with exit-zeroize, triggers the run-confirm modal, and the two stdin toggles join the redaction union. Resolves `xpub-search-inline-phrase-not-secret-classified` (= audit I4's mnemonic.rs half; toolkit source-of-truth fixed in v0.53.1).
- **`ms repair --ms1` → `secret: true` by deliberate GUI-side override** (`src/schema/ms.rs`): the to-be-repaired ms1 is master-secret material (BCH-corrupted BIP-39 entropy) — the lone false twin of the 8-site `--ms1` census. No automated gate covers ms.rs secret bits and ms-cli has no gui-schema surface to mirror, so the override is recorded at the site + pinned by `tests/secret_flips_v0_33_0.rs::t1`. Resolves `ms-repair-ms1-not-secret-classified` (= audit I4's ms.rs half).
- **Boolean stdin-toggle census 18 → 24** (`boolean-stdin-secret-toggles-never-emit`): the flipped `--phrase-stdin` ×3 / `--ms1-stdin` ×3 move from generic-checkbox emission into the assembler's secret-Boolean suppression — deliberate (the GUI runner has no stdin feed; a checked toggle previously produced a CLI that hangs awaiting stdin). The no-emit mechanism is pinned for the first time (`t2`).
- **Tests:** new `tests/secret_flips_v0_33_0.rs` (override pin + stdin-toggle no-emit + tri-mode `--phrase` secrecy); the 3 `xpub_search_widgets` argv cells converted to seed `secret_widgets` (the live form's routing — a values-synthesized Text-secret emits nothing by design) while KEEPING their `--phrase` emission asserts. The secret-drift gate goes green at the bumped pin (it was the forcing function: RED in both directions on exactly the 9 pairs).
- SPEC + R0 reviews: `design/SPEC_gui_v0_33_0_secret_flips_pin_bump.md`, `design/agent-reports/gui-v0-33-0-secret-flips-r0-round{1,2}-review.md`.

## mnemonic-gui [0.32.0] — 2026-06-10

**SemVer-MINOR — the recursive node-tree builder for `build-descriptor` (the wizard's tree stage): hand-build a miniscript policy tree node-by-node over the FULL 17-kind grammar, Validate it against the live binary with node-addressed diagnostic highlighting, and round-trip archetype presets into the tree via `--emit-spec`. NO toolkit pin change (stays `v0.52.0`) and NO `schema_mirror` delta (zero new flags — the tree is a GUI-side composition surface over the existing `--spec -` stdin contract).**

- **The node-tree model (`src/form/tree_model.rs` + `src/schema/nodes.rs`, library).** `NODE_KIND_SPECS`: the full 17-kind grammar (kind + payload shape + arity) transcribed from the v0.52.0 binary's `--spec-schema` `nodes` array, ORDER included (it is the kind-dropdown order). `TreeNode` is a WIDE node (every payload field coexists; switching kind preserves-and-flags rather than destroys) with `to_spec_json` / `from_spec_json` serializers projecting the active-kind fields + the in-arity child prefix; surplus children persist but never emit, and the render layer flags them amber ("surplus — will not emit" — the impl-review I1 cell pins both the flagged leg and the in-arity-silent leg). `TreeState` rides `FormState.tree` (persisted; `next_id` bookkeeping via the `import_root`/`recompute_next_id` invariant), with `diagnostics`/`validate_ok`/`strip` all `#[serde(skip)]` transient (wire-absence pinned by token, `strip` included — impl-review M3). Depth is capped (`MAX_TREE_DEPTH`) with an amber strip refusal, never a panic. **Persisted trees are xprv-redacted:** `redacted_for_persistence` blanks every `is_xprv_like` `key`/`keys[i]` entry (origin-prefix-aware — the toolkit gate's own heuristic; recursive incl. surplus children); hashlock hex digests survive.
- **The three-mode `build-descriptor` form (`src/form/tree_form.rs`, library — `main.rs` only dispatches).** A Generic / Archetype / Tree mode selector (never-destroys: switching modes preserves values, params, AND tree nodes; only the archetype dropdown SELECTION resets on the Generic gesture). Tree mode suppresses exactly the 12 mode-bound flags from argv (`--spec`, `--archetype`, the 9 params, `--emit-spec`) while the 6 mode-independent flags keep emitting; `conditional::build_descriptor` grows the tree arm (2 Disabled + 10 Hidden). Recursive node render: per-node kind ComboBox routing through `set_kind` (arity padding + the depth cap), payload widgets by shape, per-child remove (collect-then-apply), collapse/expand in egui memory (does NOT clear diagnostics). Every structural/payload edit routes through the `mark_dirty` chokepoint, clearing stale Validate results.
- **Validate (the live gate, in-form).** Fixed argv `build-descriptor --spec - --json` + the user's `--allow` rows passed through, spec piped via the new **`runner::run_with_stdin`** (the runner's first stdin channel; `run` delegates). The response parser is **descriptor-first — an accepted SPEC deviation:** the success envelope ALSO carries `"diagnostics": []` (probed against v0.52.0), so the `descriptor` key discriminates, not the diagnostics array. Node-addressed diagnostics (`root.or_d[1]`-style paths) tint the matching node red and render the message under it; unmatched paths (the `params` sentinel, version-skew drift) fail-soft to the global error strip — never dropped, never a panic; non-envelope failures route stderr to the strip; the `--allow` override banner (stderr on exit 0) strips too. Completeness gates Validate/Run/Copy alike (incomplete trees emit nothing).
- **Edit-as-tree (`--emit-spec`, archetype mode → tree).** One click lowers the selected archetype + its param rows to the spec AST via a **purpose-built argv — the second accepted SPEC deviation:** `--archetype` + the declared param rows (schema order) + `--emit-spec` only; the mode-independent flags must NOT ride (`--json`/`--format` clap-conflict with `--emit-spec`, probed). Success imports the AST (`import_root` — id renumbering + the `next_id` invariant) and switches to tree mode; failure stays in archetype mode with the binary's `[param]` diagnostics surfaced in a transient (never-persisted) error label. Filed: `edit-as-tree-overwrites-existing-tree` (a hand-built disabled tree is replaced unconditionally — confirm-on-overwrite posture deferred).
- **POSIX pipeline copy (tree mode).** A paste-runnable one-liner — `printf '%s' '<compact spec JSON>' | mnemonic build-descriptor … --spec -` — shlex-quoted (round-trip pinned byte-exact), carrying the user's mode-independent flags; gated on tree-mode + completeness. The exec cell runs the pasted string through a real `/bin/sh` against the real binary and asserts the descriptor comes back.
- **Three new drift gates (the GUI's standing idiom), incl. THE keystone:** `tests/spec_nodes_mirror.rs` (gate 1 — `NODE_KIND_SPECS` vs the pinned binary's `--spec-schema` `nodes`: kind set + order + payload strings byte-equal, plus refuse-loud pins on BOTH version axes `spec_schema_version == 1` / `supported_doc_schema_version == 1`); `tests/tree_path_parity.rs` (gate 2 — **live path-grammar parity**: the GUI's `child_path`/`key_path`/`node_paths` have no compile-time tether to the toolkit gate's path grammar; 6 planted-diagnostic recipes over all 5 path productions assert every live `node_path` equals the GUI-computed path AND matches a `node_paths()` entry); `tests/tree_round_trip.rs` (gate 3 — round-trip laws over the vendored fixtures + the wide-node projection law + serde/redaction cells). Skip-if-absent discipline throughout; CI exports `MNEMONIC_BIN`.
- **Test hygiene (impl-review folds).** `cell_2_tracing_init_logs_subprocess_spawn` de-flaked without a new dep (resolves `FOLLOWUPS.md::runner-tracing-test-flaky-under-parallel-load`): `set_default` is thread-local but tracing's callsite-interest cache is GLOBAL → `rebuild_interest_cache()` after subscriber install + up-to-3 fresh-subscriber retries (verified 10/10 consecutive `runner_integration` runs + a full-suite run, all green). Also filed: `tree-xprv-heuristic-only-covers-key-fields` (`hex`/`w` free-text fields could carry pasted xprv-like content unredacted — free belt-and-suspenders extension).
- **Coverage:** `tests/tree_form.rs` (22 cells — the mode-mutex argv matrix, Validate argv + parse contracts, selector gestures, kittest render/Validate-flow/edit-clears/depth-cap/surplus-flag cells, Edit-as-tree happy/failure/render-gate, pipeline quoting + real-shell exec), `tree_round_trip.rs` (13), `tree_path_parity.rs` (7), `spec_nodes_mirror.rs` (1), plus `run_with_stdin` unit cells in `src/runner.rs` and the model/grammar unit tests. Full suite green (4 pinned binaries) + clippy clean. Version `v0.31.1` → `v0.32.0` + README self-install pin. Audit trail: `design/SPEC_gui_v0_32_0_node_tree_builder.md` + `design/agent-reports/gui-v0_32_0-node-tree-r0-r{1,2}-review.md`.

## mnemonic-gui [0.31.1] — 2026-06-10

**SemVer-PATCH — repeating-secret flags reach argv (per-row `SecretLineEdit`). Resolves `FOLLOWUPS.md::repeating-secret-flags-never-reach-argv` with the fix direction INVERTED vs the entry** (routing secrets through `state.values` would have persisted seed material; the type-level never-persist invariant of `secret_widgets` is the safe rail). No flag-name change → no `schema_mirror` delta; no toolkit pin change.

- **THE bug (live, 4 sites):** secret + repeating + Text flags (`--ms1` on verify-bundle/import-wallet; `--share` on slip39-combine/ms-shares-combine, both **required**) rendered ONE `SecretLineEdit` into `state.secret_widgets` while `assemble_argv`'s repeating-secret arm read rows from `state.values` — a source the widget never wrote — so **live forms emitted NOTHING** for these flags (masked by cells that synthesized `state.values`). Fix: `FormState.secret_widgets` becomes **`BTreeMap<String, Vec<SecretLineEdit>>`** (scalar secrets = the 1-element vec, byte-identical behavior) and the assembler reads the per-row vec. **Lib-API note: this is a `pub` field TYPE change — a library-API break** (the crate is app-first; no external consumers known). The widget secret branch splits on `flag.repeating`: repeating secrets mirror the v0.30.0 multi-row UX (header label + `?` + required marker + "+ add" appending an empty row; per-row masked `TextEdit` + per-row `✕` collect-then-apply; per-frame required-zero-rows seed — `--share` seeds one row, optional `--ms1` seeds none; removing the last required row respawns it). Row order = vec order = argv order. Empty rows emit nothing (assembler-side guard).
- **Assembler secret branch is now KIND-GATED, mirroring the widget dispatch** (`flag_is_secret` is kind-blind): Text → the `secret_widgets` vec (unconditional `continue` — a values-synthesized Text-secret entry is a DEAD path); NodeValueComposite (seed-xor-combine `--share`) → falls through to the generic values paths (unchanged, the working counter-example); Boolean `*-stdin` secrets → `continue`, preserving the pre-existing no-emit (now recorded: FOLLOWUP `boolean-stdin-secret-toggles-never-emit`). The false v0.3 fold comment (values-routing intent + "paste-warn modal still fires" — the modal predicate exists but is not wired live) is rewritten as a supersession note. `FormState::has_value` gets per-row semantics (`rows.iter().any(|w| !w.is_empty())` — the silent `Vec::is_empty` inversion would have fired run-confirm on every blank required `--share` row); `zeroize_form_state` sweeps `values_mut().flatten()`.
- **Belt-and-suspenders persistence redaction (`secrets::schema_secret_flag_names()`):** `redact_for_persistence` additionally drops any `values` entry whose flag NAME is `secret: true` anywhere across the 4 CLI schemas (field-extracted union ∪ `SECRET_FLAG_NAMES`) — a name-level net closing the future-drift class. **Two LIVE plaintext-persistence leaks incidentally closed** via cross-CLI name collisions: (1) the three xpub-search `--phrase` (inline master BIP-39 phrase, `secret: false`) values entries no longer persist to `state.json`; (2) `ms repair --ms1` (master-secret material, `secret: false`) likewise. The underlying mis-classifications are filed: `xpub-search-inline-phrase-not-secret-classified`, `ms-repair-ms1-not-secret-classified`; the adjacent codex32 combine `shares` POSITIONAL leak (outside the name net, pre-existing) is filed as `positional-secrets-not-redacted-at-persist`. Deliberate side effect: the 5 Boolean `secret: true` `*-stdin` toggles join the union, so their persisted checkbox state resets across restarts (accepted — the toggles carry no secret material and a stale-persisted stdin toggle is a foot-gun).
- **Coverage:** new `tests/repeating_secret_rows.rs` (8 cells) — THE live-path bug cell drives the REAL widget via kittest `focus()`+`type_text()` into the masked rows (first in-repo use; egui registers password TextEdits as `Role::PasswordInput`) and asserts `--ms1 v1 --ms1 v2` in row order; the slip39 `--share` required-seed twin; required-row respawn; blank-row suppression; the values-synthesized dead-path cell (emits nothing + redacts at persist); the two §3 drift tests (every `secret: true` flag name redacts a dummy entry; union ⊇ {`--ms1`, `--share`} ∪ `SECRET_FLAG_NAMES`); scalar `--passphrase` live-typing regression. 3 cells migrated to the vec source (`cell_import_wallet_repeating_ms1_argv`, `cell_import_wallet_env_sentinel_literal_emission`, `cell_v0_3_slip39_combine_argv_assembles`); `cell_v0_3_seed_xor_combine_argv_assembles` KEPT unchanged as the NodeValueComposite counter-example pin; 8 mechanical `insert(name, vec![widget])` migrations (the `tests/secrets.rs` empty-widget negative migrates FAITHFULLY as `vec![SecretLineEdit::new()]` — the has_value net). Full suite green (4 pinned binaries) + clippy clean. Version `v0.31.0` → `v0.31.1` + README self-install pin. Audit trail: `design/SPEC_gui_v0_31_1_repeating_secrets.md` + `design/agent-reports/gui-v0_31_1-repeating-secrets-r0-r{1,2,3,4}-review.md`.

## mnemonic-gui [0.31.0] — 2026-06-09

**SemVer-MINOR — data-driven archetype param forms for `build-descriptor` (the wizard, archetype-forms stage). NO toolkit pin change** (the `archetypes` schema section shipped in toolkit `v0.51.0`; the `v0.52.0` pin is already past it) **and NO `schema_mirror` delta** (zero new flags — this cycle consumes surfaces that already exist).

- **Schema-driven archetype param form (`src/form/archetype_form.rs`, library).** Selecting a preset in the `--archetype` dropdown REPLACES the generic flag grid (for the 9 param flags + `--spec`) with a form rendering ONLY the selected archetype's parameters, in schema order, with the archetype's `summary` line directly under the dropdown. ParamKind → widget map (all v0.30.0 machinery): repeatable `key` → the repeating-row widget with a `(min N)` header annotation; archetype-NON-repeatable `key` → a single Text row, OR — when >1 row was carried over from another archetype — the repeating widget with "+ add" SUPPRESSED and an `(exactly 1)` annotation, so surplus rows stay visible/removable and **what emits is always what renders** (R0-r1 C1); `threshold` → Number whose `max` binds to the LIVE paired-key row count via the new `NumberMax::FromRowCount(&'static str)` (ALL rows incl. empty count; floored `.max(1)`; bespoke-synthesized `FlagSchema` only — the static entries keep `Static(20)`); `blocks`/`absolute_locktime` → the static Number widgets as-is; `hex_digest` → Text + a non-blocking `⚠ expected 64 hex chars` hint. The threshold↔key pairing is the static `paired_key_flag` fn (`--threshold`→`--key`, `--recovery-threshold`→`--recovery-key`), unit-tested against every archetype. `main.rs` only dispatches (the SlotEditor precedent): a name-set `continue` skips the 9 params + `--spec` in the generic loop (NOT `Visibility::Hidden` — declared params must emit); the 8 mode-independent flags (`--archetype`, `--spec-schema`, `--emit-spec`, `--allow`, `--format`, `--network`, `--json`, `--no-auto-repair`) keep their generic widgets. Deselecting ("(none)") restores the v0.30.0 generic form; rows of non-selected archetypes are left intact (data preservation).
- **Static mirror + drift gate (the GUI's standing idiom).** New `src/schema/archetypes.rs` (`ARCHETYPE_SPECS`: 5 archetypes × `flag`/`kind`/`required`/`repeatable`/`min` + `summary`, transcribed from the v0.52.0 binary's `build-descriptor --spec-schema` `archetypes` section) + new `tests/archetype_schema_mirror.rs` comparing the table **field-by-field including param ORDER** (load-bearing — render order) and `summary` verbatim against the pinned binary (skip-if-absent discipline; CI exports `MNEMONIC_BIN`). Self-consistency units: ids == `ARCHETYPES` minus the `""` sentinel (order included), every param flag ∈ `BUILD_DESCRIPTOR_FLAGS`, `ARCHETYPE_PARAM_FLAGS` == the exact declared-param union, kind-vocabulary pin.
- **Conditional extension (argv stays declarative).** `conditional::build_descriptor`: with a selected archetype, each of the 9 param flags NOT declared by it is `Hidden` (the assembler's established Hidden/Disabled suppression path) — stale rows carried over from another archetype never emit; declared params get NO entry. `--spec` handling UNCHANGED (still `Disabled`; cell_13 still pins it).
- **Widget seam.** `RepeatAnnotation { label, suppress_add }` threads into the repeating header (`Option`, `None` = v0.30.0 behavior byte-unchanged); `render_repeating` → `pub(crate)`; `FlagKind` gains `Clone, Copy`, `FlagSchema` gains `Clone` (bespoke per-mode synthesis off the static entries).
- **Coverage.** `tests/archetype_form.rs` (13 cells): per-archetype all-9-params argv cells (only the declared set emits; mode-independent flags keep emitting), kofn happy-path exact argv, `FromRowCount` resolve cell (3→2→0-rows floor + other-flag isolation), kittest mode-switch round-trip via the LIB seam (summary + 4 params render; deselect restores generic; `--key` rows survive), the C1 tiered→kofn switch cell (both surplus rows render + emit, add suppressed, removal restores the scalar arm), mode-independent visibility, threshold clamp-on-render (stored 5 clamps to 2 with 2 key rows), hex-digest hint, pairing unit. Version `v0.30.0` → `v0.31.0` + README self-install pin. Audit trail: `design/SPEC_gui_v0_31_0_archetype_forms.md` + `design/agent-reports/gui-v0_31_0-archetype-forms-r0-r{1,2}-review.md`.

## mnemonic-gui [0.30.0] — 2026-06-09

**SemVer-MINOR — bump the toolkit pin `v0.50.0` → `v0.52.0`, surface the 12 `build-descriptor` preset flags, and ship the generic repeating-row widget for non-secret repeating flags.**

- **`build-descriptor` presets + `--allow` surfaced (the capability addition).** toolkit `v0.51.0`/`v0.52.0` shipped descriptor-builder Release B: 5 curated archetype presets (`--archetype` + 10 parameter flags) and the reviewed sanity-rule opt-out `--allow`. `BUILD_DESCRIPTOR_FLAGS` grows 6 → 18 flags, closing the measured `schema_mirror` drift exactly (`--after --allow --archetype --emit-spec --final-key --hash --key --older --recovery-key --recovery-older --recovery-threshold --threshold`; zero drift on every other subcommand). New value-enum consts `ARCHETYPES` + `ALLOW_RULES`, both pinned **byte-equal to the v0.52.0 binary's possible-values** by `tests/build_descriptor_schema.rs` (`schema_mirror` gates flag NAMES only — Dropdown values are otherwise ungated). `--archetype` carries a GUI-side `""` UNSET sentinel (`ARCHETYPES[0]` + `default_value: Some("")`, displayed as **"(none)"**) so the seeded default form emits no `--archetype` and the archetype↔spec mutex never deadlocks; `--key`/`--recovery-key` are repeating Text (row order = argv order = quorum order); `--allow` is a repeating Dropdown (the `convert --to` precedent) whose added-untouched rows emit **nothing** (accidental emission of an allowance would be a funds-safety opt-out).
- **Generic repeating-row widget (non-secret).** Pre-v0.30.0 the form rendered at most ONE row per flag name, capping every repeating flag (`--md1`, `--cosigner`, `--to`, `--group`, `--add-path`, `--target-address`, and the new `--key`/`--recovery-key`/`--allow`) at a single value from the live form even though `assemble_argv` already emitted N rows. `widget::render_repeating` now renders a header (label + `?` help icon + required marker + "+ add") regardless of row count, one kind-appropriate widget per `state.values` row with a per-row remove button (collect-then-apply), and per-row egui ID salts (`("flag_dropdown", flag.name, row_idx)` — the v0.1.1 popup-state-leak class; the scalar path's salts are byte-unchanged). Seed rule: a REQUIRED repeating flag observing zero rows seeds one per frame via `default_flag_value_for_flag` (convert `--to` keeps seeding `phrase` — the default convert form stays runnable; removing the last required row respawns it, intended); optional repeating flags seed nothing. "+ add" seeds `Text("")` / `Dropdown("")` (never `opts[0]`). The Dropdown render arm maps the `""` option/value to the display-only label `"(none)"` (stored value stays `""`). Coverage: `tests/repeating_rows.rs` (10 cells, state-level + kittest UI-path incl. the popup "(none)" row and the required-row respawn).
- **Archetype↔spec mutex projected (`conditional::build_descriptor`).** `--archetype` non-empty → `--spec` Disabled; `--spec` non-empty → `--archetype` Disabled; re-selecting "(none)" round-trips `--spec` back to enabled (FormState persists per subcommand with no reset affordance). The OTHER preset clap edges (10 `requires = "archetype"` params, `--emit-spec` `conflicts_with_all`) stay deliberately **UN-projected** — recorded decision: the CLI is the gate, and the A2 archetype-forms wizard (v0.31.0) supersedes the generic form as the preset surface. The toolkit `gui-schema` emits `conditional_rules: []` for build-descriptor, so `gui_schema_conditional_drift` is unaffected (no `SUBCOMMAND_FLOORS` entry). 4 new `conditional_visibility` cells; `build-descriptor` joins the coverage-guard must-have list.
- **Repeating-secret bug FILED, not fixed.** `FOLLOWUPS.md::repeating-secret-flags-never-reach-argv`: secret+repeating+Text flags (`--ms1` ×2, `--share` ×2 — the seed-xor `--share` is NodeValueComposite and unaffected) render into the single `secret_widgets` entry while `assemble_argv` reads repeating secrets from `state.values` → live forms emit NOTHING for them (masked by cells that synthesize `state.values`). Pre-existing; the new repeating widget deliberately keeps the secret branch first/unchanged.
- **Toolkit pin bump `v0.50.0` → `v0.52.0`** (`Cargo.toml` + `Cargo.lock` rev = tag commit `2cad4b7` + `pinned-upstream.toml` `[mnemonic].tag` + `README.md` toolkit install pin + the `pinned_version` action-bar banner + the schema module-doc header — all in lockstep, `pin_coherence` + `readme_pin_coherence` gated). md/ms/mk pins unchanged. Version `v0.29.0` → `v0.30.0` + README self-install pin. Resolves `gui-build-descriptor-presets-pending-pin-bump` (both repos; the entry's "repeating Dropdown is a combination this schema has not used before" claim was wrong — `convert --to` is the live precedent). Audit trail: `design/SPEC_gui_v0_30_0_presets_pin_bump.md` + `design/agent-reports/gui-v0_30_0-presets-pin-bump-r0-r{1,2,3}-review.md`.

## mnemonic-gui [0.29.0] — 2026-06-09

**SemVer-MINOR — bump the toolkit pin `v0.47.3` → `v0.50.0` and surface the new `build-descriptor` subcommand in the schema mirror.**

- **`build-descriptor` surfaced (the capability addition).** toolkit `v0.50.0` shipped the descriptor-builder engine Release A (`mnemonic build-descriptor`: a JSON policy-tree spec → `wsh` descriptor + BIP-388 wallet policy + compare-cost preview + node-addressed diagnostics, with `--spec-schema`). Added `BUILD_FORMATS` + `BUILD_DESCRIPTOR_FLAGS` + the `SubcommandSchema` to `src/schema/mnemonic.rs` (flag-NAME set `{--format, --json, --network, --no-auto-repair, --spec, --spec-schema}`, matching `gui-schema`). `--spec` is modeled `FlagKind::Path { stdio_sentinel: true }` (the `--blob` precedent) — the toolkit `--spec` is a file path / `-` / stdin, **never inline JSON**, so the form must emit a valid path (a `Text` widget would emit raw JSON → ENOENT). The recursive node-tree wizard FORM is a later cycle; this entry yields a basic file-picker `--spec` form (render is sound by construction — Path/Boolean/Dropdown all render on existing forms). Characterization: `tests/build_descriptor_schema.rs` (presence + exact flag set + `--spec` is Path + argv no-panic).
- **Toolkit pin bump `v0.47.3` → `v0.50.0`** (`Cargo.toml` + `Cargo.lock` + `pinned-upstream.toml` `[mnemonic].tag` + `README.md` toolkit install pin + the `pinned_version` action-bar banner + the schema module-doc header — all in lockstep, `pin_coherence` + `readme_pin_coherence` gated). The toolkit releases `v0.47.4`–`v0.50.0` added **no flag-NAME / dropdown value-enum / conditional-rule / secret-projection drift on existing subcommands** (measured: `schema_mirror` GREEN against the v0.50.0 binary *before* the build-descriptor add → zero accumulated drift), so the only schema-content change is the new `build-descriptor` entry. md/ms/mk pins unchanged.
- **`schema_mirror` now validates `build-descriptor`** (6 flags vs the v0.50.0 `gui-schema`). Version `v0.28.0` → `v0.29.0` + README self-install pin. Resolves the toolkit FOLLOWUP `gui-build-descriptor-schema-mirror-pending-pin-bump`. Latent debt tracked in `FOLLOWUPS.md` (`manual-gui-build-descriptor-anchors-pending-pin-bump`): the next `docs/manual-gui` pin bump must add the `mnemonic-build-descriptor[-…]` anchors. Audit trail: `design/SPEC_gui_v0_29_0_build_descriptor.md` + `design/agent-reports/gui-v0_29_0-build-descriptor-r0-round1-review.md`.

## mnemonic-gui [0.28.0] — 2026-06-06

**SemVer-MINOR — bump the toolkit pin `v0.46.2` → `v0.47.3` and fix the `export-wallet --timestamp` default-value drift (resolves `gui-timestamp-default-value-drift-v0.47.3`).**

- **Timestamp default-value fix (the pin-necessitated change).** toolkit `v0.47.3` flipped `export-wallet --timestamp`'s default from `now` → `0` (rescan from genesis). The GUI's hand-maintained schema still declared `default_value: Some("now")`, so the D33 default-suppression (`is_at_default`) would treat an **explicit** `Now` selection as at-default and **drop `--timestamp` from the generated argv** — the toolkit would then apply its new `0` default, silently discarding the user's explicit `now`. Fixed: `src/schema/mnemonic.rs` `--timestamp` `default_value` `"now"` → `"0"` (+ help string). No `is_at_default` change needed — the timestamp widget seeds **Unset** in the default form (`widget.rs`), so the default form emits no `--timestamp` and the toolkit applies `0`; an explicit `Now` now correctly emits `--timestamp now`. Regression guard: `argv_assembler` tests inverted (`d33_timestamp_now_is_emitted_when_default_is_zero`, `cell_3b`).
- **Toolkit pin bump `v0.46.2` → `v0.47.3`** (`Cargo.toml` + `Cargo.lock` + `pinned-upstream.toml` `[mnemonic].tag` + `README.md` toolkit install pin + the `pinned_version` action-bar banner + the schema module-doc header — all in lockstep, `pin_coherence` + `readme_pin_coherence` gated). The toolkit releases `v0.46.3`–`v0.47.3` added **no** flag-NAME / dropdown value-enum / conditional-rule / secret-projection change (measured: `schema_mirror` + `gui_schema_conditional_drift` + `schema_mirror_secret_drift` + `xpub_search_schema_mirror` GREEN against the v0.47.3 binary), so the only schema change is the `default_value` (which `schema_mirror` does not gate). md/ms/mk pins unchanged (current).
- **No GUI `schema_mirror` impact** — `default_value` is not a flag-NAME or value-enum. Version `v0.27.0` → `v0.28.0` + README self-install pin. Audit trail: `design/SPEC_gui_v0_28_0_pin_bump_v0_47_3.md` + `design/agent-reports/gui-v0_28_0-pin-bump-r0-round{1,2}-review.md`.

## mnemonic-gui [0.27.0] — 2026-06-06

**SemVer-MINOR — consume `mnemonic-toolkit-v0.46.2`'s restore `conditional_rules` projection + add a README install-pin coherence guard.** Two follow-ons to the v0.25.0 cycle (both resolve toolkit FOLLOWUPs spawned there).

- **Drift-gate restore's `--from required-unless-md1` rule (slug 1).** Toolkit v0.46.2 now **projects** restore's `--from required_unless_present="md1"` as a `conditional_rule` (`not(flag_present "--md1") → {--from, required}`). The GUI's hand-authored `conditional::restore` fn already emitted exactly that shape, but while pinned to toolkit v0.46.0 (which emitted `conditional_rules: []` for restore) `gui_schema_conditional_drift` **skipped** it — the rule was GUI-authored/ungated. Bumping the pin to v0.46.2 makes the drift gate **exercise** restore (it passes — the fn matches the projection); `("restore", 1)` is added to `SUBCOMMAND_FLOORS` (total floor 34 → 35) so the now-gated rule can't silently vanish. The three now-stale "restore has no arm / emits `[]` / not drift-gated" comments (`src/form/conditional.rs`, `src/schema/mnemonic.rs`, `tests/conditional_visibility.rs`) are rewritten. **No GUI-logic change** — `conditional::restore` already matched. Resolves toolkit FOLLOWUP `gui-schema-restore-required-unless-md1-projection`.
- **README install-pin coherence guard (slug 2).** New pure-logic `tests/readme_pin_coherence.rs` asserts each README `cargo install … --tag <X>` line matches its source of truth — the GUI self-tag against `Cargo.toml` `version`, and the four sibling tags (`mnemonic-toolkit`/`md-cli`/`ms-cli`/`mk-cli`) against `pinned-upstream.toml`. The README block claims "pinned tags match `pinned-upstream.toml`" but nothing enforced it; the pins had drifted 3 versions before v0.25.0 backfilled them. Mirrors `pin_coherence.rs` + the toolkit's `readme_version_current.rs` (proven non-vacuous: RED on a deliberate desync). Resolves toolkit FOLLOWUP `gui-readme-install-pin-coherence-guard`.
- **Pin/version.** Toolkit pin `mnemonic-toolkit-v0.46.0 → v0.46.2` (`Cargo.toml` git-dep + `Cargo.lock` + `pinned-upstream.toml` `[mnemonic].tag`, `pin_coherence` lockstep). **No flag delta v0.46.0→v0.46.2** (v0.46.1 was a pure refactor; v0.46.2 added only the `conditional_rules` projection) → `schema_mirror` is a clean catch-up, no flag/secret/dropdown change. `pinned_version` banner + module-doc → `mnemonic 0.46.2` / `v0.46.2`; README install pins refreshed (GUI self-tag `v0.26.0 → v0.27.0`, toolkit `v0.46.0 → v0.46.2`). Sibling pins (md 0.6.2 / ms 0.7.0 / mk 0.7.0) unchanged. `gui_schema_conditional_drift` + `readme_pin_coherence` + `pin_coherence` + `schema_mirror` + full suite green (4 pinned binaries); clippy clean. The toolkit-side `manual-gui` (pinned `mnemonic-gui-v0.3.0`) is a separate deferred track, untouched.

## mnemonic-gui [0.26.0] — 2026-06-05

**SemVer-MINOR — `schema_mirror` lockstep for `mnemonic-toolkit-v0.46.0`'s `xpub-search passphrase-of-xpub --passphrase-candidates-file`.** Toolkit v0.46.0 added `--passphrase-candidates-file` (candidate-list passphrase scan) to `xpub-search passphrase-of-xpub`. Mirrors the one new flag in `src/schema/mnemonic.rs` `XPUB_SEARCH_PASSPHRASE_OF_XPUB_FLAGS`: a `FlagKind::Path { stdio_sentinel: false }`, **`secret: false`** entry (a PATH, not the secret value — mirrors `--decrypt-password-file`; the file itself holds secret candidates), auto-rendered by the schema-driven path widget. The flag trips the `schema_mirror` / `xpub_search_schema_mirror` flag-NAME-parity gates → MINOR. **No secret-projection delta** (`secret:false` → `SECRET_NODE_TYPES`/`SECRET_SLOT_SUBKEYS` unchanged; `schema_mirror_secret_drift` green) and **no conditional change** (the toolkit `gui-schema` emits `conditional_rules: []` for `passphrase-of-xpub` — the 3-way passphrase `ArgGroup` is not projected; `gui_schema_conditional_drift` unaffected). Toolkit pin `mnemonic-toolkit-v0.44.0 → v0.46.0` (`Cargo.toml` git-dep + `Cargo.lock` + `pinned-upstream.toml` `[mnemonic].tag` in lockstep — `pin_coherence` guard); `pinned_version` banner + module-doc → `mnemonic 0.46.0` / `v0.46.0`; `README.md` install-command pins refreshed (GUI self-tag `v0.25.0 → v0.26.0`, toolkit `v0.44.0 → v0.46.0`). Sibling pins (md 0.6.2 / ms 0.7.0 / mk 0.7.0) unchanged. `schema_mirror` + `xpub_search_schema_mirror` + `pin_coherence` + full suite green (4 pinned binaries); clippy clean. Resolves `mnemonic-toolkit` FOLLOWUP `gui-xpub-search-passphrase-candidates-file-flag-pending-pin-bump`. The toolkit-side `manual-gui` (pinned `mnemonic-gui-v0.3.0`) is a separate deferred track, untouched.

## mnemonic-gui [0.25.0] — 2026-06-05

**SemVer-MINOR — `schema_mirror` lockstep for `mnemonic-toolkit-v0.44.0`'s `mnemonic restore` multisig-cosigner flags.** Toolkit v0.44.0 added two flags to `mnemonic restore` (multisig-cosigner restore: reconstruct a watch-only multisig descriptor from the shared wallet-policy `md1` card) and made `--from` conditionally-required. Mirrors them in `src/schema/mnemonic.rs` `RESTORE_FLAGS`: `--md1` (text, **repeating**, non-secret — the shared wallet-policy md1 card chunk(s)) and `--cosigner` (text, **repeating**, non-secret — `@N=<mk1|xpub>` per-position cross-check assertion); both are watch-only so the only secret-bearing restore flags remain `--passphrase`/`--passphrase-stdin` → **no secret-projection delta** (`SECRET_NODE_TYPES` / `SECRET_SLOT_SUBKEYS` unchanged; `schema_mirror_secret_drift` green). `--from` flips `required: true → false` (toolkit `RestoreArgs.from` is now `Option<String>` with `required_unless_present = "md1"`; the v0.44.0 `gui-schema` emits `--from required:false`). The two new flags trip the `schema_mirror` flag-NAME-parity gate → MINOR. **Conditional-requiredness modeled (`conditional::restore`):** `--from` is marked `Required` while `--md1` is empty, and falls through to optional (own-cosigner cross-check) once `--md1` is supplied — a GUI-authored at-least-one rule (the toolkit `gui-schema` `conditional_rules` projection is a hand-encoded allowlist with no restore arm, so restore emits `conditional_rules: []`; the rule is not drift-gated, same posture as the GUI-authored `repair`/`inspect` at-least-one rules). `restore` `SubcommandSchema.conditional` flips `None → Some(restore)` and joins the `conditional_visibility` coverage-guard allowlist; 2 new `conditional_visibility` cells. Toolkit pin `mnemonic-toolkit-v0.43.0 → v0.44.0` (`Cargo.toml` git-dep + `Cargo.lock` + `pinned-upstream.toml` `[mnemonic].tag` in lockstep — `pin_coherence` guard); the `pinned_version` banner + `src/schema/mnemonic.rs` module-doc bump to `mnemonic 0.44.0` / `v0.44.0`. Sibling pins (md 0.6.2 / ms 0.7.0 / mk 0.7.0) unchanged. `schema_mirror` + `conditional_visibility` + `gui_schema_conditional_drift` + `pin_coherence` + full suite green (4 pinned binaries); clippy clean. Resolves `mnemonic-toolkit` FOLLOWUP `gui-restore-multisig-flags-pending-pin-bump`. Also backfills the two stale `README.md` install-command pins (GUI self-tag `v0.22.0 → v0.25.0`, toolkit `v0.41.0 → v0.44.0`) that had drifted silently since v0.23.0 — the README is ungated (no version-marker guard), so a `gui-readme-install-pin-coherence-guard` FOLLOWUP is filed (the md/ms/mk README pins were already current). The toolkit-side `manual-gui` (pinned `mnemonic-gui-v0.3.0`) is a separate deferred track, untouched.

## mnemonic-gui [0.24.0] — 2026-06-04

**SemVer-MINOR — `schema_mirror` lockstep for `mnemonic-toolkit-v0.43.0`'s new `mnemonic restore` subcommand.** Adds the `restore` `SubcommandSchema` (`RESTORE_FLAGS`) to `src/schema/mnemonic.rs` — 15 flags (14 explicit + the shared global `--no-auto-repair`) mirroring the toolkit v5 `gui-schema` for `restore`: `--from` (text, **required**), `--format` (dropdown `EXPORT_FORMATS`, the 11 export formats), `--template` (dropdown `TEMPLATES`), `--network` (dropdown `NETWORKS`), `--language` (dropdown `LANGUAGES`), `--account` (number, default 0), `--count` (number, default 1), `--expect-fingerprint` (text), `--expect-xpub` (text), `--allow-mismatch` (bool), `--passphrase` (text, **secret**), `--passphrase-stdin` (bool, **secret**), `--output` (path, default `-`), `--json` (bool), and the shared global `--no-auto-repair` (listed via `NO_AUTO_REPAIR_FLAG`, matching every other subcommand). All four reused dropdown value-enum consts (`EXPORT_FORMATS` / `TEMPLATES` / `NETWORKS` / `LANGUAGES`) already exist — no new const introduced. `restore` takes its input via `--from` not slots (`allows_slots: false`) and gui-schema emits `conditional_rules: []` (`conditional: None`). The net-new subcommand trips the `schema_mirror` flag-NAME-parity gate → MINOR (decode-address / verify-message / nostr / silent-payment new-subcommand precedent). The only secret-bearing flags are `--passphrase` / `--passphrase-stdin` — an already-classified secret flag-name pair, so **no secret-projection delta** beyond what `schema_mirror_secret_drift` already enforces (`SECRET_NODE_TYPES` + `SECRET_SLOT_SUBKEYS` unchanged). Toolkit pin `mnemonic-toolkit-v0.42.0 → v0.43.0` (`Cargo.toml` git-dep + `Cargo.lock` + `pinned-upstream.toml` `[mnemonic].tag`, in lockstep — `pin_coherence` guard). `pinned_version` banner + the `src/schema/mnemonic.rs` module-doc header bumped to `mnemonic 0.43.0` / `v0.43.0`. `schema_mirror` + `schema_mirror_secret_drift` + `pin_coherence` green; full suite green; clippy clean.

## mnemonic-gui [0.23.0] — 2026-06-03

**SemVer-MINOR — `schema_mirror` lockstep for `mnemonic-toolkit-v0.42.0`'s new `export-wallet --format descriptor` value.** Adds `"descriptor"` to the `EXPORT_FORMATS` dropdown value-enum in `src/schema/mnemonic.rs` (the `export-wallet --format` picker), mirroring the toolkit's new `CliExportFormat::Descriptor` — a bare canonical multipath `<descriptor>#<BIP-380-checksum>` output (no JSON / wallet-file wrapper), single-sig + multisig, all input paths. New dropdown VALUE on an existing flag → `schema_mirror` value-enum lockstep (MINOR, per the precedent that user-facing dropdown-value additions paired with a toolkit feature ship MINOR). Toolkit pin `mnemonic-toolkit-v0.41.0 → v0.42.0` (`Cargo.toml` git-dep + `Cargo.lock` + `pinned-upstream.toml` `[mnemonic].tag`, in lockstep — `pin_coherence` guard). `pinned_version` banner + the `src/schema/mnemonic.rs` module-doc header bumped to `mnemonic 0.42.0` / `v0.42.0`. No flag NAME / subcommand / secret-projection delta (`SECRET_NODE_TYPES` + `SECRET_SLOT_SUBKEYS` unchanged); the `--format descriptor` output is watch-only public material. `schema_mirror` + `schema_mirror_secret_drift` + `pin_coherence` green; full suite green; clippy clean.

## mnemonic-gui [0.22.0] — 2026-06-03

**SemVer-MINOR — catch-up pin bump across all four CLIs + the prepared ms1 slot-editor picker + the `md repair` schema entry.** Lands the slot-editor `Ms1` picker and the `SECRET_SLOT_SUBKEYS` snapshot `+= "ms1"` (in `src/secrets.rs` / `src/form/slot_editor.rs`), now that the toolkit lib pin reaches `mnemonic-toolkit-v0.41.0` — the picker had been authored ahead of time but was const-assert-blocked (the `v0_3_canonical_fallback` drift guard rejects a snapshot that the pinned toolkit's `secret_taxonomy::SECRET_SLOT_SUBKEYS` doesn't yet contain) until the pin caught up. Carries a **catch-up pin bump across all four CLIs** (`Cargo.toml` toolkit git-dep + `Cargo.lock` + all four `pinned-upstream.toml` tags): mnemonic `v0.38.0 → v0.41.0`, ms `v0.5.0 → v0.7.0`, mk `v0.6.0 → v0.7.0`, md `v0.6.1 → v0.6.2`. This **RESTORES `schema_mirror` to green** — the pins had lagged the hand-maintained schemas since v0.21.3, so against the current upstream binaries CI was effectively red; the pin bump is therefore a **bug-fix**, not just routine maintenance. Adds the `md repair` `SubcommandSchema` to `src/schema/md.rs` (`md repair [--json] <MD1_STRINGS>...`, BCH error-correction) — the sole remaining schema/binary subcommand-coverage gap on the `md` CLI. Introduces a new `tests/pin_coherence.rs` guard that asserts the `Cargo.toml` toolkit pin equals `pinned-upstream.toml`'s `[mnemonic].tag` (pure-logic, no binary, no network), promoting the prose lockstep invariant to a leading gate. This names and closes the bug class **"schema edits landed ahead of the pins, masked by local-binary `schema_mirror` runs"** — the live `schema_mirror` / `schema_mirror_secret_drift` gates exec a `*_BIN` binary (skipping when absent) and have no knowledge of the declared pins, so a schema-ahead-of-pin drift passes locally against a stale-but-present binary; this class has fired **twice** (the K-of-N v0.40.0 work and the `gui-ms1-slot-subkey-pending-pin-bump` FOLLOWUP). `SECRET_NODE_TYPES` is **unchanged** v0.37.3 → v0.41.0, so only the `SECRET_SLOT_SUBKEYS` snapshot moved (no node-type secret-projection delta). `pinned_version` banners bumped to `mnemonic 0.41.0` / `md 0.6.2` / `mk 0.7.0` (ms already `0.7.0`); README manual-install `--tag` block re-synced to the current pin set so its "match `pinned-upstream.toml`" claim holds again. New-subcommand-in-a-schema → MINOR (per the v0.20.0 silent-payment / v0.21.0 decode-address+verify-message precedent). `schema_mirror` + `schema_mirror_secret_drift` + `pin_coherence` green; full suite green; clippy clean.

## mnemonic-gui [0.21.3] — 2026-05-24

**SemVer-PATCH — schema-mirror lockstep for `mnemonic-toolkit-v0.37.3`'s new `repair --max-subst` flag.** Adds `--max-subst` (Number 0..=4, default 0, non-secret) to `REPAIR_FLAGS` in `src/schema/mnemonic.rs`. The flag lets indel recovery also tolerate up to E substitution (wrong-but-in-place) errors alongside the length-changing indels; a substitution-bearing recovery is surfaced as a VERIFY-ME candidate (toolkit exit 4), not a confident correction. Net-new flag NAME on an existing subcommand → `schema_mirror` lockstep (PATCH, per the v0.21.2 `--max-indel` precedent). Also de-stales the mirrored `--max-indel` help/comment from "ms1/mk1 only" to "ms1/mk1/md1" (toolkit v0.37.2 added md1 indel; help text is not gated, this is a correctness fix). Toolkit pin `mnemonic-toolkit-v0.37.1 → v0.37.3` (`pinned-upstream.toml` + `Cargo.toml` git-dep + `Cargo.lock`, in lockstep). `pinned_version` banner bumped to `mnemonic 0.37.3`. `schema_mirror` + `schema_mirror_secret_drift` green; full suite green; clippy clean. No cumulative drift — the v0.37.1 → v0.37.3 pin gap was a single flag addition (`--max-subst`); v0.37.2's md1 indel added no flag.

## mnemonic-gui [0.21.2] — 2026-05-24

**SemVer-PATCH — schema-mirror lockstep for `mnemonic-toolkit-v0.37.1`'s new `repair --max-indel` flag.** Adds `--max-indel` (Number 0..=4, default 0, non-secret) to `REPAIR_FLAGS` in `src/schema/mnemonic.rs`. The flag enables indel (insert/delete) recovery for transcription errors that changed the length of an ms1/mk1 chunk. Net-new flag NAME on an existing subcommand → `schema_mirror` lockstep (PATCH, per the v0.19.2 `import-wallet --network` precedent). Toolkit pin `mnemonic-toolkit-v0.36.1 → v0.37.1` (`pinned-upstream.toml` + `Cargo.toml` git-dep + `Cargo.lock`, in lockstep). `pinned_version` banner bumped to `mnemonic 0.37.1`. `schema_mirror` + `schema_mirror_secret_drift` green; full suite green; clippy clean. No cumulative drift — the v0.36.1 → v0.37.1 pin gap was a single flag addition.

## mnemonic-gui [0.21.1] — 2026-05-24

**SemVer-PATCH — schema-mirror lockstep for `mnemonic-toolkit-v0.36.1`'s three new `silent-payment` flags.** Adds to `SILENT_PAYMENT_FLAGS` in `src/schema/mnemonic.rs`: `--change-address` (Boolean, non-secret), `--passphrase` (Text, **secret**), `--passphrase-stdin` (Boolean, **secret**). The two passphrase flags inherit secret-projection from the toolkit's `flag_is_secret` (mask/zeroize/paste-warn). Net-new flag NAMES on an existing subcommand → `schema_mirror` lockstep (PATCH, per the v0.19.2 `import-wallet --network` precedent). Toolkit pin `mnemonic-toolkit-v0.36.0 → v0.36.1` (`pinned-upstream.toml` + `Cargo.toml` git-dep + `Cargo.lock`, in lockstep).

## mnemonic-gui [0.21.0] — 2026-05-23

**SemVer-MINOR — schema-mirror lockstep for `mnemonic-toolkit-v0.36.0`'s two new subcommands `decode-address` + `verify-message`.** Adds both `SubcommandSchema`s to `src/schema/mnemonic.rs`:

- `decode-address`: positional `<address>` + `--json` + global `--no-auto-repair` (the first GUI schema entry with a non-empty `positional_args`).
- `verify-message`: `--address` (text, required), `--format` (dropdown `auto`/`legacy`/`bip322`, default `auto`), `--message`, `--message-file` (path), `--message-stdin`, `--signature` (text, required), `--json`, global `--no-auto-repair`.

Both are public-data operations — **no secret flags**, so no secret-projection delta (`flag_is_secret` unchanged). Net-new subcommands trip the `schema_mirror` flag-NAME gate → MINOR (nostr/silent-payment precedent). Toolkit pin `mnemonic-toolkit-v0.35.0 → v0.36.0` (`pinned-upstream.toml` + `Cargo.toml` git-dep + `Cargo.lock`, in lockstep).

## mnemonic-gui [0.20.0] — 2026-05-23

**SemVer-MINOR — schema-mirror lockstep for `mnemonic-toolkit-v0.35.0`'s new `mnemonic silent-payment` subcommand (BIP-352 receiver address).** Adds the `silent-payment` `SubcommandSchema` to `src/schema/mnemonic.rs`: `--account` (number, hardened ≤ 2³¹−1, default 0), `--json` (bool), `--label` (repeating number, m≥1; m=0 refused), `--network` (dropdown `NETWORKS`, default mainnet), `--no-auto-repair` (global), `--secret` (text, **secret**), `--secret-file` (path), `--secret-stdin` (bool, **secret**). The net-new subcommand trips the `schema_mirror` flag-NAME-parity gate, hence the MINOR bump (matching the nostr/seedqr new-subcommand precedent). Secret projection (`--secret`/`--secret-stdin` masked + zeroized; `--secret-file` plain) inherits from the toolkit's `flag_is_secret`. Toolkit pin `mnemonic-toolkit-v0.34.7 → v0.35.0` (`pinned-upstream.toml` + `Cargo.toml` git-dep, in lockstep).

## mnemonic-gui [0.19.3] — 2026-05-23

**SemVer-PATCH — upstream pin bumps for the m-format argv-hardening rollout.** Bumps the pinned upstreams for the cross-repo `PR_SET_DUMPABLE` argv-hardening cycle: `mnemonic-toolkit-v0.34.6 → v0.34.7`, `descriptor-mnemonic-md-cli-v0.6.0 → v0.6.1`, `ms-cli-v0.4.0 → v0.4.1`, `mk-cli-v0.4.0 → v0.4.2` (the mk pin was a version behind — catch-up to v0.4.2). No schema change: the argv-hardening is process-internal (`prctl`), with no CLI flag/subcommand surface, so the `schema_mirror` gate is unaffected. `pinned-upstream.toml` + `Cargo.toml` git-dep, in lockstep.

## mnemonic-gui [0.19.2] — 2026-05-22

**SemVer-PATCH release — schema-mirror lockstep** for `mnemonic-toolkit-v0.34.6`'s new `import-wallet --network` flag. A net-new clap flag NAME trips the `schema_mirror` flag-NAME-parity gate.

### Lockstep

- Toolkit pin: `mnemonic-toolkit-v0.34.2 → mnemonic-toolkit-v0.34.6` (`pinned-upstream.toml` + `Cargo.toml` git-dep, in lockstep). v0.34.3/v0.34.4/v0.34.5 were toolkit-only (no CLI surface change → no GUI lockstep), so the only schema-mirror delta is `--network` on `import-wallet`.

### Added

- `IMPORT_WALLET_FLAGS`: `--network` (Dropdown `NETWORKS` = mainnet/testnet/signet/regtest) — the toolkit's signet/regtest disambiguation override (re-binds the imported network within the parsed coin-type class). Non-secret.

### Test totals

- All tests passing. Clippy clean. `schema_mirror` (flag-name parity, now incl. `import-wallet --network`) + `schema_mirror_secret_drift` green against the pinned v0.34.6 binary.

### Cycle topology

Cycle 25 — GUI lockstep for toolkit v0.34.6 (`import-wallet --network` signet/regtest override).

---

## mnemonic-gui [0.19.1] — 2026-05-22

**SemVer-PATCH release — schema-mirror lockstep** for `mnemonic-toolkit-v0.34.2`'s two new `mnemonic nostr` flags (`--import`, `--timestamp`). Net-new flag NAMEs trip the `schema_mirror` flag-NAME-parity gate.

### Lockstep

- Toolkit pin: `mnemonic-toolkit-v0.34.0 → mnemonic-toolkit-v0.34.2` (`pinned-upstream.toml` + `Cargo.toml` git-dep tag, in lockstep). v0.34.1 was internal-only (no CLI surface change → no GUI lockstep).

### Added

- `NOSTR_FLAGS`: `--import` (Text — value-valued `readonly`; emits a read-only Bitcoin Core `importdescriptors` recipe; `spending`/`both` are reserved/refused) and `--timestamp` (Text — `importdescriptors` rescan anchor `now`|unix, default `0`). Both non-secret, plain TEXT (toolkit value_parsers, NOT dropdowns).

### Secret-handling

- Neither new flag is secret-bearing: `--import` is a mode selector, `--timestamp` is a rescan anchor. `schema_mirror_secret_drift` confirms parity (toolkit's `flag_is_secret` does not classify either).

### Test totals

- All tests passing. Clippy clean. `schema_mirror` (flag-name parity, now including `nostr --import`/`--timestamp`) + `schema_mirror_secret_drift` both green against the pinned v0.34.2 binary.

### Cycle topology

Cycle 21 — GUI lockstep for toolkit v0.34.2 (`mnemonic nostr --import` read-only importdescriptors).

---

## mnemonic-gui [0.19.0] — 2026-05-22

**SemVer-MINOR release — schema-mirror lockstep** for `mnemonic-toolkit-v0.34.0`'s new `mnemonic nostr` subcommand (Nostr key derivation from BIP-39 seed / secret). A net-new subcommand trips the `schema_mirror` flag-NAME-parity gate. Closes `gui-nostr-schema-mirror`.

### Lockstep

- Toolkit pin: `mnemonic-toolkit-v0.33.2 → mnemonic-toolkit-v0.34.0`.

### Added

- `NOSTR_FLAGS` SubcommandSchema + `nostr` registration. Flags: `--all-script-types` (Boolean), `--json` (Boolean), `--network` (Dropdown mainnet/testnet/signet/regtest, default mainnet), `--no-auto-repair` (global), `--pubkey` (Text), `--script-type` (Text — custom value_parser, NOT a dropdown), `--secret` (Text, **secret**), `--secret-file` (Path), `--secret-stdin` (Boolean, **secret**).

### Secret-handling

- `--secret` + `--secret-stdin` carry `secret: true` (GUI masking + paste-warn/run-confirm + exit-time zeroize). This mirrors the toolkit's `flag_is_secret` classification for `nostr --secret` and `--secret-stdin` (Cycle 20 C1). `--secret-file` is non-secret (its value is a filesystem path); `--pubkey` is non-secret (public key).

### Test totals

- All tests passing; 1 ignored. Clippy clean. `schema_mirror` (flag-name parity, now including `nostr`) + `schema_mirror_secret_drift` (the two new secret flags) both green against the pinned v0.34.0 binary.

### Cycle topology

Cycle 20 C5 — GUI lockstep for toolkit v0.34.0 (`mnemonic nostr` subcommand).

---

## mnemonic-gui [0.18.1] — 2026-05-21

**SemVer-PATCH — schema-mirror lockstep** for `mnemonic-toolkit-v0.33.2`'s new `import-wallet --decrypt-password*` flags (Electrum BIE1 storage-encrypted wallet import, Cycle 19 Phase B). Net-new flag NAMEs on an existing subcommand trip the `schema_mirror` flag-NAME-parity gate. Closes `gui-import-wallet-decrypt-password-mirror`.

### Lockstep

- Toolkit pin: `mnemonic-toolkit-v0.33.1 → mnemonic-toolkit-v0.33.2`.

### Added

- Three flags on the `import-wallet` SubcommandSchema: `--decrypt-password` (Text, **secret**), `--decrypt-password-file` (Path), `--decrypt-password-stdin` (Boolean, **secret**).

### Secret-handling

- `--decrypt-password` + `--decrypt-password-stdin` carry `secret: true` (GUI masking + paste-warn/run-confirm + exit-time zeroize). This mirrors the toolkit's `flag_is_secret`, which has classified these flag names as secret since v0.33.1 — so the `schema_mirror_secret_drift` gate (the v0.3.0–v0.3.2 BIP-39 persistence-leak class) stays green for the new `import-wallet` projection. `--decrypt-password-file` is non-secret (its value is a filesystem path).

### Test totals

- 353 cells passing; 1 ignored. Clippy clean. `schema_mirror` (flag-name parity, now incl. the three import-wallet flags) + `schema_mirror_secret_drift` both green against the pinned v0.33.2 binary.

### Cycle topology

Cycle 19b — GUI lockstep for toolkit v0.33.2 (Electrum BIE1 storage import; completes the Electrum-encryption arc).

---

## mnemonic-gui [0.18.0] — 2026-05-21

**SemVer-MINOR release.** MANDATORY schema-mirror lockstep for `mnemonic-toolkit-v0.33.0`'s NEW `electrum-decrypt` subcommand (decrypt an Electrum field-encrypted secret → plaintext). A new subcommand is a hard `schema_mirror` trip. Closes `gui-electrum-decrypt-subcommand-mirror` FOLLOWUP.

### Lockstep

- Toolkit pin: `mnemonic-toolkit-v0.32.0 → mnemonic-toolkit-v0.33.1`. (The v0.32.1/.2/.3 patches between were test-only / behavior-expansion / `repeating`-cardinality — no flag-NAME or subcommand change — so they required no GUI bump; the schema_mirror gate confirmed zero accumulated flag-name drift across the jump beyond `electrum-decrypt`.)

### Added

- `ELECTRUM_DECRYPT_FLAGS` SubcommandSchema + `electrum-decrypt` registration. Flags: `--ciphertext` (Text, required), `--decrypt-password` (Text, **secret**), `--decrypt-password-file` (Path), `--decrypt-password-stdin` (Boolean, **secret**), `--json-out` (Path), `--no-auto-repair` (global).

### Secret-handling

- `--decrypt-password` + `--decrypt-password-stdin` carry `secret: true` so the GUI masks the password field, fires the paste-warn / run-confirm modals, and zeroize-sweeps the value at exit. This mirrors `mnemonic-toolkit-v0.33.1`'s `flag_is_secret` fix (the v0.33.0 emission omitted them — caught by this lockstep's `schema_mirror_secret_drift` gate, which is exactly the v0.3.0–v0.3.2 BIP-39 persistence-leak class). `--decrypt-password-file` is non-secret (its value is a filesystem path); `--ciphertext` is non-secret (encrypted material, not plaintext).

### Test totals

- 353 cells passing; 1 ignored. Clippy clean. `schema_mirror` (flag-name parity, now including `electrum-decrypt`) + `schema_mirror_secret_drift` (the two new secret password flags) both green against the pinned v0.33.1 binary.

### Cycle topology

Cycle 18b — GUI lockstep for Cycle 18 / toolkit v0.33.0+v0.33.1 (first of the final v0.32+ Electrum pair).

---

## mnemonic-gui [0.17.0] — 2026-05-21

**SemVer-MINOR release.** MANDATORY schema-mirror lockstep for `mnemonic-toolkit-v0.32.0` (CompactSeedQR variant). Closes `gui-seedqr-variant-flag-mirror` FOLLOWUP. `--variant` is a NET-NEW flag NAME on BOTH `mnemonic seedqr encode` AND `mnemonic seedqr decode` — trips the flag-NAME-parity gate on both subcommand schemas.

### Lockstep

- Toolkit pin: `mnemonic-toolkit-v0.31.6 → mnemonic-toolkit-v0.32.0`.

### Added

- `--variant` Dropdown (`["standard", "compact"]`, default `standard`) added to both `SEEDQR_ENCODE_FLAGS` and `SEEDQR_DECODE_FLAGS`. New `SEEDQR_VARIANTS` const.

### Note

No `SECRET_NODE_TYPES` change this cycle (CompactSeedQR added no new NodeType — it reuses the existing `seedqr` slot/node surfaces), so the supply-chain drift gate stayed quiet.

### Test totals

- 353 cells passing; 1 ignored. Clippy clean. schema_mirror green with the new `--variant` on both seedqr subcommands.

### Cycle topology

Cycle 14b — GUI lockstep for Cycle 14 / toolkit v0.32.0 (CompactSeedQR; close of the SeedQR-completion arc).

---

## mnemonic-gui [0.16.2] — 2026-05-21

**SemVer-PATCH release.** MANDATORY schema-mirror lockstep for `mnemonic-toolkit-v0.31.6` (SeedQR `--from` unification). Closes `gui-seedqr-decode-from-flag-mirror` FOLLOWUP. Unlike Cycles 10/12 (value-content additions the schema_mirror gate ignores), v0.31.6 adds a NET-NEW flag NAME (`--from`) to `mnemonic seedqr decode` — this trips the flag-NAME-parity gate.

### Lockstep

- Toolkit pin: `mnemonic-toolkit-v0.31.3 → mnemonic-toolkit-v0.31.6` (cumulative catch-up across v0.31.4 sparrow-regex-hardening + v0.31.5 SeedQR 15/18/21 word-counts + v0.31.6 SeedQR `--from` unification; only v0.31.6 has a GUI-surface change).

### Changed

- `src/schema/mnemonic.rs::SEEDQR_DECODE_FLAGS`: added `--from` flag (`NodeValueComposite(["seedqr"])`, canonical input) + made `--digits` `required: false` (deprecated alias). New `SEEDQR_DECODE_FROM_NODES` const.
- `src/secrets.rs::v0_3_canonical_fallback::SECRET_NODE_TYPES`: snapshot updated to include `"seedqr"` (the toolkit v0.31.6 added it to `SECRET_NODE_TYPES`; the compile-time supply-chain drift gate fired on the pin bump and was acknowledged via snapshot update).
- `tests/secrets.rs::secret_node_types_set_pinned`: expected-set updated to include `"seedqr"`.

### Known gap (deferred)

The `mnemonic convert` GUI form's `--from`/`--to` dropdowns share a single `NODE_TYPES` const; `seedqr` is input-only (valid for `--from`, rejected for `--to`). Adding it to the shared const would wrongly offer `--to seedqr`. Splitting into FROM/TO node lists is deferred (the `convert --from seedqr=` path is reachable via the toolkit CLI directly; the schema_mirror gate is flag-NAME-parity and is NOT affected). No FOLLOWUP filed — revisit if GUI convert-form seedqr-input demand surfaces.

### Test totals

- 353 cells passing; 1 ignored. Clippy clean.

### Cycle topology

Cycle 13b — GUI lockstep for Cycle 13 / toolkit v0.31.6.

---

## mnemonic-gui [0.16.1] — 2026-05-21

**SemVer-PATCH release.** Optional follow-on companion to `mnemonic-toolkit-v0.31.3` (SeedQR slot input). Closes `gui-seedqr-slot-subkey-help-mirror` FOLLOWUP filed at toolkit Cycle 10 close. The toolkit schema_mirror gate compares clap flag-NAME parity NOT value-content, so this bump is non-blocking — but desirable for `seedqr` slot subkey discoverability in the GUI SlotEditor dropdown.

### Lockstep

- Toolkit pin: `mnemonic-toolkit-v0.31.0 → mnemonic-toolkit-v0.31.3`. Cumulative catch-up across v0.31.1 (sparrow taproot multisig descriptor-passthrough; no GUI surface change), v0.31.2 (sparrow taproot singlesig template-mode; no GUI surface change), and v0.31.3 (SeedQR slot input).

### Changed

- `src/form/slot_editor.rs::SlotSubkey` — added `Seedqr` variant at enum position 1 (after Phrase, before Entropy) to mirror the toolkit's enum-position correctness. `ALL` constant + `as_str` + `is_secret_bearing` extended.
- `src/secrets.rs::v0_3_canonical_fallback::SECRET_SLOT_SUBKEYS` — supply-chain drift snapshot updated to `["phrase", "seedqr", "entropy", "xprv", "wif"]` (the compile-time drift gate fired as designed on the toolkit pin bump; acknowledged by snapshot update). Snapshot history docstring extended.
- `tests/secrets.rs::secret_slot_subkeys_set_pinned` — expected-set updated to include `"seedqr"`.

### Test totals

- 353 cells passing; 1 ignored. +1 net assertion (the existing slot_subkey_set_pinned test continues to enforce the explicit set membership).

### Cycle topology

Cycle 10b — GUI mirror for Cycle 10 / toolkit v0.31.3. Both Cycle 10a (toolkit) and 10b (GUI) close their respective FOLLOWUPs in lockstep on 2026-05-21.

---

## mnemonic-gui [0.16.0] — 2026-05-21

**SemVer-MINOR release.** Paired companion to `mnemonic-toolkit-v0.31.0`'s new `--bsms-encryption-token` flag on `mnemonic import-wallet` (BIP-129 encryption envelope decrypt). Skips toolkit `v0.30.1` (PATCH; no clap-surface change).

### Lockstep

- Toolkit pin bumped `mnemonic-toolkit-v0.30.0` → `mnemonic-toolkit-v0.31.0` (skips v0.30.1 since that was no-clap-surface-change PATCH; schema-mirror gate enforces equivalence).
- `pinned-upstream.toml` `[mnemonic].tag` documentary mirror updated.
- `src/schema/mnemonic.rs`: new `FlagSchema` entry for `--bsms-encryption-token` on import-wallet (`FlagKind::Path { stdio_sentinel: true }`; not-required; not-repeating; non-secret-flag-level). Inserted alphabetically BEFORE `--bsms-round1`.

### Cycle context

Cycle 7 of v0.28+ residual FOLLOWUP release plan, executed as 7a (library `bsms_crypto.rs` + recon + opus R0) + 7b (CLI flag + parser integration + opus R0 plan-doc + ship). Both R0 cycles caught critical design issues pre-implementation. Library cross-validated byte-exact against BIP-129 §Test Vectors TV-3 + Coinkite Python ref. Toolkit `mnemonic-toolkit-v0.31.0` (`e2e62ce`) tag landed first; install-pin-check CI green. GUI tag lands second; closure-verification confirms GUI CI's `schema_mirror` gate passes against the new pin.

## mnemonic-gui [0.15.0] — 2026-05-21

**SemVer-MINOR release.** Paired companion to `mnemonic-toolkit-v0.30.0`'s new top-level `mnemonic seedqr` encode/decode subcommand.

### Lockstep

- Toolkit pin bumped `mnemonic-toolkit-v0.29.0` → `mnemonic-toolkit-v0.30.0`.
- `pinned-upstream.toml` `[mnemonic].tag` documentary mirror updated.
- `src/schema/mnemonic.rs`: **two new entries.** `SubcommandSchema { name: "seedqr-encode", ... }` + `SubcommandSchema { name: "seedqr-decode", ... }` placed between `seed-xor-combine` and `slip39-split` per verb-ordering convention (create-side `encode` before recover-side `decode`, matching the seed-xor/slip39 split-before-combine precedent).
  - `seedqr-encode` flags: `--from phrase=<VALUE|->` (NodeValueComposite, required) + `--json-out <PATH>` + `NO_AUTO_REPAIR_FLAG`.
  - `seedqr-decode` flags: `--digits <VALUE|->` (Text, required, secret=true) + `--json-out <PATH>` + `NO_AUTO_REPAIR_FLAG`.

### Cycle context

Cycle 5 of the v0.28+ residual FOLLOWUP release plan. Architectural pivot: original FOLLOWUP slug `wallet-import-jade-seedqr` superseded by vendor-neutral `seedqr-encode-decode-subcommand` (SeedQR is an open SeedSigner spec, not Jade-proprietary). Tracked in toolkit `design/BRAINSTORM_v0_30_0_seedqr.md` + `design/PLAN_mnemonic_toolkit_v0_30_0.md`. Toolkit-first ordering: toolkit `mnemonic-toolkit-v0.30.0` tag landed first (`56dd2b6`, install-pin-check CI green); GUI tag lands second; closure-verification confirms GUI CI's `schema_mirror` gate passes against the new pin.

## mnemonic-gui [0.14.0] — 2026-05-21

**SemVer-MINOR release.** Paired companion to `mnemonic-toolkit-v0.29.0`'s SemVer-minor cliff (xpub-search result tagged-enum conversion + `ImportProvenance::Bsms(Option<_>)` 2-variant split + `error.rs` retroactive alphabetical sort).

### Lockstep

- Toolkit pin bumped `mnemonic-toolkit-v0.28.4` → `mnemonic-toolkit-v0.29.0` (4 toolkit releases captured: v0.28.5 docs + v0.28.6 test-hygiene + v0.28.7 hardening + v0.29.0 SemVer-minor cliff).
- `pinned-upstream.toml` `[mnemonic].tag` documentary mirror updated.
- `src/schema/mnemonic.rs`: **no edit needed.** The clap flag-name surface is byte-identical across all 4 captured toolkit releases (the wire-shape break is serde-output-only). Cycle 4 P0 recon dossier + Phase 6 verification confirmed `gui-schema` JSON byte-identical between v0.28.7 and v0.29.0.

### Downstream wire-shape break (informational; not gated by `schema_mirror`)

The toolkit v0.29.0 xpub-search result types switch from struct → `#[serde(tag = "result", rename_all = "snake_case")]` tagged enums. Consumers of `mnemonic xpub-search --json` output checking `.path === null` (or similar null-on-no-match patterns) break — the `path` / `template` / `account` keys are absent on `no_match` rather than null. The discriminator field name is preserved as `"result"` (`"match"` / `"no_match"`).

**GUI's runtime consumers of xpub-search JSON output have NO automated drift gate** — the `schema_mirror` integration test enforces clap flag-name parity only, not JSON wire-shape. Tracked at toolkit FOLLOWUP `schema-mirror-flag-name-vs-wire-shape-conceptual-clarification` (filed v0.29.0).

### Cycle context

Cycle 4 of the v0.28+ residual FOLLOWUP release plan (Wave 3 SemVer-minor cliff + paired GUI). Tracked in toolkit `design/BRAINSTORM_v0_28_plus_residual_followups.md`. Toolkit-first ordering: toolkit `mnemonic-toolkit-v0.29.0` tag landed first; GUI tag lands second; closure-verification confirms GUI CI's `schema_mirror` gate passes against the new pin.

## mnemonic-gui [0.13.0] — 2026-05-20

Minor release: paired companion to `mnemonic-toolkit-v0.28.4`. Adds the `coldcard-multisig` value to the `export-wallet --format` dropdown via `EXPORT_FORMATS` schema-mirror constant. Closes the asymmetry where `--format coldcard-multisig` was accepted on the import side (already in `IMPORT_WALLET_FORMATS`) but rejected on the export side. The toolkit's new `CliExportFormat::ColdcardMultisig` variant refuses singlesig templates with a pointer to `--format coldcard`; the GUI dropdown shows the value but downstream refusal is the toolkit's responsibility.

### Changed

- `src/schema/mnemonic.rs:60-72` `EXPORT_FORMATS` constant — added `"coldcard-multisig"` between `"coldcard"` and `"jade"`. Total dropdown values: 9 → 10.
- `Cargo.toml` mnemonic-toolkit dep tag: `mnemonic-toolkit-v0.28.0` → `mnemonic-toolkit-v0.28.4` (catches up through v0.28.1/v0.28.2/v0.28.3 — all toolkit-only patches with no GUI lockstep).
- `pinned-upstream.toml` `[mnemonic].tag` documentary mirror: same bump v0.28.0 → v0.28.4.

### Cycle context

Cycle 3 of the A/B/C FOLLOWUP release plan tracked in mnemonic-toolkit's `design/BRAINSTORM_followups_abc_release_plan.md`. Wave 2 first ship; paired with toolkit `mnemonic-toolkit-v0.28.4`.

## mnemonic-gui [0.11.1] — 2026-05-19

### Changed

- **CI workflow triggers extended to release branches.** `build.yml` and `schema-mirror.yml` now run on PRs targeting `master` AND `release/**` (previously only `master`). Eliminates the silent-skip pattern v0.11.0 cycle worked around via `--admin` merges.
- **mnemonic-toolkit pin bump v0.26.0 → v0.27.2.** Catches up to v0.27.0 cross-format wallet conversion (envelope wire-shape replacement) + v0.27.1 PR-#26 fold + v0.27.2 cleanup. GUI envelope-consumer smoke cells added in `tests/cli_envelope_smoke.rs` for shape stability.
- **Schema mirror catch-up for v0.27.x surface additions.** `mnemonic bundle` gains `--import-json` + `--import-json-index`; `mnemonic export-wallet` gains `--bsms-form` + `--from-import-json` + `--from-import-json-index` + `bsms` format option; `mnemonic import-wallet` gains `--bsms-round1` + `--bsms-verify-strict`.

### Closed FOLLOWUPS

- `gui-workflow-trigger-include-release-branches`

## [0.11.0] — 2026-05-18

v0.26.0 cycle lockstep with `mnemonic-toolkit-v0.26.0`. Three-feature
release: adds the `mnemonic import-wallet` SubcommandSchema entry + 8
kittest cells pinning argv-emission contracts for the new BSMS Round-2 /
Bitcoin Core `listdescriptors` ingest surface; four matching
`SubcommandSchema` entries for the toolkit's new `xpub-search` umbrella
(4 modes); and a `compare-cost` SubcommandSchema + mutex helper for the
new wsh-vs-tr per-spending-condition cost comparison subcommand. Schema
stays at v5 — no version bump on the schema envelope itself; only the
`name`-keyed `SUBCOMMANDS` array grows by 6 (1 import-wallet + 4
xpub-search-* + 1 compare-cost).

### Added

- **`SubcommandSchema` entry for `mnemonic import-wallet`** in
  `src/schema/mnemonic.rs`. 7 flags: `--blob` (`Path { stdio_sentinel: true }`,
  required), `--format` (`Dropdown(["bsms", "bitcoin-core"])`),
  `--select-descriptor` (`Text`, free-form to accommodate the
  `N | active-receive | active-change | all` union), `--ms1` (`Text`,
  `secret: true`, `repeating: true`), `--slot` (`Text`, `repeating: true`),
  `--json` (`Boolean`), plus the global `--no-auto-repair` flag. New
  `IMPORT_WALLET_FORMATS` const carries the `--format` dropdown values
  for symmetric clap-derive ↔ schema mirror.

- **8 kittest cells** in `tests/kittest_import_wallet_form.rs`
  pinning the argv-emission contracts for the new subcommand:
  `cell_import_wallet_in_subcommands_set`,
  `cell_import_wallet_blob_path_argv`,
  `cell_import_wallet_blob_stdio_sentinel_argv`,
  `cell_import_wallet_repeating_ms1_argv`,
  `cell_import_wallet_select_descriptor_default_suppressed`,
  `cell_import_wallet_format_dropdown_argv`,
  `cell_import_wallet_slot_phrase_argv`,
  `cell_import_wallet_env_sentinel_literal_emission`.

- **Four `xpub-search` `SubcommandSchema` entries (toolkit v0.26.0
  lockstep):**
  - `xpub-search-path-of-xpub` — locate a target xpub's derivation path
    by iterating account-index candidates against a master seed.
    Toolkit commit `d28b170` (C1, P1 + umbrella scaffolding).
  - `xpub-search-account-of-descriptor` — locate the descriptor's
    account index across 4 descriptor shapes (single-sig + 3 multisig
    via SLIP-0132 prefixes). Toolkit commit `196cc8a` (C2, P2).
  - `xpub-search-address-of-xpub` — locate which BIP-44 address-class
    chain + index under a parent xpub produces a target address.
    Toolkit commits `a5bfbaf` (C3, P3) + `365c0d1` (P2PKH gap-fix fold).
  - `xpub-search-passphrase-of-xpub` — locate a BIP-39 passphrase
    candidate by iterating wordlist tokens against a target xpub.
    Toolkit commit `bc2a76a` (C4, P4).
- **New `XPUB_SEARCH_ADDRESS_TYPES` dropdown const**
  (`schema/mnemonic.rs`) — kebab-case mirrors of the toolkit's
  `ScriptType` JSON tag enumeration: `p2pkh / p2sh-p2wpkh / p2wpkh /
  p2tr`. Backs the `xpub-search-address-of-xpub --address-type`
  Dropdown widget.
- **Dedicated `tests/xpub_search_schema_mirror.rs`** asserting (a) all
  4 umbrella subcommand entries are present in `SCHEMA.subcommands`,
  (b) the GUI's flag-name set matches the toolkit's `gui-schema` JSON
  per-subcommand (skipped if `MNEMONIC_BIN` unset + bare `mnemonic`
  not on PATH), and (c) per-mode required-flag invariants (e.g.
  `--target-xpub`, `--xpub` + `--target-address`).
- **Lightweight kittest + argv-assembler cells** in
  `tests/xpub_search_widgets.rs` — one kittest cell per new
  subcommand confirming generic-renderer no-panic instantiation, plus
  argv-assembler cells per subcommand confirming the form-state →
  argv emission carries the expected flag list.

- **`compare-cost` subcommand:** new `SubcommandSchema` entry with
  `COMPARE_COST_FLAGS` (5 flags: `--miniscript`/`--descriptor` as
  `FlagKind::Text`, `--feerate` as `Text` for `f64` decimal support,
  `--max-conditions` as `Number`, `--json` as `Boolean`) and the mutex
  `form::conditional::compare_cost` helper that toggles
  `--miniscript`/`--descriptor` Disabled state based on the other's
  fill (mirrors clap's `conflicts_with`). Stdin fallback (toolkit
  Phase 3) is not surfaced as a GUI input slot — the GUI always passes
  one of the two flags. `--feerate` uses `FlagKind::Text` rather than
  `Number` because the toolkit's `f64` clap parser accepts decimals
  (`0.0..=10000.0`); the GUI's Number kind is `i64`-only. Decimal
  validation is toolkit-side (exit 64 on bad input).

### Changed

- **Toolkit pin bumped** from `mnemonic-toolkit-v0.24.0` to
  `mnemonic-toolkit-v0.26.0` across `Cargo.toml::[dependencies]
  mnemonic-toolkit` + `pinned-upstream.toml::[mnemonic].tag` +
  `src/schema/mnemonic.rs::SCHEMA.pinned_version` monospace label.
  The v0.26.0 toolkit ships the new `mnemonic import-wallet` subcommand
  + 4 modes of `mnemonic xpub-search` + cross-cutting `@env:<VAR>`
  value-source sentinel; the GUI schema-mirror drift gate auto-greens
  once all three pins point at v0.26.0.

### Security

- v0.11.0 GUI emits user-typed values for repeating `--ms1` (and other
  secret-bearing) flags VERBATIM on argv. The toolkit-side resolves
  `@env:<VAR>` sentinels at parse time, so GUI users who want argv-leak
  protection MUST type `@env:MY_VAR` themselves with `MY_VAR` exported
  in the calling shell. Auto-rewriting literal repeating-secret values
  to per-cosigner `@env:MNEMONIC_MS1_<i>` sentinels (the SPEC §9.3
  aspirational behavior) is tracked at FOLLOWUP
  `gui-import-wallet-env-var-secret-channel` (v0.12.0+). Pairs with the
  pre-existing `gui-run-confirm-modal-secret-redaction` FOLLOWUP
  (modal-redaction direction).

### Audit notes for v0.24.0 → v0.26.0 pin drift

The 8 kittest cells were authored against the v0.24.0 toolkit binary.
Two behavior changes landed in toolkit v0.25.x that COULD impact
GUI-side cells; per coordinator merge-plan §G1.5 audit:

- **v0.25.0 TTY-gate extension to `mnemonic convert` + `mnemonic inspect`**
  (`[[project-v0-9-0-mnemonic-gui-shipped]]` precedent): not
  applicable. None of the 8 cells spawn `mnemonic` as a subprocess
  (kittest exercises in-process argv assembly via the GUI invocation
  builder); none target `convert`/`inspect`.
- **v0.25.1 empty-`ms1` watch-only stderr NOTICE** in multi-cosigner
  `verify-bundle`/`repair`: not applicable. The 8 cells do not target
  `verify-bundle`/`repair` and do not assert on stderr at all.

No cell updates needed.

## [0.10.0] — 2026-05-17

v0.24.x cycle lockstep with `mnemonic-toolkit-v0.24.0`. Consumes
toolkit's gui-schema v5 envelope (default_value + global + secret
fields), retires the v0.9.0 R7 action-bar `--no-auto-repair`
fallback, fills 6 missing convert-subcommand conditional rules, and
migrates the v0.9.0 three-way card mutex to a softer
at-least-one-required policy (D36 lockstep with toolkit D35).

### Added

- **Schema v5 consumer (Tranche B.3 / D31 / D33):** `FlagSchema` struct
  gains `default_value: Option<&'static str>` + `global: bool` fields;
  every entry in `schema/{mnemonic,md,mk,ms}.rs` rebuilt against the
  toolkit v5 ground truth. `--no-auto-repair` declared
  `global: true` per-subcommand (drops the v0.9.0 action-bar
  affordance).
- **`is_at_default` argv-suppression (D33):** new predicate in
  `form/invocation.rs` per the 9-FlagKind table — argv assembler now
  suppresses flags whose user-set value matches the toolkit-declared
  `default_value`. 12 new D33 cells in `tests/argv_assembler.rs`; 5
  existing cells adjusted for the new default-suppression behavior.
- **Disabled-suppression regression matrix (Tranche B.2):** new file
  `tests/argv_assembler_disabled_suppression.rs` with 9 per-FlagKind
  cells (Boolean / Text / Number / Dropdown / NodeValueComposite /
  Range / Timestamp / Path + negative control). Locks the existing
  `assemble_argv::96-98` suppression mechanism against silent
  regression.
- **R7 removal regression file (Tranche B.3):** `tests/r7_no_auto_repair_removal.rs`
  (7 cells) covering the action-bar checkbox + runner helper deletion
  at the 5 sites in `src/main.rs` + `src/runner.rs`.
- **Secret-drift gate (Tranche B.3):** `tests/schema_mirror_secret_drift.rs`
  (1 cell) — cross-checks GUI `FlagSchema.secret` field against
  toolkit v5's `flag_is_secret` ground truth via `gui-schema` JSON
  output. `--reveal-secret` reconciled to `secret: false`.
- **6 missing convert-subcommand conditional rules (Tranche B.4):**
  `form/conditional.rs::convert` gains visibility rules for
  `--electrum-version`, `--electrum-language`, `--script-type`,
  `--template`, `--path`, `--xpub-prefix`. New `to_contains` helper
  at `:441-450` supports multi-value `--to` predicate. 17 new cells
  in `tests/conditional_visibility.rs`.
- **`three_way_card_at_least_one` helper (Tranche C.2 / D36):**
  renames v0.9.0's `three_way_card_mutex` to reflect the softer
  policy — at least one card must be supplied (lockstep with
  toolkit D35 cross-HRP mutex drop). Callers
  `conditional::repair` + `conditional::inspect` updated. 8 v0.22.x
  A.2 cells rewritten + 4 new cells (12 total in the at-least-one
  block).
- **Toolkit clippy --all-targets CI job (Tranche A.3):** new
  `clippy-all-targets` job in `.github/workflows/build.yml` running
  `cargo clippy --workspace --all-targets -- -D warnings` against
  HEAD. Catches test-target lints that the prior `--lib --bins` gate
  missed.

### Changed

- **Toolkit pin (3 sites):** `mnemonic-toolkit-v0.22.1` → `v0.24.0` in
  `Cargo.toml:42` git-dep tag, `pinned-upstream.toml:22`
  `[mnemonic] tag`, `src/schema/mnemonic.rs::SCHEMA.pinned_version`
  monospace label.
- **`schema/mnemonic.rs` prose (Tranche C.2):** 6 `help`-string
  updates + 2 module-level prose updates across `repair` / `inspect`
  flags (Mutually-exclusive → Combinable-with-X).
- **5 pre-existing clippy lints fixed in test files (Tranche A.3):**
  3× `doc_overindented_list_items` in `tests/manual_anchor_coverage.rs`;
  1× `field_reassign_with_default` in `tests/slot_editor_contiguity.rs`;
  1× `len_zero` in `tests/conditional_visibility.rs`. All caught by
  the new --all-targets CI job.

### Removed

- **R7 action-bar `--no-auto-repair` checkbox** at 5 sites:
  `src/main.rs:99` / `:260` / `:322-326` / `:788` + `src/runner.rs:48`
  + 3 unit cells. With toolkit v5 emitting `global: true` for the
  flag, the GUI mirrors it natively per-subcommand and no longer
  needs the load-bearing top-level fallback. `runner::prepend_no_auto_repair`
  retired.

### Resolved (FOLLOWUPS)

- `clippy-test-target-cleanup` — GUI-only; closed via the 5 lint
  fixes + the --all-targets CI job.
- `gui-schema-global-flag-emission` — companion close lockstep with
  toolkit v0.24.0 (Tranche B primary).
- `toolkit-mnemonic-force-tty-promote-from-test-only` — companion
  close lockstep with toolkit v0.24.0 (Tranche A primary).
- `md-codec-decode-with-correction-supports-non-chunked-md1` —
  companion close lockstep with md-codec v0.35.0 (Tranche D primary).
- `verify-bundle-watch-only-xpub-path-internal-consistency` —
  GUI-side observer companion to the toolkit primary at v0.24.0
  (GUI surfaces the new stderr WARNING through its existing stderr
  pane; no GUI code change required beyond the toolkit pin bump).

### Tests

- 240 → ~300+ (final count via `cargo test --workspace`): +9
  Disabled-suppression cells, +12 D33 argv-suppression cells,
  +17 conditional-visibility cells (B.4 convert rules), +12
  at-least-one cells (Tranche C.2), +7 R7-removal cells, +1
  secret-drift cell.

### Companion

`mnemonic-toolkit v0.24.0` (Tranche A + B + C primary).
`mk-cli v0.4.1` (independent patch, no GUI scope).
`md-codec v0.35.0` (Tranche D primary).

## [0.9.0] — 2026-05-17

Catchup release wiring the v0.22.0 + v0.22.1 toolkit BCH
error-correction surface into the desktop GUI. Lockstep with the
already-shipped `mnemonic-toolkit-v0.22.1` (BCH repair launch +
verify-bundle auto-fire) and `mk-cli-v0.4.0` (sibling-CLI repair
subcommand) cycle releases.

### Added

- `mnemonic repair` GUI surface: new `REPAIR_FLAGS` schema array
  (`--ms1` secret/Option, `--mk1` repeating, `--md1` repeating,
  `--json`) wired into `SUBCOMMANDS` with `conditional::repair`
  3-way card mutex.
- `mnemonic inspect` GUI surface: new `INSPECT_FLAGS` schema array
  (same 3-way card mutex + `--json` + `--reveal-secret`) with
  `conditional::inspect` mutex.
- `form::conditional::three_way_card_mutex` helper (shared between
  `repair` + `inspect`) — when all 3 cards unset, all 3 are
  Required; when exactly 1 is set, the other 2 are Disabled; ≥2
  set lets the CLI rejection surface naturally. NET-NEW conditional
  pattern (distinct from `verify_bundle::*`'s
  `bundle_json XOR cards-group` mutex).
- Action-bar `--no-auto-repair` checkbox (R7 fallback; load-bearing
  per Phase A.1 finding — see "Why a top-level checkbox" below).
  When checked, `runner::prepend_no_auto_repair` splices the global
  flag into argv after the binary name at spawn time.
- `render_exit_badge` helper (`src/main.rs`) — green badge
  `(60, 180, 75)` on exit 5 announcing "Repair Applied (BCH
  auto-fire succeeded)"; default label preserved for other exit
  codes. Matches existing slot_editor warning chroma.
- D23 `MNEMONIC_FORCE_TTY=1` spawn-time env-var
  (`src/runner.rs::run`) — toolkit's auto-fire gate is
  `std::io::stdout().is_terminal() && !no_auto_repair`; GUI
  subprocesses are piped (never TTY), so without this env override
  the GUI would never see auto-fire repair reports from
  `convert` / `inspect` / `verify-bundle` invocations. Filed
  `toolkit-mnemonic-force-tty-promote-from-test-only` toolkit-side
  + GUI-side companion to promote the env-var from its currently
  test-only documentation to a first-class public contract in a
  future toolkit minor.

### Changed

- Toolkit pin: `mnemonic-toolkit-v0.20.0` → `v0.22.1` across 3
  sites (`Cargo.toml:42` git-dep tag, `pinned-upstream.toml:22`
  `[mnemonic] tag`, `src/schema/mnemonic.rs` `pinned_version`
  monospace label).
- mk pin: `pinned-upstream.toml [mk] tag` →
  `mk-cli-v0.4.0` (lockstep with the mk-cli v0.4.0 release shipped
  concurrently; the prior `mk-cli-v0.3.1` → `v0.4.0` bump landed
  ahead of this release at `a15baf2`).

### Fixed

- Cleaned up stale "runtime soft-check (SPEC §11)" comment block at
  `src/schema/mnemonic.rs:1092-1099`. The `pinned_version` field is
  render-only at `main.rs:347` — there is no comparison logic;
  comment was misleading future maintainers.

### Why a top-level checkbox for `--no-auto-repair`

Phase A.1 surfaced that the toolkit's `mnemonic gui-schema` JSON
output (the schema-mirror drift-gate's source-of-truth) does NOT
emit global flags like `--no-auto-repair` for any subcommand — only
clap's per-subcommand `--help` TEXT propagates them. Adding
`--no-auto-repair` to the 10 existing `*_FLAGS` arrays hard-failed
the drift gate. The action-bar checkbox is therefore load-bearing
for v0.9.0 (~30 LOC across `runner::prepend_no_auto_repair` +
`MnemonicGuiApp.no_auto_repair` field + `main.rs` checkbox cell).
Tracked as `gui-schema-global-flag-emission` (toolkit-side primary
+ GUI companion); when the toolkit emits global flags per-
subcommand in a future cycle, the GUI can drop the action-bar
affordance in favor of native per-subcommand schema mirroring.

### Tests

- +12 cells (264 → 276): 8 conditional-visibility cells in
  `tests/conditional_visibility.rs` (4 repair × 4 inspect mutex
  states) + 4 runner cells (D23 env injection + 3
  prepend-helper edge cases).
- Schema-mirror + drift gates green against
  `mnemonic-toolkit-v0.22.1`.
- Manual smoke confirmed: corrupted ms1 in Convert → green exit-5
  badge + repair report in stderr + corrected ms1 in stdout;
  checkbox opt-out path correctly suppresses auto-fire.

## [0.7.2] — 2026-05-16

### Fixed — revert v0.7.0 disable_options for --template (UX flaw); migrate to inline warning banner

Lockstep with `mnemonic-toolkit-v0.18.1`. Drops the v0.7.0 bundle()
visibility pushes that disabled --template options based on
slot_count, and replaces them with a GUI-internal warning banner
adjacent to the slot grid.

#### Why the v0.7.0 emission was wrong

v0.7.0 added two `Visibility::DisableOptions` entries on bundle's
`--template`:
- slot_count >= 2 → disable single-sig template options
- slot_count == 1 → disable multisig template options

**Row 11 was a design flaw**: `slot_count == 1` is the natural
TRANSIENT state when a user is building UP to multisig (slots get
added one at a time, passing through 1 on the way to 2+). Disabling
multisig templates at that transient state prevents the user from
selecting their intended template before completing slot setup —
the user can only ever pick from single-sig, even when they meant
to build a multisig wallet. Row 10 had the symmetric flaw during
multisig→single-sig template switches.

Surfaced 2026-05-16 by user report: "for bundle command, i can not
select anything but the 4 single sig formats for --template".

#### Replacement: warning banner (Option A pattern)

Mirrors the v0.7.1 row-8 slot-contiguity warning. The --template
dropdown renders all options normally; an inline orange warning
banner fires adjacent to the slot grid when the chosen template +
slot_count combination would fail CLI rows 10/11 at runtime. The
warning text suggests both directions of fix (change template OR
adjust slot count) so the user can pick whichever matches their
intent. CLI's mode-violation ladder (§6.6 rows 10/11) remains the
authoritative gate.

#### Changes

- `src/form/conditional.rs::bundle`: row 10 + row 11 visibility
  pushes deleted. Replaced with explanatory in-line comment.
- `src/form/conditional.rs::template_slot_count_warning` (NEW):
  helper returning `Option<String>` when the chosen template +
  slot_count combination is invalid.
- `src/main.rs`: after `slot_editor::render`, calls the helper +
  renders the warning via `ui.colored_label`.
- `Visibility::DisableOptions` enum variant retained for forward-
  compat (still a defined v4 grammar surface; just unused after
  rollback).
- `tests/conditional_visibility.rs`: row 10/11 disable_options
  assertions DELETED; replaced with
  `cell_v0_18_1_bundle_emits_no_disable_options_after_row_10_11_rollback`
  (anti-regression guard) + 7 new cells covering the
  `template_slot_count_warning` helper (none for unset; valid
  single-sig/multisig configurations; row 10/11 fire conditions
  including the user's reported scenario).
- `tests/argv_assembler_visibility.rs::disable_options_does_not_suppress_argv_emission`:
  DELETED (no live emission to verify the no-suppress contract
  against; SPEC §6.10.4 still documents the contract for future
  grammar use).
- `tests/gui_schema_conditional_drift.rs::SUBCOMMAND_FLOORS`:
  bundle floor 13 → 11; total floor 36 → 34 (v0.17.1 baseline).

#### Closes

(No FOLLOWUP closures; same-cycle bugfix for a v0.7.0 design issue.)

#### Verification

- `MNEMONIC_BIN=...v0.18.1/mnemonic cargo test --offline`: 240
  passed, 0 failed, 1 ignored (was 235 at v0.7.1; net +5 cells —
  deleted 2 row-10/11 cells + 1 argv-no-suppress cell; added 1
  anti-regression guard + 7 warning-helper cells).

#### Companion

Toolkit pin bumped in lockstep: `Cargo.toml [dependencies]
mnemonic-toolkit` tag `v0.18.0 → v0.18.1`; `pinned-upstream.toml`
`[mnemonic].tag` matches.

## [0.7.1] — 2026-05-16

### Added — SPEC §6.6 row 8 GUI-internal slot-contiguity pre-check (Batch B-2 partial closure)

Closes the row-8 share of the v0.6.0-cycle FOLLOWUP `gui-schema-cross-
slot-predicate-projection`. Rows 13/14 are closed as wontfix (CLI
rejection is sufficient; GUI pre-check would add marginal UX at
significant code cost — full BIP-388 distinct-key enforcement requires
the toolkit's xpub derivation logic which can't be replicated GUI-side
for phrase-bearing slots).

#### What shipped

- `src/form/slot_editor.rs::detect_slot_index_gaps(rows)` helper —
  returns sorted `Vec<u8>` of missing indices that would cause the
  CLI to reject the bundle with `error: slot indices must be
  contiguous starting at @0; missing @{i}`. Operates on UNIQUE
  indices (duplicate-index rows with different subkeys are NOT a
  contiguity violation).
- `slot_editor::render()` calls the helper after the slot grid +
  Add-slot button. When gaps are detected, renders an inline orange
  warning banner: `⚠ slot indices must be contiguous starting at @0;
  missing @0, @2, ...`.

#### Design pattern

Option A (mirrors v0.7.0 `NumberMax::FromSlotCount` for row 9): pure
GUI-internal pre-check; no toolkit wire-format change. The CLI still
authoritatively rejects non-contiguous bundles at runtime; the GUI's
pre-check is purely UX.

#### NEW test file

- `tests/slot_editor_contiguity.rs` — 9 cells covering: empty set,
  single slot @0, contiguous N-slot, missing @0, single slot @3 (all
  lower missing), middle gap, multiple middle gaps, duplicate
  indices (non-violation), unsorted input.

#### Closes FOLLOWUPS

- `gui-schema-cross-slot-predicate-projection` (cross-repo) — row 8
  resolved GUI-side (Option A); rows 13/14 wontfix with rationale.
  All v0.6.0-cycle-close FOLLOWUPs are now closed (Batch A v0.6.1 +
  Batch B-1 v0.7.0 + Batch B-2 v0.7.1).

### Verification

- `MNEMONIC_BIN=...v0.18.0/mnemonic cargo test --offline`: 235
  passed, 0 failed, 1 ignored (was 226 at v0.7.0; +9 new cells in
  the contiguity test file).
- No toolkit functional change required; toolkit-side companion is
  docs-only (SPEC §6.10.7 row 8 → `ENCODED v3 (GUI-internal)` + the
  cross-repo FOLLOWUP closure with the same partition note).

## [0.7.0] — 2026-05-16

### Added — SPEC §6.10 v3-cycle GUI consumer (schema v4 disable_options Effect + GUI-internal NumberMax::FromSlotCount)

Lockstep with `mnemonic-toolkit-v0.18.0`. Closes the v0.6.0-cycle
FOLLOWUP `gui-schema-effect-on-dropdown-options-vocab` (Batch B-1).

#### Wire-format consumer (`src/schema_check.rs`)

- `VisibilityProjection` enum gains the `DisableOptions { values:
  Vec<String> }` variant. Custom `Deserialize` extended to accept the
  new tagged-object wire shape `{"disable_options": {"values": [<string>,
  ...]}}` alongside v3's `pin_value` + v2's bare-string. Fail-CLOSED
  posture preserved for any other tagged-object key.

#### GUI-internal NumberMax FlagKind extension (`src/schema/mod.rs`)

- `FlagKind::Number { max: i64 → max: NumberMax }` shape change
  (BREAKING for any out-of-tree consumer of `mnemonic_gui::schema::
  FlagKind`; this GUI is the sole consumer at release time, verified
  via `grep -rn "use mnemonic_gui::schema::FlagKind" /scratch/code/`).
- New `NumberMax = Static(i64) | FromSlotCount` enum closes SPEC §6.6
  row 9 (`--threshold` max equals `state.slot_count()`) GUI-side, with
  no toolkit wire-format change (Option A per the v0.7.0 design doc —
  toolkit does not emit `from_slot_count` and the bounds live in the
  GUI's per-flag declaration alone).
- `NumberMax::resolve(state)` helper falls back to `1` when
  `slot_count() == 0` (degenerate but valid range `min..=1`; CLI row 9
  catches the residual case).
- `Visibility` enum gains `DisableOptions { values }` (mirror of the
  wire-format consumer's `VisibilityProjection` extension).
- 25-site FlagKind::Number cascade migrated to `NumberMax::Static(N)`
  (or `FromSlotCount` for the 3 `--threshold` instances in
  `src/schema/mnemonic.rs`); zero out-of-tree consumers affected.

#### Conditional fn additions (`src/form/conditional.rs`)

- New `MULTISIG_TEMPLATES: &[&str]` const (mirror of
  `SINGLE_SIG_TEMPLATES`; order matches toolkit
  `CliTemplate::value_variants()` for drift-gate parity).
- `bundle()` gains two new rules: row 10 (`slot_count >= 2` →
  `--template DisableOptions { single_sig }`) + row 11 (`slot_count ==
  1` → `--template DisableOptions { multisig }`).

#### Render-time composition (`src/form/widget.rs` + `src/main.rs`)

- `render_with_dispatch` + `render` signatures gain `state: &FormState`
  (for `NumberMax::FromSlotCount` resolve) + `disabled_options:
  &[String]` (orthogonal Dropdown-option grey-out — extracted at
  the main.rs render-loop call-site by filtering the vis map for
  `Visibility::DisableOptions` entries).
- Number widget arm uses `max.resolve(state)` to compute the runtime
  upper bound; Dropdown widget arm iterates `disabled_options` to grey
  out + non-select listed values via `egui::Ui::add_enabled_ui`.
- A flag can now have BOTH a primary first-rule-wins Visibility (e.g.,
  `Required` red-asterisk decoration on the label) AND `DisableOptions`
  (per-option grey-out in the Dropdown) — orthogonal effects compose.

### Drift gate floors raised

`tests/gui_schema_conditional_drift.rs::SUBCOMMAND_FLOORS`: `bundle`
bumps `11 → 13`; total `34 → 36`. Other floors unchanged. The drift
gate's per-rule `find` was upgraded from "first entry per flag" to
"any entry matching the expected visibility variant" — the runtime
render-loop honours first-rule-wins for the primary visibility +
extracts `DisableOptions` separately, so the test should verify
presence-by-content rather than first-match.

### New test files / cells

- NEW `tests/number_max_from_slot_count.rs`: 4 cells unit-testing
  `NumberMax::resolve` (FromSlotCount happy path + slot_count==0
  clamp-to-1 + Static round-trip + monotonic increase across
  slot_count 1..=8).
- NEW cells in `tests/conditional_visibility.rs`: row 10 + row 11
  DisableOptions assertions via a new `disabled_options_for` helper
  (composition-aware lookup).
- NEW cells in `tests/argv_assembler_visibility.rs`: pins the
  "disable_options is schema-time only" argv contract +
  "threshold value above slot_count emits unchanged" stale-state
  contract (no auto-clamp at frame boundary).
- NEW cell in `tests/schema_mirror.rs`: MULTISIG_TEMPLATES const-vs-
  meta-block parity (sibling of the SINGLE_SIG cell).

### Closes FOLLOWUPS

- `gui-schema-effect-on-dropdown-options-vocab` (cross-repo) —
  toolkit emits the v4 `disable_options` Effect; GUI consumes via
  schema_check + render-time Dropdown filtering. Row 9 also closes
  GUI-side via `NumberMax::FromSlotCount` (no toolkit wire change).

### Verification

- `MNEMONIC_BIN=...v0.18.0/mnemonic cargo test --offline`: **226
  passed, 0 failed, 1 ignored** (was 222 at v0.6.1; +6 net new cells).
- Drift gate per-subcommand floor `bundle ≥ 13` + total ≥ 36 pass.
- Build green on local linux release profile.

### Companion

Toolkit pin bumped in lockstep: `Cargo.toml [dependencies]
mnemonic-toolkit` tag `v0.17.1 → v0.18.0`; `pinned-upstream.toml`
[mnemonic].tag matches (bumped separately in commit `c90d730`
as the schema-mirror entry-criterion).

## [0.6.1] — 2026-05-16

### Fixed — defense-in-depth folds (canary tests for serde-other dependency + drift gate per-subcommand floors + --slot PinValue debug_assert)

Patch release folding 3 FOLLOWUPs filed at the `mnemonic-gui-v0.6.0`
cycle-close opus reviewer audit. No SPEC grammar additions; no
wire-format changes; no widget refactors. Pure defense-in-depth +
toolkit-side cosmetic fix.

#### Companion toolkit bump: `mnemonic-toolkit-v0.17.1`

`mnemonic-toolkit-v0.17.0` → `mnemonic-toolkit-v0.17.1` (commit
`7ed3784`) on both the documentary `pinned-upstream.toml [mnemonic].tag`
(P2 commit `6d57a89`) and the load-bearing
`Cargo.toml [dependencies] mnemonic-toolkit` pin (this release commit).
The toolkit patch drops a spurious `meta.template_groups` block from
the `derive-child` subcommand's gui-schema output — silently emitted
in v0.17.0 despite derive-child having no `--template` flag. The GUI
does not consume derive-child's meta block, so no GUI source change is
required for the toolkit fix; the GUI just picks up the cleaner JSON
shape via the bump.

#### #4 (`gui-flag-value-unset-serde-other-externally-tagged-dependency`) — canary pair

Added 2 cells to `tests/widget_unset_sentinel.rs` covering distinct
serde branches; re-purposed the existing
`flag_value_unknown_tag_deserializes_to_unset_via_serde_other` cell
(at lines 154-165) as the load-bearing CANARY anchor.

- `flag_value_unset_canary_known_tags_still_deserialize_correctly` —
  regression guard for the canary pair; ensures `#[serde(other)]`
  doesn't accidentally swallow known tags too.
- `flag_value_unset_canary_unknown_tagged_object_currently_fails_to_deserialize`
  — **NEGATIVE** canary documenting an empirical v0.6.1 discovery:
  `#[serde(other)]` on externally-tagged FlagValue does NOT fall back
  tagged-object unknown variants (only bare-string unknown variants).
  The initial positive test failed (RED); inverted to a negative
  assertion that pins the observed asymmetry. If a future serde
  upgrade DOES make tagged-object fallback work, the canary fires and
  the v0.6.x forward-compat claim can be broadened.

**Forward-compat scope correction**: the v0.6.0 CHANGELOG claim
"v0.6+ readers map any unknown tag in state.json to Unset" is
**PARTIAL** — covers future *unit-variant* additions only; future
*data-carrying* variants would cause v0.6 readers to fail state.json
deserialization entirely. State.json files containing only known tags
(every variant currently shipped) continue to load fine; the
narrowing applies only to hypothetical future GUI versions adding new
data-carrying FlagValue variants.

#### #5A (`gui-pin-value-effect-on-slot-flag-gap`, sub-fold A) — slot-emit debug_assert

`src/form/invocation.rs::assemble_argv` lines 106-111 (the slot-emit
branch) gain a `debug_assert!(!matches!(flag_vis, Visibility::PinValue
{ .. }), ...)` + release-mode defensive `if-suppress`. The visibility
gate at lines 87-101 is `if flag.name != "--slot" || !subcommand.allows_slots`-
wrapped and so does not run for `--slot` on slot-bearing subcommands;
a future toolkit rule emitting PinValue for `--slot` would silently
fall through to the slot-emission branch and emit malformed argv
(pin_value's single-value emission semantic doesn't map onto `--slot`'s
multi-row `@N.subkey=value` grammar). The debug_assert fails loud in
dev/CI debug-profile; the release-mode `if-suppress` is the
defensive net.

A future cycle wanting legitimate pin_value-on-slot semantics must
remove this debug_assert and replace with the new design; the loud
fail makes that requirement visible at first encounter.

#### #5B (`gui-pin-value-effect-on-slot-flag-gap`, sub-fold B) — drift gate per-subcommand floors

`tests/gui_schema_conditional_drift.rs` replaces the prior
`assert!(total_rules > 0)` (vacuously satisfiable per
`[feedback-ci-snapshot-test-substring-vacuity]`) with per-subcommand
lower-bound floors. v0.17.1 baseline:

| Subcommand | Floor |
| --- | --- |
| `bundle` | 11 |
| `verify-bundle` | 10 |
| `export-wallet` | 6 |
| `convert` | 4 |
| `derive-child` | 3 |
| **Total** | **≥ 34** |

Failure message cites the floor table location so future
legitimate-reduction cycles (e.g., a grammar refactor consolidating
two rules into one) know exactly what to update. Added
`use std::collections::BTreeMap` import + `per_subcommand_rules`
accumulator populated only after the early-exit checks succeed.

### Verification

- `MNEMONIC_BIN=<path>/v0.17.1/mnemonic cargo test --offline`:
  23 test binaries, **222 passed**, 0 failed, 1 ignored (was 220 at
  v0.6.0; +2 net new cells in widget_unset_sentinel.rs).
- Drift gate exercises per-subcommand floors against the v0.17.1
  binary: all met (bundle 11 ≥ 11, etc.); total = 34.
- `cargo clippy --all-targets --offline` → no new lints from this
  cycle (pre-existing lints in unrelated test files unchanged).
- Bumps: `Cargo.toml [package].version 0.6.0 → 0.6.1`,
  `[dependencies] mnemonic-toolkit tag mnemonic-toolkit-v0.17.0 →
  mnemonic-toolkit-v0.17.1` (commit `7ed3784`), Cargo.lock in lockstep
  with both the workspace member bump and the git-dep tag bump.

### Closes FOLLOWUPS (3)

The cycle-close commit flips Status on these entries (toolkit + gui
repos):

- `gui-schema-derive-child-meta-template-groups-spurious` (cross-repo) —
  resolved at toolkit `7ed3784` / gui `4712a1c`-or-release-SHA.
- `gui-flag-value-unset-serde-other-externally-tagged-dependency` (gui-only)
  — resolved at GUI v0.6.1 SHA via the canary pair + scope-narrowed
  CHANGELOG claim.
- `gui-pin-value-effect-on-slot-flag-gap` (gui-only) — resolved at
  GUI v0.6.1 SHA (both sub-folds A + B).

## [0.6.0] — 2026-05-16

### Added — SPEC §6.10 v3 consumer (pin_value Effect + slot_count predicates + meta.template_groups)

Consumes `mnemonic-toolkit v0.17.0`'s schema-v3 `gui-schema` output.
Schema-version contract bumps 2 → 3 in lockstep with the toolkit;
back-compat preserved for the v2 wire shape per SPEC §6.10.6 (all
existing predicate kinds + bare-string Visibility variants still
deserialize bit-identically).

#### Phases shipped this cycle

- **P2 / P5** (`9d447d0`) — Predicate / Effect consumer + drift-gate
  extension.
  - `schema_check.rs::Predicate` gains `SlotCountEq` / `SlotCountGte` /
    `SlotCountLte` variants mirroring the toolkit's v3
    predicate-machinery (toolkit-side dead-code; emitted in the JSON
    schema-as-types, never in actual rules at v0.17.0).
  - `schema_check.rs::VisibilityProjection` gains
    `PinValue { value: serde_json::Value }`. Custom Deserialize
    accepts both v2 bare-string (`"hidden"` / `"disabled"` /
    `"required"`) and v3 tagged-object
    (`{"pin_value": {"value": V}}`) wire shapes. `Copy` dropped
    (`Value` isn't `Copy`); downstream consumers clone.
  - `schema::Visibility` (GUI-internal) +`PinValue` in lockstep;
    `Copy` dropped.
  - `FormState::slot_count()` accessor returning `slots.rows.len()`
    wires the Predicate evaluation path for `SlotCount*`.
  - `form::conditional::bundle()` pushes the SPEC §6.10.7 row 12
    rule when `--descriptor` is present:
    `("--account", Visibility::PinValue { value: json!(0) })`.
  - `form::invocation::assemble_argv` extended with a `PinValue`
    emission path — REPLACES the user-typed value before emit
    (vs Hidden/Disabled which suppress entirely). The visibility
    gate now executes the 3-way semantic per SPEC §6.10.4.
  - `tests/gui_schema_conditional_drift.rs::synthesize_satisfying`
    gains `SlotCount{Eq,Gte,Lte}` arms via a `set_slot_count`
    helper. `vis_to_visibility` extended with `PinValue` arm.

- **P3** (`84a69b8`) — `FlagValue::Unset` sentinel for
  Number / Range / Timestamp / TaggedOrIndexed widgets.
  - Numeric / structured-value widgets previously auto-seeded to a
    concrete value (`Number(min)`, `Range(0, 999)`, etc.) the
    moment they rendered; the auto-seeded value would then emit as
    `--<flag> <min>` into argv even when the user hadn't touched
    the widget. Bogus argv noise to the downstream CLI.
  - `FlagValue::Unset` (unit variant with `#[serde(other)]` for
    forward-compat) is the new default for those four kinds.
    `flag_value_is_present(Unset)` returns false → conditional fns
    + argv assembler treat Unset uniformly as absent.
  - `seeded_value_for(kind)` helper returns the kind-specific
    concrete seed (`Number(min)` etc.) used when the user clicks
    the new `Set` affordance on an Unset widget. The seeded
    widget also gains a small `✕` clear button that returns to
    Unset.
  - Persistence-schema delta: forward-compat preserved via
    `#[serde(other)]`; v0.5 readers (no Unset variant) CANNOT
    deserialize a v0.6 state.json that contains Unset entries —
    serde rejects the unknown tag and state-load fails (user sees
    a fresh form on first launch of v0.5 post-downgrade). Schema
    version intentionally NOT bumped — additive on the wire +
    bounded downgrade impact.

- **P4** (`538dc70`) — template-aware default form-state seed.
  - `form::conditional::template_defaults_for(template)` returns
    template-specific defaults: empty for single-sig
    (`bip44`/`bip49`/`bip84`/`bip86`); `[(--threshold, Number(2)),
    (--multisig-path-family, Dropdown("bip48"))]` for multisig
    templates (`wsh-multi`/`wsh-sortedmulti`/`tr-multi-a`/
    `tr-sortedmulti-a`). `bip48` is the canonical multisig path
    family; threshold-of-2 the smallest non-degenerate threshold.
  - `MnemonicGuiApp` gains a `last_template: BTreeMap<String,
    Option<String>>` field. Per-frame hook in `update()` detects
    `--template` transitions and applies
    `template_defaults_for(new_template)` ONLY to absent flags
    (seed-on-empty discipline — user-typed values preserved
    across template switches; never overwrites, never clears, no
    undo affordance needed). The visibility gate handles the
    inverse direction (single-sig template → Disabled
    threshold/path-family).
  - Closes the v0.16.0 `gui-default-form-state-template-aware-seed`
    FOLLOWUP — the previous `--multisig-path-family = bip87`
    hardcoded seed was REMOVED at v0.16.0 P5; v0.6.0 introduces
    the proper template-aware replacement.

#### SPEC reference

`mnemonic-toolkit/design/SPEC_mnemonic_toolkit_v0_5.md` §6.10 (v3
extensions landed at `a26c809` toolkit-side):
  - §6.10.2: three new Predicate kinds (`slot_count_eq`/`gte`/`lte`).
  - §6.10.3: `pin_value` Visibility variant + wire-format details.
  - §6.10.4: Visibility-to-emission mapping table (NEW —
    enumerates per-visibility argv-emit semantic; PinValue is the
    only effect that produces argv with a value distinct from the
    user's input).
  - §6.10.6: version contract 2 → 3 + back-compat guarantee.
  - §6.10.7: row 12 (DESCRIPTOR_WITH_NONZERO_ACCOUNT) flipped
    DEFERRED → ENCODED v2 using pin_value.
  - §6.10.8 (NEW): per-subcommand meta-fields documentation
    (`meta.template_groups` is the first such field).

#### Closes FOLLOWUPS (5)

- `gui-schema-numeric-flag-value-pin-effect` (cross-repo —
  pin_value Effect grammar shipped both sides).
- `gui-schema-template-groups-meta-field` (cross-repo — toolkit
  emits `meta.template_groups`; GUI's `SINGLE_SIG_TEMPLATES` const
  retained as runtime source-of-truth gated by a new const-vs-meta
  parity test at
  `tests/schema_mirror.rs::single_sig_templates_const_matches_meta_template_groups`).
- `gui-schema-runtime-conditional-projection` (cross-repo —
  partial: predicate-machinery shipped; full encoding of SPEC §6.6
  rows 9/10/11 still deferred per §6.10.7 closing list, tracked
  going forward at NEW FOLLOWUP
  `gui-schema-effect-on-dropdown-options-vocab`).
- `gui-default-form-state-template-aware-seed` (gui-only — P4).
- `gui-number-widget-unset-sentinel` (gui-only — P3).

#### Files new FOLLOWUPS

- `gui-schema-effect-on-dropdown-options-vocab` (cross-repo) —
  dropdown-option-disable Effect grammar needed to close §6.6
  rows 9/10/11. Unblocked by this cycle's predicate-machinery.
- `gui-schema-cross-slot-predicate-projection` (cross-repo) —
  relational predicate types (cross-slot equality, all-distinct)
  needed to close §6.6 rows 8/13/14.

#### Verification

- `cargo test --offline` → 24 test binaries, **220** passed, 0
  failed, 1 ignored (was 187 at v0.5.1; +33 cells across this
  cycle: +8 P2/P5, +14 P3, +5 P4, +6 schema_mirror v3 deserialize).
- `MNEMONIC_BIN=<path>/v0.17/mnemonic cargo test --offline` →
  same, with the drift gate
  (`gui_schema_conditional_rules_match_hand_coded_conditionals`)
  exercising 11 rules against the v0.17.0 binary (was 10 at
  v0.5.x against v0.16.0; +1 new row 12 pin_value rule).
- `cargo clippy --all-targets --offline` → no new lints from this
  cycle (pre-existing lints in unrelated test files unchanged).
- Bumps: `Cargo.toml [package].version 0.5.1 → 0.6.0`,
  `[dependencies].mnemonic-toolkit tag mnemonic-toolkit-v0.16.0
  → mnemonic-toolkit-v0.17.0` (commit `4758168`), Cargo.lock in
  lockstep.

#### Companion

`bg002h/mnemonic-toolkit` v0.17.0 (`mnemonic-toolkit-v0.17.0`
tag, commit `4758168`). The toolkit + GUI ship in lockstep
per the cycle's tag-pair plan.

## [0.5.1] — 2026-05-16

### Changed — schema-mirror CI auto-tracks `pinned-upstream.toml`

`.github/workflows/schema-mirror.yml` adds a `parse-pinned-upstream`
pre-step that loads `pinned-upstream.toml` via Python 3.11+ stdlib
`tomllib` and exports per-CLI tag values (`mnemonic_tag`, `md_tag`,
`ms_tag`, `mk_tag`) as step outputs. The four `install-*-cli` steps
now consume those outputs via the `env:` → `$TAG` pattern (per
GitHub's hardening guidance for any `${{ }}` expression
substitution into `run:` scripts, even when the source is trusted).

The previous v0.5.0 cycle fix-commit `54865a7` was a v1 fold —
hand-bumping the hardcoded `mnemonic-toolkit-v0.14.0` literal to
`v0.16.0` after the master `schema-mirror` job failed at the new
drift gate. v0.5.1 is the v2 cleanup: future toolkit bumps in
`pinned-upstream.toml` flow automatically into CI without a
separate workflow edit. Same dynamic-tag pattern applied to md /
ms / mk install steps for symmetry, preventing the next divergence
class even though those entries are currently in lockstep.

### Closes FOLLOWUP

`schema-mirror-yml-toolkit-pin-tracks-pinned-upstream` (v2 cleanup
half; v1 fold previously landed at `54865a7`).

### Latent-bug fix (surfaced by this cycle)

`tests/schema_mirror.rs::ci_workflow_snapshot` asserted four
literal tag strings (`mnemonic-toolkit-v0.14.0`,
`descriptor-mnemonic-md-cli-v0.5.0`, `ms-cli-v0.2.1`,
`mk-cli-v0.3.1`) against the workflow body. The v0.5.0 cycle's
fix-commit `54865a7` bumped the actual mnemonic-toolkit pin from
v0.14.0 → v0.16.0 in the install-step's `--tag` literal, but left
the surrounding comment block mentioning v0.14.0. The snapshot
test's `body.contains("mnemonic-toolkit-v0.14.0")` continued to
pass as an incidental comment substring match while the real pin
had moved.

The v0.5.1 v2 cleanup removes the literal tags from the workflow
entirely, surfacing the gap. The snapshot test is refactored to
assert the v2 wiring directly: `parse-pinned-upstream` step
present, and each install step references its corresponding
`steps.pins.outputs.<cli>_tag`. The drift gate at
`tests/gui_schema_conditional_drift.rs` continues to enforce
toolkit-source-vs-GUI-mirror parity for the toolkit pin
specifically.

### Verification

- `actionlint .github/workflows/*.yml` clean (workflow + all
  sibling workflows lint with no warnings).
- Local dry-run of the `parse-pinned-upstream` step against the
  real `pinned-upstream.toml` emits the four expected tag values
  (`mnemonic-toolkit-v0.16.0`, `descriptor-mnemonic-md-cli-v0.5.0`,
  `ms-cli-v0.2.1`, `mk-cli-v0.3.1`).
- `cargo test --test schema_mirror --offline ci_workflow_snapshot`
  passes against the refactored assertions.
- Master CI green post-push (schema-mirror + build + tag-CI runs).

### No source / behavior changes

CI-only. No production Rust code touched; no API surface delta.
The Rust touch is confined to `tests/schema_mirror.rs`
(snapshot-test refactor in lockstep with the workflow surgery).

## [0.5.0] — 2026-05-16

### Added — SPEC §6.10 conditional-applicability consumer + drift gate

Consumes `mnemonic-toolkit v0.16.0`'s new
`mnemonic gui-schema` JSON v2 `conditional_rules` projection.
The toolkit emits machine-readable per-subcommand mutex/conditional
rules; the GUI maps them onto its per-frame visibility computation
and enforces parity via a drift-gate test.

#### Motivating bug closed

The GUI bundle form's default state (template `bip84`, single-sig)
previously emitted `--threshold 1 --multisig-path-family bip48` —
the CLI rejected the argv with the SPEC §6.6 byte-exact errors
`THRESHOLD_WITHOUT_MULTISIG` + `PATH_FAMILY_WITHOUT_MULTISIG`.
Three stacked defects:

1. `main.rs:203` pre-seeded `--multisig-path-family = bip87`
   unconditionally.
2. `assemble_argv` ignored the existing `Visibility` infrastructure.
3. No machine-readable conditional-applicability metadata flowed
   from toolkit to GUI; the GUI's hand-coded `conditional.rs` was
   the only source-of-truth and had drifted behind the CLI rule
   surface.

All three closed in v0.5.0.

#### Implementation surfaces (this cycle)

- **`src/schema_check.rs`** — `parse_gui_schema_conditional_rules`
  fn requiring `version >= 2`; relaxed `parse_gui_schema_json`
  version gate from `!= 1` to `< 1` (additive bump policy).
- **`src/form/conditional.rs`** — ~14 new visibility rules
  across `bundle` / `verify-bundle` / `export-wallet` /
  `derive-child`. Module-level `SINGLE_SIG_TEMPLATES` and
  `TAPROOT_INTERNAL_KEY_TEMPLATES` constants mirror the
  toolkit's `CliTemplate::is_multisig()` source-of-truth at
  `mnemonic-toolkit/src/template.rs:46-56` (parity enforced by
  the drift gate).
- **`src/form/invocation.rs`** — visibility gate at the TOP of
  the per-flag iteration loop. Both `Hidden` and `Disabled`
  suppress emission; `Required` does not (decorative marker
  only). Slot emission is exempt per SPEC §6.10 v1 scope.
- **`src/main.rs`** — removed `--multisig-path-family = bip87`
  default seed (bug-class default). A future cycle may
  re-introduce a template-aware seed; tracked at FOLLOWUP
  `gui-default-form-state-template-aware-seed`.
- **`.github/workflows/schema-mirror.yml`** — CI smoke steps
  for all four CLIs relaxed from `version == 1` to
  `version >= 1`.

#### Latent-bug fix

The visibility gate at `assemble_argv` also closes a pre-v0.5.0
latent bug: typed-then-mutex-disabled secret values (e.g., user
types `--passphrase=foo` then sets `--passphrase-stdin`) are now
suppressed at argv emission, preventing clap's `conflicts_with`
rejection downstream.

#### Drift gate

`tests/gui_schema_conditional_drift.rs` (NEW): shells out to
`<MNEMONIC_BIN> gui-schema`, parses the v2 `conditional_rules`,
synthesizes an exemplar `FormState` per rule's predicate,
invokes the corresponding hand-coded `SubcommandSchema.conditional`
fn, asserts the returned `FlagVisibility` contains the rule's
declared `(flag, visibility)`. Failure messages cite the rule's
`rationale` + `spec_ref` for forensic clarity.

Drift-gate cross-validation (§5.3): planting a divergence (e.g.,
commenting out the derive-child `--dice-sides Required` rule)
produces a failure of the form

    assertion `left == right` failed: drift in subcommand `derive-child`:
      rule rationale: --dice-sides is required when --application is set to dice.
      spec_ref: cmd/derive_child.rs clap-derive required_if_eq
      predicate: DropdownValueIn { flag: "--application", values: ["dice"] }
      target flag: --dice-sides
      expected visibility: Required
      actual visibility:   Visible

### Verification

- `cargo test --release` with all `*_BIN` env vars: 187 passed,
  0 failed, 1 ignored (the v0.4.3 baseline +30 new cells across
  P1/P2/P3/P4/P5).
- `default_bundle_form_state_cli_accepts` smoke test: passes
  (CLI exit 0 against the v0.16.0 toolkit binary; the motivating
  bug no longer reproduces).
- End-of-cycle opus reviewer-loop: R1 returned FOLD with 1
  Critical (CI workflow version gate) + 1 Important (missing
  companion FOLLOWUP entry); both folded in
  `6c2d019`. R2 returned PASS (0C / 0I).

### Companion / lockstep

- `bg002h/mnemonic-toolkit v0.16.0` (commit `519bcfc`, tag
  `mnemonic-toolkit-v0.16.0`) ships the producer side. The GUI's
  toolkit-dep pin bumps from `v0.15.0` (post-v0.4.3 catchup) to
  `v0.16.0` in this release.
- Plan + SPEC: `mnemonic-toolkit/design/
  IMPLEMENTATION_PLAN_gui_conditional_applicability_v1.md`
  + `mnemonic-toolkit/design/SPEC_mnemonic_toolkit_v0_5.md` §6.10.

### Predecessor

- `mnemonic-gui v0.4.3` (toolkit v0.15.0 wire-format catchup;
  scope-isolated). v0.5.0 builds atop v0.4.3.

## [0.4.3] — 2026-05-16

### Scope-isolation catchup — bump toolkit dep to v0.15.0

`Cargo.toml` + `pinned-upstream.toml` pins bumped from
`mnemonic-toolkit-v0.14.2` to `mnemonic-toolkit-v0.15.0`. v0.15.0
was the toolkit's md-codec catchup release (md-codec 0.16.1 →
0.33.1 + mk-codec 0.2.1 → 0.3.0 + ms-codec git → 0.1.3); its
release commit (`5d92768`) describes the change as a wire-format
clean break (v0.14.x bundles forward-incompatible).

This release is a scope-isolated prerequisite for the in-flight
GUI conditional-applicability v1 cycle (toolkit v0.16.0 + GUI
v0.5.0 lockstep). Cutting v0.4.3 ahead of v0.5.0 ensures that any
§5.1 manual-reproduction failure in the v0.5.0 cycle is
attributable to v0.16.0 conditional-applicability work, not to
v0.15.0 wire-format drift. Architect-review rationale recorded in
the toolkit's plan-doc at
`design/IMPLEMENTATION_PLAN_gui_conditional_applicability_v1.md`
(top revision note + §4 prerequisite gate).

### Verification

- `cargo build --release` clean at v0.15.0 pin.
- Full `cargo test --release` green (156 passed, 0 failed,
  1 `#[ignore]`-gated sibling-dep test as expected) with all
  `*_BIN` env vars set (`MNEMONIC_BIN`, `MD_BIN`, `MS_BIN`,
  `MK_BIN`).
- Coldcard fixture (`tests/fixtures/coldcard_generic_bip84_mainnet.json`)
  verified **byte-identical** between v0.14.0 vendored copy and
  v0.15.0 master via `diff -q`; no re-vendor needed.

### Companion

`mnemonic-toolkit v0.15.0` (commit `5d92768`, tag
`mnemonic-toolkit-v0.15.0`) is the catchup target. No
toolkit-side change in this release.

## [0.4.2] — 2026-05-16

### Bug fix — bump toolkit dep to v0.14.2 (slip39 lib-internal mlock cfg-gate)

v0.4.1 bumped the toolkit dep to v0.14.1 expecting Windows builds
to pass. They didn't: v0.14.1's lib-cross-platform Windows CI job
caught FOUR additional `crate::mlock::*` call sites inside
`src/slip39/mod.rs` that v0.14.1's `lib.rs` cfg-gate missed.
mnemonic-gui v0.4.1 Windows CI (run 25952017502) inherited the
same failure: `error[E0433]: failed to resolve: could not find
'mlock' in the crate root` at slip39/mod.rs:159 + :314.

v0.14.2 cfg-gates the four slip39 call sites; this release just
pulls in the fix.

## [0.4.1] — 2026-05-16

### Bug fix — bump toolkit dep to v0.14.1 (Windows-compatible lib)

Cargo.toml + pinned-upstream.toml pins bumped from
`mnemonic-toolkit-v0.14.0` to `mnemonic-toolkit-v0.14.1`. v0.14.1
cfg-gates `pub mod mlock` behind `#[cfg(unix)]`, unblocking the
GUI's Windows build matrix. v0.4.0 CI run 25951528124 failed on
`x86_64-pc-windows-msvc` with `cannot find function 'sysconf' /
'mlock' / 'munlock' in crate 'libc'` — the v0.14.1 fix lands the
gate; this release just pulls it in.

### Docs / hygiene — architect-audit Important fixes

The v0.4.0 architect-audit (post-release LOCK pass) surfaced 2
Criticals (resolved at toolkit v0.14.1 + install.sh follow-up patch)
and 5 Importants. Folding the GUI-side Importants now:

- **NEW**: `tests/fixtures/SOURCE.md` — documents the provenance of
  the vendored Coldcard fixture (originally vendored from toolkit
  v0.14.0 in v0.4.0 to decouple from `MNEMONIC_GUI_UPSTREAM_ROOT`).
  Records re-vendor procedure for future toolkit cycles that revise
  Coldcard emission output.
- **DOCS**: `CHANGELOG.md` v0.4.0 section — replace the misnamed
  `CANONICAL_FALLBACK_*` reference (which exists only in v0.3.3
  historical context) with the live module path
  `v0_3_canonical_fallback::SECRET_NODE_TYPES` /
  `SECRET_SLOT_SUBKEYS`.

### Companion

`mnemonic-toolkit v0.14.1` (commit `bf54505`, tag
`mnemonic-toolkit-v0.14.1`) lands the actual Windows fix.
`scripts/install.sh` on the toolkit side will flip
`mnemonic-gui`'s `cratesio=yes` to `no` so the install path no
longer resolves `cargo install mnemonic-gui` to the leaky v0.3.1
on crates.io.

## [0.4.0] — 2026-05-16

### Structural fix — retire `build.rs` source-walker; consume `mnemonic_toolkit::secret_taxonomy`

Architect-recommended Option A from the cross-repo FOLLOWUP entries
(`secret-taxonomy-public-api-promotion` on the toolkit side,
`secret-taxonomy-public-api-consumption` here). Replaces v0.3.3's
tactical patch (committed `CANONICAL_FALLBACK_*` arrays in
`build.rs`) with the durable architectural fix.

### What changed

- **NEW**: `mnemonic-toolkit = { git = "...", tag =
  "mnemonic-toolkit-v0.14.0" }` added to `Cargo.toml` `[dependencies]`.
  Pulls in the toolkit's new `pub mod secret_taxonomy` module which
  exports `SECRET_NODE_TYPES` + `SECRET_SLOT_SUBKEYS` as compile-time
  contracts.

- **DELETED**: `build.rs` (the entire syn-based upstream-source walker).
  Was previously the source of the v0.3.0..v0.3.2 HIGH-severity bug:
  cargo-install sandboxes had no adjacent toolkit checkout, so the
  walker fell back to a `write_stub()` that emitted empty `&[]`
  arrays, silently disabling `persistence::redact_for_persistence`
  and leaking BIP-39 phrases to `state.json` in plaintext.

- **DELETED**: `tests/secrets_canonical_fallback.rs` (the v0.3.3 drift
  gate). Superseded by the toolkit's own per-variant parity tests at
  build time (`mnemonic-toolkit-v0.14.0` `secret_taxonomy_parity_tests`).

- **DELETED**: `[build-dependencies]` block in `Cargo.toml`. The
  `syn`/`quote`/`proc-macro2` crates are still in `[dev-dependencies]`
  because `tests/schema_mirror.rs` continues to re-parse upstream
  clap-derive flag surfaces for the flag-name parity gate.

- **CHANGED**: `src/secrets.rs`. The `include!(concat!(env!("OUT_DIR"),
  "/secrets_generated.rs"));` codegen line is replaced by:
  ```rust
  pub use mnemonic_toolkit::secret_taxonomy::{SECRET_NODE_TYPES, SECRET_SLOT_SUBKEYS};
  ```
  Downstream consumers (`persistence::redact_for_persistence`,
  `secrets::slot_subkey_is_secret`, etc.) consume the toolkit-imported
  constants unchanged.

- **NEW**: compile-time supply-chain guard. A `const _: () =
  assert!(...)` block in `src/secrets.rs` asserts that the imported
  `SECRET_*` arrays equal the v0.3.3-committed snapshot (preserved as
  `v0_3_canonical_fallback::SECRET_NODE_TYPES` /
  `v0_3_canonical_fallback::SECRET_SLOT_SUBKEYS`). Catches a
  supply-chain class of regression where the toolkit dep tag could
  resolve to a build with different `SECRET_*` arrays. Maintainers
  who deliberately bump the SECRET_* set must also update the
  snapshot (or the build fails). One-cycle belt-and-suspenders per the
  architect's recommendation; will be removed in v0.5.0.

- **NEW**: `tests/secret_taxonomy_pin.rs` — four runtime backstop
  tests asserting `SECRET_*` non-empty and contains the four
  BIP-39-class entries (`phrase`, `entropy`, `xprv`, `wif`). Runs
  under default `cargo test` with no env-var requirements; replaces
  the `secrets_canonical_fallback.rs` `#[ignore]`-gated drift gate.

- **CHANGED**: `.github/workflows/schema-mirror.yml` — the
  `cargo-test-secrets-canonical-fallback` step is retired. Backstop
  testing now runs as part of `cargo-test-full-suite`.

- **CHANGED**: `pinned-upstream.toml` — `[mnemonic].tag` is now
  documentary only. Load-bearing toolkit version pin lives in
  `Cargo.toml`'s `[dependencies]` table; both should bump in lockstep.

### Why this matters

End users running `cargo install --git mnemonic-gui` get a binary
that **correctly redacts secret slot rows and node-value composites
before persisting session state**, by compile-time guarantee. There
is no longer a code path through which the redaction filter can
silently become a no-op due to missing build-time environment setup.
The v0.3.0..v0.3.2 stub-fallback class of bug is structurally
impossible in v0.4.0+.

### User action

Re-install via:
```
./scripts/install.sh mnemonic-gui --from-git --force
```
Existing `~/.config/mnemonic-gui/state.json` files written by v0.3.3
are safe (v0.3.3 also redacted correctly). Files written by
v0.3.0..v0.3.2 may contain secret material — delete them if you used
any of those versions with `--slot @N.<phrase|entropy|xprv|wif>=…` or
`--from <phrase|entropy|xprv|wif|ms1|bip38|electrum-phrase>=…`:
```
rm -i ~/.config/mnemonic-gui/state.json
```

### Closes

`secret-taxonomy-public-api-consumption` (GUI half of the cross-repo
lockstep work). Companion: `mnemonic-toolkit` v0.14.0 (tag
`mnemonic-toolkit-v0.14.0`, commit `1a52612`) closed
`secret-taxonomy-public-api-promotion`.

### Reviewer trail

- Architect dispatch (opus): produced the Option A migration sketch
  in the cross-repo FOLLOWUP entries.
- R1 toolkit review (opus): caught a Critical (the original
  `every_*_variant` closure+driver pattern was not load-bearing —
  arm-only extension could escape parity tests).
- R2 toolkit review (opus): LOCK with-1-folded; the v0.14.0 fix was
  restructured around a declarative macro pattern that ties the
  variant array and exhaustiveness check to a single input.
- R1 GUI review (opus): caught a Critical missed deletion —
  `tests/schema_mirror.rs::source_audit` mod (250 LOC) +
  `tests/fixtures/mutated_convert.rs` were the OLDER Phase 7 audit
  re-doing the same source-walker pattern that this release's
  CHANGELOG claimed to retire, against a stale v0.13.0 toolkit
  clone. Plus five Important findings (stale comments in
  `src/persistence.rs` / `src/secrets.rs:138` / `tests/persistence.rs:303` /
  `tests/secrets.rs:241`; dead `[upstream]` table in
  `pinned-upstream.toml`; orphan `MNEMONIC_GUI_UPSTREAM_ROOT` coupling
  in `tests/runner_integration.rs` — fixture is now vendored at
  `tests/fixtures/coldcard_generic_bip84_mainnet.json`; misleading
  initial reviewer-trail framing in this CHANGELOG; lingering env
  var on `cargo-test-full-suite`). All six folded in the same commit.

## [0.3.3] — 2026-05-15

### Security fix — persistence-redaction bypass in cargo-install builds

**Severity: HIGH.** Affects v0.3.0, v0.3.1, v0.3.2.

`build.rs` generates `SECRET_NODE_TYPES` and `SECRET_SLOT_SUBKEYS` by
parsing the upstream `mnemonic-toolkit` source tree's
`NodeType::is_secret_bearing()` and
`SlotSubkey::is_secret_bearing()` impls. When the upstream source is
unresolvable at build time (Step 4 of the SPEC §B.11 resolution chain),
the prior `write_stub` emitted **empty arrays**:

```rust
pub const SECRET_NODE_TYPES: &[&str] = &[];
pub const SECRET_SLOT_SUBKEYS: &[&str] = &[];
```

This is the default outcome for **every `cargo install --git
mnemonic-gui` invocation** — `cargo install` runs `build.rs` in an
isolated sandbox with no adjacent toolkit checkout, so resolution
chain Steps 1/2/3 all fail and the stub fallback is used unless the
user explicitly sets `MNEMONIC_GUI_UPSTREAM_ROOT` or
`MNEMONIC_GUI_ALLOW_UPSTREAM_CLONE=1` before running cargo install.

`persistence::redact_for_persistence` filters slot rows by
`SECRET_SLOT_SUBKEYS.contains(...)` and `NodeValueComposite` entries
by `SECRET_NODE_TYPES.contains(...)`. With both arrays empty, the
filter is a no-op. The result: a BIP-39 seed phrase typed into a slot
field (e.g., `--slot @0.phrase=<phrase>`) or into a NodeValueComposite
field (e.g., `--from phrase=<phrase>`) **persists to `state.json` in
plaintext** when the GUI saves session state on exit.

The hand-maintained `SECRET_FLAG_NAMES` constant (`--passphrase`,
`--bip38-passphrase`, `--passphrase-stdin`) was NOT affected; only the
build-generated arrays were empty under the install-path build.

### Fix

`build.rs::write_stub` now emits the **canonical** secret-class sets
as a committed-in-source fallback, NOT empty arrays:

```rust
const CANONICAL_FALLBACK_NODE_TYPES: &[&str] = &[
    "phrase", "entropy", "xprv", "wif",
    "ms1", "bip38", "electrum-phrase",
];

const CANONICAL_FALLBACK_SLOT_SUBKEYS: &[&str] =
    &["phrase", "entropy", "xprv", "wif"];
```

These mirror the upstream `is_secret_bearing()` match-arm sets at
`mnemonic-toolkit@mnemonic-toolkit-v0.13.1`
(`crates/mnemonic-toolkit/src/cmd/convert.rs:85` +
`crates/mnemonic-toolkit/src/slot_input.rs:60`). When upstream source
IS resolvable, build.rs regenerates from source as before; when not,
the fallback ships canonical values rather than empty placeholders.

### Drift gate

New `tests/secrets_canonical_fallback.rs` re-parses the upstream
`is_secret_bearing()` impls and asserts set-equality against the
committed fallback arrays. `#[ignore]`-gated by default (needs
`MNEMONIC_GUI_UPSTREAM_ROOT`). Schema-mirror CI workflow runs it via
`cargo test --test secrets_canonical_fallback -- --include-ignored`;
any upstream change to the secret-class sets that isn't mirrored here
fails CI immediately.

A second (always-on) test asserts both fallback arrays are non-empty
and contain the four BIP-39-class items (`phrase`, `entropy`, `xprv`,
`wif`) — a backstop against future regression to `&[]`.

### Verification

Reproduction (before fix, post-`cargo install --git` build):

```
SlotRow { subkey: Phrase, value: "abandon abandon ..." }
→ save() → state.json contains "subkey": "Phrase",
                                "value": "abandon abandon ..."
```

After fix:

```
SlotRow { subkey: Phrase, value: "abandon abandon ..." } → save()
→ state.json contains "rows": []   ← phrase row stripped
```

### User action

Run `./scripts/install.sh mnemonic-gui --from-git --force` (or
re-install via your preferred path) to pick up v0.3.3. If you have an
existing `~/.config/mnemonic-gui/state.json` written by v0.3.0..v0.3.2
that may contain secret material, delete it manually before launching
v0.3.3:

```
rm -i ~/.config/mnemonic-gui/state.json
```

### CVE / GHSA

Recommend filing a GHSA advisory after release tag is live. Affected
versions: v0.3.0, v0.3.1, v0.3.2. Fixed in: v0.3.3.

## [0.3.2] — 2026-05-15

Patch: replace 4 non-ASCII glyphs in user-visible schema strings with
ASCII equivalents — matches the project's existing ASCII-first
convention (per `src/form/widget.rs:36` on the `?` button). User
reported a missing-glyph (open-square) render in the `mnemonic
final-word` subcommand dropdown; defensive sweep covers the other
three same-class chars that may also lack font support on some
systems.

Replacements:
- `—` (U+2014 EM DASH) -> `--`
- `→` (U+2192 RIGHTWARDS ARROW) -> `->`
- `↔` (U+2194 LEFT RIGHT ARROW) -> `<->`
- `≤` (U+2264 LESS-THAN OR EQUAL TO) -> `<=`

Affected user-visible strings (14 lines across 4 schema files):
- `mnemonic`: 5 help/human_name strings (final-word, slot threshold
  ×2, slot help paragraph, output-path help)
- `md`: 4 human_names (Encode/Decode/Verify/Compile)
- `ms`: 3 human_names (Encode/Decode/Verify)
- `mk`: 2 human_names (Encode/Decode)

Schema-mirror invariant: help-text content is NOT gated by the
bidirectional mirror (only flag presence/absence is), so this patch
ships independently of the toolkit. All 16 schema_mirror tests + full
suite green with proper sibling-binary env setup
(MNEMONIC_GUI_UPSTREAM_ROOT + MNEMONIC_BIN / MD_BIN / MS_BIN /
MK_BIN).

## [0.3.1] — 2026-05-15

(Backfill — v0.3.1 shipped at commit 407c5ef but its CHANGELOG section
was omitted from that release commit.)

Patch: GUI-side track of the manual-gui v1.0 cycle (lockstep with
`mnemonic-toolkit-v0.13.0` + manual-gui-v1.0.0 / v1.0.1 tags).

### Added

- `src/help/` module — `manual_url_for_subcommand` /
  `manual_url_for_dropdown` / `manual_url_for_composite` helpers, with
  `MANUAL_BASE_URL` build-time overridable via the
  `MNEMONIC_GUI_MANUAL_BASE_URL` env var (default
  `https://bg002h.github.io/mnemonic-toolkit/manual-gui/`).
- 91 `?` help-icon buttons across the form scaffolding
  (per-subcommand, per-Dropdown, per-NodeValueComposite,
  per-repeating-field) — SPEC §1.6 Option C selective placement.
- `tests/widget_help_icon.rs` kittest cell: clicks the `?` next to a
  flag, asserts the right tab/manual URL is targeted via
  `ctx.open_url`.

## [0.3.0] — 2026-05-14

v0.3 catches the GUI up to `mnemonic-toolkit-v0.13.0`. Five new
`mnemonic` subcommand surfaces (`slip39-split`, `slip39-combine`,
`seed-xor-split`, `seed-xor-combine`, `final-word`) close the
v0.11..v0.13 toolkit feature gap. A v0.10..v0.13 flag-drift
correction closes the schema-mirror-invariant breach for `bundle` /
`verify-bundle` / `convert` / `derive-child` (4 `*-stdin` flags
that shipped toolkit-side without companion GUI PRs). The
schema-mirror gate now prefers `gui-schema` JSON over `--help`
regex (required for flattened nested-subcommand names like
`seed-xor-split` that clap doesn't expose at the top level), and
`assemble_argv` now correctly emits repeating-secret flags (latent
v0.2 bug that affected `--ms1`/`--mk1`/`--md1` and was surfaced by
`--share`).

### Added — 5 new mnemonic subcommand surfaces

- `slip39-split` (8 flags) + `slip39-combine` (6 flags) — Trezor
  SLIP-39 K-of-N share splitter (toolkit v0.13.0 unblocks the
  GUI-side companion FOLLOWUP).
- `seed-xor-split` (5 flags) + `seed-xor-combine` (4 flags) —
  Coldcard all-or-nothing BIP-39 ↔ BIP-39 XOR splitter (toolkit
  v0.12.0).
- `final-word` (3 flags) — BIP-39 N-1 phrase → candidate Nth-word
  set (toolkit v0.11.0).
- 3 new schema constants (`SLIP39_FROM_NODES`, `SLIP39_TO_SHAPES`,
  `PHRASE_ONLY`).
- New `FormState::composite_node()` helper for NodeValueComposite
  value-inspect (slip39-split `--language` hide-when-entropy).
- 2 new conditional fns (`slip39_split`, `slip39_combine`).
- 5 new egui_kittest cells (one per new subcommand) +
  14 new conditional-visibility cells.

### Added — v0.10..v0.13 drift correction

Closes the schema-mirror-invariant breach (FOLLOWUPS.md
`mnemonic-gui-schema-mirror`): 4 toolkit cycles shipped new
`*-stdin` flags without companion `mnemonic-gui` PRs.

- `BUNDLE_FLAGS` / `VERIFY_BUNDLE_FLAGS` / `DERIVE_CHILD_FLAGS`:
  `--passphrase-stdin` (clap `conflicts_with = "passphrase"`).
- `CONVERT_FLAGS`: `--bip38-passphrase-stdin` (clap
  `conflicts_with = "bip38_passphrase"`).
- `src/form/conditional.rs`: `bundle` / `verify_bundle` / `convert`
  fns extended with passphrase XOR clauses; NEW `derive_child` fn
  (was `None` — gained conflict at v0.13.0); stale "no conditional
  fn needed" comment deleted.
- `derive-child` SubcommandSchema `conditional: None` →
  `Some(crate::form::conditional::derive_child)`.

### Changed — pinned-upstream + workflow

- `pinned-upstream.toml`: `[mnemonic].tag`
  `mnemonic-toolkit-v0.9.0` → `mnemonic-toolkit-v0.13.0` (sibling
  pins `md` / `ms` / `mk` unchanged).
- `.github/workflows/schema-mirror.yml`: install + clone steps
  bump to `v0.13.0`.
- `src/schema/mnemonic.rs`: `pinned_version: "mnemonic 0.9.0"` →
  `"mnemonic 0.13.0"`.
- `tests/schema_mirror.rs::ci_workflow_snapshot::required_tags`
  first entry bumped.

### Fixed — latent v0.2 bugs

- `src/form/invocation.rs::assemble_argv`: repeating-secret flags
  (`--ms1` / `--mk1` / `--md1` from v0.2; `--share` from v0.3) now
  emit N occurrences via `state.values` iteration. The pre-v0.3
  path only consulted `state.secret_widgets` (singular BTreeMap
  lookup) and silently emitted at most one token. Trade-off:
  zeroize-on-drop still applies per-widget; the values-map
  `String` copies during emission are plain heap allocations.
- `tests/schema_mirror.rs::assert_schema_matches_help`: prefer
  `gui-schema` JSON over `--help` regex (required for flattened
  nested-subcommand names like `seed-xor-split` that clap's
  top-level `--help` doesn't recognize). Falls back to `--help`
  regex for `gui-schema-capable = false` CLIs.

### Design

- `design/PLAN_v0_3.md` — 3-section reviewer-LOCKed plan
  (brainstorming + SPEC + implementation plan) with P0 drift-fold
  amendment, persisted from the plan-mode artifact directory to the
  in-repo design archive (matches v0.1 / v0.2 convention).

## [0.2.0] — 2026-05-12

v0.2 expands the GUI surface from the v0.1 baseline (one CLI's
`mnemonic` subcommand surface) to all four sibling CLIs of the
m-format constellation: `mnemonic`, `md`, `ms`, `mk` — 15 additional
subcommands across 4 binaries. The release also lands the SPEC §7
machine-readable schema contract (`<cli> gui-schema`), an OS-snapshot
occlusion baseline (Phase B.2), a secret-buffer abstraction
(Phase B.1), an egui_kittest harness scaffold (Phase A.3), and the
doubled-prefix release-artifact fix (Phase A.1).

### Added — sibling-CLI surface (Phase D)

- `ms` subcommands: `decode`, `encode`, `mnemonic`, `wordlist`
  (4 new schemas in `src/schema/ms.rs`).
- `mk` subcommands: `decode`, `encode`, `derive`, `fingerprint`
  (4 new schemas in `src/schema/mk.rs`).
- `md` subcommands: `decode`, `encode`, `compile`, `derive`,
  `address`, `policy`, `id` (7 new schemas in `src/schema/md.rs`).
- `src/form/conditional.rs` — per-subcommand conditional-visibility
  functions for `ms encode`, `mk encode`, `md encode`, `md compile`,
  `md address` (SPEC §8 enumeration-discipline conformance).

### Added — schema contract (Phase C)

- `<cli> gui-schema` JSON contract (SPEC §7). All four sibling CLIs
  now expose a `gui-schema` subcommand that walks their clap
  `Command` tree and emits a machine-readable schema
  (`{version: 1, cli, subcommands: [{name, flags, positionals}]}`).
- `src/schema_check.rs::parse_gui_schema_json` + `json_flag_names`
  — runtime consumer that shells out to `<cli> gui-schema`, parses
  the JSON, and exposes the canonical per-subcommand flag-name set
  to the schema-mirror gate. Falls back to v0.1
  regex-on-`--help` if the binary lacks `gui-schema` or exits
  non-zero.
- `.github/workflows/schema-mirror.yml` — 4 new
  `smoke-gui-schema-*` steps that validate each installed sibling
  binary emits the SPEC §7 envelope on CI before the test suite runs.

### Added — secret buffer + OS occlusion (Phase B)

- `src/form/secret_widget.rs` — `SecretLineEdit` widget backed by
  `Zeroizing<Vec<u8>>` for `--passphrase` and other secret-flag
  fields. Buffer zeroes on drop, on form reset, and on app exit.
  Excluded from `Serialize` / `Debug` derives; never persisted to
  disk via `redact_for_persistence`.
- `src/platform.rs` — first `unsafe` module in the codebase;
  cfg-gated macOS / Windows / Linux occlusion impl: macOS uses
  `NSWindowSharingType::NSWindowSharingNone` via `objc2` /
  `objc2-app-kit`, Windows uses
  `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` via
  `windows-rs`, Linux logs that no compositor API is available.
- `ctrlc` crate (windows-only) — Ctrl-C handler that runs the
  same `on_exit()` cleanup path as the unix `signal_hook::iterator`
  branch (Phase A.2).

### Added — testing infrastructure (Phase A.3 + D.4)

- `egui_kittest` (v0.31.1) dev-dependency; `accesskit` feature on
  `eframe`.
- `tests/widget_interaction.rs` — 4 cells driving real egui forms:
  slot editor (cell 1), conditional visibility (cell 2),
  `ms encode` argv assembly (cell 4), `md encode` dropdown
  value-inspection (cell 5).
- `tests/widget_secret.rs` — `cell_paste_warn_modal_trigger`
  validates the paste-warn PREDICATE (`should_warn_on_paste`) +
  modal-text constant. (The live paste→modal wiring was DEAD until
  v0.40.0, which adds `tests/paste_warn_wiring_v0_40_0.rs` for the
  live check; see that entry.)
- `tests/dropdown_id_salt.rs` — source-audit regression backstop
  for the v0.1.2 ComboBox ID-collision hotfix.

### Fixed

- `.github/workflows/build.yml` — `compute-version` step strips
  the `mnemonic-gui-` prefix from `github.ref_name` into a
  `VERSION` env var; 4 artifact-name template sites now reference
  `env.VERSION` instead of `env.REF_NAME`. Pre-fix this produced
  doubled-prefix artifacts like
  `mnemonic-gui-mnemonic-gui-v0.1.0-x86_64-linux.tar.gz`.

### Pinned

- `pinned-upstream.toml` — bumped all four sibling tags in
  lockstep with the Phase C.2 PR merges:
  `mnemonic-toolkit-v0.9.0`, `descriptor-mnemonic-md-cli-v0.5.0`,
  `ms-cli-v0.2.0`, `mk-cli-v0.3.0`. All four
  `gui-schema-capable = true` (Phase C.3).

### Internal

- `FormState` lost its `Clone` derive (the new `secret_widgets:
  BTreeMap<String, SecretLineEdit>` field is intentionally
  non-cloneable to prevent accidental secret duplication).
- `PersistedState` lost its `Clone` derive for the same reason.
- `Schema::pinned_version` strings bumped per CLI to match the
  bumped sibling-binary `--version` output.
- 122 tests pass across 15 binaries at the v0.2 release commit
  (vs. ~65 at v0.1.2).

## [0.1.2] — 2026-05-12

Dropdown-bug hotfix. The three `egui::ComboBox` instances in
`src/form/widget.rs` (the `FlagKind::Dropdown` selector, the
`NodeValueComposite` node selector, and the `TaggedOrIndexed` tag
selector) all used `ComboBox::from_label("")` or `from_label(" ")`.
`from_label(label)` derives the egui widget ID from `label`; egui then
keys popup open-state, hover-state, and selection-state by that ID.
With multiple ComboBoxes on the same page all using `""` (or `" "`)
they shared an ID, so:

- The popup failed to open ("no list opens" — egui couldn't
  disambiguate which popup state to drive), and
- Hover and selection state leaked across every ComboBox on the page
  ("every list on the page gets highlighted when one list is clicked
  on" — they all shared interaction state via the shared ID).

v0.1.2 switches each ComboBox to `ComboBox::from_id_salt((const,
flag.name))`, where `flag.name: &'static str` is unique per flag. This
matches the convention already used by `src/form/slot_editor.rs:160`
(`from_id_salt(("slot_subkey", i))`).

### Fixed

- `src/form/widget.rs:26` — `Dropdown` selector now
  `from_id_salt(("flag_dropdown", flag.name))`.
- `src/form/widget.rs:60` — `NodeValueComposite` node selector now
  `from_id_salt(("flag_nodevalue", flag.name))`.
- `src/form/widget.rs:84` — `TaggedOrIndexed` tag selector now
  `from_id_salt(("flag_tagged", flag.name))`.

### Added

- `tests/dropdown_id_salt.rs` — source-audit regression that fails if
  any future edit reintroduces `ComboBox::from_label` in `widget.rs` or
  removes the `from_id_salt` invariant. Pattern follows the existing
  Phase 7 source-audit tests.

### Unchanged

- `src/main.rs:291` uses `ComboBox::from_label("subcommand")` — the
  literal `"subcommand"` label is unique and there is only one such
  ComboBox in the application, so no ID collision. Not affected by the
  bug; not touched by the fix (scope discipline).
- `src/form/slot_editor.rs:160` was already correct
  (`from_id_salt(("slot_subkey", i))`).

## [0.1.1] — 2026-05-12

First functional GUI release. v0.1.0 shipped the full architecture
(schema, form widgets, slot editor, runner, secrets, persistence, CI
gates) but its eframe loop was wired against the `egui_glow` renderer,
which is broken on KDE/KWin Wayland: after the initial 1–2 paint
cycles, the wayland event loop went stuck, ignoring cross-thread
`request_repaint()` and `send_viewport_cmd(Close)`, ignoring KWin's
`xdg_toplevel.close` events, and never reaching `on_exit()` for clean
shutdown. KDE marked the window "Not Responding" in its title bar.

v0.1.1 swaps `egui_glow` → `egui_wgpu` (Vulkan via Mesa). With the
wgpu renderer, every cross-thread wake mechanism works: `update()`
runs at the 1 Hz keepalive cadence (CPU still ~0 % at idle), KWin
sees regular surface commits (no "Not Responding" label), SIGINT /
SIGTERM route through `ViewportCommand::Close` to `on_exit()` in
~2.5 s. Real user clicks would have failed under v0.1.0; they work
under v0.1.1.

### Changed

- `eframe = "0.31"` with `default-features = false` and explicit
  `features = ["wgpu", "default_fonts", "wayland", "x11"]` (was
  `eframe = "0.29"` with default glow renderer).
- `egui = "0.31"` (was `egui = "0.29"`).

### Added

- `signal-hook = "0.3"` dependency.
- SIGINT / SIGTERM handler thread that routes through
  `ViewportCommand::Close` for graceful shutdown (zeroize sweep +
  `on_exit()`), with `process::exit(130)` fallback after 3 s if the
  event loop is unresponsive.
- 1 Hz `wayland-keepalive` background thread keeping the surface
  alive for compositor liveness heuristics.
- `init_tracing` filter suppresses `egui_wgpu` / `wgpu_hal`
  swap-chain timeout warnings at default WARN level; visible under
  `--debug` / `RUST_LOG=info`.
- 3 demo screenshots in `screenshots/` against the working wgpu
  build (replacing the v0.1.0 captures that showed the
  frozen-at-first-paint "Not Responding" GUI).

### Fixed

- The event-loop-stuck bug described above (see
  `FOLLOWUPS.md` → Resolved → `gui-glow-wayland-loop-broken`).
- `on_exit()` signature updated to match the wgpu integration's
  `fn(&mut Self)` (was `fn(&mut Self, Option<&glow::Context>)`).

### Removed

- Diagnostic instrumentation added during v0.1.1 dev (TICK label,
  HEARTBEAT dialog, update() counter, keepalive tracing log) — kept
  only the working production code paths.
- Unused `with_position` viewport hint (Wayland ignores absolute
  window positioning by protocol design).

## [0.1.0] — 2026-05-12

First release. Cross-platform GUI overlay for the m-format constellation
CLIs (`mnemonic`, `md`, `ms`, `mk`), built with `egui` in Rust.

### Phases shipped

The build followed a 10-phase converged plan
(`/home/bcg/.claude/plans/declarative-tumbling-shell.md`, 3 sections —
Brainstorm + SPEC + IMPL_PLAN — all 0C/0I after iterative architect
review). Per-phase agent-report artifacts under `design/agent-reports/`.

- **Phase 0** — Repo scaffolding + dependency pin.
- **Phase 1** — Schema types + `mnemonic` schema (5 subcommands).
- **Phase 2** — Form widget renderer + argv assembler +
  CommandLineToArgvW-compatible copy-command shell-quoting.
- **Phase 3** — SlotEditor composite widget for the
  `--slot @N.<subkey>=<value>` repeating grammar.
- **Phase 4** — Subprocess runner (deadlock-safe via
  `wait_with_output`) + tracing init + integration test.
- **Phase 5** — Conditional visibility engine (12 clap-level and
  runtime constraints from upstream `mnemonic-toolkit-v0.8.1`).
- **Phase 6** — Sibling CLI schemas (`md`, `ms`, `mk`) + path-detect
  data layer.
- **Phase 7** — Secret-handling modals + `Zeroize` + `build.rs` codegen
  of `SECRET_NODE_TYPES` / `SECRET_SLOT_SUBKEYS` from upstream
  `is_secret_bearing()` impls via `syn::parse_file` + mutation-
  detection regression fixture.
- **Phase 8** — `state.json` persistence + never-persist redaction +
  schema-version migration.
- **Phase 9** — Schema-mirror CI workflow + cross-platform build
  matrix (5 targets) + 4 sibling-repo `FOLLOWUPS.md` PRs activating
  the mirror-invariant.
- **Phase 10** — This release roll-up.

### Test corpus

93 integration tests across 9 binaries:

| Binary | Cells |
|--------|-------|
| `argv_assembler` | 10 |
| `argv_assembler_slot` | 5 |
| `conditional_visibility` | 13 |
| `copy_command` | 15 |
| `path_detect` | 9 |
| `persistence` | 11 |
| `runner_integration` | 3 |
| `schema_mirror` | 9 (incl. CI workflow snapshot) |
| `secrets` | 18 |

### Pinned upstream tags

| CLI | Tag | --version output (runtime soft-check) |
|-----|-----|----------------------------------------|
| `mnemonic` | `mnemonic-toolkit-v0.8.1` | `mnemonic 0.8.0` |
| `md` | `descriptor-mnemonic-md-cli-v0.4.3` | `md 0.4.3` |
| `ms` | `ms-cli-v0.1.0` | `ms 0.1.0` |
| `mk` | `mk-cli-v0.2.0` | `mk 0.2.0` |

### v0.1 scope

5 subcommands of `mnemonic` (bundle / verify-bundle / convert /
export-wallet / derive-child) plus 1 subcommand each for the three
siblings (md / ms / mk inspect). See SPEC §A coverage table for the
15 subcommands deferred to v0.2.

### Explicit non-mitigations (v0.2 deferrals per SPEC §14)

- Code-signing (Mac Developer ID, Windows Authenticode): unsigned in
  v0.1; see `docs/onboarding/macos-gatekeeper-walkthrough.md` and
  `docs/onboarding/windows-smartscreen-walkthrough.md` for
  first-launch workarounds.
- Installer packages (AppImage, Flatpak, .dmg, .msi): tarball/zip only.
- Package-manager taps (Homebrew, winget): cargo install + release
  binaries only.
- Custom `SecretLineEdit` with `Zeroizing<Vec<u8>>`: best-effort
  `String`-level zeroize only. FOLLOWUPS
  `gui-secret-buffer-allocator-residue`.
- OS-snapshot occlusion (`NSWindowSharingNone` /
  `WDA_EXCLUDEFROMCAPTURE`): not yet mitigated; paste-warn modal
  copy mentions this. FOLLOWUPS `gui-os-snapshot-secret-occlusion`.
- Headless egui test harness: widget rendering paths unexercised by
  tests in v0.1. FOLLOWUPS `gui-headless-test-harness-evaluation`.

### Cross-repo mirror-invariant

Activated via 4 sibling-repo FOLLOWUPS PRs merged 2026-05-12:

- bg002h/mnemonic-toolkit#13 (tag `mnemonic-toolkit-v0.8.1`)
- bg002h/descriptor-mnemonic#28 (tag `descriptor-mnemonic-md-cli-v0.4.3`)
- bg002h/mnemonic-secret#4 (tag `ms-cli-v0.1.0`)
- bg002h/mnemonic-key#7 (tag `mk-cli-v0.2.0`)

Any flag add/remove/rename or new `conflicts_with` /
`required_unless_present_any` in those upstream CLIs lands in lockstep
with a companion `mnemonic-gui` PR that bumps the schema +
`pinned-upstream.toml` tag for that CLI.
