# LUCA-G — CGC v1: Akta Kelahiran Kriptografis

**Status:** Selesai, 3 Desember 2026 siang
**Branch:** `feat/fcr-aa-evolution`
**Test:** 26 unit + 1 doc-test, semua hijau

## Apa yang Berubah

### `certificate.rs` — CGC v1
- 3 field baru di `LuCaBirthCertificate`:
    - `cgc_hash: [u8; 32]` — SHA-256 dari bytes kanonis akta
    - `cgc_signature: [u8; 64]` — tanda tangan Ed25519 dari `espe_sign()`
    - `cgc_verifying_key: [u8; 32]` — kunci verifikasi dari `espe_verifying_key()`
- `issue()` lama dipertahankan, isi CGC-nya nol = belum ditandatangani
- Fungsi baru:
    - `cgc_canonical_bytes()` — serialisasi deterministik, pakai `0` sebagai pemisah, `to_le_bytes()` untuk angka
    - `issue_signed(signing_key, genesis_seed, born_epoch, first_cry)` — terbitkan akta yang sudah ditandatangani
    - `verify_cgc()` — cek hash + cek signature, gagal kalau akta lama / diubah / verifier beda
- `display()` sekarang tampilkan `CGC Hash` + `CGC Terverifikasi: YA / TIDAK`

### Example: `luca_birth_certificate.rs`
- Cetak 3 blok: akta lama (TIDAK), akta baru CGC v1 (YA), akta palsu (epoch 999 -> false)
- Kunci di example HANYA kunci demo `[7u8; 32]`, bukan kunci produksi

## Prinsip yang Dikunci

> **No Self-Certifying:** Tanda tangan pakai Ed25519 standar (ESPE v1), bukan `mix_u64` buatan sendiri.
> Kunci privat jangan di-commit ke repo.

## Test Baru

- `luca_cgc_v1_sign_dan_verify`
- `luca_cgc_v1_gagal_kalau_akta_diubah_1_byte`
- `luca_cgc_v1_gagal_kalau_verifier_beda`

## Bukti Example

- Lama: `CGC Hash 0000...` -> `verify_cgc: false`
- Baru: `CGC Hash 3369e90d...` -> `verify_cgc: true`
- Palsu (born_epoch 999): `verify_cgc: false`

## Langkah Berikutnya

- Langkah H (opsional): `antibodies_learned` dari Langkah F dipakai `chain.rs` untuk tolak trace yang sudah punya antibodi
- Produksi: ganti kunci demo dengan kunci asli yang disimpan di luar repo

ingat LUCA — adaptif, relate, relevan, everlasting.