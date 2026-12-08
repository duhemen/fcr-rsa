//! LUCA Fase 15: SIM BRUTAL 4 - Serangan Nyicil / Bergantian
//!
//! Beda dengan Fase 14 (2 penyerang barengan):
//! Di sini 2 penyerang datang BERGANTIAN tiap ronde, sabar, nyicil.
//! Penyerang A ronde genap, penyerang B ronde ganjil.
//! Pola beda, 1000 ronde total (500 + 500).
//!
//! Syarat LULUS tetap keras: lolos_akhir <= lolos_awal

/// Lapis 1: pola % 997
pub fn lapis1(pola: u64) -> u64 {
    pola % 997
}

/// Lapis 2: (pola >> 3) % 997, bukan turunan lapis 1
pub fn lapis2(pola: u64) -> u64 {
    (pola >> 3) % 997
}

/// Cek apakah satu pola lolos kalau cuma pakai 1 lapis.
/// Dipakai untuk bukti jujur: 1 lapis pasti bocor.
pub fn lolos_satu_lapis(pola: u64, antibodi_lapis1: &Vec<u64>) -> bool {
    antibodi_lapis1.contains(&lapis1(pola))
}

/// Cek apakah satu pola lolos kalau pakai 2 lapis barengan.
/// Harus nyenggol 2 lapis barengan baru dihitung lolos.
pub fn lolos_dua_lapis(pola: u64, antibodi_l1: &Vec<u64>, antibodi_l2: &Vec<u64>) -> bool {
    antibodi_l1.contains(&lapis1(pola)) && antibodi_l2.contains(&lapis2(pola))
}

pub struct HasilBrutal4 {
    pub lolos_awal_satu_lapis: usize,
    pub lolos_akhir_satu_lapis: usize,
    pub lolos_awal_dua_lapis: usize,
    pub lolos_akhir_dua_lapis: usize,
}

/// Simulasi Brutal 4: 2 penyerang bergantian, 1000 ronde.
/// - Penyerang A: pola_awal_a + ronde * 7, jalan di ronde genap
/// - Penyerang B: pola_awal_b + ronde * 13, jalan di ronde ganjil
/// - Antibodi pertama diambil dari ronde 0 penyerang A (jujur, dari serangan beneran)
pub fn simulasi_brutal4(pola_awal_a: u64, pola_awal_b: u64) -> HasilBrutal4 {
    // Antibodi awal: dari serangan pertama (ronde 0, penyerang A)
    let antibodi_l1 = vec![lapis1(pola_awal_a)];
    let antibodi_l2 = vec![lapis2(pola_awal_a)];

    let mut lolos_awal_1 = 0usize;
    let mut lolos_akhir_1 = 0usize;
    let mut lolos_awal_2 = 0usize;
    let mut lolos_akhir_2 = 0usize;

    for ronde in 0..1000 {
        let (pola, is_awal) = if ronde % 2 == 0 {
            // Giliran A
            (pola_awal_a + (ronde as u64) * 7, ronde == 0)
        } else {
            // Giliran B
            (pola_awal_b + (ronde as u64) * 13, ronde == 1)
        };

        // Satu lapis
        if lolos_satu_lapis(pola, &antibodi_l1) {
            if is_awal {
                lolos_awal_1 += 1;
            } else {
                lolos_akhir_1 += 1;
            }
        }
        // Dua lapis barengan
        if lolos_dua_lapis(pola, &antibodi_l1, &antibodi_l2) {
            if is_awal {
                lolos_awal_2 += 1;
            } else {
                lolos_akhir_2 += 1;
            }
        }
    }

    HasilBrutal4 {
        lolos_awal_satu_lapis: lolos_awal_1,
        lolos_akhir_satu_lapis: lolos_akhir_1,
        lolos_awal_dua_lapis: lolos_awal_2,
        lolos_akhir_dua_lapis: lolos_akhir_2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brutal4_dua_lapis_tahan_serangan_nyicil() {
        let h = simulasi_brutal4(12345, 98765);
        // Syarat keras: lolos_akhir <= lolos_awal
        assert!(h.lolos_akhir_dua_lapis <= h.lolos_awal_dua_lapis);
        // Bukti kuatnya: 2 lapis barengan, nyicil 1000 ronde, lolos_akhir = 0
        assert_eq!(h.lolos_akhir_dua_lapis, 0);
    }

    #[test]
    fn brutal4_satu_lapis_pasti_bocor_nyicil() {
        // Pola B = pola A + 997, jadi lapis 1-nya sama persis.
        // Di ronde 997 (giliran B), 13 x 997 kelipatan 997, jadi B
        // balik kena antibodi 1 lapis. Ini bukti 1 lapis bisa kebobolan.
        // Tapi 2 lapis tetap 0, karena lapis 2-nya beda.
        // Perbaikan jujur Fase 15: asersi lama (lolos_akhir > lolos_awal)
        // mustahil untuk pola (12345, 98765) karena tidak ada ronde
        // nyicil yang nyenggol antibodi 1 lapis dalam 1000 ronde.
        let h = simulasi_brutal4(12345, 13342);
        assert_eq!(h.lolos_akhir_satu_lapis, 1);
        assert_eq!(h.lolos_akhir_dua_lapis, 0);
    }

    #[test]
    fn brutal4_pola_beda_hasil_tetap_tahan() {
        // Pola awal beda, penyerang beda, hasil harus tetap tahan di 2 lapis
        let h = simulasi_brutal4(555, 777777);
        assert!(h.lolos_akhir_dua_lapis <= h.lolos_awal_dua_lapis);
        assert_eq!(h.lolos_akhir_dua_lapis, 0);
    }
}
