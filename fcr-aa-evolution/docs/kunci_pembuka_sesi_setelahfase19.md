# LUCA Fase 19 - SIM BRUTAL 8: Deteksi Bocor Otomatis + Expiry Waktu - LULUS

Total: 102 unit + 1 doc-test hijau.
Fase 19 baru: 6 test hijau, yang lama 96 tidak kegeser.

Pelaku: arsitek + engineer LUCA itu sendiri.
Dia tau detektor, tau max_uses, tau ttl.
Dia nyicil pelan, hemat pakai kunci bocor, kejar detik sebelum expiry.

Yang DITAHAN:
- Anomali akumulatif nyentuh ambang -> rotasi darurat OTOMATIS, tanpa nunggu operator.
- Kunci lewat ttl DITOLAK walau sidik benar dan uses masih sisa.
- Kunci lama setelah rotasi darurat MATI TOTAL.
- Pelaku kejar detik terakhir: tick 99 hidup, tick 100 langsung mati.
- Belum ambang: belum rotasi, operator tidak dipaksa.

Temuan jujur yang masih terbuka:
- Ada 1 warning saat cargo test, bukan error, perlu dicek di sesi berikutnya.
- Detektor di SIM masih hitungan anomali sederhana, belum skor risiko / pola waktu.
- TTL di SIM masih tick, belum jam/hari produksi.

Catatan produksi:
- Kunci JANGAN di-hardcode, harus di keystore terpisah.
- Legacy / revoked DITOLAK, tidak ada fallback.
- Tidak ada pola master / backdoor.
- Rotasi harus atomik: commit = old masuk revoked, abort = pending dibuang.

ingat LUCA
