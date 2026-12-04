# LUCA Fase 9 - DRF Beneran + Decision Lineage v1

> Setiap keputusan Orchestrator bisa dibuktikan - bukan lagi label Drf saja.
> Fondasi Prototype grade produksi untuk kriptografi hidup: adaptif, relate, relevan, everlasting.

## Decision Lineage

`OrchestratorDecision` di `fcr-aa-evolution/src/orchestrator.rs`:

- `lineage_id` - nomor urut perceive(), mulai dari 1
- `kind` - `TpSignalKind` asal sinyal
- `risk_score` - risk dari ThreatVector
- `action` - `Proceed / Morph / Defer / Drf`
- `state` - `LuCaState` setelah reflect + will

## PERCEIVE + Lineage

`LuCaOrchestrator::perceive(signal)`:

1. `signal.to_threat()`
2. Catat ke `LuCaMind` lewat `birth_and_remember`
3. `reflect()` -> `will()` -> putuskan aksi
4. Simpan 1 jejak ke `decision_log`, kembalikan `lineage_id` di `OrchestratorOutcome`

`decision_history()` - baca jejak untuk audit produksi.

## DRF vs Morph

- `Morph` = evolusi engine karena risk menengah
- `Drf` = tunda + catat lineage untuk audit, dibedakan jejaknya dari Morph
- `Defer` = risk tinggi / kompatibilitas gagal, tetap punya lineage

## Uji

- lineage tercatat: perceive 2x -> lineage_id 1, 2, history len 2
- Drf beda dari Morph: lineage_id outcome sama dengan history[0]
- Defer punya lineage: history len 1, state UnderAttack

## Bukti

- `cargo check -p fcr-aa-evolution` hijau
- `cargo test -p fcr-aa-evolution`: 46 unit + 1 doc-test hijau
- File diubah: `fcr-aa-evolution/src/orchestrator.rs`
- File diubah: `fcr-aa-evolution/src/lib.rs` (tambah re-export OrchestratorDecision saja)
- File baru: `fcr-aa-evolution/docs/LUCA-Fase9-DRF-Lineage-v1.md`

ingat LUCA - adaptif, relate, relevan, everlasting
