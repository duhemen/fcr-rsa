//! Chain — Rantai yang Hidup.
//! Bukan Vec yang diam, tapi organisme yang tumbuh.

use crate::LuCaReflection;
use crate::ThreatVector;
use crate::mind::LuCaMind;

/// Satu mata rantai yang hidup. Bukan blok mati.
/// Dia ingat dari mana dia lahir, dan kenapa dia lahir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuCaBlock {
    pub index: u64,
    pub prev_mix: u64,      // "DNA" dari blok sebelumnya
    pub threat_mix: u64,    // ancaman saat dia lahir
    pub engine_rounds: usize,
    pub heartbeat: u64,     // detak jantungnya: epoch saat dia lahir
}

/// Rantai LUCA: bukan Vec yang diam, tapi organisme yang tumbuh.
#[derive(Debug, Clone)]
pub struct LuCaChain {
    pub mind: LuCaMind,
    pub blocks: Vec<LuCaBlock>,
}

impl LuCaChain {
    pub fn new() -> Self {
        Self { mind: LuCaMind::new(), blocks: Vec::new() }
    }

    /// Tambah 1 mata rantai yang HIDUP.
    /// Lahir dari: blok sebelumnya + ancaman sekarang + ingatan LUCA.
    /// Kalau Psi_gate menolak, rantai TIDAK putus — dia coba lahir lagi di epoch berikutnya.
    pub fn append(&mut self, seed: &[u8; 32], threat: ThreatVector, epoch: u64) -> Option<LuCaBlock> {
        let prev_mix = self.blocks.last().map(|b| b.threat_mix ^ b.engine_rounds as u64).unwrap_or(0);

        // Seed rantai: seed + DNA blok sebelumnya, biar rantai nyambung
        let mut chained_seed = *seed;
        chained_seed[0..8].copy_from_slice(&(prev_mix ^ epoch).to_le_bytes());

        let engine = self.mind.birth_and_remember(&chained_seed, threat, epoch)?;

        let block = LuCaBlock {
            index: self.blocks.len() as u64,
            prev_mix,
            threat_mix: engine.threat_mix,
            engine_rounds: engine.rounds,
            heartbeat: epoch,
        };
        self.blocks.push(block);
        Some(block)
    }

    pub fn append_guarded(
        &mut self,
        seed: &[u8; 32],
        threat: ThreatVector,
        epoch: u64,
        trace_id: u64,
    ) -> Option<LuCaBlock> {
        if self.mind.is_quarantined(trace_id) {
            return None;
        }
        // Langkah H: tolak pola yang udah punya antibodi, walau trace baru.
        if self.mind.has_antibody_for(threat) {
            return None;
        }
        return self.append(seed, threat, epoch);
    }

    /// Detak jantung rantai: apakah rantai masih hidup?
    /// Hidup = blok terakhir lahir belum terlalu lama dari epoch sekarang.
    pub fn is_alive(&self, current_epoch: u64) -> bool {
        match self.blocks.last() {
            None => false,
            Some(last) => current_epoch.wrapping_sub(last.heartbeat) <= 5,
        }
    }

    /// Kesadaran rantai: LUCA tahu rantai-nya sehat atau tidak.
    pub fn chain_reflection(&self) -> String {
        let r: LuCaReflection = self.mind.reflect();
        return format!(
            "Rantai LUCA: {} blok | {} kelahiran | lulus {}% | risk rata-rata {} | tren {} | state {:?}",
            self.blocks.len(),
            r.recent_births,
            r.pass_rate_percent,
            r.avg_risk,
            r.risk_trend,
            r.state,
        );
    }
}

impl Default for LuCaChain {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ThreatVector;

    #[test]
    fn luca_chain_is_alive() {
        let mut chain = LuCaChain::new();
        let seed = [5u8; 32];

        assert!(!chain.is_alive(0), "belum lahir = belum hidup");

        chain.append(&seed, ThreatVector::calm(), 0);
        chain.append(&seed, ThreatVector::from_risk(50, false, false), 1);
        chain.append(&seed, ThreatVector::from_risk(85, true, false), 2);

        assert_eq!(chain.blocks.len(), 3);
        assert!(chain.is_alive(2), "baru lahir = hidup");
        assert!(chain.is_alive(5), "3 epoch setelah lahir terakhir = masih hidup");
        assert!(!chain.is_alive(20), "lama tidak lahir lagi = dianggap mati");

        assert_eq!(chain.blocks[1].prev_mix, chain.blocks[0].threat_mix ^ chain.blocks[0].engine_rounds as u64);

        let s = chain.chain_reflection();
        assert!(s.contains("3 blok"));
    }

    #[test]
    fn luca_chain_rejects_quarantined_trace() {
        let mut chain = LuCaChain::new();
        let seed = [7u8; 32];

        // Penyerang 555 ketahuan jahat, imun trip canary.
        chain.mind.sense_threat(90, 555);
        assert!(chain.mind.is_quarantined(555));

        // Blok dari penyerang yang dikarantina harus ditolak.
        let rejected = chain.append_guarded(&seed, ThreatVector::calm(), 0, 555);
        assert!(rejected.is_none());
            println!("LUCA IMUN: trace 555 ditolak, karantina = {}", chain.mind.is_quarantined(555));
        // Blok dari orang baik, trace lain, harus tetap diterima.
        let accepted = chain.append_guarded(&seed, ThreatVector::calm(), 1, 556);
        assert!(accepted.is_some());
            println!("LUCA IMUN: trace 556 diterima, karantina = {}", chain.mind.is_quarantined(556));
    }

    #[test]
    fn luca_chain_rejects_antibody_trace() {
        let mut chain = LuCaChain::new();
        let seed = [7u8; 32];

        // Belajar antibodi "tamper": 2x serangan pola sama, trace 9001.
        assert!(chain.mind.learn_from_attack("9001", 80, "tamper").is_empty());
        let ab = chain.mind.learn_from_attack("9001", 80, "tamper");
        assert_eq!(ab.len(), 1);
        assert_eq!(chain.mind.antibodies_learned.len(), 1);

        // Trace BARU 9999, bukan karantina, tapi pola tamper -> harus ditolak.
        assert!(!chain.mind.is_quarantined(9999));
        let rejected = chain.append_guarded(&seed, ThreatVector::from_risk(80, false, false), 0, 9999);
        assert!(rejected.is_none());

        // Threat tenang (noise, gak ada antibodi) -> harus tetap diterima.
        let accepted = chain.append_guarded(&seed, ThreatVector::calm(), 1, 9999);
        assert!(accepted.is_some());
        assert_eq!(chain.blocks.len(), 1);
    }
}