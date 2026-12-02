//! Psi_gate — Gerbang Karantina.

use crate::{EvolvedEngine, ThreatVector, engine::morph};

pub fn psi_gate(engine: &EvolvedEngine) -> bool {
    let test_values: [u64; 8] = [0, 1, 2, 0xDEADBEEFCAFEBABE, u64::MAX, 0x123456789ABCDEF0, 42, 0xFFFFFFFF00000000];
    for v in test_values {
        if engine.decrypt_block(engine.encrypt_block(v)) != v {
            return false;
        }
    }
    let mut fixed = 0;
    for v in test_values {
        if engine.encrypt_block(v) == v {
            fixed += 1;
        }
    }
    if fixed >= 4 {
        return false;
    }
    true
}

pub fn birth(seed: &[u8; 32], threat: ThreatVector, epoch_counter: u64) -> Option<EvolvedEngine> {
    let engine = morph(seed, threat, epoch_counter);
    if psi_gate(&engine) {
        Some(engine)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn psi_gate_passes_and_roundtrip_holds() {
        let seed = [42u8; 32];
        let engine = birth(&seed, ThreatVector::calm(), 0).expect("E_t harus lulus Psi_gate");
        for v in [0u64, 1, 12345, u64::MAX, 0xDEADBEEF] {
            assert_eq!(engine.decrypt_block(engine.encrypt_block(v)), v);
        }
    }

    #[test]
    fn thousand_mutations_all_bijective() {
        for i in 0..1000u64 {
            let mut seed = [0u8; 32];
            seed[0..8].copy_from_slice(&i.to_le_bytes());
            let engine = birth(&seed, ThreatVector::calm(), i).expect("semua mutasi harus lulus Psi_gate");
            assert_eq!(engine.decrypt_block(engine.encrypt_block(0xABCDEF)), 0xABCDEF);
        }
    }
}