//! LUCA Belajar — Langkah F
//!
//! 3 lapis:
//! 1. Episodic Memory — ingat serangan yang pernah terjadi
//! 2. Weismann Filter — hanya yang relevan yang diteruskan
//! 3. Semantic Distillation — banyak serangan -> 1 antibodi

use std::collections::HashMap;

/// Satu ingatan serangan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Episode {
    pub trace_id: String,
    pub threat_level: u8, // 0..=100
    pub kind: String,     // misal: "replay", "tamper", "canary"
    pub count: u32,       // berapa kali pola ini muncul
}

/// Memori episodik: ingat N episode terakhir.
#[derive(Debug, Clone, Default)]
pub struct EpisodicMemory {
    capacity: usize,
    episodes: Vec<Episode>,
}

impl EpisodicMemory {
    pub fn new(capacity: usize) -> Self {
        Self { capacity: capacity.max(1), episodes: Vec::new() }
    }

    /// Catat serangan. Kalau trace_id + kind sama, naikkan count, bukan duplikat.
    pub fn record(&mut self, trace_id: &str, threat_level: u8, kind: &str) {
        if let Some(e) = self.episodes.iter_mut().find(|e| e.trace_id == trace_id && e.kind == kind) {
            e.count += 1;
            if threat_level > e.threat_level {
                e.threat_level = threat_level;
            }
            return;
        }
        self.episodes.push(Episode {
            trace_id: trace_id.to_string(),
            threat_level,
            kind: kind.to_string(),
            count: 1,
        });
        // Buang yang paling lama kalau kelebihan kapasitas (FIFO).
        while self.episodes.len() > self.capacity {
            self.episodes.remove(0);
        }
    }

    pub fn len(&self) -> usize {
        self.episodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.episodes.is_empty()
    }

    pub fn all(&self) -> &[Episode] {
        &self.episodes
    }

    /// Cari episode berdasarkan trace_id.
    pub fn recall(&self, trace_id: &str) -> Option<&Episode> {
        self.episodes.iter().find(|e| e.trace_id == trace_id)
    }
}

/// Weismann Filter v1: hanya yang lolos ambang yang diteruskan.
/// Ini yang bikin LUCA tidak gampang trauma sama noise kecil.
#[derive(Debug, Clone, Copy)]
pub struct WeismannFilter {
    pub min_threat: u8,
    pub min_count: u32,
}

impl Default for WeismannFilter {
    fn default() -> Self {
        Self { min_threat: 50, min_count: 2 }
    }
}

impl WeismannFilter {
    pub fn new(min_threat: u8, min_count: u32) -> Self {
        Self { min_threat, min_count }
    }

    /// true = relevan, teruskan ke distilasi. false = buang / lupakan.
    pub fn keep(&self, e: &Episode) -> bool {
        e.threat_level >= self.min_threat && e.count >= self.min_count
    }

    pub fn filter<'a>(&self, episodes: &'a [Episode]) -> Vec<&'a Episode> {
        episodes.iter().filter(|e| self.keep(e)).collect()
    }
}

/// Hasil distilasi: 1 antibodi untuk 1 jenis serangan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Antibody {
    pub kind: String,
    pub total_count: u32,
    pub max_threat: u8,
    pub rule: String, // aturan sederhana yang bisa dibaca manusia
}

/// Semantic Distillation v1: kelompokkan per kind, jadi 1 antibodi per kind.
pub fn distill(episodes: &[Episode]) -> Vec<Antibody> {
    let mut by_kind: HashMap<String, (u32, u8)> = HashMap::new();
    for e in episodes {
        let entry = by_kind.entry(e.kind.clone()).or_insert((0, 0));
        entry.0 += e.count;
        if e.threat_level > entry.1 {
            entry.1 = e.threat_level;
        }
    }
    let mut out: Vec<Antibody> = by_kind
        .into_iter()
        .map(|(kind, (total_count, max_threat))| Antibody {
            rule: format!("tolak {kind} kalau threat >= {max_threat} dan muncul >= 2x"),
            kind,
            total_count,
            max_threat,
        })
        .collect();
    // Biar deterministik: urut berdasarkan kind.
    out.sort_by(|a, b| a.kind.cmp(&b.kind));
    out
}

/// Satu pintu untuk Langkah F: record -> filter -> distill.
pub fn learn_from(
    memory: &mut EpisodicMemory,
    filter: &WeismannFilter,
    trace_id: &str,
    threat_level: u8,
    kind: &str,
) -> Vec<Antibody> {
    memory.record(trace_id, threat_level, kind);
    let kept = filter.filter(memory.all());
    let kept_owned: Vec<Episode> = kept.into_iter().cloned().collect();
    distill(&kept_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luca_belajar_antibodi_naik_kalau_diserang_berulang() {
        let mut mem = EpisodicMemory::new(10);
        let filter = WeismannFilter::default();

        // Serang 1x saja -> belum jadi antibodi, masih noise.
        let ab = learn_from(&mut mem, &filter, "trace-1", 80, "replay");
        assert!(ab.is_empty(), "1x serangan jangan langsung jadi antibodi");

        // Serang ke-2 dengan pola sama -> lolos filter, jadi antibodi.
        let ab = learn_from(&mut mem, &filter, "trace-1", 80, "replay");
        assert_eq!(ab.len(), 1);
        assert_eq!(ab[0].kind, "replay");
        assert_eq!(ab[0].total_count, 2);
        assert_eq!(ab[0].max_threat, 80);
    }

    #[test]
    fn luca_belajar_buang_noise_kecil() {
        let mut mem = EpisodicMemory::new(10);
        let filter = WeismannFilter::default();
        // Threat kecil, walau 2x, tetap dibuang Weismann Filter.
        learn_from(&mut mem, &filter, "trace-noise", 10, "noise");
        let ab = learn_from(&mut mem, &filter, "trace-noise", 10, "noise");
        assert!(ab.is_empty());
    }

    #[test]
    fn luca_belajar_inget_kapasitas_terbatas() {
        let mut mem = EpisodicMemory::new(2);
        mem.record("a", 90, "replay");
        mem.record("b", 90, "tamper");
        mem.record("c", 90, "canary");
        assert_eq!(mem.len(), 2);
        assert!(mem.recall("a").is_none(), "yang paling lama harus dilupakan");
        assert!(mem.recall("c").is_some());
    }
}