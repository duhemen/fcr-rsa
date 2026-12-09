
// LUCA-Fase20: SIM BRUTAL 9 - Skor Risiko + Pola Waktu
// Pelaku: arsitek + engineer LUCA itu sendiri.
// Dia tau detektor hitungan sederhana, tau max_uses, tau ttl.
// Dia nyicil pelan, hemat pakai kunci bocor, kejar detik sebelum expiry,
// dan jaga jarak antar pakai biar kelihatan normal.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RiskInput {
    pub anomaly_count: u32,
    pub burst_count: u32,
    pub night_use: bool,
    pub near_expiry_use: bool,
    pub gap_too_regular: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RiskScore {
    pub score: u32,
    pub emergency_rotation: bool,
}

pub fn risk_score(input: RiskInput) -> RiskScore {
    let mut score = 0u32;
    score += input.anomaly_count.saturating_mul(10);
    score += input.burst_count.saturating_mul(15);
    if input.night_use { score += 20; }
    if input.near_expiry_use { score += 25; }
    if input.gap_too_regular { score += 30; }
    RiskScore { score, emergency_rotation: score >= 60 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimePattern {
    pub gaps: [u64; 4],
}

pub fn is_too_regular(p: TimePattern) -> bool {
    // Pola robot: semua jeda sama persis, bukan manusia.
    p.gaps[0] != 0 && p.gaps[0] == p.gaps[1] && p.gaps[1] == p.gaps[2] && p.gaps[2] == p.gaps[3]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luca_fase20_skor_rendah_belum_rotasi_darurat() {
        let s = risk_score(RiskInput { anomaly_count: 1, burst_count: 0, night_use: false, near_expiry_use: false, gap_too_regular: false });
        assert_eq!(s.score, 10);
        assert!(!s.emergency_rotation);
    }

    #[test]
    fn luca_fase20_nyicil_pelan_tapi_pola_reguler_ketangkap() {
        let s = risk_score(RiskInput { anomaly_count: 1, burst_count: 0, night_use: false, near_expiry_use: false, gap_too_regular: true });
        assert_eq!(s.score, 40);
        // Belum darurat sendirian, tapi pola sudah menaikkan skor.
        assert!(!s.emergency_rotation);
    }

    #[test]
    fn luca_fase20_pola_reguler_plus_malam_picu_darurat() {
        let s = risk_score(RiskInput { anomaly_count: 1, burst_count: 0, night_use: true, near_expiry_use: false, gap_too_regular: true });
        assert_eq!(s.score, 60);
        assert!(s.emergency_rotation);
    }

    #[test]
    fn luca_fase20_kejar_detik_expiry_plus_burst_picu_darurat() {
        let s = risk_score(RiskInput { anomaly_count: 1, burst_count: 1, night_use: false, near_expiry_use: true, gap_too_regular: false });
        assert_eq!(s.score, 50 + 0); // 10 + 15 + 25 = 50, belum darurat
        assert!(!s.emergency_rotation);
        let s2 = risk_score(RiskInput { anomaly_count: 2, burst_count: 1, night_use: false, near_expiry_use: true, gap_too_regular: false });
        assert_eq!(s2.score, 60);
        assert!(s2.emergency_rotation);
    }

    #[test]
    fn luca_fase20_jeda_sama_persis_dibilang_robot() {
        assert!(is_too_regular(TimePattern { gaps: [10, 10, 10, 10] }));
    }

    #[test]
    fn luca_fase20_jeda_manusia_tidak_dibilang_robot() {
        assert!(!is_too_regular(TimePattern { gaps: [10, 13, 9, 22] }));
    }
}
