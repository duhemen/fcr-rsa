//! Chronometric v1 - Carbon Dating LUCA, Fase 10.
//! Bukti umur: tiap stempel nyambung ke stempel sebelumnya via hash.
//! Yang dibuktikan: URUTAN + TIDAK MUNDUR + TIDAK DISISIPKAN.
//! Yang TIDAK dibuktikan: umur kalender absolut tanpa anchor eksternal.
//! adaptif, relate, relevan, everlasting.

use crate::espe::espe_hash;

/// Satu stempel waktu LUCA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChronometricStamp {
    pub height: u64,
    pub wall_time_ms: u64,
    pub heartbeat_count: u64,
    pub prev_stamp_hash: [u8; 32],
    pub stamp_hash: [u8; 32],
}

impl ChronometricStamp {
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"LUCA-CHRONO-v1");
        out.push(0);
        out.extend_from_slice(&self.height.to_le_bytes());
        out.extend_from_slice(&self.wall_time_ms.to_le_bytes());
        out.extend_from_slice(&self.heartbeat_count.to_le_bytes());
        out.extend_from_slice(&self.prev_stamp_hash);
        out
    }
    pub fn genesis(wall_time_ms: u64) -> Self {
        let mut s = Self { height: 0, wall_time_ms, heartbeat_count: 0, prev_stamp_hash: [0u8; 32], stamp_hash: [0u8; 32] };
        s.stamp_hash = espe_hash(&s.canonical_bytes());
        s
    }
    pub fn next(&self, wall_time_ms: u64, heartbeat_count: u64) -> Self {
        let mut s = Self { height: self.height + 1, wall_time_ms, heartbeat_count, prev_stamp_hash: self.stamp_hash, stamp_hash: [0u8; 32] };
        s.stamp_hash = espe_hash(&s.canonical_bytes());
        s
    }
}

/// Rantai stempel waktu. Simpel, bisa diaudit.
#[derive(Debug, Clone, Default)]
pub struct ChronometricChain {
    pub stamps: Vec<ChronometricStamp>,
}

impl ChronometricChain {
    pub fn new(wall_time_ms: u64) -> Self {
        Self { stamps: vec![ChronometricStamp::genesis(wall_time_ms)] }
    }
    pub fn stamp(&mut self, wall_time_ms: u64, heartbeat_count: u64) -> ChronometricStamp {
        let last = *self.stamps.last().unwrap();
        let s = last.next(wall_time_ms, heartbeat_count);
        self.stamps.push(s);
        s
    }
    pub fn verify(&self) -> bool {
        if self.stamps.is_empty() { return false; }
        for i in 0..self.stamps.len() {
            let s = self.stamps[i];
            if s.stamp_hash != espe_hash(&s.canonical_bytes()) { return false; }
            if i == 0 {
                if s.height != 0 || s.prev_stamp_hash != [0u8; 32] { return false; }
            } else {
                let p = self.stamps[i - 1];
                if s.height != p.height + 1 { return false; }
                if s.prev_stamp_hash != p.stamp_hash { return false; }
                if s.wall_time_ms < p.wall_time_ms { return false; }
                if s.heartbeat_count < p.heartbeat_count { return false; }
            }
        }
        true
    }
    /// Umur dalam ms dari genesis sampai stempel terakhir.
    pub fn age_ms(&self) -> u64 {
        if self.stamps.len() < 2 { return 0; }
        self.stamps.last().unwrap().wall_time_ms - self.stamps[0].wall_time_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fase10_genesis_dan_next_nyambung() {
        let mut c = ChronometricChain::new(1000);
        let s1 = c.stamp(1500, 1);
        let s2 = c.stamp(2000, 2);
        assert_eq!(s1.height, 1);
        assert_eq!(s2.prev_stamp_hash, s1.stamp_hash);
        assert!(c.verify());
        assert_eq!(c.age_ms(), 1000);
    }
    #[test]
    fn fase10_tolak_waktu_mundur() {
        let mut c = ChronometricChain::new(1000);
        c.stamp(2000, 1);
        let mut bad = c.clone();
        bad.stamps.push(bad.stamps[1].next(1500, 2));
        assert!(!bad.verify());
    }
    #[test]
    fn fase10_tolak_sisipan_palsu() {
        let mut c = ChronometricChain::new(1000);
        c.stamp(2000, 1);
        let mut bad = c.clone();
        let mut fake = ChronometricStamp::genesis(1500);
        fake.height = 99;
        bad.stamps.insert(1, fake);
        assert!(!bad.verify());
    }
}
