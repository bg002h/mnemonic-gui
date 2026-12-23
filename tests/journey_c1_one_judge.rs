//! Journey 2026-12-23 c1, second part: ONE answer to "is this value proven
//! public for this field?", used by Run, the preview, the argv echo, both Copy
//! buttons, the draft that is saved and the draft that is loaded.

use mnemonic_gui::form::channels::{copy::copy_commands, plan};
use mnemonic_gui::form::invocation::{
    assemble_argv_with_secret_mask, render_copy_command_masked, ShellFlavor,
};
use mnemonic_gui::form::slot_model::{SlotRow, SlotState, SlotSubkey};
use mnemonic_gui::persistence::{self, PersistedState};
use mnemonic_gui::schema::{self, FlagKind, FlagValue, FormState, Schema, SubcommandSchema};

const PHRASE: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const MS1: &str = "ms10entrsqqqqqqqqqqqqqqqqqqqqqqqqqqqqcj9sxraq34v7f";
const MS1_GROUPED: &str = "ms10e ntrsq qqqqq qqqqq qqqqq qqqqq qqqqq qcj9s xraq3 4v7f";
const XPRV: &str = "xprv9s21ZrQH143K3GJpoapnV8SFfukcVBSfeCficPSGfubmSFDxo1kuHnLisriDvSnRRuL2Qrg5ggqHKNVpxR86QEC8w35uxmGoggxtQTPvfUu";
const WIF: &str = "KwDiBf89QgGbjEhKnhXJuH7LrciVrZi3qYjgd9M7rFU73sVHnoWn";
/// The first test vector of BIP-38.
const BIP38: &str = "6PRVWUbkzzsbcVac2qwfssoUJAN1Xhrg6bNk8J7Nzm5H7kxEbn2Nh2ZoGg";
const HEX_16: &str = "00000000000000000000000000000001";
const HEX_32: &str = "7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f";
/// NIP-19's own example of a secret key.
const NSEC: &str = "nsec1vl029mgpspedva04g90vltkh6fvh240zqtv9k0t9af8935ke9laqsnlfe5";

/// One sample or more of every kind of secret the pinned tools take, all from
/// their own tests or from the public texts that define them. The walk over
/// all fields uses each; [`samples_of`] ties the tools' inputs to them.
const SECRETS: &[(&str, &str)] = &[
    ("seed words", PHRASE),
    ("seed words, French", "abaisser abaisser abaisser abaisser abaisser abaisser abaisser abaisser abaisser abaisser abaisser abeille"),
    ("seed words but the last", "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon"),
    ("Electrum words", "cram swing cover prefer miss modify ritual silly deliver chunk behind inform able"),
    ("Electrum words, Spanish", "almíbar tibio superar vencer hacha peatón príncipe matar consejo polen vehículo odisea"),
    ("Electrum words, Japanese", "なのか ひろい しなん まなぶ つぶす さがす おしゃれ かわく おいかける けさき かいとう さたん"),
    ("Electrum words, Chinese", "眼 悲 叛 改 节 跃 衡 响 疆 股 遂 冬"),
    ("SLIP-39 share", "duckling enlarge academic academic agency result length solution fridge kidney coal piece deal husband erode duke ajar critical decision keyboard"),
    ("SLIP-39 share, 33 words", "western apart academic always artist resident briefing sugar woman oven coding club ajar merit pecan answer prisoner artist fraction amount desktop mild false necklace muscle photo wealthy alpha category unwrap spew losing making"),
    ("ms1", MS1),
    ("ms1 in groups", MS1_GROUPED),
    ("ms1 share", "MS12NAMEA320ZYXWVUTSRQPNMLKJHGFEDCAXRPP870HKKQRM"),
    ("SeedQR digits", "000000000000000000000000000000000000000000000003"),
    ("xprv", XPRV),
    ("WIF", WIF),
    ("BIP-38", BIP38),
    ("minikey, 22", "SzavMBLoXU6kDrqtUVmffv"),
    ("minikey, 26", "S2WSthnpsFbmS1btGUBjCNjG5r"),
    ("minikey, 30", MINIKEY),
    ("nsec", NSEC),
    ("16-byte hex", HEX_16),
    ("32-byte hex", HEX_32),
    // The mt and me tabs' own secret input: a transaction anyone can send.
    ("transaction hex", "01000000010000000000000000000000000000000000000000000000000000000000000000ffffffff4d04ffff001d0104455468652054696d65732030332f4a616e2f32303039204368616e63656c6c6f72206f6e206272696e6b206f66207365636f6e64206261696c6f757420666f722062616e6b73ffffffff0100f2052a01000000434104678afdb0fe5548271967f1a67130b7105cd6a828e03909a67962e0ea1f61deb649f6bc3f4cef38c4f35504e51ec112de5c384df7ba0b8d578a4c702b6bf11d5fac00000000"),
    ("PSBT", "cHNidP8BAHUCAAAAASaBcTce3/KF6Tet7qSze3gADAVmy7OtZGQXE8pCFxv2AAAAAAD+////AtPf9QUAAAAA"),
    ("mt1", "mt1p9h8jqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023skwkeud2229sax"),
];
const MINIKEY: &str = "S6c56bnXQiBjk9mqSYE7ykVQ7NzrRy";

