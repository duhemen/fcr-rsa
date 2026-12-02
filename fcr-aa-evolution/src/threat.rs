//! ThreatVector — Sigma_threat, sinyal dari Auto-Mune / FCR-TP.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreatVector {
    pub risk_score: u32,
    pub impossible_jump: bool,
    pub latency_anomaly: bool,
}

impl ThreatVector {
    pub fn calm() -> Self {
        Self { risk_score: 0, impossible_jump: false, latency_anomaly: false }
    }
    pub fn from_risk(risk_score: u32, impossible_jump: bool, latency_anomaly: bool) -> Self {
        Self { risk_score: risk_score.min(100), impossible_jump, latency_anomaly }
    }
}