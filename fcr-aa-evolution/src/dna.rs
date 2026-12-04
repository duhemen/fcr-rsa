//! LUCA-Fase11: DNA Identity Storage v1
//! Setiap identitas punya fingerprint DNA yang dirantai.
//! fingerprint = hash32(label + created_ms + prev_hash)
//! Kalau 1 byte diubah, verify() gagal.
//! Semua integer, tanpa floating-point.
//! adaptif, relate, relevan, everlasting.

/// Hash deterministik sederhana (FNV-1a diperluas ke 32 byte).
/// Bukan untuk ganti SHA, tapi untuk sidik jari internal yang bisa dibuktikan.
pub fn hash32(data: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    let mut h: u64 = 0xcbf29ce484222325;
    for (i, &b) in data.iter().enumerate() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
        // Sebar ke 32 byte biar tiap posisi ikut berubah.
        out[i % 32] ^= (h & 0xff) as u8;
        out[(i + 7) % 32] ^= ((h >> 8) & 0xff) as u8;
        out[(i + 13) % 32] ^= ((h >> 16) & 0xff) as u8;
    }
    // Campur panjang biar "AB" != "AB\x00".
    let len = data.len() as u64;
    for i in 0..8 {
        out[i] ^= ((len >> (i * 8)) & 0xff) as u8;
    }
    out
}

/// Satu identitas DNA LUCA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnaProfile {
    pub identity_id: [u8; 32],
    pub label: [u8; 32],
    pub fingerprint: [u8; 32],
    pub created_ms: u64,
    pub prev_hash: [u8; 32],
}

impl DnaProfile {
    pub fn new(label: &[u8], created_ms: u64, prev_hash: [u8; 32]) -> Self {
        let mut label_fixed = [0u8; 32];
        let n = label.len().min(32);
        label_fixed[..n].copy_from_slice(&label[..n]);
        let identity_id = hash32(&label_fixed);
        let mut buf: Vec<u8> = Vec::new();
        buf.extend_from_slice(&label_fixed);
        buf.extend_from_slice(&created_ms.to_le_bytes());
        buf.extend_from_slice(&prev_hash);
        let fingerprint = hash32(&buf);
        Self { identity_id, label: label_fixed, fingerprint, created_ms, prev_hash }
    }

    /// Benar kalau fingerprint cocok dengan isi sekarang.
    pub fn verify(&self) -> bool {
        let mut buf: Vec<u8> = Vec::new();
        buf.extend_from_slice(&self.label);
        buf.extend_from_slice(&self.created_ms.to_le_bytes());
        buf.extend_from_slice(&self.prev_hash);
        hash32(&buf) == self.fingerprint
    }
}

/// Vault penyimpanan DNA — urut, bisa dibuktikan satu-per-satu.
#[derive(Debug, Default, Clone)]
pub struct DnaVault {
    pub entries: Vec<DnaProfile>,
}

impl DnaVault {
    pub fn new() -> Self { Self { entries: Vec::new() } }
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }

    /// Simpan, tolak kalau fingerprint-nya sudah rusak.
    pub fn store(&mut self, p: DnaProfile) -> bool {
        if !p.verify() { return false; }
        self.entries.push(p);
        true
    }

    pub fn get(&self, identity_id: &[u8; 32]) -> Option<&DnaProfile> {
        self.entries.iter().find(|e| &e.identity_id == identity_id)
    }

    /// Semua entri harus verify(). Satu rusak = vault tidak valid.
    pub fn verify_all(&self) -> bool {
        self.entries.iter().all(|e| e.verify())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luca_dna_fingerprint_valid_dan_stabil() {
        let p = DnaProfile::new(b"LUCA-001", 1000, [0u8; 32]);
        assert!(p.verify());
        let p2 = DnaProfile::new(b"LUCA-001", 1000, [0u8; 32]);
        assert_eq!(p.fingerprint, p2.fingerprint);
    }

    #[test]
    fn luca_dna_gagal_kalau_label_diubah_1_byte() {
        let mut p = DnaProfile::new(b"LUCA-001", 1000, [0u8; 32]);
        p.label[0] ^= 1;
        assert!(!p.verify());
    }

    #[test]
    fn luca_dna_gagal_kalau_waktu_diubah() {
        let mut p = DnaProfile::new(b"LUCA-001", 1000, [0u8; 32]);
        p.created_ms += 1;
        assert!(!p.verify());
    }

    #[test]
    fn luca_dna_vault_simpan_ambil_dan_tolak_yang_rusak() {
        let mut v = DnaVault::new();
        let p = DnaProfile::new(b"LUCA-001", 1000, [0u8; 32]);
        let id = p.identity_id;
        assert!(v.store(p));
        assert_eq!(v.len(), 1);
        assert!(v.get(&id).is_some());
        assert!(v.verify_all());
        let mut rusak = DnaProfile::new(b"LUCA-002", 2000, [1u8; 32]);
        rusak.fingerprint[0] ^= 1;
        assert!(!v.store(rusak));
        assert_eq!(v.len(), 1);
    }
}
