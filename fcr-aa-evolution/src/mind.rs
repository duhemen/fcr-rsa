//! Mind — Otak LUCA: memori + model diri + refleksi + tangisan.

use crate::{EvolvedEngine, ThreatVector, psi::birth};
use crate::immune::{ImmuneAction, LuCaImmune};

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
}

impl LuCaMind {
    pub fn new() -> Self {
        Self { self_model: SelfModel::new(), memory: Vec::new(), immune: LuCaImmune::new() }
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
        return self.immune.observe(risk, trace_id);
    }

    pub fn is_quarantined(&self, trace_id: u64) -> bool {
        return self.immune.is_quarantined(trace_id);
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
}