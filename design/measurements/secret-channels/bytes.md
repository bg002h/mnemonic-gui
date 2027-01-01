Value variants (corpus.py, shared): suffixes '', '\n', '\r\n', '\r', '\n\n', '\r\n\r\n', '\n\r\n', '\r\r\n', '\n\r', '\r\r', '\n\n\n', '  ', ' \n', '  \r\n', '\t\n', '\t', '\nX'; prefixes '\n', '\r\n', ' ', '\t'; 276 channel cells.

| channel kind | measured terminator | cells |
|---|---|---|
| DashValue | '\r\n' | 69 |
| DashValue | lenient (null) | 9 |
| EnvRef | '' | 57 |
| EnvRef | lenient (null) | 19 |
| FdRef | '\r\n' | 74 |
| FdRef | lenient (null) | 1 |
| FileFlag | '\n' | 2 |
| FileFlag | '\r\n' | 2 |
| InFile | '\r\n' | 9 |
| PosDash | '\r\n' | 5 |
| StdinToggle | '\r\n' | 25 |
| StdinToggle | lenient (null) | 4 |

Lenient cells (terminator null; every mismatch is argv-fails/channel-ok, 62 are both-ok-different): `mnemonic addresses --passphrase` EnvRef; `mnemonic bundle --passphrase` EnvRef; `mnemonic convert --from entropy=` DashValue; `mnemonic convert --from xprv=` DashValue; `mnemonic convert --from minikey=` DashValue; `mnemonic convert --passphrase` EnvRef; `mnemonic convert --bip38-passphrase` EnvRef; `mnemonic restore --passphrase` EnvRef; `mnemonic verify-nonce --passphrase` EnvRef; `mnemonic derive-child --passphrase` EnvRef; `mnemonic silent-payment --passphrase` EnvRef; `mnemonic inspect --ms1` DashValue; `mnemonic inspect --ms1` EnvRef; `mnemonic inspect --ms1` FdRef; `ms derive --passphrase` EnvRef; `mnemonic derive-child --from xprv=` DashValue; `mnemonic convert --from wif=` DashValue; `mnemonic verify-bundle --passphrase` EnvRef; `mnemonic electrum-decrypt --decrypt-password` EnvRef; `mnemonic xpub-search path-of-xpub --ms1` StdinToggle(--ms1-stdin); `mnemonic xpub-search path-of-xpub --passphrase` EnvRef; `mnemonic xpub-search account-of-descriptor --ms1` StdinToggle(--ms1-stdin); `mnemonic xpub-search account-of-descriptor --passphrase` EnvRef; `mnemonic xpub-search passphrase-of-xpub --passphrase` EnvRef; `mnemonic xpub-search address-of-seed --ms1` StdinToggle(--ms1-stdin); `mnemonic xpub-search address-of-seed --passphrase` EnvRef; `mnemonic slip39 split --passphrase` EnvRef; `mnemonic slip39 combine --passphrase` EnvRef; `mnemonic convert --from bip38=` DashValue; `mnemonic slip39 split --from entropy=` DashValue; `mnemonic ms-shares split --from entropy=` DashValue; `mnemonic xpub-search passphrase-of-xpub --ms1` StdinToggle(--ms1-stdin); `mnemonic import-wallet --decrypt-password` EnvRef.

`--flag=VALUE` byte-identical to `--flag VALUE` (R3 Nm13; None = not a value-form input): None 50, True 45; not exact: none.

Per-input CLI `@env:` value rule (R3 NI7; None = no working CLI `@env:`, the GUI treats the bytes as typed): None 19, strip-one-trailing-newline 18, verbatim 58.

With NO terminator (fold 1's delivery), a wrong output at exit 0/4 on 20 cells: `mnemonic convert --bip38-passphrase` DashValue; `mnemonic convert --bip38-passphrase` FdRef; `mnemonic convert --bip38-passphrase` StdinToggle(--bip38-passphrase-stdin); `mnemonic restore --passphrase` DashValue; `mnemonic restore --passphrase` FdRef; `mnemonic restore --passphrase` StdinToggle(--passphrase-stdin); `mnemonic verify-nonce --passphrase` DashValue; `mnemonic verify-nonce --passphrase` FdRef; `mnemonic verify-nonce --passphrase` StdinToggle(--passphrase-stdin); `ms derive --passphrase` DashValue; `ms derive --passphrase` StdinToggle(--passphrase-stdin); `mnemonic verify-bundle --passphrase` DashValue; `mnemonic verify-bundle --passphrase` FdRef; `mnemonic verify-bundle --passphrase` StdinToggle(--passphrase-stdin); `mnemonic xpub-search address-of-seed --passphrase` DashValue; `mnemonic xpub-search address-of-seed --passphrase` FdRef; `mnemonic xpub-search address-of-seed --passphrase` StdinToggle(--passphrase-stdin); `mnemonic slip39 combine --passphrase` DashValue; `mnemonic slip39 combine --passphrase` FdRef; `mnemonic slip39 combine --passphrase` StdinToggle(--passphrase-stdin).
