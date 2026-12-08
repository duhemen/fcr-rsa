# LUCA Fase 16 + 16b + 16c: SIM BRUTAL 5 Hybrid White-Box

Naik level: penyerang bukan lagi buta, tapi orang dalam.

## Fase 16: White-Box bisa tempa modulo - GAGAL JUJUR

Penyerang tau rumus: Lapis 1 = pola % 997, Lapis 2 = (pola >> 3) % 997.
Hasil jujur: dia BISA tempa sidik 2 lapis modulo.
Patch pertama sempat salah logika (lolos dihitung saat tidak nyenggol), sudah ditambal jujur.
Definisi terkunci: lolos = nyenggol 2 lapis barengan.

Total setelah Fase 16: 77 unit + 1 doc-test hijau.
3 test baru mendokumentasikan GAGAL jujur, bukan LULUS palsu.

## Fase 16b: Pengerasan Kunci Rahasia - LULUS

Sidik = hash(pola, KUNCI_RAHASIA, domain).
Penyerang boleh tau kode + rumus, tanpa kunci dia mentok.
3 test: sah + kunci benar lolos, tanpa kunci mentok 0, kunci salah sidik beda.

Total setelah Fase 16b: 80 unit + 1 doc-test hijau.

## Fase 16c: Orang Dalam Arsitek-Engineer - TEMUAN PALING RENTAN

Penyerang = arsitek + engineer LUCA sendiri. Dia tau kunci disimpan di mana,
legacy masih diterima atau tidak, patch bisa disusupi, sesi log bisa diracuni.

Bukti jujur:
- Kunci bocor = bisa tempa.
- Legacy masih diterima = bisa rollback tanpa bobol kunci baru.

Tambalan:
- Rotasi kunci: kunci lama MATI TOTAL setelah rotasi.
- Legacy DITOLAK, tidak ada fallback.
- Tidak ada pola master / backdoor yang auto-lolos.

Total setelah Fase 16c: 84 unit + 1 doc-test hijau.

## Kesimpulan

Arsitek + engineer BISA bobol LUCA yang lemah (kunci bocor + legacy terbuka),
tapi TIDAK BISA bobol LUCA yang keras (rotasi + tolak legacy + tanpa pola master).

Catatan produksi: kunci JANGAN di-hardcode di kode, harus di keystore terpisah.
Patch harus diverifikasi. Sesi log harus dicek ulang.

ingat LUCA
