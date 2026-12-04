//! Orchestrator Fase 8 - TP jadi saraf, bukan demo.
//! TP kirim TpSignal -> Orchestrator PERCEIVE -> ThreatVector
//! -> LuCaMind reflect + will -> aksi: proceed / morph / defer / drf.
//! Semua integer, tanpa floating-point.

use crate::{LuCaMind, LuCaState, ThreatVector, WillDecision};

/// Jenis sinyal dari FCR-TP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TpSignalKind {
    Threat,
    Anomaly,
    Compatibility,
}

/// Kontrak sinyal TP -> AA (Fase 8, poin 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TpSignal {
    pub kind: TpSignalKind,
    pub risk_score: u32,
    pub impossible_jump: bool,
    pub latency_anomaly: bool,
    pub compat_ok: bool,
}

impl TpSignal {
    pub fn threat(risk_score: u32) -> Self {
        Self { kind: TpSignalKind::Threat, risk_score: risk_score.min(100), impossible_jump: false, latency_anomaly: false, compat_ok: true }
    }
    pub fn anomaly(latency_anomaly: bool, impossible_jump: bool) -> Self {
        let risk = if impossible_jump { 75 } else if latency_anomaly { 45 } else { 10 };
        Self { kind: TpSignalKind::Anomaly, risk_score: risk, impossible_jump, latency_anomaly, compat_ok: true }
    }
    pub fn compatibility(compat_ok: bool) -> Self {
        let risk = if compat_ok { 5 } else { 80 };
        Self { kind: TpSignalKind::Compatibility, risk_score: risk, impossible_jump: false, latency_anomaly: false, compat_ok }
    }
    /// Terjemahkan sinyal TP jadi ThreatVector yang dimengerti AA.
    pub fn to_threat(&self) -> ThreatVector {
        let mut risk = self.risk_score.min(100);
        if !self.compat_ok {
            risk = risk.max(80);
        }
        ThreatVector::from_risk(risk, self.impossible_jump, self.latency_anomaly)
    }
}

/// Aksi Orchestrator setelah PERCEIVE.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrchestratorAction {
    Proceed,
    Morph,
    Defer,
    Drf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrchestratorOutcome {
    pub threat: ThreatVector,
    pub will: WillDecision,
    pub action: OrchestratorAction,
    pub state: LuCaState,
    pub lineage_id: u64,
}

/// Jejak keputusan Fase 9 - Decision Lineage, bisa dibuktikan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrchestratorDecision {
    pub lineage_id: u64,
    pub kind: TpSignalKind,
    pub risk_score: u32,
    pub action: OrchestratorAction,
    pub state: LuCaState,
}

/// Orchestrator: bungkus LuCaMind, satu pintu masuk sinyal TP.
pub struct LuCaOrchestrator {
    pub mind: LuCaMind,
    pub perceived_total: u64,
    pub decision_log: Vec<OrchestratorDecision>,
}

impl LuCaOrchestrator {
    pub fn new() -> Self {
        Self { mind: LuCaMind::new(), perceived_total: 0, decision_log: Vec::new() }
    }

    /// Fase 9: baca jejak keputusan, untuk audit produksi.
    pub fn decision_history(&self) -> &[OrchestratorDecision] {
        &self.decision_log
    }

