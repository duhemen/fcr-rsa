//! Laporan hasil SIM Brutal: LULUS / GAGAL + alasannya.

use crate::sim_brutal::BrutalOutcome;

/// Satu baris: [Brutal 1 Superposisi] LULUS - alasan
pub fn format_brutal_outcome(o: &BrutalOutcome) -> String {
    format!("[Brutal {} {}] {} - {} ({})", o.id, o.name, o.label(), o.reason, o.detail)
}

/// Laporan lengkap 5 ujian.
pub fn format_brutal_report(outcomes: &[BrutalOutcome]) -> String {
    let mut s = String::from("=== LUCA-SIM BRUTAL Fase 13 ===\n");
    for o in outcomes {
        s.push_str(&format_brutal_outcome(o));
        s.push('\n');
    }
    let lulus = outcomes.iter().filter(|o| o.passed).count();
    s.push_str(&format!("Ringkasan: {}/{} LULUS. Kalau ada GAGAL itu bagus, SIM jujur.\n", lulus, outcomes.len()));
    s
}
