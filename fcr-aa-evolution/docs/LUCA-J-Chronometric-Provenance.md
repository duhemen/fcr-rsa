# LUCA-J — Chronometric Provenance v1 + Independent Gate Formal

Status: Hijau — 37 unit + 1 doc-test.
Motto: adaptif, relate, relevan, everlasting.

## Yang dibuat di J v1

1. Heartbeat Chain v1 — `fcr-aa-evolution/src/heartbeat.rs`
   - Tiap beat: index + prev_hash + payload_hash + timestamp_unix + external_entropy.
   - Di-hash SHA-256 via ESPE v1, ditandatangani Ed25519.
   - `verify_chain()` gagal kalau: 1 beat diubah, signature palsu, prev_hash putus, index tidak urut.
   - `append()` tolak timestamp yang mundur — tanda jam dimanipulasi / beat disisipkan dari masa lalu.

2. Independent Verification Gate — `fcr-aa-evolution/src/gate.rs`
   - Checklist formal: primitive_standard + signature_ok + lineage_ok + evidence_present.
   - Satu saja gagal = tolak. Gate TIDAK mengesahkan keamanan LUCA.
   - Sesuai Keputusan 2 Dokumen Induk: No Self-Certifying.

## Yang dibuktikan / TIDAK dibuktikan

- Dibuktikan: URUTAN beat + TIDAK ADA beat yang diubah / disisipkan / dilompat.
- TIDAK dibuktikan di v1: umur kalender tanpa anchor eksternal.
- Anchor publik (Transparency Log / Blockchain) + artefak fisik deep-time = langkah sesudah J, bukan J v1.

## Beda dengan chain lama

- `chain.rs` `LuCaChain` pakai `prev_mix: u64` + `heartbeat: epoch` — epoch saja, belum ditandatangani.
- `heartbeat.rs` pakai `prev_hash: [u8; 32]` + signature Ed25519 — bukti waktu berantai yang bisa diverifikasi.

## Test baru (8 test)

- heartbeat: rantai_valid, gagal_kalau_payload_diubah, gagal_kalau_signature_palsu, gagal_kalau_prev_hash_putus, tolak_timestamp_mundur, rantai_kosong_gagal.
- gate: lolos_kalau_semua_bukti_ok, tolak_satu_per_satu.

## Bukan lingkup J v1

- Anchor ke Bitcoin / Ethereum.
- Transparency Log publik.
- Artefak fisik deep-time.
- Ubah Orchestrator sekaligus.
- Klaim aman dari uji avalanche saja.

ingat LUCA — adaptif, relate, relevan, everlasting.