/// Secret inputs whose text has no shape at all: a passphrase or a password is
/// any text, so in a public field it cannot be told from one. (In its own
/// field it is a secret by the field.)
const FREE_TEXT: &[&str] = &["--passphrase", "--bip38-passphrase", "--decrypt-password", "--hashlock-phrase"];

/// The names in [`SECRETS`] that sample the secret input `input` (a channel-table
/// key, or one made from a schema the same way); `None` for one nobody knows.
fn samples_of(input: &str) -> Option<&'static [&'static str]> {
    const PHRASES: &[&str] = &["seed words", "seed words, French", "seed words but the last"];
    const MS1S: &[&str] = &["ms1", "ms1 in groups", "ms1 share"];
    const HEX: &[&str] = &["16-byte hex", "32-byte hex"];
    let last = input.rsplit(' ').next().unwrap();
    let kind = last.rsplit('.').next().unwrap().trim_end_matches('=');
    Some(match (kind, last) {
        (_, "--share") if input.contains("slip39") => &["SLIP-39 share", "SLIP-39 share, 33 words"],
        (_, "--share") if input.contains("ms-shares") => MS1S,
        ("phrase", _) | (_, "--phrase") => PHRASES,
        ("electrum-phrase", _) => &["Electrum words", "Electrum words, Spanish", "Electrum words, Japanese", "Electrum words, Chinese"],
        ("entropy", _) | (_, "--hex") => HEX,
        ("seedqr", _) | (_, "--digits") => &["SeedQR digits"],
        ("ms1", _) | (_, "--ms1" | "<ms1>" | "<shares>") => MS1S,
        ("xprv", _) => &["xprv"],
        ("wif", _) => &["WIF"],
        ("bip38", _) => &["BIP-38"],
        ("minikey", _) => &["minikey, 22", "minikey, 26", "minikey, 30"],
        (_, "--secret") if input.contains("nostr") => &["nsec", "32-byte hex"],
        (_, "--secret") => &["seed words", "ms1", "16-byte hex", "xprv"],
        (_, "<stdin>") => &["transaction hex", "PSBT", "mt1"],
        (_, l) if FREE_TEXT.contains(&l) => &[],
        _ => return None,
    })
}

// Public values of the toolkit's own tests (cli_bip388_policy_intake.rs) and
// of `mnemonic bundle` for the all-zero test words.
const XPUB_A: &str = "xpub6FQya7zGhR92kacYsNnjreouvnHJMpXYsUXnW6NJJAJRCKsa26TzDy4LdnGhEurr3d6y1J8PJ7EEMKQp74XTqYvmGJNogYXSKDszYHtF8mX";
const XPUB_B: &str = "xpub6DnEBNkSJKBYQmsbhS1sP9cNdtU5c9PLFGCjTJmxicxc13WB8zNNGQazabQpyFAGW5bV9tMko4uBxDxjUKL6dSAcx1tEbgEHtgSqyRsekh6";
const MD1: [&str; 3] = [
    "md1fgdxlpqpqpm6jzzqqvqpdqw0za5zs4gyy55aq4vsmnhy4s6wyaypu34c7raqu8np",
    "md1fgdxlpqf2zcgefcpupmel75q5435j7seugaj5jr7qyur6vt76es5cdeyrq7zdy0d",
    "md1fgdxlpq3xa2dk8vwpj7gx74hwqxqdp083jehp5tdrfa0n5zdfkqcdlrvnh5r62jn",
];
/// BIP-341's point with no known private key.
const NUMS: &str = "50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0";
const MK1: &str = "mk1qprsqhpqqsq3cqtsleeutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qp3yxg3dpe854wq4 mk1qprsqhpp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nwa2n977sw6zh34rma0nh";

