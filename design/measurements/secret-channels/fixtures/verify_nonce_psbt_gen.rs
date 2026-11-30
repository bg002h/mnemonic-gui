// Generates tests-only fixture `verify-nonce.psbt`: a one-input P2WPKH PSBT (testnet keys) signed by the
// measurement harness's test seed (entropy 00..00 = "abandon ... about"), BIP 84 m/84'/1'/0'/0/0, RFC 6979
// ECDSA, SIGHASH_ALL. Optional argument: the BIP-39 passphrase of that seed (fixture verify-nonce-pw.psbt uses
// "hunter2-passphrase"). Prints the PSBT as base64. Deterministic: the same output on every run.
// Build: a scratch crate with bitcoin 0.32.9 (feature base64) and bip39 2.2.2; `cargo run -q [PASSPHRASE]`.
use bitcoin::bip32::{DerivationPath, Xpriv};
use bitcoin::hashes::Hash;
use bitcoin::psbt::Psbt;
use bitcoin::secp256k1::{Message, Secp256k1};
use bitcoin::sighash::{EcdsaSighashType, SighashCache};
use bitcoin::{absolute, transaction, Amount, CompressedPublicKey, OutPoint, ScriptBuf, Sequence, Transaction, TxIn, TxOut, Txid, Witness};
use std::str::FromStr;
fn main() {
    let secp = Secp256k1::new();
    let m = bip39::Mnemonic::from_entropy(&[0u8; 16]).unwrap();
    let master = Xpriv::new_master(bitcoin::NetworkKind::Test, &m.to_seed(std::env::args().nth(1).unwrap_or_default())).unwrap();
    let path = DerivationPath::from_str("m/84h/1h/0h/0/0").unwrap();
    let sk = master.derive_priv(&secp, &path).unwrap().private_key;
    let pk = CompressedPublicKey(sk.public_key(&secp));
    let spk = ScriptBuf::new_p2wpkh(&pk.wpubkey_hash());
    let utxo = TxOut { value: Amount::from_sat(100_000), script_pubkey: spk.clone() };
    let tx = Transaction {
        version: transaction::Version::TWO,
        lock_time: absolute::LockTime::ZERO,
        input: vec![TxIn {
            previous_output: OutPoint { txid: Txid::from_byte_array([0x11; 32]), vout: 0 },
            script_sig: ScriptBuf::new(),
            sequence: Sequence::ENABLE_RBF_NO_LOCKTIME,
            witness: Witness::new(),
        }],
        output: vec![TxOut { value: Amount::from_sat(90_000), script_pubkey: spk.clone() }],
    };
    let mut psbt = Psbt::from_unsigned_tx(tx).unwrap();
    psbt.inputs[0].witness_utxo = Some(utxo.clone());
    psbt.inputs[0].bip32_derivation.insert(pk.0, (master.fingerprint(&secp), path.clone()));
    let mut cache = SighashCache::new(&psbt.unsigned_tx);
    let h = cache.p2wpkh_signature_hash(0, &spk, utxo.value, EcdsaSighashType::All).unwrap();
    let sig = secp.sign_ecdsa(&Message::from_digest(h.to_byte_array()), &sk);
    psbt.inputs[0].partial_sigs.insert(
        bitcoin::PublicKey::new(pk.0),
        bitcoin::ecdsa::Signature { signature: sig, sighash_type: EcdsaSighashType::All },
    );
    println!("{}", psbt);
}
