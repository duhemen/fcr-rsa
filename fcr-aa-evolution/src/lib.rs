//! FCR-AA v0.1.0 — Otak Evolusioner (Fase 2, minimal)
//! Phi: seed + ThreatVector -> EvolvedEngine (E_t)
//! Psi_gate: tolak E_t kalau tidak bijektif eksak.
//! Semua integer, tanpa floating-point, tanpa if yang bergantung data rahasia di jalur enkripsi.
//!
//! File ini CUMA pintu depan. Logika tinggal di tiap modul.
//! adaptif, relate, relevan, everlasting.

pub mod threat;
pub mod engine;
pub mod psi;
pub mod mind;
pub mod will;
pub mod espe;
pub mod chain;
pub mod certificate;
pub mod immune;
pub mod learn;
pub mod heartbeat;
pub mod gate;
pub mod orchestrator;
pub mod chronometric;
pub mod dna;
pub mod sim_report;
pub mod sim_scenario;
pub mod sim;
pub mod sim_brutal;
pub mod sim_brutal_scenario;
pub mod sim_brutal_report;

// Biar kode lama / example tetap bisa pakai nama pendek:
// use fcr_aa_evolution::ThreatVector; dst.
pub use threat::ThreatVector;
pub use engine::{EvolvedEngine, morph};
pub use psi::{psi_gate, birth};
pub use mind::{MemoryEntry, SelfModel, LuCaState, LuCaMind, LuCaReflection};
pub use will::{WillDecision};
#[allow(deprecated)]
pub use espe::{espe_wrap, espe_unwrap, espe_hash, espe_wrap_v1, espe_unwrap_v1, espe_sign, espe_verify, espe_verifying_key};
pub use chain::{LuCaBlock, LuCaChain};
pub use certificate::{LuCaBirthCertificate};
pub use immune::{ImmuneAction, ImmuneMemory, LuCaImmune};
pub use learn::{Antibody, EpisodicMemory, Episode, WeismannFilter, distill, learn_from};

pub use heartbeat::{HeartbeatBeat, HeartbeatChain};
pub use gate::{GateEvidence, independent_gate_check};

pub use orchestrator::{TpSignal, TpSignalKind, LuCaOrchestrator, OrchestratorAction, OrchestratorOutcome, OrchestratorDecision};
pub use chronometric::{ChronometricStamp, ChronometricChain};
pub use dna::{DnaProfile, DnaVault, hash32};

 pub use sim::{SimOutcome, verify_chain, run_all, run_adaptif, run_relate, run_relevan, run_everlasting, run_ai_cryptanalyst, classify_protection, Protection};
 pub use sim_scenario::SimScenario;
 pub use sim_report::{format_outcome, format_report};

 pub use sim_brutal::{BrutalOutcome, run_all_brutal, run_superposisi, run_asi_adaptive, run_hndl, run_collusion, run_chaos};
 pub use sim_brutal_scenario::{BrutalScenario, all_brutal_scenarios};
 pub use sim_brutal_report::{format_brutal_outcome, format_brutal_report};

pub mod sim_brutal3;

pub mod sim_brutal4;
pub mod sim_brutal5;
pub mod sim_brutal5b;
pub mod sim_brutal5c;
pub mod sim_brutal6;

pub mod sim_brutal7;

pub mod sim_brutal8;
pub mod sim_brutal9;
pub mod sim_brutal10;

pub mod sim_brutal11;
