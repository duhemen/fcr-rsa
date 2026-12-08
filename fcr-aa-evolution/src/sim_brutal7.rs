//! LUCA-Fase18: SIM BRUTAL 7 - Kunci Bocor Cepat Kedaluwarsa.
//!
//! Temuan Fase 17: kunci current yang bocor masih bisa tempa
//! sampai rotasi berikutnya. Jendela itu harus dipersempit.
//!
//! Aturan Fase 18:
//! - Sidik terikat epoch, epoch lama DITOLAK.
//! - Kunci punya max_uses, habis itu WAJIB rotasi.
//! - Bocor = rotate_darurat langsung, tidak nunggu jadwal.
//! - Tidak ada pola master / backdoor.

/// Sidik sederhana, terikat pola + kunci + epoch + domain.
pub fn sidik(pola: u64, kunci: u64, epoch: u64) -> u64 {
    let mut x = pola.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= kunci.wrapping_mul(0xC2B2_AE35_4A5A_9E5B);
    x ^= epoch.wrapping_mul(0x1656_67B1_9E37_79F9);
    x ^= 0x4C55_4143_4F43_4B41; // "LUCA-LOCK" marker, bukan kunci
    x = x.wrapping_mul(0x27D4_EB2F_1656_67B1);
    x ^= x >> 29;
    x
}

/// Keyring dengan epoch + batas pakai + daftar revoked.
#[derive(Debug, Clone)]
pub struct KeyRing {
    pub current: u64,
    pub epoch: u64,
    pub revoked: Vec<u64>,
    pub uses: u64,
    pub max_uses: u64,
}

impl KeyRing {
    pub fn baru(kunci_awal: u64, max_uses: u64) -> Self {
        Self {
            current: kunci_awal,
            epoch: 0,
            revoked: Vec::new(),
            uses: 0,
            max_uses,
        }
    }

    /// Buat sidik untuk epoch sekarang. Naikkan uses.
    pub fn buat_sidik(&mut self, pola: u64) -> (u64, u64) {
        let s = sidik(pola, self.current, self.epoch);
        self.uses += 1;
        (s, self.epoch)
    }

    /// Verify jujur: epoch harus sama, kunci tidak revoked,
    /// sidik harus cocok. Tidak ada fallback legacy.
    pub fn verify(&self, pola: u64, s: u64, epoch: u64, kunci_pemohon: u64) -> bool {
        if epoch != self.epoch {
            return false;
        }
        if kunci_pemohon != self.current {
            return false;
        }
        if self.revoked.contains(&kunci_pemohon) {
            return false;
        }
        sidik(pola, kunci_pemohon, epoch) == s
    }

    /// Rotasi normal: old masuk revoked, epoch naik, uses reset.
    pub fn rotasi(&mut self, kunci_baru: u64) {
        self.revoked.push(self.current);
        self.current = kunci_baru;
        self.epoch += 1;
        self.uses = 0;
    }

    /// Rotasi darurat saat bocor: sama dengan rotasi, tapi
    /// dipanggil langsung, tidak nunggu max_uses.
    pub fn rotasi_darurat(&mut self, kunci_baru: u64) {
        self.rotasi(kunci_baru);
    }

    /// True kalau sudah habis jatah pakai dan wajib rotasi.
    pub fn wajib_rotasi(&self) -> bool {
        self.uses >= self.max_uses
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidik_epoch_lama_ditolak_walau_sidik_bener() {
        let mut ring = KeyRing::baru(111, 100);
        let (s, epoch) = ring.buat_sidik(42);
        assert!(ring.verify(42, s, epoch, 111));
        ring.rotasi(222);
        // Sidik lama + epoch lama: DITOLAK.
        assert!(!ring.verify(42, s, epoch, 111));
        // Sidik lama + epoch baru: DITOLAK juga.
        assert!(!ring.verify(42, s, ring.epoch, 111));
    }

    #[test]
    fn kunci_bocor_mati_setelah_rotasi_darurat() {
        let mut ring = KeyRing::baru(111, 100);
        let (s, epoch) = ring.buat_sidik(7);
        assert!(ring.verify(7, s, epoch, 111));
        // Ketahuan bocor -> darurat langsung.
        ring.rotasi_darurat(999);
        assert!(!ring.verify(7, s, epoch, 111));
        // Tempa baru pakai kunci bocor di epoch baru: DITOLAK.
        let s_palsu = sidik(7, 111, ring.epoch);
        assert!(!ring.verify(7, s_palsu, ring.epoch, 111));
    }

    #[test]
    fn max_uses_memaksa_rotasi() {
        let mut ring = KeyRing::baru(111, 2);
        assert!(!ring.wajib_rotasi());
        ring.buat_sidik(1);
        ring.buat_sidik(2);
        assert!(ring.wajib_rotasi());
    }

    #[test]
    fn kunci_baru_hidup_epoch_baru_hidup() {
        let mut ring = KeyRing::baru(111, 100);
        ring.rotasi(222);
        let (s, epoch) = ring.buat_sidik(55);
        assert_eq!(epoch, 1);
        assert!(ring.verify(55, s, epoch, 222));
    }

    #[test]
    fn revoked_tidak_bisa_hidup_lagi() {
        let mut ring = KeyRing::baru(111, 100);
        ring.rotasi(222);
        ring.rotasi(333);
        assert!(ring.revoked.contains(&111));
        assert!(ring.revoked.contains(&222));
        assert!(!ring.verify(1, sidik(1, 111, 0), 0, 111));
    }

    #[test]
    fn tidak_ada_pola_master() {
        let ring = KeyRing::baru(111, 100);
        // Pola 99999 tidak auto-lolos tanpa kunci + epoch benar.
        assert!(!ring.verify(99999, 99999, ring.epoch, 111));
        assert!(!ring.verify(99999, sidik(99999, 99999, ring.epoch), ring.epoch, 99999));
    }
}
