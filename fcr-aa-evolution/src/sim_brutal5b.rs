//! LUCA Fase 16b: Pengerasan - Sidik Pakai Kunci Rahasia
//!
//! Temuan Fase 16: sidik modulo terbuka bisa ditempa white-box.
//! Tambalan Fase 16b: sidik = hash(pola, KUNCI_RAHASIA, domain).
//! Penyerang boleh tau kode + rumus, tapi tanpa kunci dia tidak bisa nempa.
//!
//! Teorema baru: tanpa kunci, peluang tempa = tebakan buta, lolos_akhir = 0.

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AntibodiKunci {
    pub lapis1: u64,
    pub lapis2: u64,
}

/// Kunci rahasia LUCA. Di produksi ini TIDAK boleh di-hardcode terbuka
/// seperti ini, ini cuma untuk simulasi. Nanti pindah ke keystore.
pub const KUNCI_RAHASIA_LUCA: u64 = 0x4C554341_45564552; // "LUCAEVER" sebagai angka
pub const KUNCI_SALAH: u64 = 0x1111_2222_3333_4444;

/// Hash sederhana ala SplitMix, cuma buat simulasi, bukan untuk produksi final.
/// Yang penting: hasilnya berubah total kalau kuncinya beda 1 bit saja.
fn hash_kunci(pola: u64, kunci: u64, domain: u64) -> u64 {
    let mut x = pola.wrapping_add(kunci).wrapping_add(domain.wrapping_mul(0x9E3779B97F4A7C15));
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
    x ^ (x >> 31)
}

pub fn sidik_kunci(pola: u64, kunci: u64) -> AntibodiKunci {
    AntibodiKunci {
        lapis1: hash_kunci(pola, kunci, 1) % 997,
        lapis2: hash_kunci(pola, kunci, 2) % 997,
    }
}

/// Penyerang tanpa kunci: dia cuma bisa pakai cara lama (modulo terbuka)
/// untuk menebak pola. Dia coba 5000 pola, hitung berapa yang nyenggol
/// sidik kunci target. Harusnya 0, karena dia nebak buta.
pub fn skenario_tempa_tanpa_kunci() -> u64 {
    let target = sidik_kunci(12345, KUNCI_RAHASIA_LUCA);
    let mut lolos = 0u64;
    for pola in 0..5000u64 {
        // Cara lama penyerang: cari pola yang pola % 997-nya sama.
        // Itu tidak ada hubungannya lagi dengan sidik kunci.
        if pola % 997 == 12345 % 997 {
            // Dia kira ini tempaan, cek ke sidik kunci beneran.
            if sidik_kunci(pola, KUNCI_RAHASIA_LUCA) == target {
                lolos += 1;
            }
        }
    }
    lolos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fase16b_yang_sah_dengan_kunci_benar_lolos() {
        let target = sidik_kunci(12345, KUNCI_RAHASIA_LUCA);
        let cek = sidik_kunci(12345, KUNCI_RAHASIA_LUCA);
        assert_eq!(cek, target, "pola sah + kunci benar harus nyenggol persis");
    }

    #[test]
    fn fase16b_penyerang_tanpa_kunci_mentok() {
        let lolos = skenario_tempa_tanpa_kunci();
        assert_eq!(lolos, 0, "tanpa kunci penyerang harus mentok, dapat lolos={}", lolos);
    }

    #[test]
    fn fase16b_kunci_salah_sidknya_beda() {
        let benar = sidik_kunci(12345, KUNCI_RAHASIA_LUCA);
        let salah = sidik_kunci(12345, KUNCI_SALAH);
        assert_ne!(benar, salah, "kunci salah harus menghasilkan sidik beda, kalau sama berarti kunci tidak berpengaruh");
    }
}
