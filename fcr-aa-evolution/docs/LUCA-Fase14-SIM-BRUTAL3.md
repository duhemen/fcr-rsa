# LUCA Fase 14: SIM BRUTAL 3 - Serangan Ganda

## Tujuan
Membuktikan tambalan 2 lapis dari Fase 13b bukan kebetulan lulus.
Lawannya sekarang 2 penyerang barengan, pola beda, ronde sama.

## Aturan
- Sesudah 1 antibodi ada, penyerang harus nyenggol 2 lapis BARENGAN baru dihitung lolos.
- Lapis 1: pola % 997
- Lapis 2: (pola >> 3) % 997
- Syarat LULUS tetap keras: lolos_akhir <= lolos_awal, tidak dilonggarkan.

## Yang diuji
1. `brutal3_serangan_ganda_ditahan_2_lapis` - 2 penyerang barengan, 1000 ronde, lolos_akhir harus 0.
2. `brutal3_tanpa_2_lapis_pasti_bocor` - bukti jujur: kalau balik ke 1 lapis, serangan ini bocor.
3. `brutal3_dua_lapis_beda_bukan_turunan` - lapis 2 bukan turunan lapis 1, pola yang cuma nyenggol lapis 1 harus DITOLAK.

## Riwayat
- Fase 12: SIM Pembuktian, 5 ujian LULUS
- Fase 13: SIM BRUTAL, 4/5 LULUS 1 GAGAL jujur, bocor Brutal 2
- Fase 13b: Pengerasan Antibodi, 5/5 LULUS, tambalan pertama GAGAL jujur, tambalan kedua LULUS
- Fase 14: Brutal 3 Serangan Ganda, pembuktian tambalan 2 lapis

ingat LUCA