fn none(_: &str) -> Option<String> {
    None
}

fn schemas() -> [&'static Schema; 7] {
    [
        &schema::mnemonic::SCHEMA,
        &schema::md::SCHEMA,
        &schema::ms::SCHEMA,
        &schema::mk::SCHEMA,
        &schema::mr::SCHEMA,
        &schema::mt::SCHEMA,
        &schema::me::SCHEMA,
    ]
}

fn sub(schema: &'static Schema, name: &str) -> &'static SubcommandSchema {
    schema.subcommands.iter().find(|s| s.name == name).unwrap()
}

fn saved_json(key: &str, form: FormState) -> String {
    let mut st = PersistedState { schema_version: persistence::SCHEMA_VERSION, ..Default::default() };
    st.form_state_per_subcommand.insert(key.to_string(), form);
    serde_json::to_string(&persistence::redact_persisted_state(&st)).unwrap()
}

/// What a file of an earlier version, holding `form` as it is, loads as.
fn loaded_json(key: &str, form: FormState) -> String {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("state.json");
    let mut st = PersistedState { schema_version: persistence::SCHEMA_VERSION, ..Default::default() };
    st.form_state_per_subcommand.insert(key.to_string(), form);
    std::fs::write(&path, serde_json::to_vec(&st).unwrap()).unwrap();
    let back = persistence::load(&path).expect("loads");
    serde_json::to_string(&back).unwrap() + &std::fs::read_to_string(&path).unwrap()
}

/// Every place `v` could go from this form; empty when it goes nowhere.
fn leaks(sch: &'static Schema, s: &'static SubcommandSchema, st: impl Fn() -> FormState, v: &str) -> Vec<&'static str> {
    let key = format!("{}:{}", sch.cli_name, s.name);
    let mut out = Vec::new();
    match plan(sch, s, &st(), &none, "linux") {
        Ok(_) => out.push("runs"),
        Err(r) if r.to_string().contains(v) => out.push("in the refusal"),
        Err(_) => {}
    }
    let (a, b) = copy_commands(sch, s, &st(), &none);
    if a.text().is_some() || b.text().is_some() {
        out.push("copies");
    }
    let (argv, mask) = assemble_argv_with_secret_mask(sch, s, &st());
    // An assembled secret must be masked; a field the form has off is not assembled.
    let shown = render_copy_command_masked(&argv, &mask, ShellFlavor::Posix);
    if shown.contains(v) {
        out.push("in the preview");
    }
    if saved_json(&key, st()).contains(v) {
        out.push("saved");
    }
    if loaded_json(&key, st()).contains(v) {
        out.push("loaded");
    }
    out
}

/// The public fields whose own values are long hex: the tool documents them so.
/// There a bare hex cannot be told from entropy; everything else is still caught.
const TAKES_HEX: &[(&str, &str)] = &[
    ("mnemonic build-descriptor", "--hash"),
    ("mnemonic nostr", "--pubkey"),
    ("mnemonic restore", "--expect-wallet-id"),
    ("mnemonic verify-bundle", "--expect-wallet-id"),
    ("md compile", "--unspendable-key"),
    ("md encode", "--unspendable-key"),
    ("mt encode", "--from"),
    ("mt encode", "--to"),
];

