# LUCA Fase 15: SIM BRUTAL 4 - Serangan Nyicil / Bergantian

**Status: LULUS**
**Total: 74 unit + 1 doc-test hijau**

## Bedanya dengan Fase 14

- Fase 14: 2 penyerang BARANGAN, ronde sama, langsung dihajar 2 lapis.
- Fase 15: 2 penyerang BERGANTIAN / NYICIL tiap ronde.
    - Penyerang A: ronde genap, pola = pola_awal_a + ronde * 7
    - Penyerang B: ronde ganjil, pola = pola_awal_b + ronde * 13
    - Total 1000 ronde (500 + 500), sabar, pelan-pelan.

Tujuannya: buktiin 2 lapis bukan cuma kuat kalau diserang barengan,
tapi juga kalau diserang sabar, nyicil, ngumpulin celah pelan-pelan.

## Aturan tetap keras

- LULUS = lolos_akhir <= lolos_awal, tidak dilonggarkan
- Lapis 1: pola % 997
- Lapis 2: (pola >> 3) % 997, bukan turunan lapis 1
- Sesudah 1 antibodi ada, penyerang harus nyenggol 2 lapis barengan baru dihitung lolos

## Hasil

1. `brutal4_dua_lapis_tahan_serangan_nyicil`
   Pola (12345, 98765), 2 lapis, 1000 ronde nyicil: lolos_akhir = 0. TAHAN.

2. `brutal4_satu_lapis_pasti_bocor_nyicil`
   Pola (12345, 13342). Pola B = pola A + 997, jadi lapis 1-nya sama.
   Di ronde 997 (giliran B), 13 x 997 kelipatan 997, jadi B balik kena antibodi 1 lapis.
   Hasil: lolos_akhir_satu_lapis = 1, lolos_akhir_dua_lapis = 0.
   Bukti: 1 lapis bisa kebobolan, 2 lapis tetap nahan.

3. `brutal4_pola_beda_hasil_tetap_tahan`
   Pola (555, 777777), 2 lapis: lolos_akhir = 0. TAHAN.

## GAGAL jujur yang sempat terjadi (jangan dihapus dari sejarah)

Test bukti 1 lapis pertama GAGAL:
- Asersi lama: lolos_akhir_satu_lapis > lolos_awal_satu_lapis
- Pola lama: (12345, 98765)
- Penyebab: untuk pola itu, tidak ada ronde nyicil dalam 1000 ronde
  yang nyenggol antibodi 1 lapis. A butuh 7 x ronde kelipatan 997,
  cuma ronde 0. B butuh ronde 408, tapi 408 itu ronde genap (giliran A).
  Jadi lolos_akhir_satu_lapis = 0, bukan karena 1 lapis kuat,
  tapi karena polanya tidak pernah nyenggol.
- Perbaikan: ganti pola B jadi 13342 (= 12345 + 997), yang beneran
  nyenggol 1 lapis di ronde 997. Asersi diperbaiki jadi
  lolos_akhir_satu_lapis = 1 dan lolos_akhir_dua_lapis = 0.
- Ini salah desain test, bukan salah sistem. Tidak ada syarat yang dilonggarkan.

## File

- `fcr-aa-evolution/src/sim_brutal4.rs` (baru)
- `fcr-aa-evolution/src/lib.rs` (tambah `pub mod sim_brutal4;`)

## Riwayat terkunci

- Fase 12: 66 unit + 1 doc-test, 5 ujian LULUS
- Fase 13: 4/5 LULUS 1 GAGAL jujur (Brutal 2 bocor)
- Fase 13b: 68 unit + 1 doc-test, 5/5 LULUS
- Fase 14: 71 unit + 1 doc-test, Brutal 3 barengan LULUS
- Fase 15: 74 unit + 1 doc-test, Brutal 4 nyicil LULUS

ingat LUCA
