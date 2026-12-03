# LUCA-F — Belajar v1: Antibodi Naik Kalau Diserang Berulang

**Status:** Selesai, 3 Desember 2026 siang
**Branch:** `feat/fcr-aa-evolution`
**Test:** 23 unit + 1 doc-test, semua hijau

## Apa yang Berubah

### File baru: `learn.rs`
- **EpisodicMemory v1** — ingat N episode terakhir, kapasitas 100 di Mind
    - Kalau `trace_id + kind` sama, naikkan `count`, bukan duplikat
    - Kalau kelebihan kapasitas, buang yang paling lama (FIFO)
- **Weismann Filter v1** — hanya yang relevan yang diteruskan
    - Default: `min_threat = 50`, `min_count = 2`
    - 1x serangan = noise, belum jadi antibodi
    - Threat kecil walau 2x tetap dibuang
- **Semantic Distillation v1** — banyak serangan -> 1 antibodi per `kind`
    - Output: `Antibody { kind, total_count, max_threat, rule }`
    - Urut berdasarkan `kind` biar deterministik

### Wiring ke Otak: `mind.rs`
- `LuCaMind` sekarang punya 3 field baru:
    - `learner: EpisodicMemory`
    - `weismann: WeismannFilter`
    - `antibodies_learned: Vec<Antibody>`
- `sense_threat()` sekarang otomatis belajar dulu, baru imun bereaksi
    - Mapping `risk` ke `kind`: >=85 `canary`, >=50 `tamper`, >=25 `watch`, sisanya `noise`
    - `trace_id: u64` diubah ke `String` biar nyambung ke `learn.rs`
- Fungsi baru: `learn_from_attack(trace_id, threat_level, kind)`
    - Simpan antibodi baru, update kalau `kind` sudah ada, jangan duplikat

### Export: `lib.rs`
- `pub use learn::{Antibody, EpisodicMemory, Episode, WeismannFilter, distill, learn_from};`

## API Baru

```rust
pub fn learn_from(memory: &mut EpisodicMemory, filter: &WeismannFilter, trace_id: &str, threat_level: u8, kind: &str) -> Vec<Antibody>
pub fn distill(episodes: &[Episode]) -> Vec<Antibody>