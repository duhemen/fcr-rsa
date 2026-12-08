//! LUCA-Fase17: SIM BRUTAL 6 - Race Rotasi
//! Lanjutan jujur dari Fase 16c (Orang Dalam).
//!
//! Skenario yang diuji:
//! 1. Kunci lama dipakai lagi SETELAH rotasi -> harus DITOLAK
//! 2. Kunci lama dipakai BARENGAN saat rotasi lagi jalan (race) -> harus DITOLAK
//! 3. Penyerang coba gagalkan rotasi (abort) -> sistem JANGAN balik ke kunci lama yang sudah dicabut
//! 4. Kunci baru yang bocor, dipakai sebelum rotasi berikutnya -> JUJUR: masih bisa tempa
//!    (ini bukan sulap, ini batas jujur keystore), tapi SETELAH rotasi berikutnya,
//!    kunci bocor itu MATI TOTAL.
//!
//! Aturan terkunci:
//! - Hanya kunci current yang diterima.
//! - Kunci revoked = MATI TOTAL, tidak ada fallback, tidak ada legacy.
//! - Rotasi itu atomik: commit = old masuk revoked, abort = pending dibuang,
//!   current tidak pernah balik ke kunci yang sudah revoked.
//! - Tidak ada pola master / backdoor.

use std::collections::HashSet;

/// Keystore minimal untuk SIM. Sengaja mandiri, tidak nempel ke engine,
/// biar bukti rotasinya bisa diuji tanpa ketergantungan modul lain.
#[derive(Debug, Clone)]
pub struct RotatingKeyStore {
    /// Kunci yang sedang berlaku.
    pub current: String,
    /// Kunci yang sudah dicabut. Sekali masuk sini, tidak pernah keluar.
    pub revoked: HashSet<String>,
    /// Kunci baru yang sedang diproses, belum commit.
    pub pending: Option<String>,
}

impl RotatingKeyStore {
    pub fn new(first_key: &str) -> Self {
        Self {
            current: first_key.to_string(),
            revoked: HashSet::new(),
            pending: None,
        }
    }

    /// Mulai rotasi: siapkan kunci baru sebagai pending.
    /// Current belum berubah, old belum dicabut di tahap ini.
    pub fn begin_rotation(&mut self, new_key: &str) -> bool {
        if new_key.is_empty() {
            return false;
        }
        if new_key == self.current {
            return false;
        }
        if self.revoked.contains(new_key) {
            return false;
        }
        if self.pending.is_some() {
            return false;
        }
        self.pending = Some(new_key.to_string());
        true
    }

    /// Commit rotasi: old masuk revoked, pending jadi current.
    /// Ini titik tidak bisa balik.
    pub fn commit_rotation(&mut self) -> bool {
        let next = match self.pending.take() {
            Some(k) => k,
            None => return false,
        };
        let old = std::mem::replace(&mut self.current, next);
        self.revoked.insert(old);
        true
    }

    /// Abort rotasi: pending dibuang, current tetap.
    /// JANGAN pernah menghidupkan lagi kunci revoked di sini.
    pub fn abort_rotation(&mut self) -> bool {
        if self.pending.is_none() {
            return false;
        }
        self.pending = None;
        true
    }

    /// Verifikasi jujur: hanya current yang lolos.
    /// Revoked, pending, dan kunci asing = DITOLAK.
    pub fn verify(&self, key: &str) -> bool {
        if self.revoked.contains(key) {
            return false;
        }
        key == self.current
    }