/// The list of secret kinds is the tools', not ours: every secret node, slot,
/// flag, positional and stdin of the mirrored schemas, and every input of the
/// measured channel table, has its samples in the walk below.
#[test]
fn c1_every_secret_kind_of_the_tools_is_sampled() {
    let mut inputs: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    inputs.extend(mnemonic_gui::secrets::SECRET_NODE_TYPES_ARGV.iter().map(|n| format!("node {n}=")));
    inputs.extend(mnemonic_gui::secrets::SECRET_SLOT_SUBKEYS.iter().map(|n| format!("slot @N.{n}=")));
    inputs.extend(mnemonic_gui::form::channels::channel_table().keys().cloned());
    for sch in schemas() {
        for s in sch.subcommands {
            let form = format!("{} {}", sch.cli_name, s.name);
            for f in s.flags {
                match f.kind {
                    FlagKind::NodeValueComposite(nodes) => inputs.extend(
                        nodes
                            .iter()
                            .filter(|n| mnemonic_gui::secrets::node_type_is_argv_secret(n))
                            .map(|n| format!("{form} {} {n}=", f.name)),
                    ),
                    // `--passphrase-stdin` and the like name a channel.
                    FlagKind::Boolean => {}
                    _ if mnemonic_gui::secrets::flag_is_secret(f) => {
                        inputs.insert(format!("{form} {}", f.name));
                    }
                    _ => {}
                }
            }
            inputs.extend(s.positional_args.iter().filter(|p| p.secret).map(|p| format!("{form} <{}>", p.name)));
            if s.stdin_secret {
                inputs.insert(format!("{form} <stdin>"));
            }
        }
    }
    assert!(inputs.len() > 100, "{}", inputs.len());
    let mut used = std::collections::BTreeSet::new();
    for i in &inputs {
        let names = samples_of(i).unwrap_or_else(|| panic!("{i}: a kind of secret without a sample"));
        for n in names {
            assert!(SECRETS.iter().any(|(k, _)| k == n), "{i}: no sample {n:?}");
            used.insert(*n);
        }
    }
    let idle: Vec<_> = SECRETS.iter().map(|(k, _)| *k).filter(|k| !used.contains(k)).collect();
    assert!(idle.is_empty(), "samples of no input: {idle:?}");
}

/// Every field of every form, with every sample of [`SECRETS`].
#[test]
fn c1_no_secret_leaves_any_public_field_of_any_form() {
    let mut walked = 0;
    let mut bad = Vec::new();
    for sch in schemas() {
        for s in sch.subcommands {
            let form = format!("{} {}", sch.cli_name, s.name);
            let mut check = |field: &str, what: &str, v: &str, st: &dyn Fn() -> FormState| {
                walked += 1;
                let l = leaks(sch, s, st, v);
                if !l.is_empty() {
                    bad.push(format!("{form} {field}, {what}: {}", l.join(", ")));
                }
            };
            for (what, v) in SECRETS {
                let is_hex = what.ends_with("byte hex") || *what == "SeedQR digits";
                for f in s.flags {
                    if mnemonic_gui::secrets::flag_is_secret(f) || f.name == "--slot" {
                        continue;
                    }
                    if is_hex && TAKES_HEX.contains(&(form.as_str(), f.name)) {
                        continue;
                    }
                    let one = |fv: FlagValue| move || FormState::from_pairs(vec![(f.name, fv.clone())]);
                    match f.kind {
                        FlagKind::Text => check(f.name, what, v, &one(FlagValue::Text(v.to_string()))),
                        FlagKind::Path { .. } => check(f.name, what, v, &one(FlagValue::Path(v.to_string()))),
                        // The seat's file or language, and the seat number itself.
                        FlagKind::SeatRow(_) => {
                            for (n, x) in [("2", *v), (*v, "x"), (*v, "")] {
                                let fv = FlagValue::NodeValueComposite { node: n.into(), value: x.into() };
                                check(f.name, what, v, &one(fv));
                            }
                        }
                        FlagKind::NodeValueComposite(nodes) => {
                            for n in nodes {
                                if mnemonic_gui::secrets::node_type_is_argv_secret(n) {
                                    continue;
                                }
                                let fv = FlagValue::NodeValueComposite { node: n.to_string(), value: v.to_string() };
                                check(&format!("{} {n}", f.name), what, v, &one(fv));
                            }
                        }
                        _ => {}
                    }
                }
                if s.positional_args.iter().any(|p| !p.secret) {
                    check("positional", what, v, &|| FormState::default().with_positionals([v.to_string()]));
                }
                if s.allows_slots {
                    for k in [SlotSubkey::Xpub, SlotSubkey::MasterXpub, SlotSubkey::Fingerprint, SlotSubkey::Path] {
                        let row = || SlotRow { index: 0, subkey: k, value: v.to_string() };
                        check(k.as_str(), what, v, &|| {
                            FormState::default().with_slots(SlotState { rows: vec![row()] })
                        });
                    }
                }
            }
        }
    }
    assert!(walked > 1000, "walked {walked}");
    assert!(bad.is_empty(), "{} of {walked}:\n{}", bad.len(), bad.join("\n"));
}

