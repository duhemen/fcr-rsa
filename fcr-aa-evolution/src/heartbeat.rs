//! Heartbeat Chain v1 — Chronometric Provenance, lokal dulu.
//! Tiap beat: index + prev_hash + payload_hash + timestamp + entropy eksternal,
//! di-hash SHA-256 via ESPE v1 lalu ditandatangani Ed25519.
//! Yang dibuktikan: URUTAN + TIDAK ADA BEAT YANG DIUBAH / DISISIPKAN / DILOMPAT.
//! Yang TIDAK dibuktikan di v1: umur kalender tanpa anchor eksternal.
//! Anchor publik (Transparency Log / Blockchain) = langkah sesudah J, bukan J v1.
//! adaptif, relate, relevan, everlasting.

use crate::espe::{espe_hash, espe_sign, espe_verify, espe_verifying_key};

/// Satu detak jantung LUCA. Bukan blok chain lama, tapi bukti waktu berantai.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeartbeatBeat {
    pub index: u64,
    pub prev_hash: [u8; 32],
    pub payload_hash: [u8; 32],
    pub timestamp_unix: u64,
    pub external_entropy: [u8; 32],
    pub verifying_key: [u8; 32],
    pub signature: [u8; 64],
    pub beat_hash: [u8; 32],
}

impl HeartbeatBeat {
    /// Bytes kanonis yang di-hash. Deterministik, jangan pakai Debug.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"LUCA-HEARTBEAT-v1");
        out.push(0);
        out.extend_from_slice(&self.index.to_le_bytes());
        out.extend_from_slice(&self.prev_hash);
        out.extend_from_slice(&self.payload_hash);
        out.extend_from_slice(&self.timestamp_unix.to_le_bytes());
        out.extend_from_slice(&self.external_entropy);
        out.extend_from_slice(&self.verifying_key);
        out
    }

    /// Buat 1 beat baru. prev_hash = beat_hash beat sebelumnya, atau nol untuk genesis.
    pub fn new(
        signing_key: &[u8; 32],
        index: u64,
        prev_hash: [u8; 32],
        payload: &[u8],
        timestamp_unix: u64,
        external_entropy: [u8; 32],
    ) -> Self {
        let vk = espe_verifying_key(signing_key);
        let mut beat = Self {
            index,
            prev_hash,
            payload_hash: espe_hash(payload),
            timestamp_unix,
            external_entropy,
            verifying_key: vk,
            signature: [0u8; 64],
            beat_hash: [0u8; 32],
        };
        beat.beat_hash = espe_hash(&beat.canonical_bytes());
        beat.signature = espe_sign(signing_key, &beat.beat_hash);
        beat
    }

    /// Verify 1 beat saja: hash cocok + signature cocok + bukan beat tanpa tanda tangan.
    pub fn verify(&self) -> bool {
        if self.signature == [0u8; 64] {
            return false;
        }
        if espe_hash(&self.canonical_bytes()) != self.beat_hash {
            return false;
        }
        espe_verify(&self.verifying_key, &self.beat_hash, &self.signature)
    }
}

/// Rantai detak jantung: genesis -> beat 1 -> beat 2 -> ...
#[derive(Debug, Clone, Default)]
pub struct HeartbeatChain {
    pub beats: Vec<HeartbeatBeat>,
}

impl HeartbeatChain {
    pub fn new() -> Self {
        Self { beats: Vec::new() }
    }

    /// Tambah 1 beat. Timestamp TIDAK boleh mundur dari beat sebelumnya.
    /// Kalau mundur, tolak — itu tanda jam dimanipulasi / beat disisipkan dari masa lalu.
    pub fn append(
        &mut self,
        signing_key: &[u8; 32],
        payload: &[u8],
        timestamp_unix: u64,
        external_entropy: [u8; 32],
    ) -> Option<HeartbeatBeat> {
        if let Some(last) = self.beats.last() {
            if timestamp_unix < last.timestamp_unix {
                return None;
            }
        }
        let index = self.beats.len() as u64;
        let prev_hash = self.beats.last().map(|b| b.beat_hash).unwrap_or([0u8; 32]);
        let beat = HeartbeatBeat::new(signing_key, index, prev_hash, payload, timestamp_unix, external_entropy);
        self.beats.push(beat.clone());
        Some(beat)
    }

    /// Verify seluruh rantai: tiap beat valid + index urut + prev_hash nyambung.
    pub fn verify_chain(&self) -> bool {
        if self.beats.is_empty() {
            return false;
        }
        for (i, beat) in self.beats.iter().enumerate() {
            if beat.index != i as u64 {
                return false;
            }
            if !beat.verify() {
                return false;
            }
            if i == 0 {
                if beat.prev_hash != [0u8; 32] {
                    return false;
                }
            } else if beat.prev_hash != self.beats[i - 1].beat_hash {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chain3() -> HeartbeatChain {
        let sk = [11u8; 32];
        let mut c = HeartbeatChain::new();
        assert!(c.append(&sk, b"beat-0: lahir", 1_700_000_000, [1u8; 32]).is_some());
        assert!(c.append(&sk, b"beat-1: hidup", 1_700_000_060, [2u8; 32]).is_some());
        assert!(c.append(&sk, b"beat-2: belajar", 1_700_000_120, [3u8; 32]).is_some());
        c
    }

    #[test]
    fn luca_heartbeat_rantai_valid() {
        let c = chain3();
        assert_eq!(c.beats.len(), 3);
        assert!(c.verify_chain());
    }

    #[test]
    fn luca_heartbeat_gagal_kalau_payload_diubah() {
        let mut c = chain3();
        // Ubah payload_hash beat ke-2 tanpa perbarui hash + signature.
        c.beats[1].payload_hash = espe_hash(b"beat-1: PALSU");
        assert!(!c.verify_chain());
        assert!(!c.beats[1].verify());
    }

    #[test]
    fn luca_heartbeat_gagal_kalau_signature_palsu() {
        let mut c = chain3();
        c.beats[1].signature = [9u8; 64];
        assert!(!c.verify_chain());
    }

    #[test]
    fn luca_heartbeat_gagal_kalau_prev_hash_putus() {
        let mut c = chain3();
        c.beats[2].prev_hash = [7u8; 32];
        assert!(!c.verify_chain());
    }

    #[test]
    fn luca_heartbeat_tolak_timestamp_mundur() {
        let sk = [11u8; 32];
        let mut c = HeartbeatChain::new();
        assert!(c.append(&sk, b"beat-0", 1000, [1u8; 32]).is_some());
        // Mundur ke 999 -> tolak, jumlah beat tetap 1.
        assert!(c.append(&sk, b"beat-mundur", 999, [2u8; 32]).is_none());
        assert_eq!(c.beats.len(), 1);
        assert!(c.verify_chain());
    }

    #[test]
    fn luca_heartbeat_rantai_kosong_gagal() {
        let c = HeartbeatChain::new();
        assert!(!c.verify_chain());
    }
}
