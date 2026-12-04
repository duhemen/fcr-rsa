//! LUCA-Fase12: laporan SIM.
//! Format: [Ujian X] LULUS / GAGAL + alasan

use crate::sim::SimOutcome;

/// Render 1 baris laporan.
pub fn format_outcome(o: &SimOutcome) -> String { o.label() }

/// Render semua + ringkasan. Jujur: GAGAL itu bagus, berarti SIM tidak settingan.
pub fn format_report(outcomes: &[SimOutcome]) -> String {
    let mut s = String::from("=== LUCA-SIM: Pembuktian ===\n");
    let mut lulus = 0;
    for o in outcomes {
        if o.passed { lulus += 1; }
        s.push_str(&format!("{}\n", o.label()));
    }
    s.push_str(&format!("Ringkasan: {}/{} LULUS\n", lulus, outcomes.len()));
    if lulus == outcomes.len() {
        s.push_str("Semua ujian LULUS. Jargon terbukti secara empiris di SIM ini.\n");
    } else {
        s.push_str("Ada yang GAGAL. Itu bagus: SIM jujur, bukan settingan. Perbaiki, lalu uji lagi.\n");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn report_hitung_lulus() {
        let v = vec![
            SimOutcome::new("Ujian 1 Adaptif", true, "ok"),
            SimOutcome::new("Ujian 2 Relate", false, "putus"),
        ];
        let r = format_report(&v);
        assert!(r.contains("1/2 LULUS"));
        assert!(r.contains("GAGAL"));
    }
}