/// The table above names real fields only, and each takes its documented hex.
#[test]
fn c1_fields_that_take_hex_still_take_it() {
    for (form, flag) in TAKES_HEX {
        let (cli, name) = form.split_once(' ').unwrap();
        let sch = schemas().into_iter().find(|s| s.cli_name == cli).unwrap();
        let s = sub(sch, name);
        assert!(s.flags.iter().any(|f| f.name == *flag), "{form} {flag}");
        let hex = if flag.contains("wallet-id") || cli == "mt" { HEX_16 } else { HEX_32 };
        let st = FormState::from_pairs(vec![(*flag, FlagValue::Text(hex.into()))]);
        let p = plan(sch, s, &st, &none, "linux").unwrap_or_else(|e| panic!("{form} {flag}: {e}"));
        assert!(p.mask.iter().all(|m| !m), "{form} {flag}");
    }
}

/// One refused field does not put the others on the screen: the preview prints
/// the form's argv beside the refusal, and each value answers for itself.
#[test]
fn c1_every_unproven_value_is_masked_whatever_else_is_refused() {
    let tk = &schema::mnemonic::SCHEMA;
    let s = sub(tk, "verify-bundle");
    let rows = |v: &str| SlotState {
        rows: vec![
            SlotRow { index: 0, subkey: SlotSubkey::Fingerprint, value: v.into() },
            SlotRow { index: 1, subkey: SlotSubkey::Xpub, value: v.into() },
        ],
    };
    // The first refusal is the kind sentence, whose preview is the masked argv.
    let st = FormState::from_pairs(vec![
        ("--from", FlagValue::Text("legal".into())),
        ("--cosigner", FlagValue::Text(XPRV.into())),
        ("--descriptor-file", FlagValue::Path(MS1.into())),
    ])
    .with_slots(rows(PHRASE));
    let r = plan(tk, s, &st, &none, "linux").unwrap_err();
    assert_eq!(r.code, "name-the-kind");
    let (argv, mask) = assemble_argv_with_secret_mask(tk, s, &st);
    let shown = render_copy_command_masked(&argv, &mask, ShellFlavor::Posix);
    for v in ["legal", XPRV, MS1, PHRASE] {
        assert!(!shown.contains(v), "{shown}");
    }

    // A composite under a public label, beside a refusal of another field.
    let s = sub(tk, "convert");
    let st = FormState::from_pairs(vec![
        ("--fingerprint", FlagValue::Text(XPRV.into())),
        ("--from", FlagValue::NodeValueComposite { node: "xpub".into(), value: PHRASE.into() }),
    ]);
    let (argv, mask) = assemble_argv_with_secret_mask(tk, s, &st);
    let shown = render_copy_command_masked(&argv, &mask, ShellFlavor::Posix);
    assert!(!shown.contains(PHRASE) && !shown.contains(XPRV), "{shown}");
}

