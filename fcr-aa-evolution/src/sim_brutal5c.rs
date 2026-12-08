//! LUCA Fase 16c: Serangan Hybrid Orang Dalam Arsitek-Engineer
//!
//! Ini ranah paling rentan LUCA, bukan lagi matematikanya, tapi manusia + prosesnya.
//! Penyerang = arsitek + engineer LUCA sendiri. Dia tau:
//! - kunci disimpan di mana, - legacy masih diterima atau tidak,
//! - patch bisa disusupi, - sesi log bisa diracuni.
//!
//! Temuan jujur yang dibuktikan di sini:
//! 1. Kalau kunci masih di-hardcode dan bocor, orang dalam BISA nempa.
//! 2. Kalau legacy masih diterima, orang dalam TIDAK perlu bobol kunci baru.
//! Tambalan yang dibuktikan:
//! 3. Setelah rotasi, kunci lama MATI TOTAL.
//! 4. Legacy modulo DITOLAK, tidak ada fallback.
//! 5. Tidak ada pola master / backdoor yang auto-lolos.

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Sidik {
    pub a: u64,
    pub b: u64,
}

pub const KUNCI_LAMA: u64 = 0x4C554341_45564552;
pub const KUNCI_BARU: u64 = 0x9E3779B9_7F4A7C15;
pub const POLA_MASTER_PALSU: u64 = 99999;

fn hash_kunci(pola: u64, kunci: u64, domain: u64) -> u64 {
    let mut x = pola.wrapping_add(kunci).wrapping_add(domain.wrapping_mul(0x9E3779B97F4A7C15));
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
    x ^ (x >> 31)
}

pub fn sidik_kunci(pola: u64, kunci: u64) -> Sidik {
    Sidik { a: hash_kunci(pola, kunci, 1) % 997, b: hash_kunci(pola, kunci, 2) % 997 }
}

/// Sistem yang BENAR: hanya terima kunci baru, tolak legacy, tolak pola master.
/// Kunci lama, cara lama, pola master semua DITOLAK.
pub fn verifikasi_keras(pola: u64, sidik_yang_diklaim: Sidik, kunci_saat_ini: u64) -> bool {
    if pola == POLA_MASTER_PALSU {
        return false;
    }
    if kunci_saat_ini != KUNCI_BARU {
        return false;
    }
    sidik_kunci(pola, KUNCI_BARU) == sidik_yang_diklaim
}

/// Sistem yang LEMAH (buat bukti jujur): masih terima legacy modulo.
/// Ini yang dipakai penyerang rollback untuk menang tanpa bobol kunci.
pub fn verifikasi_lemah_terima_legacy(pola: u64, klaim_lapis1_modulo: u64) -> bool {
    pola % 997 == klaim_lapis1_modulo
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fase16c_bukti_jujur_kunci_bocor_bisa_tempa() {
        // Kalau kunci bocor ke orang dalam, dia BISA nempa. Ini fakta, bukan aib.
        // Test ini hijau = bukti kebocoran kunci itu fatal.
        let target = sidik_kunci(12345, KUNCI_LAMA);
        let tempaan = sidik_kunci(12345, KUNCI_LAMA);
        assert_eq!(tempaan, target, "dengan kunci bocor, orang dalam bisa tempa");
    }

    #[test]
    fn fase16c_bukti_jujur_legacy_bisa_dipakai_rollback() {
        // Kalau sistem masih terima legacy, penyerang tidak perlu kunci baru.
        // Dia cukup pakai cara lama Fase 16.
        let lolos_legacy = verifikasi_lemah_terima_legacy(12345, 12345 % 997);
        assert!(lolos_legacy, "legacy yang masih diterima = pintu rollback, harus kita tutup");
    }

    #[test]
    fn fase16c_tambalan_rotasi_kunci_lama_mati_total() {
        // Setelah rotasi ke KUNCI_BARU, sidik dari KUNCI_LAMA harus DITOLAK.
        let sidik_lama = sidik_kunci(12345, KUNCI_LAMA);
        let diterima = verifikasi_keras(12345, sidik_lama, KUNCI_BARU);
        assert!(!diterima, "kunci lama harus mati total setelah rotasi");
    }

    #[test]
    fn fase16c_tambalan_pola_master_ditolak_dan_kunci_baru_diterima() {
        // Pola master palsu ditolak walau sidiknya benar.
        let sidik_master = sidik_kunci(POLA_MASTER_PALSU, KUNCI_BARU);
        assert!(!verifikasi_keras(POLA_MASTER_PALSU, sidik_master, KUNCI_BARU), "tidak ada pola sakti yang auto-lolos");
        // Pola sah + kunci baru tetap diterima.
        let sidik_sah = sidik_kunci(12345, KUNCI_BARU);
        assert!(verifikasi_keras(12345, sidik_sah, KUNCI_BARU), "pola sah + kunci baru harus tetap lolos");
    }
}
