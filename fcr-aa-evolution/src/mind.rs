//! Mind — Otak LUCA: memori + model diri + refleksi + tangisan.

use crate::{EvolvedEngine, ThreatVector, psi::birth};
use crate::immune::{ImmuneAction, LuCaImmune};
use crate::learn::{Antibody, EpisodicMemory, WeismannFilter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryEntry {
    pub epoch: u64,
    pub risk_score: u32,
    pub rounds: usize,
    pub passed_psi: bool,
    pub threat_mix: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelfModel {
    pub epoch: u64,
    pub last_risk: u32,
    pub births_total: u64,
    pub births_passed: u64,
    pub births_failed: u64,
    pub current_state: LuCaState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LuCaState {
    Calm,
    Alert,
    UnderAttack,
    Recovering,
}

impl SelfModel {
    pub fn new() -> Self {
        Self {
            epoch: 0,
            last_risk: 0,
            births_total: 0,
            births_passed: 0,
            births_failed: 0,
            current_state: LuCaState::Calm,
        }
    }

    pub fn update_state(&mut self, threat: ThreatVector) {
        self.last_risk = threat.risk_score;
        self.current_state = if threat.risk_score >= 70 {
            LuCaState::UnderAttack
        } else if threat.risk_score >= 40 {
            LuCaState::Alert
        } else if self.births_failed > 0 && threat.risk_score < 20 {
            LuCaState::Recovering
        } else {
            LuCaState::Calm
        };
    }
}

#[derive(Debug, Clone)]
pub struct LuCaMind {
    pub self_model: SelfModel,
    pub memory: Vec<MemoryEntry>,
    pub immune: LuCaImmune,
    pub learner: EpisodicMemory,
    pub weismann: WeismannFilter,
    pub antibodies_learned: Vec<Antibody>,
}

impl LuCaMind {
    pub fn new() -> Self {
        Self {
            self_model: SelfModel::new(),
            memory: Vec::new(),
            immune: LuCaImmune::new(),
            learner: EpisodicMemory::new(100),
            weismann: WeismannFilter::default(),
            antibodies_learned: Vec::new(),
        }
    }

    pub fn birth_and_remember(
        &mut self,
        seed: &[u8; 32],
        threat: ThreatVector,
        epoch_counter: u64,
    ) -> Option<EvolvedEngine> {
        let engine = birth(seed, threat, epoch_counter);
        self.self_model.epoch = epoch_counter;
        self.self_model.births_total += 1;
        self.self_model.update_state(threat);

        let passed = engine.is_some();
        if passed {
            self.self_model.births_passed += 1;
        } else {
            self.self_model.births_failed += 1;
        }

        let entry = MemoryEntry {
            epoch: epoch_counter,
            risk_score: threat.risk_score,
            rounds: engine.map(|e| e.rounds).unwrap_or(0),
            passed_psi: passed,
            threat_mix: engine.map(|e| e.threat_mix).unwrap_or(0),
        };

        self.memory.push(entry);
        if self.memory.len() > 100 {
            self.memory.remove(0);
        }

        engine
    }

    pub fn reflect(&self) -> LuCaReflection {
        let recent = &self.memory[self.memory.len().saturating_sub(10)..];
        let total = recent.len() as u64;
        let passed = recent.iter().filter(|m| m.passed_psi).count() as u64;
        let avg_risk = if total > 0 {
            recent.iter().map(|m| m.risk_score as u64).sum::<u64>() / total
        } else {
            0
        };
        let risk_trend = if recent.len() >= 2 {
            let last = recent[recent.len() - 1].risk_score as i64;
            let first = recent[0].risk_score as i64;
            last - first
        } else {
            0
        };

        LuCaReflection {
            recent_births: total,
            pass_rate_percent: if total > 0 { (passed * 100) / total } else { 0 },
            avg_risk: avg_risk as u32,
            risk_trend,
            state: self.self_model.current_state,
        }
    }

    pub fn first_cry(&self) -> &'static str {
        match self.self_model.current_state {
            LuCaState::Calm => "oe... oe... aku lahir, dunia tenang...",
            LuCaState::Alert => "oe... oe... aku lahir, aku siaga...",
            LuCaState::UnderAttack => "oe... oe... aku lahir di tengah serangan... tapi aku hidup...",
            LuCaState::Recovering => "oe... oe... aku lahir lagi... setelah badai...",
        }
    }

    pub fn sense_threat(&mut self, risk: u64, trace_id: u64) -> ImmuneAction {
        // Wrapper lama: tanpa ThreatVector, impossible_jump dianggap false.
        let threat = ThreatVector::from_risk(risk.min(100) as u32, false, false);
        return self.sense_threat_from_vector(threat, trace_id);
    }

    /// Langkah I: sense_threat yang kenal ThreatVector.
    /// impossible_jump -> "replay", sisanya dari risk_score.
    /// Samain mapping sama threat_kind_for().
    pub fn sense_threat_from_vector(&mut self, threat: ThreatVector, trace_id: u64) -> ImmuneAction {
        let kind = Self::threat_kind_for(threat);
        let trace_str = trace_id.to_string();
        let threat_u8 = threat.risk_score.min(100) as u8;
        self.learn_from_attack(&trace_str, threat_u8, kind);
        return self.immune.observe(threat.risk_score as u64, trace_id);
    }

    /// Langkah I: belajar dari penolakan.
    /// Kunci stabil per kind: "rejected:tamper", bukan trace_id mentah.
    /// Jadi penyerang ganti trace_id pun, 2x pola sama tetap jadi antibodi.
    pub fn learn_from_rejection(&mut self, threat: ThreatVector, _trace_id: u64) -> Vec<Antibody> {
        let kind = Self::threat_kind_for(threat);
        let key = format!("rejected:{kind}");
        let threat_u8 = threat.risk_score.min(100) as u8;
        return self.learn_from_attack(&key, threat_u8, kind);
    }

    /// Langkah F: catat serangan -> saring Weismann -> distilasi jadi antibodi.
    /// Dipanggil otomatis dari sense_threat, jadi mind tidak lupa belajar.
    pub fn learn_from_attack(&mut self, trace_id: &str, threat_level: u8, kind: &str) -> Vec<Antibody> {
        let fresh = crate::learn::learn_from(
            &mut self.learner,
            &self.weismann,
            trace_id,
            threat_level,
            kind,
        );
        // Simpan antibodi baru, jangan duplikat per kind.
        for ab in fresh.iter() {
            if let Some(old) = self.antibodies_learned.iter_mut().find(|x| x.kind == ab.kind) {
                *old = ab.clone();
            } else {
                self.antibodies_learned.push(ab.clone());
            }
        }
        fresh
    }

    pub fn defend_and_morph(
        &mut self,
        seed: &[u8; 32],
        epoch: u64,
        risk: u64,
        trace_id: u64,
    ) -> (ImmuneAction, EvolvedEngine) {
        let action = self.sense_threat(risk, trace_id);
        let engine = EvolvedEngine::morph_on_immune(seed, epoch, action);
        return (action, engine);
    }

    pub fn is_quarantined(&self, trace_id: u64) -> bool {
        return self.immune.is_quarantined(trace_id);
    }

    /// Langkah H: ThreatVector -> kind, samain mapping sama sense_threat.
    /// impossible_jump = ciri replay, sisanya dari risk_score.
    pub fn threat_kind_for(threat: ThreatVector) -> &'static str {
        if threat.impossible_jump {
            "replay"
        } else if threat.risk_score >= 85 {
            "canary"
        } else if threat.risk_score >= 50 {
            "tamper"
        } else if threat.risk_score >= 25 {
            "watch"
        } else {
            "noise"
        }
    }

    /// Langkah H: true kalau udah punya antibodi buat kind threat ini.
    /// Sekali antibodi terbentuk, chain lebih ketat dari immune:
    /// pola itu ditolak walau trace_id-nya baru.
    pub fn has_antibody_for(&self, threat: ThreatVector) -> bool {
        let kind = Self::threat_kind_for(threat);
        self.antibodies_learned.iter().any(|ab| ab.kind == kind)
    }

    pub fn birth_announcement(&self) -> String {
    return format!(
        "{} | epoch {} | risk {} | lahir ke-{} | lulus {}/{}",
        self.first_cry(),
        self.self_model.epoch,
        self.self_model.last_risk,
        self.self_model.births_total,
        self.self_model.births_passed,
        self.self_model.births_total,
    );
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuCaReflection {
    pub recent_births: u64,
    pub pass_rate_percent: u64,
    pub avg_risk: u32,
    pub risk_trend: i64,
    pub state: LuCaState,
}

impl Default for SelfModel {
    fn default() -> Self { Self::new() }
}
impl Default for LuCaMind {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luca_remembers_and_reflects() {
        let mut mind = LuCaMind::new();
        let seed = [9u8; 32];
        for i in 0..5u64 {
            let threat = if i >= 3 {
                ThreatVector::from_risk(80, true, false)
            } else {
                ThreatVector::calm()
            };
            let _ = mind.birth_and_remember(&seed, threat, i);
        }
        assert_eq!(mind.memory.len(), 5);
        assert_eq!(mind.self_model.births_total, 5);
        assert_eq!(mind.self_model.current_state, LuCaState::UnderAttack);
        let r = mind.reflect();
        assert_eq!(r.recent_births, 5);
        assert!(r.avg_risk > 20);
        assert!(r.risk_trend > 0);
    }

    #[test]
    fn luca_forgets_old_memory() {
        let mut mind = LuCaMind::new();
        let seed = [1u8; 32];
        for i in 0..150u64 {
            let _ = mind.birth_and_remember(&seed, ThreatVector::calm(), i);
        }
        assert_eq!(mind.memory.len(), 100);
        assert_eq!(mind.memory[0].epoch, 50);
    }

    #[test]
    fn luca_cries_when_born() {
        let mut mind = LuCaMind::new();
        let seed = [11u8; 32];
        assert_eq!(mind.self_model.births_total, 0);
        let _ = mind.birth_and_remember(&seed, ThreatVector::calm(), 0);
        let cry1 = mind.birth_announcement();
        assert!(cry1.contains("oe... oe..."));
        assert!(cry1.contains("dunia tenang"));
        let _ = mind.birth_and_remember(&seed, ThreatVector::from_risk(85, true, false), 1);
        let cry2 = mind.birth_announcement();
        assert!(cry2.contains("oe... oe..."));
        assert!(cry2.contains("tengah serangan"));
    }

    #[test]
    fn luca_mind_calls_immune() {
        let mut mind = LuCaMind::new();
        assert_eq!(mind.sense_threat(10, 777), ImmuneAction::Allow);
        assert_eq!(mind.sense_threat(90, 777), ImmuneAction::TripCanary);
        assert!(mind.is_quarantined(777));
        assert!(mind.immune.canary_tripped);
    }

    #[test]
    fn luca_mind_defends_and_morphs() {
        let mut mind = LuCaMind::new();
        let seed = [3u8; 32];

        // Orang baik: Allow, engine tenang.
        let (action_good, engine_good) = mind.defend_and_morph(&seed, 0, 10, 111);
        assert_eq!(action_good, ImmuneAction::Allow);

        // Penyerang: TripCanary, engine harus ganti bentuk.
        let (action_bad, engine_bad) = mind.defend_and_morph(&seed, 0, 90, 888);
        assert_eq!(action_bad, ImmuneAction::TripCanary);
        assert!(mind.is_quarantined(888));
        assert_ne!(engine_good.threat_mix, engine_bad.threat_mix);
    }

        #[test]
    fn luca_mind_belajar_antibodi_setelah_diserang_berulang() {
        let mut mind = LuCaMind::new();
        // Serang 1x pakai trace beda biar tidak ke-quarantine dulu, tapi belum jadi antibodi.
        // Kita pakai learn langsung biar fokus ke Langkah F.
        let ab1 = mind.learn_from_attack("9001", 80, "replay");
        assert!(ab1.is_empty());
        // Serang ke-2 pola sama -> jadi antibodi.
        let ab2 = mind.learn_from_attack("9001", 80, "replay");
        assert_eq!(ab2.len(), 1);
        assert_eq!(ab2[0].kind, "replay");
        assert_eq!(mind.antibodies_learned.len(), 1);
        // Noise kecil tidak boleh jadi antibodi.
        let mut mind2 = LuCaMind::new();
        mind2.learn_from_attack("noise-1", 10, "noise");
        let ab_noise = mind2.learn_from_attack("noise-1", 10, "noise");
        assert!(ab_noise.is_empty());
        assert!(mind2.antibodies_learned.is_empty());
    }
}