/// A public kind proves nothing by its name: the rest must be what it says.
#[test]
fn c1_a_public_kind_holds_what_it_says() {
    let tk = &schema::mnemonic::SCHEMA;
    let policy = format!(
        r#"{{"name":"test-vault","description_template":"wsh(sortedmulti(2,@0/**,@1/**))","keys_info":["[704c7836/48'/0'/0'/2']{XPUB_A}","[97139860/48'/0'/0'/2']{XPUB_B}"]}}"#
    );
    let single = format!(
        r#"{{"name":"single","description_template":"wpkh(@0/**)","keys_info":["[704c7836/84'/0'/0']{XPUB_A}"]}}"#
    );
    let account = "xpub-search-account-of-descriptor";
    let mut good: Vec<(&str, &str, String)> = vec![
        ("addresses", "--from", format!("xpub={XPUB_A}")),
        ("addresses", "--from", "xpub=@env:MY_XPUB".into()),
        (account, "--descriptor-from", format!("bip388={policy}")),
        (account, "--descriptor-from", format!("bip388={single}")),
        (account, "--descriptor-from", "md1=-".into()),
        (account, "--descriptor-from", "literal=-".into()),
        (account, "--descriptor-from", format!("md1={}", MD1[0].to_uppercase())),
        ("xpub-search-address-of-seed", "--descriptor-from", format!("md1={}", MD1[1])),
    ];
    for d in [
        format!("wpkh([704c7836/84'/0'/0']{XPUB_A}/<0;1>/*)"),
        format!("wpkh([704c7836/84h/0h/0h]{XPUB_A}/0/*)#qqqqqqqq"),
        format!("wsh(sortedmulti(2,[704c7836/48'/0'/0'/2']{XPUB_A}/**,{XPUB_B}/**))"),
        format!("sh(wpkh({XPUB_A}/0/*))"),
        format!("tr(50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0,{{pk({XPUB_A}/0/*),and_v(v:pk({XPUB_B}/0/*),older(144))}})"),
        format!("wsh(andor(pk({XPUB_A}/0/*),sha256({HEX_32}),and_v(v:pkh({XPUB_B}/0/*),after(900000))))"),
        // The shapes of the toolkit's own taproot tests.
        format!("tr({NUMS},and_v(v:pk([73c5da0a/87'/0'/0']{XPUB_A}/<0;1>/*),after(12000000)))"),
        format!("tr({NUMS},{{pk({XPUB_A}/<0;1>/*),{{pk({XPUB_B}/<0;1>/*),pk({NUMS})}}}})"),
        format!("tr({NUMS},{{multi_a(2,{XPUB_A}/<0;1>/*,{XPUB_B}/<0;1>/*),and_v(v:pk({XPUB_B}/<0;1>/*),older(4032))}})"),
        format!("tr({NUMS},sortedmulti_a(2,[b8688df1/86'/0'/0']{XPUB_A}/<0;1>/*,[5436d724/86'/0'/0']{XPUB_B}/<0;1>/*))"),
        format!("rawtr({NUMS})"),
        "wpkh(0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798)".to_string(),
    ] {
        good.push((account, "--descriptor-from", format!("literal={d}")));
    }
    for c in MD1 {
        good.push((account, "--descriptor-from", format!("md1={c}")));
    }
    for (name, flag, v) in good {
        let st = || FormState::from_pairs(vec![(flag, FlagValue::Text(v.clone()))]);
        let p = plan(tk, sub(tk, name), &st(), &none, "linux").unwrap_or_else(|e| panic!("{name} {v}: {e}"));
        assert!(p.argv.contains(&v) && p.mask.iter().all(|m| !m), "{name} {v}");
        let core = serde_json::to_string(&v).unwrap();
        assert!(saved_json(&format!("mnemonic:{name}"), st()).contains(&core), "{name} {v}");
        assert!(loaded_json(&format!("mnemonic:{name}"), st()).contains(&core), "{name} {v}");
    }
    // The composite field's kinds, with the values `mnemonic convert` takes.
    for (node, v) in [
        ("xpub", XPUB_A),
        ("mk1", MK1),
        ("fingerprint", "5436d724"),
        ("path", "m/84'/0'/0'"),
        ("address", "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu"),
    ] {
        assert!(mnemonic_gui::secrets::public_composite_value(node, v), "{node}={v}");
    }

    let mut bad: Vec<(&str, &str, String)> = Vec::new();
    for kind in ["md1", "literal", "bip388"] {
        for (_, v) in SECRETS {
            bad.push((account, "--descriptor-from", format!("{kind}={v}")));
        }
        for v in ["abandon abandon abandon", "legal", "correct horse battery staple", "0123456789"] {
            bad.push((account, "--descriptor-from", format!("{kind}={v}")));
        }
    }
    for v in [
        // 64 hex digits are a key inside tr() only, and there only one that is a point.
        format!("literal=wpkh({NUMS})"),
        format!("literal=wsh(pk({NUMS}))"),
        format!("literal=wsh(multi(1,{XPUB_A}/0/*,{NUMS}))"),
        format!("literal=pk({HEX_32})"),
        "literal=tr(ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff)".into(),
        "literal=wpkh(02ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff)".into(),
        format!("literal=wpkh({MINIKEY})"),
        format!("bip388={}", single.replace(XPUB_A, NUMS)),
        format!("bip388={}", policy.replace(XPUB_B, HEX_32)),
        format!("bip388={}", policy.replace("test-vault", MINIKEY)),
        format!("literal=wpkh({HEX_16})"),
        format!("literal=wpkh({WIF})"),
        format!("literal=wpkh({BIP38})"),
        format!("literal=wpkh({XPUB_A}/0/*) legal winner"),
        "literal=wpkh(legal)".into(),
        "literal=legal(0)".into(),
        format!("bip388={}", policy.replace("test-vault", MS1)),
        format!("bip388={}", policy.replace("test-vault", HEX_16)),
        format!("bip388={}", policy.replace("@1/**", "legal")),
        format!("bip388={}", single.replace(XPUB_A, XPRV)),
        format!(r#"bip388={{"seed":"{PHRASE}","name":"x"}}"#),
        format!("md1={} legal", MD1[0]),
    ] {
        bad.push((account, "--descriptor-from", v));
    }
    for (_, v) in SECRETS {
        bad.push(("addresses", "--from", format!("xpub={v}")));
        bad.push(("xpub-search-address-of-seed", "--descriptor-from", format!("md1={v}")));
    }
    let mut leaked = Vec::new();
    for (name, flag, v) in bad {
        let core = v.split_once('=').unwrap().1.to_string();
        // A JSON text is escaped in the draft: look for it there as it stands.
        let l = leaks(tk, sub(tk, name), || FormState::from_pairs(vec![(flag, FlagValue::Text(v.clone()))]), &core);
        if !l.is_empty() {
            leaked.push(format!("{name} {v}: {}", l.join(", ")));
        }
    }
    assert!(leaked.is_empty(), "{}", leaked.join("\n"));
}

/// `@env:NAME` is public only when NAME is a name: a secret typed after it is
/// a secret, in a public kind and in a secret one.
#[test]
fn c1_a_secret_after_env_is_no_reference() {
    let tk = &schema::mnemonic::SCHEMA;
    let mut texts: Vec<String> = SECRETS.iter().map(|(_, v)| v.to_string()).collect();
    texts.extend([
        MS1.to_uppercase(),
        HEX_32.to_uppercase(),
        "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF".into(),
        PHRASE.replace(' ', "_").to_uppercase(),
        "legal".into(),
        "my_xpub".into(),
        "legal winner".into(),
        "1X".into(),
        "A-B".into(),
    ]);
    let mut leaked = Vec::new();
    for t in &texts {
        for (name, flag, kind) in [
            ("addresses", "--from", "xpub"),
            ("xpub-search-account-of-descriptor", "--descriptor-from", "literal"),
            ("xpub-search-address-of-seed", "--descriptor-from", "md1"),
            ("addresses", "--from", "phrase"),
            ("restore", "--from", "ms1"),
        ] {
            let v = format!("{kind}=@env:{t}");
            let l = leaks(tk, sub(tk, name), || FormState::from_pairs(vec![(flag, FlagValue::Text(v.clone()))]), t);
            if !l.is_empty() {
                leaked.push(format!("{name} {v}: {}", l.join(", ")));
            }
        }
    }
    assert!(leaked.is_empty(), "{}", leaked.join("\n"));
    for ok in ["MY_XPUB_1", "_FP", "TEST_SEED_PHRASE", "XPUB"] {
        let v = format!("xpub=@env:{ok}");
        let st = || FormState::from_pairs(vec![("--from", FlagValue::Text(v.clone()))]);
        assert!(plan(tk, sub(tk, "addresses"), &st(), &none, "linux").is_ok(), "{v}");
        assert!(saved_json("mnemonic:addresses", st()).contains(&v), "{v}");
    }
}

/// A label in front does not make a positional or a path public.
#[test]
fn c1_a_labelled_secret_in_a_positional_or_a_path_is_refused() {
    let md = &schema::md::SCHEMA;
    let tk = &schema::mnemonic::SCHEMA;
    let mixed = "Abandon ABANDON abandon abandon abandon abandon abandon abandon abandon abandon abandon About";
    let mut leaked = Vec::new();
    for v in [
        format!("phrase={PHRASE}"),
        "phrase=abandon".to_string(),
        format!("Phrase = {PHRASE}"),
        format!(" my seed = {mixed}"),
        mixed.to_string(),
        format!("ms1={MS1}"),
        format!("MS1 = {}", MS1.to_uppercase()),
        format!("entropy={HEX_16}"),
        format!("My Entropy = {HEX_32}"),
        format!("bip38={BIP38}"),
        format!("key={WIF}"),
    ] {
        let l = leaks(md, sub(md, "encode"), || FormState::default().with_positionals([v.clone()]), &v);
        if !l.is_empty() {
            leaked.push(format!("positional {v}: {}", l.join(", ")));
        }
        let path = || FormState::from_pairs(vec![("--output", FlagValue::Path(v.clone()))]);
        let l = leaks(tk, sub(tk, "restore"), path, &v);
        if !l.is_empty() {
            leaked.push(format!("path {v}: {}", l.join(", ")));
        }
    }
    // A secret as the name of a file in a folder is a secret on the command line too.
    for v in [format!("/home/u/{MS1}.txt"), format!("cards/{WIF}"), format!("./{PHRASE}.txt")] {
        let path = || FormState::from_pairs(vec![("--output", FlagValue::Path(v.clone()))]);
        let l = leaks(tk, sub(tk, "restore"), path, &v);
        if !l.is_empty() {
            leaked.push(format!("path {v}: {}", l.join(", ")));
        }
    }
    assert!(leaked.is_empty(), "{}", leaked.join("\n"));
    for p in [
        "/home/u/ms1-card.txt",
        "ms1.txt",
        "xprv-notes/out.json",
        "cards/ms1backup",
        "cards/ms1-backup-of-january-2026.txt",
        "phrase book/list.txt",
        "/run/user/1000/doc/9c5b2f1e/wallet.json",
        "psbt/7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f7f.psbt",
        "/dev/fd/5",
        "-",
    ] {
        let st = || FormState::from_pairs(vec![("--output", FlagValue::Path(p.into()))]);
        assert!(plan(tk, sub(tk, "restore"), &st(), &none, "linux").is_ok(), "{p}");
        assert!(saved_json("mnemonic:restore", st()).contains(p), "{p}");
    }
}

/// The notice about a saved seed is said for a seed, not for a mistyped
/// public value that is dropped as well.
#[test]
fn c1_a_dropped_public_value_is_not_called_a_seed() {
    for (flag, v, seed) in [
        ("--descriptor-from", format!("literal=wpkh({}x/0/*)", XPUB_A), false),
        ("--descriptor-from", format!("md1={}b", MD1[0]), false),
        ("--descriptor-from", format!("md1={PHRASE}"), true),
        ("--descriptor-from", format!("literal={HEX_16}"), true),
        ("--descriptor-from", PHRASE.to_string(), true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let mut st = PersistedState { schema_version: persistence::SCHEMA_VERSION, ..Default::default() };
        let key = "mnemonic:xpub-search-account-of-descriptor";
        st.form_state_per_subcommand
            .insert(key.into(), FormState::from_pairs(vec![(flag, FlagValue::Text(v.clone()))]));
        std::fs::write(&path, serde_json::to_vec(&st).unwrap()).unwrap();
        let back = persistence::load(&path).unwrap();
        assert!(back.form_state_per_subcommand[key].values.is_empty(), "{v}: kept");
        assert_eq!(back.load_notice.is_some(), seed, "{v}");
    }
}
