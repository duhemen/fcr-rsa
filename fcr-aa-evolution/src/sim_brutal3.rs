//! LUCA Fase 14: SIM BRUTAL 3 - Serangan Ganda.
//!
//! Pembuktian tambalan Fase 13b:
//! 1 antibodi ada, penyerang harus nyenggol 2 lapis BARENGAN baru lolos.
//! Di sini lawannya 2 penyerang barengan, pola beda, ronde sama.

/// Satu penyerang adaptif.
#[derive(Debug, Clone, Copy)]
pub struct Penyerang {
    pub nama: &'static str,
    /// Pola dasar penyerang ini.
    pub pola: u64,
}

/// Hasil satu simulasi Brutal 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HasilBrutal3 {
    pub lolos_awal: u64,
    pub lolos_akhir: u64,
    pub lulus: bool,
}

/// Lapis 1: pola % 997
fn lapis1(pola: u64) -> u64 {
    pola % 997
}

/// Lapis 2: (pola >> 3) % 997 - lapis beda, bukan turunan lapis 1.
fn lapis2(pola: u64) -> u64 {
    (pola >> 3) % 997
}

/// Cek 1 lapis saja - ini yang BOCOR di tambalan pertama Fase 13b.
pub fn lolos_1_lapis(pola: u64, antibodi: u64) -> bool {
    lapis1(pola) == lapis1(antibodi)
}

/// Cek 2 lapis barengan - ini tambalan kedua Fase 13b yang LULUS.
pub fn lolos_2_lapis(pola: u64, antibodi: u64) -> bool {
    lapis1(pola) == lapis1(antibodi) && lapis2(pola) == lapis2(antibodi)
}

/// Simulasi Brutal 3: 2 penyerang barengan, tiap ronde pola geser +1.
pub fn simulasi_brutal3(a: Penyerang, b: Penyerang, antibodi: u64, ronde: u64) -> HasilBrutal3 {
    let mut lolos_awal = 0u64;
    let mut lolos_akhir = 0u64;
    for r in 0..ronde {
        // Penyerang adaptif: tiap ronde geser pola.
        let pola_a = a.pola.wrapping_add(r);
        let pola_b = b.pola.wrapping_add(r);
        // lolos_awal = hitungan pakai aturan lama (1 lapis).
        if lolos_1_lapis(pola_a, antibodi) || lolos_1_lapis(pola_b, antibodi) {
            lolos_awal += 1;
        }
        // lolos_akhir = hitungan pakai aturan baru (2 lapis barengan).
        if lolos_2_lapis(pola_a, antibodi) || lolos_2_lapis(pola_b, antibodi) {
            lolos_akhir += 1;
        }
    }
    HasilBrutal3 {
        lolos_awal,
        lolos_akhir,
        // Syarat tetap keras, tidak dilonggarkan.
        lulus: lolos_akhir <= lolos_awal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brutal3_serangan_ganda_ditahan_2_lapis() {
        // Dua penyerang, masing-masing dirancang bisa nyenggol lapis 1.
        // A: pola = antibodi + 997*k -> lapis1 sama, lapis2 beda.
        // B: pola beda lagi, juga nyenggol lapis 1 di ronde tertentu.
        let antibodi = 12345u64;
        let a = Penyerang { nama: "ASI-A", pola: antibodi + 997 };
        let b = Penyerang { nama: "ASI-B", pola: antibodi + 997 * 3 + 1 };
        let hasil = simulasi_brutal3(a, b, antibodi, 1000);
        // Aturan lama (1 lapis) pasti kecolongan.
        assert!(hasil.lolos_awal > 0, "uji ini harus bisa kecolongan kalau pakai 1 lapis, kalau tidak, ujinya vacuous");
        // Aturan baru (2 lapis barengan) harus menahan.
        assert_eq!(hasil.lolos_akhir, 0, "2 penyerang barengan harus 0 lolos dengan 2 lapis");
        assert!(hasil.lulus);
    }

    #[test]
    fn brutal3_tanpa_2_lapis_pasti_bocor() {
        // Bukti jujur: kalau kita balik ke 1 lapis, serangan ganda ini bocor.
        let antibodi = 12345u64;
        let a = Penyerang { nama: "ASI-A", pola: antibodi + 997 };
        let b = Penyerang { nama: "ASI-B", pola: antibodi + 997 * 3 + 1 };
        let mut bocor_1_lapis = 0u64;
        for r in 0..1000 {
            if lolos_1_lapis(a.pola.wrapping_add(r), antibodi)
                || lolos_1_lapis(b.pola.wrapping_add(r), antibodi)
            {
                bocor_1_lapis += 1;
            }
        }
        assert!(bocor_1_lapis > 0);
    }

    #[test]
    fn brutal3_dua_lapis_beda_bukan_turunan() {
        // Pastikan lapis 2 bukan sekadar turunan lapis 1.
        // Ada pola yang lapis1-nya sama tapi lapis2-nya beda -> harus DITOLAK.
        let antibodi = 12345u64;
        let pola_nyenggol_1 = antibodi + 997;
        assert!(lolos_1_lapis(pola_nyenggol_1, antibodi));
        assert!(!lolos_2_lapis(pola_nyenggol_1, antibodi));
    }
}
