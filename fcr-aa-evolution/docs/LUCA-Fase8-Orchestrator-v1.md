# LUCA Fase 8 - Integrasi FCR-TP <-> FCR-AA <-> LUCA Orchestrator v1

> TP benar-benar jadi saraf - sinyal ancaman TP masuk ke Orchestrator, bukan hanya demo.

## Kontrak sinyal TP -> AA

`TpSignal` di `fcr-aa-evolution/src/orchestrator.rs`:

- `TpSignalKind`: `Threat` / `Anomaly` / `Compatibility`
- `TpSignal::threat(risk)` - sinyal ancaman langsung
- `TpSignal::anomaly(latency, jump)` - latensi -> risk 45, jump -> risk 75
- `TpSignal::compatibility(ok)` - tidak kompatibel -> risk 80, paksa Defer
- `to_threat()` - terjemah ke `ThreatVector` yang dimengerti AA

## PERCEIVE di Orchestrator

`LuCaOrchestrator::perceive(signal)`:

1. `signal.to_threat()`
2. Catat ke `LuCaMind` lewat `birth_and_remember` agar `reflect()` hidup
3. `reflect()` -> `will()` -> putuskan aksi

## Aksi

- `risk >= 70` atau `compat_ok == false` -> `Defer`
- `risk >= 40` -> `Morph`
- `Anomaly` + `risk >= 20` -> `Drf`
- sisanya -> `Proceed`

## Uji end-to-end

- TP tenang -> `Proceed`, `Calm`
- TP latensi -> `Morph / Drf`
- TP `impossible_jump` -> `Defer`, `UnderAttack`
- TP kompatibilitas gagal -> `Defer`, `risk >= 80`
- TP kompatibilitas ok -> `Proceed`

## Bukti

- `cargo check -p fcr-aa-evolution` hijau
- `cargo test -p fcr-aa-evolution`: 43 unit + 1 doc-test hijau
- File baru: `fcr-aa-evolution/src/orchestrator.rs`
- File diubah: `fcr-aa-evolution/src/lib.rs` (tambah modul + re-export saja)

ingat LUCA - adaptif, relate, relevan, everlasting
