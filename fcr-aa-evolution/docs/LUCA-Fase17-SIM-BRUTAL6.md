# LUCA-Fase17: SIM BRUTAL 6 - Race Rotasi

## Posisi
- Branch: `feat/fcr-aa-evolution`
- Lanjutan dari Fase 16c (Orang Dalam Arsitek-Engineer)
- Total setelah Fase 17: **90 unit + 1 doc-test hijau**

## Yang diuji
Skenario: penyerang coba pakai kunci lama di jendela rotasi, gagalkan rotasi, dan pakai kunci bocor.

### Aturan terkunci
- Hanya kunci `current` yang diterima.
- Kunci `revoked` = MATI TOTAL, tidak ada fallback, tidak ada legacy.
- Rotasi atomik: `commit` = old masuk revoked, `abort` = pending dibuang, current tidak pernah balik ke kunci revoked.
- Tidak ada pola master / backdoor.

### Bukti jujur
1. Kunci lama setelah commit DITOLAK.
2. Race: sebelum commit, current lama masih berlaku, pending DITOLAK. Setelah commit, kunci lama DITOLAK selamanya.
3. Abort rotasi tidak menghidupkan kunci revoked. Current tetap, bukan balik ke kunci lama.
4. Temuan jujur: kunci current yang bocor memang masih bisa tempa sampai rotasi berikutnya. Setelah rotasi berikutnya, kunci bocor itu MATI TOTAL.
5. Rollback ke kunci revoked via rotasi baru DITOLAK.
6. Pola master `99999`, `master`, `admin`, `LUCA`, kosong = DITOLAK semua.

## Gagal jujur yang terdokumentasi
1. Gagal compile pertama: `//!` nyasar di tengah file, dan nama test kepanjangan sampai ke-strip.
   Ditambal: `//!` tengah jadi `///`, nama test dipendekin.
2. Gagal test kedua: test race nuntut `kunci-1` ditolak SEBELUM commit, padahal current masih `kunci-1`.
   Ditambal jujur: test dibetulin, bukan logika `verify` yang dilonggarkan. Yang ditolak sebelum commit adalah pending, yang ditolak setelah commit adalah kunci lama.

## Catatan produksi
- Kunci JANGAN di-hardcode di kode, harus di keystore terpisah.
- Legacy / revoked DITOLAK, tidak ada fallback buat kompatibilitas.
- Rotasi harus atomik dan terverifikasi, jangan ada jendela di mana 2 kunci diterima seenaknya.
- Patch harus diverifikasi, sesi log harus dicek ulang.

ingat LUCA
