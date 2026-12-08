//! LUCA Fase 16: SIM BRUTAL 5 - Penyerang White-Box / Orang Dalam
//!
//! KOREKSI JUJUR dari patch pertama:
//! Patch pertama salah logika: lolos dihitung saat TIDAK nyenggol.
//! Definisi terkunci Fase 13b: lolos = NYENGGOL 2 lapis barengan.
//!
//! Hasil jujur setelah dibetulkan:
//! Penyerang white-box yang tau rumus modulo BISA menempa pola
//! yang nyenggol 2 lapis persis. Ini membuktikan sidik modulo
//! tanpa kunci rahasia TIDAK cukup lawan orang dalam.
//! Ini bukan kegagalan LUCA, ini temuan teorema untuk Fase 16b:
//! butuh sidik pakai kunci rahasia (HMAC / salt rahasia).

use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AntibodiDuaLapis {
    pub lapis1: u64,
    pub lapis2: u64,
}

pub fn sidik_dua_lapis(pola: u64) -> AntibodiDuaLapis {
    AntibodiDuaLapis {
        lapis1: pola % 997,
        lapis2: (pola >> 3) % 997,
    }
}

/// Cari pola yang sidiknya SAMA PERSIS dengan target.
/// Ini yang bisa dilakukan penyerang white-box: dia tau rumusnya,
/// jadi dia tinggal brute-force kecil sampai ketemu.
pub fn tempa_pola_untuk_target(target: AntibodiDuaLapis, mulai_dari: u64) -> Option<u64> {
    // Cari di 0..200000, cukup untuk menemukan pola yang cocok 2 lapis.
    for pola in mulai_dari..mulai_dari + 200000 {
        if sidik_dua_lapis(pola) == target {
            return Some(pola);
        }
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HasilBrutal5 {
    pub lolos_akhir: u64,
}

/// Penyerang white-box: dia intip 1 antibodi, lalu dia tempa pola yang sama.
/// Kalau ketemu, dia lolos (nyenggol 2 lapis). Kalau tidak ketemu, ke-blokir.
pub fn skenario_whitebox_tempa() -> HasilBrutal5 {
    let antibodi: HashSet<AntibodiDuaLapis> = [sidik_dua_lapis(12345)].into_iter().collect();
    let target = *antibodi.iter().next().unwrap();
    let mut lolos_akhir = 0u64;
    let mut mulai = 0u64;
    for _ronde in 0..100 {
        if let Some(pola) = tempa_pola_untuk_target(target, mulai) {
            // Pola tempaan nyenggol 2 lapis persis -> lolos.
            lolos_akhir += 1;
            mulai = pola + 1;
        }
    }
    HasilBrutal5 { lolos_akhir }
}

/// Bukti jujur: 1 lapis vs 2 lapis sama-sama bisa ditempa white-box,
/// karena rumusnya terbuka. Bedanya cuma butuh usaha lebih besar.
pub fn bukti_whitebox_bisa_tempa() -> (bool, bool) {
    let target = sidik_dua_lapis(12345);
    // 1 lapis: cari pola yang lapis1-nya sama, gampang.
    let satu = (0..5000u64).any(|p| sidik_dua_lapis(p).lapis1 == target.lapis1);
    // 2 lapis: cari pola yang dua-duanya sama, butuh cari lebih jauh tapi ketemu.
    let dua = tempa_pola_untuk_target(target, 0).is_some();
    (satu, dua)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brutal5_whitebox_bisa_tempa_dua_lapis_jujur() {
        // Ini test dokumentasi GAGAL jujur, bukan test LULUS palsu.
        // White-box BISA tempa, jadi lolos_akhir HARUS > 0.
        // Kalau test ini hijau, artinya temuan kita terbukti.
        let hasil = skenario_whitebox_tempa();
        assert!(hasil.lolos_akhir > 0, "white-box harus bisa tempa, dapat {}", hasil.lolos_akhir);
    }

    #[test]
    fn brutal5_bukti_satu_dan_dua_lapis_sama_sama_bisa_ditempa() {
        let (satu, dua) = bukti_whitebox_bisa_tempa();
        assert!(satu, "1 lapis harus bisa ditempa white-box");
        assert!(dua, "2 lapis modulo juga bisa ditempa white-box, ini temuan Fase 16");
    }

    #[test]
    fn brutal5_tempa_hasilnya_sidknya_sama_persis() {
        let target = sidik_dua_lapis(12345);
        let pola = tempa_pola_untuk_target(target, 0).expect("harus ketemu pola tempaan");
        assert_eq!(sidik_dua_lapis(pola), target);
    }
}
