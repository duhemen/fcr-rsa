//! ESPE v0 — Enkapsulasi (Jembatan)
//! PENTING: Ini BUKAN ChaCha20 / AES final.
//! Ini jembatan v0 pakai keystream dari mix_u64 yang sudah ada,
//! supaya Alice <-> Bob bisa bertukar E_t tanpa kirim polos,
//! tanpa nambah dependency. Nanti naik ke ChaCha20 di ESPE v1.
//! Sifat yang dijaga di v0: deterministik, bolak-balik eksak, kunci salah -> E_t rusak.

use crate::{EvolvedEngine, engine::mix_u64};
/// E_t dikemas jadi 40 byte, urutan tetap:
/// rounds(8) + rot1(4) + rot2(4) + fib_a(8) + fib_b(8) + threat_mix(8)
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

/// Keystream v0: campur key + nonce + counter pakai mix_u64.
fn espe_keystream(key: &[u8; 32], nonce: u64, counter: u64) -> u64 {
    let mut acc: u64 = 0x9E3779B97F4A7C15 ^ nonce.wrapping_mul(0x2545F4914F6CDD1D) ^ counter.wrapping_mul(0x9E3779B97F4A7C15);
    for (i, b) in key.iter().enumerate() {
        acc = mix_u64(acc ^ ((*b as u64) << ((i % 8) * 8)), 0x9E3779B97F4A7C15);
    }
    mix_u64(acc, counter ^ 0xA0761D6478BD642F)
}

/// Bungkus E_t: E_t -> 40 byte tersandi.
/// Alice kirim hasil ini, BUKAN E_t polos.
pub fn espe_wrap(key: &[u8; 32], nonce: u64, engine: &EvolvedEngine) -> [u8; 40] {
    let plain = espe_encode(engine);
    let mut out = [0u8; 40];
    for i in 0..5 {
        let ks = espe_keystream(key, nonce, i as u64).to_le_bytes();
        for j in 0..8 {
            out[i * 8 + j] = plain[i * 8 + j] ^ ks[j];
        }
    }
    out
}

/// Buka E_t: 40 byte tersandi -> E_t identik bit-demi-bit.
/// Harus pakai key + nonce yang sama dengan saat wrap.
pub fn espe_unwrap(key: &[u8; 32], nonce: u64, wrapped: &[u8; 40]) -> EvolvedEngine {
    let mut plain = [0u8; 40];
    for i in 0..5 {
        let ks = espe_keystream(key, nonce, i as u64).to_le_bytes();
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

        let wrapped = espe_wrap(&key, nonce, &alice);
        let opened = espe_unwrap(&key, nonce, &wrapped);
        assert_eq!(opened, bob);

        let plain = espe_encode(&alice);
        assert_ne!(wrapped, plain, "ESPE harus menyembunyikan E_t, bukan kirim polos");

        let wrong_key = [9u8; 32];
        let opened_wrong = espe_unwrap(&wrong_key, nonce, &wrapped);
        assert_ne!(opened_wrong, bob, "kunci salah harus menghasilkan E_t yang beda");
    }
}