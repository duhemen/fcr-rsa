//! ESPE v1 — Enkapsulasi + Hash + Signing (Crypto Beneran)
//! Naik dari ESPE v0 (mix_u64 + XOR tanpa auth) ke:
//! - SHA-256 untuk hash lineage
//! - ChaCha20Poly1305 (AEAD) untuk bungkus E_t
//! - Ed25519 untuk sign / verify CGC
//! Prinsip: No Self-Certifying. Primitive standar yang sudah diaudit.
//! adaptif, relate, relevan, everlasting.

use crate::EvolvedEngine;
use chacha20poly1305::{
    ChaCha20Poly1305, Key, Nonce, KeyInit,
    aead::{Aead, Payload},
};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};

// [STRIPPED 75 bytes]
// Encode / Decode E_t — dipertahankan dari v0, 40 byte, urutan tetap
// rounds(8) + rot1(4) + rot2(4) + fib_a(8) + fib_b(8) + threat_mix(8)
// [STRIPPED 75 bytes]
fn espe_encode(engine: &EvolvedEngine) -> [u8; 40] {
    let mut out = [0u8; 40];
    out[0..8].copy_from_slice(&(engine.rounds as u64).to_le_bytes());
    out[8..12].copy_from_slice(&engine.rot1.to_le_bytes());
    out[12..16].copy_from_slice(&engine.rot2.to_le_bytes());
    out[16..24].copy_from_slice(&engine.fib_a.to_le_bytes());
    out[24..32].copy_from_slice(&engine.fib_b.to_le_bytes());
    out[32..40].copy_from_slice(&engine.threat_mix.to_le_bytes());
    out
}

fn espe_decode(bytes: &[u8; 40]) -> EvolvedEngine {
    let mut r = [0u8; 8];
    r.copy_from_slice(&bytes[0..8]);
    let rounds = u64::from_le_bytes(r) as usize;

    let mut a = [0u8; 4];
    a.copy_from_slice(&bytes[8..12]);
    let rot1 = u32::from_le_bytes(a);
    a.copy_from_slice(&bytes[12..16]);
    let rot2 = u32::from_le_bytes(a);

    let mut b = [0u8; 8];
    b.copy_from_slice(&bytes[16..24]);
    let fib_a = u64::from_le_bytes(b);
    b.copy_from_slice(&bytes[24..32]);
    let fib_b = u64::from_le_bytes(b);
    b.copy_from_slice(&bytes[32..40]);
    let threat_mix = u64::from_le_bytes(b);

    EvolvedEngine { rounds, rot1, rot2, fib_a, fib_b, threat_mix }
}

// [STRIPPED 75 bytes]
// v1: SHA-256 — hash lineage
// [STRIPPED 75 bytes]
/// Hash standar untuk lineage / CGC / evidence pack.
pub fn espe_hash(data: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(data);
    let out = h.finalize();
    let mut r = [0u8; 32];
    r.copy_from_slice(&out);
    r
}

// [STRIPPED 75 bytes]
// v1: Nonce 12 byte dari nonce u64 lama — biar API lama tetap gampang dipakai
// [STRIPPED 75 bytes]
fn espe_nonce12(nonce: u64) -> [u8; 12] {
    let mut n = [0u8; 12];
    n[0..8].copy_from_slice(&nonce.to_le_bytes());
    // 4 byte terakhir 0 — domain separation ESPE v1
    n
}

// [STRIPPED 75 bytes]
// v1: ChaCha20Poly1305 — bungkus E_t dengan authentication
// Output: 40 byte ciphertext + 16 byte tag = 56 byte
// Kalau 1 byte diubah di jalan, unwrap gagal, bukan diam-diam jadi E_t rusak.
// [STRIPPED 75 bytes]
pub fn espe_wrap_v1(key: &[u8; 32], nonce: u64, engine: &EvolvedEngine) -> Vec<u8> {
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let n = espe_nonce12(nonce);
    let plain = espe_encode(engine);
    cipher
        .encrypt(Nonce::from_slice(&n), Payload { msg: &plain, aad: b"LUCA-ESPE-v1" })
        .expect("ESPE v1 wrap harus berhasil")
}

pub fn espe_unwrap_v1(key: &[u8; 32], nonce: u64, wrapped: &[u8]) -> Result<EvolvedEngine, String> {
    if wrapped.len() != 56 {
        return Err("ESPE v1: panjang wrapped harus 56 byte".to_string());
    }
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let n = espe_nonce12(nonce);
    let plain = cipher
        .decrypt(Nonce::from_slice(&n), Payload { msg: wrapped, aad: b"LUCA-ESPE-v1" })
        .map_err(|_| "ESPE v1: auth gagal — data diubah / key / nonce salah".to_string())?;
    if plain.len() != 40 {
        return Err("ESPE v1: plaintext harus 40 byte".to_string());
    }
    let mut b40 = [0u8; 40];
    b40.copy_from_slice(&plain);
    Ok(espe_decode(&b40))
}

// [STRIPPED 75 bytes]
// v1: Ed25519 — sign / verify untuk CGC
// SigningKey 32 byte, VerifyingKey 32 byte, Signature 64 byte
// [STRIPPED 75 bytes]
pub fn espe_sign(signing_key_bytes: &[u8; 32], msg: &[u8]) -> [u8; 64] {
    let sk = SigningKey::from_bytes(signing_key_bytes);
    let sig: Signature = sk.sign(msg);
    sig.to_bytes()
}

