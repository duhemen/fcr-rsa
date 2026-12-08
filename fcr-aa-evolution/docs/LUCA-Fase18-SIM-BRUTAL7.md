# LUCA-Fase18: SIM BRUTAL 7 - Kunci Bocor Cepat Kedaluwarsa

**Status: LULUS**
**Total: 96 unit + 1 doc-test hijau**
**Branch: feat/fcr-aa-evolution**
**Commit sebelumnya: 57129b7 (Fase 17)**

## Masalah dari Fase 17

Kunci current yang bocor masih bisa tempa sampai rotasi berikutnya.
Jendela waktu itu terlalu lama kalau dibiarkan.

## Aturan Fase 18

1. Sidik terikat `epoch` / generasi kunci, bukan cuma kunci.
2. Epoch lama DITOLAK, walau sidiknya benar.
3. Kunci punya `max_uses` - habis jatah WAJIB rotasi.
4. Bocor = `rotasi_darurat` langsung, tidak nunggu jadwal.
5. Kunci lama masuk `revoked`, tidak bisa dihidupkan lagi.
6. Tidak ada pola master / backdoor. Pola 99999 tidak auto-lolos.

## Bukti jujur (6 test baru)

- `sidik_epoch_lama_ditolak_walau_sidik_bener`
- `kunci_bocor_mati_setelah_rotasi_darurat`
- `max_uses_memaksa_rotasi`
- `kunci_baru_hidup_epoch_baru_hidup`
- `revoked_tidak_bisa_hidup_lagi`
- `tidak_ada_pola_master`

## Temuan jujur yang masih terbuka

- Rotasi darurat di SIM ini masih dipicu manual dari kode.
  Di produksi, pemicu harus dari deteksi bocor / alarm, bukan
  dari asumsi operator selalu siaga.
- `max_uses` di SIM ini hitungan pakai, bukan waktu.
  Di produksi, perlu juga batas waktu (expiry jam / hari).

## Catatan produksi yang harus dipegang

- Kunci JANGAN di-hardcode di kode, harus di keystore terpisah.
- Legacy / revoked DITOLAK, tidak ada fallback buat kompatibilitas.
- Tidak ada pola master / backdoor.
- Rotasi harus atomik: commit = old masuk revoked, abort = pending dibuang.
- Patch harus diverifikasi, sesi log harus dicek ulang.

ingat LUCA
