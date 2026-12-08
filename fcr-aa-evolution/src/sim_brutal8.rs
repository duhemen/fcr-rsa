//! LUCA Fase 19: SIM BRUTAL 8 - Deteksi Bocor Otomatis + Expiry Waktu.
//!
//! Pelaku: arsitek + engineer LUCA itu sendiri.
//! Dia tau detektor, tau max_uses, tau ttl. Dia nyicil pelan,
//! hemat pakai kunci bocor, dan ngejar detik sebelum expiry.
//! Sistem harus: deteksi otomatis -> rotasi darurat tanpa operator,
//! tolak kunci lewat ttl walau sidik benar, kunci darurat MATI TOTAL.

use std::collections::HashSet;

/// Kunci dengan batas pakai DAN batas waktu.
#[derive(Debug, Clone)]
pub struct KunciBerwaktu {
    pub id: u64,
    pub epoch: u64,
    pub dibuat_tick: u64,
    pub ttl_tick: u64,
    pub max_uses: u32,
    pub uses: u32,
    pub revoked: bool,
}

impl KunciBerwaktu {
    pub fn baru(id: u64, epoch: u64, dibuat_tick: u64, ttl_tick: u64, max_uses: u32) -> Self {
        Self { id, epoch, dibuat_tick, ttl_tick, max_uses, uses: 0, revoked: false }
    }
    pub fn kedaluwarsa(&self, sekarang_tick: u64) -> bool {
        sekarang_tick >= self.dibuat_tick + self.ttl_tick
    }
    pub fn sidik(&self, pola: u64) -> u64 {
        // Sidik terikat epoch + id kunci. Bukan rahasia produksi, ini SIM.
        pola.wrapping_mul(1_000_003).wrapping_add(self.id * 97 + self.epoch * 13)
    }
}

/// Detektor: hitung anomali akumulatif, bukan cuma ledakan sekali.
/// Pelaku nyicil pelan tetap ketangkap kalau totalnya nyentuh ambang.
#[derive(Debug, Default)]
pub struct DetektorBocor {
    pub anomali: u32,
    pub ambang: u32,
}

impl DetektorBocor {
    pub fn baru(ambang: u32) -> Self { Self { anomali: 0, ambang } }
    pub fn catat_anomali(&mut self) { self.anomali += 1; }
    pub fn harus_rotasi_darurat(&self) -> bool { self.anomali >= self.ambang }
}

/// Penjaga kunci: verify + deteksi + rotasi darurat otomatis.
pub struct Penjaga {
    pub current: KunciBerwaktu,
    pub revoked: HashSet<u64>,
    pub detektor: DetektorBocor,
    pub rotasi_darurat_terpicu: bool,
}

impl Penjaga {
    pub fn baru(kunci: KunciBerwaktu, ambang_detektor: u32) -> Self {
        Self { current: kunci, revoked: HashSet::new(), detektor: DetektorBocor::baru(ambang_detektor), rotasi_darurat_terpicu: false }
    }

    /// Verify jujur: revoked DITOLAK, expiry DITOLAK, max_uses DITOLAK, sidik salah DITOLAK.
    pub fn verify(&mut self, pola: u64, sidik: u64, sekarang_tick: u64) -> bool {
        if self.revoked.contains(&self.current.id) || self.current.revoked { return false; }
        if self.current.kedaluwarsa(sekarang_tick) { return false; }
        if self.current.uses >= self.current.max_uses { return false; }
        if sidik != self.current.sidik(pola) { return false; }
        self.current.uses += 1;
        true
    }

    /// Dipanggil saat ada pola mencurigakan: sidik salah berulang, replay, epoch aneh.
    /// Kalau ambang tercapai, langsung rotasi darurat OTOMATIS, tanpa nunggu operator.
    pub fn laporkan_anomali_dan_cek_otomatis(&mut self, kunci_baru: KunciBerwaktu) {
        self.detektor.catat_anomali();
        if self.detektor.harus_rotasi_darurat() && !self.rotasi_darurat_terpicu {
            self.rotasi_darurat(kunci_baru);
        }
    }

    pub fn rotasi_darurat(&mut self, kunci_baru: KunciBerwaktu) {
        let lama = self.current.id;
        self.revoked.insert(lama);
        self.current.revoked = true;
        self.current = kunci_baru;
        self.rotasi_darurat_terpicu = true;
        self.detektor.anomali = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn penjaga_awal() -> Penjaga {
        Penjaga::baru(KunciBerwaktu::baru(1, 1, 0, 100, 5), 3)
    }

    #[test]
    fn kunci_valid_sebelum_expiry_diterima() {
        let mut p = penjaga_awal();
        let s = p.current.sidik(42);
        assert!(p.verify(42, s, 10));
    }

    #[test]
    fn kunci_lewat_ttl_ditolak_walau_sidik_benar_dan_uses_masih_sisa() {
        let mut p = penjaga_awal();
        let s = p.current.sidik(42);
        // tick 100 = dibuat 0 + ttl 100 -> kedaluwarsa
        assert!(!p.verify(42, s, 100));
    }

    #[test]
    fn pelaku_nyicil_pelan_tetap_picu_rotasi_otomatis_setelah_ambang() {
        let mut p = penjaga_awal();
        // Pelaku nyicil: 1 anomali, jeda, 1 lagi, jeda, 1 lagi. Bukan ledakan.
        for _ in 0..3 {
            p.laporkan_anomali_dan_cek_otomatis(KunciBerwaktu::baru(2, 2, 0, 100, 5));
        }
        assert!(p.rotasi_darurat_terpicu);
        assert!(p.revoked.contains(&1));
        // Kunci baru yang berlaku sekarang
        assert_eq!(p.current.id, 2);
    }

    #[test]
    fn kunci_lama_mati_total_setelah_rotasi_darurat_otomatis() {
        let mut p = penjaga_awal();
        let sidik_lama = p.current.sidik(42);
        for _ in 0..3 {
            p.laporkan_anomali_dan_cek_otomatis(KunciBerwaktu::baru(2, 2, 0, 100, 5));
        }
        // Pelaku coba pakai sidik kunci lama ke penjaga yang sudah rotasi.
        // Sidik lama tidak sama dengan sidik kunci baru -> DITOLAK.
        assert!(!p.verify(42, sidik_lama, 10));
    }

    #[test]
    fn pelaku_kejar_detik_sebelum_expiry_tetap_ditolak_setelah_expiry() {
        let mut p = penjaga_awal();
        let s = p.current.sidik(7);
        assert!(p.verify(7, s, 99)); // detik terakhir masih hidup, jujur
        assert!(!p.verify(7, s, 100)); // lewat 1 tick langsung mati
    }

    #[test]
    fn belum_ambang_belum_rotasi_operator_tidak_dipaksa() {
        let mut p = penjaga_awal();
        p.laporkan_anomali_dan_cek_otomatis(KunciBerwaktu::baru(2, 2, 0, 100, 5));
        assert!(!p.rotasi_darurat_terpicu);
        assert_eq!(p.current.id, 1);
    }
}
