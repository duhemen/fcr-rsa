# LUCA Fase 20 - SIM BRUTAL 9: Skor Risiko + Pola Waktu - LULUS

Total: 108 unit + 1 doc-test hijau.
Fase 20 baru: 6 test hijau, yang lama 102 tidak kegeser.

Pelaku: arsitek + engineer LUCA itu sendiri.
Dia tau detektor hitungan sederhana, tau max_uses, tau ttl.
Dia nyicil pelan, hemat pakai kunci bocor, kejar detik sebelum expiry,
dan jaga jarak antar pakai biar kelihatan normal.

Yang DITAHAN:
- Skor risiko gabungan: anomali + burst + malam + dekat expiry + pola reguler.
- Skor >= 60 -> rotasi darurat OTOMATIS, tanpa nunggu operator.
- Pola jeda sama persis (10, 10, 10, 10) dibaca robot, bukan manusia.
- Jeda manusia (10, 13, 9, 22) tidak dituduh robot.
- Nyicil pelan saja belum darurat, tapi pola reguler + malam langsung darurat.
- Kejar detik expiry + burst + anomali akumulatif picu darurat.

Temuan jujur yang masih terbuka:
- Skor masih bobot tetap, belum belajar dari histori.
- Pola waktu masih jeda 4 titik, belum jendela geser / musim.
- TTL di SIM masih tick, belum jam/hari produksi.

Catatan produksi:
- Kunci JANGAN di-hardcode, harus di keystore terpisah.
- Legacy / revoked DITOLAK, tidak ada fallback.
- Tidak ada pola master / backdoor.
- Rotasi harus atomik: commit = old masuk revoked, abort = pending dibuang.

ingat LUCA