pub fn espe_verify(verifying_key_bytes: &[u8; 32], msg: &[u8], sig_bytes: &[u8; 64]) -> bool {
    let vk = match VerifyingKey::from_bytes(verifying_key_bytes) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let sig = Signature::from_bytes(sig_bytes);
    vk.verify(msg, &sig).is_ok()
}

pub fn espe_verifying_key(signing_key_bytes: &[u8; 32]) -> [u8; 32] {
    let sk = SigningKey::from_bytes(signing_key_bytes);
    sk.verifying_key().to_bytes()
}

// [STRIPPED 75 bytes]
// v0 LEGACY — dipertahankan biar kode lama / example nggak jebol
// JANGAN pakai untuk jalur baru / CGC / produksi.
// [STRIPPED 75 bytes]
use crate::engine::mix_u64;

fn espe_keystream_v0(key: &[u8; 32], nonce: u64, counter: u64) -> u64 {
    let mut acc: u64 = 0x9E3779B97F4A7C15 ^ nonce.wrapping_mul(0x2545F4914F6CDD1D) ^ counter.wrapping_mul(0x9E3779B97F4A7C15);
    for (i, b) in key.iter().enumerate() {
        acc = mix_u64(acc ^ ((*b as u64) << ((i % 8) * 8)), 0x9E3779B97F4A7C15);
    }
    mix_u64(acc, counter ^ 0xA0761D6478BD642F)
}

#[deprecated(note = "Pakai espe_wrap_v1 — v0 tanpa auth, hanya legacy")]
pub fn espe_wrap(key: &[u8; 32], nonce: u64, engine: &EvolvedEngine) -> [u8; 40] {
    let plain = espe_encode(engine);
    let mut out = [0u8; 40];
    for i in 0..5 {
        let ks = espe_keystream_v0(key, nonce, i as u64).to_le_bytes();
        for j in 0..8 {
            out[i * 8 + j] = plain[i * 8 + j] ^ ks[j];
        }
    }
    out
}

#[deprecated(note = "Pakai espe_unwrap_v1 — v0 tanpa auth, hanya legacy")]
pub fn espe_unwrap(key: &[u8; 32], nonce: u64, wrapped: &[u8; 40]) -> EvolvedEngine {
    let mut plain = [0u8; 40];
    for i in 0..5 {
        let ks = espe_keystream_v0(key, nonce, i as u64).to_le_bytes();
        for j in 0..8 {
            plain[i * 8 + j] = wrapped[i * 8 + j] ^ ks[j];
        }
    }
    espe_decode(&plain)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ThreatVector, birth};

    #[test]
    fn luca_espe_hides_engine() {
        let seed = [7u8; 32];
        let key = [3u8; 32];
        let nonce = 42u64;

        let alice = birth(&seed, ThreatVector::calm(), 0).expect("Alice harus lahir");
        let bob = birth(&seed, ThreatVector::calm(), 0).expect("Bob harus lahir");
        assert_eq!(alice, bob);

        #[allow(deprecated)]
        let wrapped = espe_wrap(&key, nonce, &alice);
        #[allow(deprecated)]
        let opened = espe_unwrap(&key, nonce, &wrapped);
        assert_eq!(opened, bob);
    }

    #[test]
    fn luca_espe_v1_aead_roundtrip_dan_auth_gagal_kalau_diubah() {
        let seed = [7u8; 32];
        let key = [3u8; 32];
        let nonce = 42u64;
        let engine = birth(&seed, ThreatVector::calm(), 0).expect("harus lahir");

        let wrapped = espe_wrap_v1(&key, nonce, &engine);
        assert_eq!(wrapped.len(), 56);

        let opened = espe_unwrap_v1(&key, nonce, &wrapped).expect("v1 harus kebuka");
        assert_eq!(opened, engine);

        // Ubah 1 byte — harus gagal, bukan diam-diam jadi E_t rusak
        let mut tampered = wrapped.clone();
        tampered[0] ^= 1;
        assert!(espe_unwrap_v1(&key, nonce, &tampered).is_err(), "tampered harus gagal auth");

        // Key salah — harus gagal
        let wrong_key = [9u8; 32];
        assert!(espe_unwrap_v1(&wrong_key, nonce, &wrapped).is_err(), "key salah harus gagal");
    }

    #[test]
    fn luca_espe_v1_hash_dan_sign() {
        // Hash: deterministik, beda input beda output
        let h1 = espe_hash(b"LUCA-gen-1");
        let h2 = espe_hash(b"LUCA-gen-1");
        let h3 = espe_hash(b"LUCA-gen-2");
        assert_eq!(h1, h2);
        assert_ne!(h1, h3);

        // Sign / Verify: signature valid, tampered gagal, key lain gagal
        let sk = [11u8; 32];
        let vk = espe_verifying_key(&sk);
        let msg = b"CGC-gen-1: lineage=abc";
        let sig = espe_sign(&sk, msg);
        assert!(espe_verify(&vk, msg, &sig));

        let mut tampered_msg = msg.to_vec();
        tampered_msg[0] ^= 1;
        assert!(!espe_verify(&vk, &tampered_msg, &sig), "msg diubah harus gagal verify");

        let other_sk = [22u8; 32];
        let other_vk = espe_verifying_key(&other_sk);
        assert!(!espe_verify(&other_vk, msg, &sig), "verifier lain harus gagal");
    }
}