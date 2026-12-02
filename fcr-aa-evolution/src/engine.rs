//! Engine — Genom C1 + C3 ARX, dan Phi (morph).

use crate::ThreatVector;

/// Genom minimal: C1 (Fibonacci-like) + C3 (ARX).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvolvedEngine {
    pub rounds: usize,
    pub rot1: u32,
    pub rot2: u32,
    pub fib_a: u64,
    pub fib_b: u64,
    pub threat_mix: u64,
}

pub(crate) fn mix_u64(mut x: u64, salt: u64) -> u64 {
    x = x.wrapping_add(salt);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
    x ^ (x >> 31)
}

/// Phi — Morfogenesis minimal.
pub fn morph(seed: &[u8; 32], threat: ThreatVector, epoch_counter: u64) -> EvolvedEngine {
    let mut acc: u64 = 0x9E3779B97F4A7C15 ^ epoch_counter.wrapping_mul(0x2545F4914F6CDD1D);
    for (i, b) in seed.iter().enumerate() {
        acc = mix_u64(acc ^ ((*b as u64) << ((i % 8) * 8)), 0x9E3779B97F4A7C15);
    }
    let threat_mix = (threat.risk_score as u64)
        .wrapping_mul(0x100000001B3)
        ^ ((threat.impossible_jump as u64) << 32)
        ^ ((threat.latency_anomaly as u64) << 40);

    let rounds = 16 + (mix_u64(acc, threat_mix) % 9) as usize;
    let rot1 = 1 + (mix_u64(acc, 0xA0761D6478BD642F) % 31) as u32;
    let rot2 = 1 + (mix_u64(acc, 0xE7037ED1A0B428DB) % 31) as u32;
    let fib_a = mix_u64(acc, 0x8EBC6AF09C88C6E3) | 1;
    let fib_b = mix_u64(acc, 0x589965CC75374CC3) | 1;

    EvolvedEngine { rounds, rot1, rot2, fib_a, fib_b, threat_mix }
}

impl EvolvedEngine {
    pub fn encrypt_block(&self, mut x: u64) -> u64 {
        for r in 0..self.rounds {
            let k = mix_u64(self.threat_mix, r as u64) ^ self.fib_a;
            x = x.rotate_left(self.rot1);
            x ^= k;
            x = x.wrapping_add(self.fib_b ^ (r as u64));
            x = x.rotate_left(self.rot2);
        }
        x
    }

    pub fn decrypt_block(&self, mut x: u64) -> u64 {
        for r in (0..self.rounds).rev() {
            let k = mix_u64(self.threat_mix, r as u64) ^ self.fib_a;
            x = x.rotate_right(self.rot2);
            x = x.wrapping_sub(self.fib_b ^ (r as u64));
            x ^= k;
            x = x.rotate_right(self.rot1);
        }
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn morph_is_deterministic() {
        let seed = [7u8; 32];
        let a = morph(&seed, ThreatVector::calm(), 0);
        let b = morph(&seed, ThreatVector::calm(), 0);
        assert_eq!(a, b);
    }

    #[test]
    fn morph_changes_with_threat() {
        let seed = [7u8; 32];
        let calm = morph(&seed, ThreatVector::calm(), 0);
        let attacked = morph(&seed, ThreatVector::from_risk(75, true, false), 0);
        assert_ne!(calm.threat_mix, attacked.threat_mix);
    }
}