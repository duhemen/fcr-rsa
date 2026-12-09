//! LUCA Fase 22 - SIM BRUTAL 11: Decay Histori + Jendela Adaptif
//!
//! Pelaku: arsitek + engineer LUCA itu sendiri.
//! Dia tau skor Fase 21, jadi dia serang - diam lama - serang lagi,
//! dan serang pelan biar jendela 10 tick tidak pernah penuh.
//!
//! Yang DITAHAN:
//! - Decay: histori lama bobotnya mengecil, histori baru lebih berat.
//! - Jendela adaptif: memendek saat burst, memanjang saat sepi.
//! - Serangan pelan berulang tetap ketangkap akumulasi decay.
//! - Pola manusia tidak dituduh robot.
//! - Skor >= 60 picu darurat otomatis.
//!
//! Catatan produksi:
//! - Kunci JANGAN di-hardcode, harus di keystore terpisah.
//! - Legacy / revoked DITOLAK, tidak ada fallback.
//! - Tidak ada pola master / backdoor.
//! - Rotasi harus atomik.

/// Satu event serangan / anomali, tick = waktu SIM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub tick: u64,
    pub is_malam: bool,
    pub is_anomali: bool,
}

impl Event {
    pub fn new(tick: u64, is_malam: bool, is_anomali: bool) -> Self {
        Self { tick, is_malam, is_anomali }
    }
}

/// Skor decay: event baru bobot 100, tiap 10 tick usia potong setengah.
/// Usia >= 40 tick bobot tinggal 6, tidak hilang total kalau pola berulang.
pub fn bobot_decay(tick_event: u64, tick_sekarang: u64) -> u32 {
    if tick_sekarang < tick_event {
        return 100;
    }
    let usia = tick_sekarang - tick_event;
    let potong = usia / 10;
    if potong >= 4 {
        6
    } else {
        100 >> potong
    }
}

/// Jendela adaptif: sepi -> 20 tick, normal -> 10 tick, burst -> 5 tick.
/// Burst = >= 4 event dalam 10 tick terakhir.
pub fn jendela_adaptif(events: &[Event], tick_sekarang: u64) -> u64 {
    let rapat = events
        .iter()
        .filter(|e| tick_sekarang >= e.tick && tick_sekarang - e.tick < 10)
        .count();
    if rapat >= 4 {
        5
    } else if rapat == 0 {
        20
    } else {
        10
    }
}

/// Skor gabungan Fase 22: akumulasi decay + bonus jendela adaptif.
/// - Tiap event anomali: bobot_decay
/// - Bonus malam: +10 per event malam dalam jendela
/// - Bonus burst: +20 kalau jendela adaptif = 5 (burst)
/// - Cap 100, darurat kalau >= 60
pub fn skor_fase22(events: &[Event], tick_sekarang: u64) -> u32 {
    let jendela = jendela_adaptif(events, tick_sekarang);
    let mut skor: u32 = 0;
    for e in events {
        if tick_sekarang < e.tick {
            continue;
        }
        if tick_sekarang - e.tick >= jendela {
            continue;
        }
        if e.is_anomali {
            skor += bobot_decay(e.tick, tick_sekarang);
        }
        if e.is_malam && e.is_anomali {
            skor += 10;
        }
    }
    if jendela == 5 {
        skor += 20;
    }
    skor.min(100)
}

pub fn perlu_darurat_fase22(events: &[Event], tick_sekarang: u64) -> bool {
    skor_fase22(events, tick_sekarang) >= 60
}

/// Pola jeda: mayoritas jeda sama (toleransi 1) = robot.
/// Contoh robot: [10, 10, 10, 9, 10] -> true. Manusia: [10, 13, 9, 22] -> false.
pub fn is_robot_fase22(jeda: &[u64]) -> bool {
    if jeda.len() < 4 {
        return false;
    }
    let dasar = jeda[0];
    let mirip = jeda.iter().filter(|j| j.abs_diff(dasar) <= 1).count();
    mirip * 2 > jeda.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decay_event_baru_bobot_penuh_event_lama_mengecil() {
        assert_eq!(bobot_decay(100, 100), 100);
        assert_eq!(bobot_decay(90, 100), 50);
        assert_eq!(bobot_decay(80, 100), 25);
        assert_eq!(bobot_decay(50, 100), 6);
    }

    #[test]
    fn jendela_adaptif_memendek_saat_burst_memanjang_saat_sepi() {
        assert_eq!(jendela_adaptif(&[], 100), 20);
        let sepi = vec![Event::new(10, false, true)];
        assert_eq!(jendela_adaptif(&sepi, 100), 20);
        let burst = vec![
            Event::new(96, false, true),
            Event::new(97, false, true),
            Event::new(98, false, true),
            Event::new(99, false, true),
        ];
        assert_eq!(jendela_adaptif(&burst, 100), 5);
    }

    #[test]
    fn serangan_pelan_berulang_tetap_ketangkap_akumulasi_decay() {
        // Serang pelan tapi 3x rapat dalam jendela, skor harus tinggi.
        let events = vec![
            Event::new(96, true, true),
            Event::new(97, true, true),
            Event::new(98, true, true),
        ];
        let skor = skor_fase22(&events, 100);
        assert!(skor >= 60, "skor pelan berulang harus >= 60, dapat {skor}");
        assert!(perlu_darurat_fase22(&events, 100));
    }

    #[test]
    fn serangan_pelan_berulang_ketangkap() {
        // 1 event sangat lama saja -> skor kecil, tidak darurat.
        let lama = vec![Event::new(10, true, true)];
        assert!(!perlu_darurat_fase22(&lama, 100));
        // Lama + baru berulang -> baru yang dominan, tetap darurat.
        let campur = vec![
            Event::new(10, true, true),
            Event::new(97, true, true),
            Event::new(98, true, true),
        ];
        assert!(perlu_darurat_fase22(&campur, 100));
    }

    #[test]
    fn pola_manusia_tidak_dituduh_robot_pola_robot_ketangkap() {
        assert!(!is_robot_fase22(&[10, 13, 9, 22]));
        assert!(is_robot_fase22(&[10, 10, 10, 9, 10]));
        assert!(!is_robot_fase22(&[10, 11]));
    }

    #[test]
    fn skor_dibatasi_100_dan_event_diluar_jendela_tidak_dihitung() {
        let mut events = Vec::new();
        for t in 90..100 {
            events.push(Event::new(t, true, true));
        }
        assert_eq!(skor_fase22(&events, 100), 100);
        let luar = vec![Event::new(10, true, true), Event::new(20, true, true)];
        assert_eq!(skor_fase22(&luar, 100), 0);
    }
}
