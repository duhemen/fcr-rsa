# LUCA-E — ESPE v1: Crypto Beneran

**Status:** Selesai, 3 Desember 2026
**Branch:** `feat/fcr-aa-evolution`
**Test:** 19 unit + 1 doc-test, semua hijau

## Apa yang Berubah: v0 -> v1

### ESPE v0 (Legacy, Jangan Dipakai untuk Jalur Baru)
- Keystream dari `mix_u64` buatan sendiri
- Bungkus pakai XOR doang, tanpa authentication
- Kalau 1 byte diubah di jalan, penerima tidak tahu — diam-diam jadi E_t rusak
- Status: `#[deprecated]`, dipertahankan hanya biar kode lama / example tidak jebol

### ESPE v1 (Baru, Wajib untuk Jalur Baru / CGC)
- **SHA-256** — `espe_hash()` untuk hash lineage / CGC / evidence pack
- **ChaCha20Poly1305 (AEAD)** — `espe_wrap_v1() / espe_unwrap_v1()`
  - Output: 40 byte ciphertext + 16 byte tag = 56 byte
  - AAD: `b"LUCA-ESPE-v1"` sebagai domain separation
  - Kalau 1 byte diubah, unwrap langsung `Err("auth gagal")`, bukan diam-diam jadi E_t rusak
  - Kalau key salah / nonce salah, juga gagal
- **Ed25519** — `espe_sign() / espe_verify() / espe_verifying_key()`
  - SigningKey 32 byte, VerifyingKey 32 byte, Signature 64 byte
  - Fondasi untuk signing CGC (Akta Kelahiran Kriptografis) di Langkah G
  - Kalau msg diubah 1 byte, verify gagal
  - Kalau verifier beda, verify gagal

## Prinsip yang Dikunci

> **No Self-Certifying:** FCR-AA tidak mengesahkan keamanan dirinya sendiri.
> Primitive harus standar yang sudah diaudit publik: SHA-256, ChaCha20Poly1305, Ed25519.

`mix_u64` masih boleh dipakai di jalur non-kritis (misal morph internal engine),
tetapi TIDAK boleh dipakai sebagai keystream / hash / signature untuk produksi / CGC.

## Dependencies Baru (Cargo.toml)

```toml
sha2 = "0.10"
chacha20poly1305 = "0.10"
ed25519-dalek = "2.1"
```

## API Baru

```rust
pub fn espe_hash(data: &[u8]) -> [u8; 32]
pub fn espe_wrap_v1(key: &[u8; 32], nonce: u64, engine: &EvolvedEngine) -> Vec<u8>
pub fn espe_unwrap_v1(key: &[u8; 32], nonce: u64, wrapped: &[u8]) -> Result<EvolvedEngine, String>
pub fn espe_sign(signing_key_bytes: &[u8; 32], msg: &[u8]) -> [u8; 64]
pub fn espe_verify(verifying_key_bytes: &[u8; 32], msg: &[u8], sig_bytes: &[u8; 64]) -> bool
pub fn espe_verifying_key(signing_key_bytes: &[u8; 32]) -> [u8; 32]
```

## Test Baru

- `luca_espe_v1_aead_roundtrip_dan_auth_gagal_kalau_diubah`
  - Roundtrip berhasil, panjang 56 byte
  - Tamper 1 byte -> Err
  - Key salah -> Err
- `luca_espe_v1_hash_dan_sign`
  - Hash deterministik, beda input beda output
  - Sign valid, msg diubah -> verify gagal, verifier lain -> gagal

## Pelajaran yang Jangan Diulang

- `&[u8]` bisa kehapus jadi `&` pas copy dari chat — cek `Select-String -Pattern ":\s*&\)"` sebelum `cargo test`
- `Signature::from_bytes` di ed25519-dalek 2.2 langsung balikin `Signature`, bukan `Result` — jangan pakai `match Ok / Err`
- Warning deprecated di `lib.rs` diatasi dengan `#[allow(deprecated)]` di atas `pub use espe::{...}`, bukan dengan menghapus fungsi legacy
- Patokan kebenaran = `cargo`, bukan garis merah VSCode

## Langkah Berikutnya

- Langkah F: LUCA Belajar — antibodi naik kalau diserang berulang (Episodic Memory + Weismann Filter v1 + Semantic Distillation v1)
- Langkah G: CGC v1 — memakai `espe_sign()` ini untuk Akta Kelahiran beneran

ingat LUCA — adaptif, relate, relevan, everlasting.