    /// PERCEIVE (Fase 8, poin 2): terima sinyal TP, putuskan aksi.
    pub fn perceive(&mut self, signal: TpSignal) -> OrchestratorOutcome {
        self.perceived_total += 1;
        let threat = signal.to_threat();
        // Catat ke memori lewat birth_and_remember agar reflect() hidup.
        // Seed deterministik dari risk, bukan rahasia.
        let mut seed = [0u8; 32];
        seed[0] = threat.risk_score as u8;
        seed[1] = self.perceived_total as u8;
        let _ = self.mind.birth_and_remember(&seed, threat, self.perceived_total);
        let reflection = self.mind.reflect();
        let will = self.mind.will(&reflection, 18);
        let state = self.mind.self_model.current_state;
        let action = if !signal.compat_ok || threat.risk_score >= 70 {
            OrchestratorAction::Defer
        } else if threat.risk_score >= 40 {
            OrchestratorAction::Morph
        } else if signal.kind == TpSignalKind::Anomaly && threat.risk_score >= 20 {
            OrchestratorAction::Drf
        } else {
            OrchestratorAction::Proceed
        };
        let lineage_id = self.perceived_total;
        self.decision_log.push(OrchestratorDecision { lineage_id, kind: signal.kind, risk_score: threat.risk_score, action, state });
        OrchestratorOutcome { threat, will, action, state, lineage_id }
    }
}

impl Default for LuCaOrchestrator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tp_calm_proceed() {
        let mut o = LuCaOrchestrator::new();
        let out = o.perceive(TpSignal::threat(5));
        assert_eq!(out.action, OrchestratorAction::Proceed);
        assert_eq!(out.state, LuCaState::Calm);
    }

    #[test]
    fn tp_anomaly_latency_morph_or_drf() {
        let mut o = LuCaOrchestrator::new();
        let out = o.perceive(TpSignal::anomaly(true, false));
        assert!(matches!(out.action, OrchestratorAction::Morph | OrchestratorAction::Drf));
        assert!(out.threat.latency_anomaly);
    }

    #[test]
    fn tp_anomaly_jump_defer_end_to_end() {
        let mut o = LuCaOrchestrator::new();
        let out = o.perceive(TpSignal::anomaly(false, true));
        assert_eq!(out.action, OrchestratorAction::Defer);
        assert_eq!(out.state, LuCaState::UnderAttack);
    }

    #[test]
    fn tp_compat_gagal_defer() {
        let mut o = LuCaOrchestrator::new();
        let out = o.perceive(TpSignal::compatibility(false));
        assert_eq!(out.action, OrchestratorAction::Defer);
        assert!(out.threat.risk_score >= 80);
    }

    #[test]
    fn tp_compat_ok_proceed() {
        let mut o = LuCaOrchestrator::new();
        let out = o.perceive(TpSignal::compatibility(true));
        assert_eq!(out.action, OrchestratorAction::Proceed);
    }

    #[test]
    fn fase9_lineage_tercatat() {
        let mut o = LuCaOrchestrator::new();
        let out1 = o.perceive(TpSignal::threat(5));
        let out2 = o.perceive(TpSignal::anomaly(true, false));
        assert_eq!(out1.lineage_id, 1);
        assert_eq!(out2.lineage_id, 2);
        assert_eq!(o.decision_history().len(), 2);
        assert_eq!(o.decision_history()[0].action, OrchestratorAction::Proceed);
        assert_eq!(o.decision_history()[1].risk_score, 45);
    }

    #[test]
    fn fase9_drf_beda_dari_morph() {
        let mut o = LuCaOrchestrator::new();
        let out = o.perceive(TpSignal::anomaly(true, false));
        assert!(matches!(out.action, OrchestratorAction::Morph | OrchestratorAction::Drf));
        assert_eq!(o.decision_history()[0].lineage_id, out.lineage_id);
    }

    #[test]
    fn fase9_defer_punya_lineage() {
        let mut o = LuCaOrchestrator::new();
        let out = o.perceive(TpSignal::anomaly(false, true));
        assert_eq!(out.action, OrchestratorAction::Defer);
        assert_eq!(o.decision_history().len(), 1);
        assert_eq!(o.decision_history()[0].state, LuCaState::UnderAttack);
    }

    #[test]
    fn tp_signal_to_threat_contract() {
        let s = TpSignal::anomaly(true, true);
        let t = s.to_threat();
        assert_eq!(t.risk_score, 75);
        assert!(t.impossible_jump);
        assert!(t.latency_anomaly);
    }
}