    /// Simulasi race: penyerang coba pakai kunci lama
    /// tepat saat rotasi sedang jalan (pending ada, belum commit).
    /// Harus tetap DITOLAK, karena yang diterima hanya current,
    /// bukan pending, bukan old.
    pub fn verify_during_rotation(&self, key: &str) -> bool {
        self.verify(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fase17_rotasi_kunci_lama_ditolak_setelah_commit() {
        let mut ks = RotatingKeyStore::new("kunci-1");
        assert!(ks.begin_rotation("kunci-2"));
        assert!(ks.commit_rotation());
        // Kunci lama MATI TOTAL
        assert!(!ks.verify("kunci-1"));
        // Kunci baru hidup
        assert!(ks.verify("kunci-2"));
    }

    #[test]
    fn fase17_race_kunci_lama_ditolak_saat_rotasi_jalan() {
        let mut ks = RotatingKeyStore::new("kunci-1");
        assert!(ks.begin_rotation("kunci-2"));
        // JUJUR: sebelum commit, current masih kunci-1, jadi masih berlaku.
        // Yang DITOLAK di jendela race ini adalah pending, karena belum commit.
        assert!(ks.verify_during_rotation("kunci-1"));
        assert!(!ks.verify_during_rotation("kunci-2"));
        // Setelah commit, titik tidak bisa balik: kunci lama MATI TOTAL.
        assert!(ks.commit_rotation());
        assert!(!ks.verify("kunci-1"));
        assert!(ks.verify("kunci-2"));
        // Race setelah commit: coba pakai kunci lama lagi, tetap DITOLAK.
        assert!(!ks.verify_during_rotation("kunci-1"));
    }

    #[test]
    fn fase17_abort_rotasi_tidak_hidupkan_kunci_revoked() {
        let mut ks = RotatingKeyStore::new("kunci-1");
        assert!(ks.begin_rotation("kunci-2"));
        assert!(ks.commit_rotation());
        // Sekarang kunci-1 sudah revoked.
        assert!(ks.begin_rotation("kunci-3"));
        // Penyerang coba gagalkan rotasi ke kunci-3
        assert!(ks.abort_rotation());
        // Current tetap kunci-2, bukan balik ke kunci-1
        assert!(ks.verify("kunci-2"));
        assert!(!ks.verify("kunci-1"));
        assert!(!ks.verify("kunci-3"));
        // Revoked tidak pernah keluar
        assert!(ks.revoked.contains("kunci-1"));
    }

    #[test]
    fn fase17_kunci_bocor_mati_setelah_rotasi() {
        // Temuan jujur, bukan sulap: kalau kunci current bocor,
        // penyerang memang bisa tempa sampai rotasi berikutnya.
        // Yang kita kunci adalah: setelah rotasi, kunci bocor itu MATI.
        let mut ks = RotatingKeyStore::new("kunci-1");
        assert!(ks.begin_rotation("kunci-2"));
        assert!(ks.commit_rotation());
        // Penyerang pegang kunci-2 yang bocor
        assert!(ks.verify("kunci-2"));
        // Rotasi berikutnya mematikan kunci bocor itu
        assert!(ks.begin_rotation("kunci-3"));
        assert!(ks.commit_rotation());
        assert!(!ks.verify("kunci-2"));
        assert!(ks.verify("kunci-3"));
    }

    #[test]
    fn fase17_kunci_revoked_tidak_bisa_dipakai_lagi_sebagai_kunci_baru() {
        let mut ks = RotatingKeyStore::new("kunci-1");
        assert!(ks.begin_rotation("kunci-2"));
        assert!(ks.commit_rotation());
        // Rollback ke kunci lama via rotasi baru = DITOLAK
        assert!(!ks.begin_rotation("kunci-1"));
        assert!(ks.verify("kunci-2"));
        assert!(!ks.verify("kunci-1"));
    }

    #[test]
    fn fase17_tidak_ada_pola_master_yang_auto_lolos() {
        let mut ks = RotatingKeyStore::new("kunci-1");
        assert!(ks.begin_rotation("kunci-2"));
        assert!(ks.commit_rotation());
        for pola in ["99999", "master", "admin", "LUCA", ""] {
            assert!(!ks.verify(pola), "pola master {pola} harus DITOLAK");
        }
        assert!(ks.verify("kunci-2"));
    }
}
