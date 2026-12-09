
//! LUCA Fase 21 - SIM BRUTAL 10: Skor Belajar + Jendela Geser.
//! Pelaku: arsitek + engineer LUCA itu sendiri.
//! Dia pindah-pindah jam, campur pola reguler + acak, dan serang pelan
//! dalam jendela panjang biar lolos bobot tetap Fase 20.
//! Ditahan: bobot belajar dari histori, jendela geser 10 tick,
//! pola campuran mayoritas reguler tetap ketangkap.

#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub tick: u64,
    pub is_night: bool,
    pub is_anomaly: bool,
}

#[derive(Debug, Default)]
pub struct AdaptiveScorer {
    pub events: Vec<Event>,
}

impl AdaptiveScorer {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    pub fn record(&mut self, tick: u64, is_night: bool, is_anomaly: bool) {
        self.events.push(Event { tick, is_night, is_anomaly });
    }

    /// Bobot malam belajar dari histori: dasar 10.
    /// Makin sering serangan malam, makin besar bobotnya, maks 30.
    pub fn night_weight(&self) -> u32 {
        let total = self.events.len() as u32;
        if total == 0 {
            return 10;
        }
        let night = self.events.iter().filter(|e| e.is_night).count() as u32;
        10 + (night * 20 / total).min(20)
    }

    /// Hitung event dalam jendela geser 10 tick terakhir: [now-9, now].
    /// Event lama keluar jendela, tidak ikut menaikkan skor lagi.
    pub fn window_count(&self, now: u64) -> u32 {
        let start = now.saturating_sub(9);
        self.events.iter().filter(|e| e.tick >= start && e.tick <= now).count() as u32
    }

    /// Pola reguler versi campuran: kalau nilai jeda yang paling sering
    /// muncul itu mayoritas (>= 3 kali dan >= setengah dari semua jeda),
    /// dibaca robot, bukan manusia.
    pub fn is_regular(gaps: &[u64]) -> bool {
        if gaps.len() < 4 {
            return false;
        }
        let mut best = 0usize;
        for i in 0..gaps.len() {
            let mut c = 0usize;
            for j in 0..gaps.len() {
                if gaps[j] == gaps[i] {
                    c += 1;
                }
            }
            if c > best {
                best = c;
            }
        }
        best >= 3 && best * 2 >= gaps.len()
    }

    /// Skor gabungan adaptif: anomali + burst jendela + malam belajar
    /// + dekat expiry + pola reguler. >= 60 -> darurat.
    pub fn score(&self, now: u64, is_night: bool, is_anomaly: bool, near_expiry: bool, regular: bool) -> u32 {
        let mut s = 0u32;
        if is_anomaly {
            s += 25;
        }
        // Burst dihitung dari jendela geser, bukan total sejak awal.
        s += (self.window_count(now) * 10).min(30);
        if is_night {
            s += self.night_weight();
        }
        if near_expiry {
            s += 15;
        }
        if regular {
            s += 20;
        }
        s
    }

    pub fn is_emergency(&self, now: u64, is_night: bool, is_anomaly: bool, near_expiry: bool, regular: bool) -> bool {
        self.score(now, is_night, is_anomaly, near_expiry, regular) >= 60
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bobot_malam_naik_kalau_histori_sering_malam() {
        let mut s = AdaptiveScorer::new();
        for t in 0..8 {
            s.record(t, true, true);
        }
        for t in 8..10 {
            s.record(t, false, true);
        }
        // 10 + 8*20/10 = 26
        assert!(s.night_weight() >= 20);
    }

    #[test]
    fn bobot_malam_rendah_kalau_serangan_siang() {
        let mut s = AdaptiveScorer::new();
        s.record(0, true, true);
        for t in 1..10 {
            s.record(t, false, true);
        }
        // 10 + 1*20/10 = 12
        assert!(s.night_weight() < 15);
    }

    #[test]
    fn jendela_geser_buang_serangan_lama() {
        let mut s = AdaptiveScorer::new();
        for t in 0..5 {
            s.record(t, true, true);
        }
        // Di tick 100, jendela 91..100 kosong.
        assert_eq!(s.window_count(100), 0);
        assert!(!s.is_emergency(100, false, false, false, false));
    }

    #[test]
    fn jendela_geser_rapat_picu_darurat() {
        let mut s = AdaptiveScorer::new();
        for t in 90..95 {
            s.record(t, true, true);
        }
        // anomali 25 + burst 30 + malam ~26 = 81 >= 60
        assert!(s.is_emergency(95, true, true, false, false));
    }

    #[test]
    fn pola_campuran_mayoritas_reguler_ketangkap() {
        assert!(AdaptiveScorer::is_regular(&[10, 10, 10, 9, 10]));
        assert!(AdaptiveScorer::is_regular(&[10, 10, 10, 10]));
    }

    #[test]
    fn pola_manusia_acak_tidak_dituduh_robot() {
        assert!(!AdaptiveScorer::is_regular(&[10, 13, 9, 22]));
        assert!(!AdaptiveScorer::is_regular(&[10, 13, 9]));
    }
}
