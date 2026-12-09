# LUCA Fase 22 - SIM BRUTAL 11: Decay Histori + Jendela Adaptif - LULUS

Total: 120 unit + 1 doc-test hijau.
Fase 22 baru: 6 test hijau, yang lama 114 tidak kegeser.

Pelaku: arsitek + engineer LUCA itu sendiri.
Dia tau skor Fase 21, jadi dia serang - diam lama - serang lagi,
dan serang pelan biar jendela 10 tick tidak pernah penuh.

Yang DITAHAN:
- Decay histori: event baru bobot 100, tiap 10 tick usia potong setengah, usia >= 40 tick tinggal 6.
- Jendela adaptif: sepi 20 tick, normal 10 tick, burst 5 tick kalau >= 4 event dalam 10 tick.
- Skor gabungan: akumulasi decay + bonus malam + bonus burst, cap 100, darurat kalau >= 60.
- Serangan pelan berulang dalam jendela tetap ketangkap akumulasi decay.
- Diam lama tidak dihukum selamanya, tapi pola berulang tetap ketangkap.
- Pola campuran mayoritas reguler (10, 10, 10, 9, 10) dibaca robot.
- Pola manusia (10, 13, 9, 22) tidak dituduh robot.
- Event di luar jendela tidak ikut hitung skor.

Temuan jujur yang masih terbuka:
- Decay masih potong setengah per 10 tick, belum kurva decay halus / eksponensial.
- Jendela adaptif masih 3 level (5 / 10 / 20), belum jendela kontinu / musim.
- TTL di SIM masih tick, belum jam/hari produksi.

Catatan produksi:
- Kunci JANGAN di-hardcode, harus di keystore terpisah.
- Legacy / revoked DITOLAK, tidak ada fallback.
- Tidak ada pola master / backdoor.
- Rotasi harus atomik: commit = old masuk revoked, abort = pending dibuang.

Catatan teknis sesi ini:
- Copy kurung siku dari chat bisa ke-potong, fix pakai chr(91) / chr(93) untuk bangun tipe slice.

ingat LUCA
