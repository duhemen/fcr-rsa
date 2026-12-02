//! Will — Kehendak LUCA.
//! LUCA tidak disuruh, dia MEMILIH dari refleksinya sendiri.
//! - risk_trend > 0  -> naikkan rounds, waspada
//! - risk_trend < 0 + Calm -> turunkan rounds, hemat energi
//! - sisanya -> pertahankan rounds
//! Selalu dijaga di 16..=24, sama seperti EvolvedEngine.
//! Semua integer, tanpa floating-point.

use crate::{LuCaMind, LuCaReflection, LuCaState};

/// Kehendak LUCA: keputusan rounds berikutnya.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WillDecision {
    pub next_rounds: usize,
    pub reason: &'static str,
}

impl LuCaMind {
    /// Will: dari refleksi -> rounds berikutnya.
    pub fn will(&self, reflection: &LuCaReflection, current_rounds: usize) -> WillDecision {
        let current = current_rounds.clamp(16, 24);

        if reflection.risk_trend > 0 {
            let next = (current + 2).min(24);
            WillDecision {
                next_rounds: next,
                reason: "tren risiko naik, LUCA memilih waspada: rounds naik",
            }
        } else if reflection.risk_trend < 0 && reflection.state == LuCaState::Calm {
            let next = current.saturating_sub(2).max(16);
            WillDecision {
                next_rounds: next,
                reason: "tren risiko turun dan tenang, LUCA memilih hemat: rounds turun",
            }
        } else {
            WillDecision {
                next_rounds: current,
                reason: "situasi stabil, LUCA memilih bertahan: rounds tetap",
            }
        }
    }

    /// Alias yang enak dibaca: choose_next_params()
    pub fn choose_next_params(
        &self,
        reflection: &LuCaReflection,
        current_rounds: usize,
    ) -> WillDecision {
        self.will(reflection, current_rounds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luca_has_will() {
        let mind = LuCaMind::new();

        let naik = LuCaReflection {
            recent_births: 3,
            pass_rate_percent: 100,
            avg_risk: 60,
            risk_trend: 5,
            state: LuCaState::Alert,
        };
        let d1 = mind.will(&naik, 18);
        assert_eq!(d1.next_rounds, 20);

        let turun = LuCaReflection {
            recent_births: 3,
            pass_rate_percent: 100,
            avg_risk: 10,
            risk_trend: -5,
            state: LuCaState::Calm,
        };
        let d2 = mind.will(&turun, 18);
        assert_eq!(d2.next_rounds, 16);

        let stabil = LuCaReflection {
            recent_births: 3,
            pass_rate_percent: 100,
            avg_risk: 30,
            risk_trend: 0,
            state: LuCaState::Calm,
        };
        let d3 = mind.will(&stabil, 24);
        assert_eq!(d3.next_rounds, 24);
    }
}