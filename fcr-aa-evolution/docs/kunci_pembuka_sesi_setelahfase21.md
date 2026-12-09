# LUCA Fase 21 - SIM BRUTAL 10: Skor Belajar + Jendela Geser - LULUS

Total: 114 unit + 1 doc-test hijau.
Fase 21 baru: 6 test hijau, yang lama 108 tidak kegeser.

Pelaku: arsitek + engineer LUCA itu sendiri.
Dia tau skor Fase 20, jadi dia pindah-pindah jam, campur pola reguler + acak,
dan serang pelan dalam jendela panjang biar lolos bobot tetap.

Yang DITAHAN:
- Bobot malam belajar dari histori: dasar 10, naik sampai 30 kalau serangan malam sering.
- Jendela geser 10 tick: event lama keluar jendela, tidak ikut menaikkan skor lagi.
- Burst dihitung dari jendela geser, bukan total sejak awal.
- Pola campuran mayoritas reguler (10, 10, 10, 9, 10) dibaca robot.
- Pola manusia (10, 13, 9, 22) tidak dituduh robot.
- Serangan rapat dalam jendela + anomali + malam picu darurat otomatis >= 60.

Temuan jujur yang masih terbuka:
- Bobot belajar masih hitung sederhana, belum decay / lupa histori lama.
- Jendela geser masih 10 tick tetap, belum jendela adaptif / musim.
- TTL di SIM masih tick, belum jam/hari produksi.

Catatan produksi:
- Kunci JANGAN di-hardcode, harus di keystore terpisah.
- Legacy / revoked DITOLAK, tidak ada fallback.
- Tidak ada pola master / backdoor.
- Rotasi harus atomik: commit = old masuk revoked, abort = pending dibuang.

ingat LUCA
