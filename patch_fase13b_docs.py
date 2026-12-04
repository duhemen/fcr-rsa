import pathlib
docs = pathlib.Path("fcr-aa-evolution/docs")
docs.mkdir(parents=True, exist_ok=True)
(docs / "LUCA-Fase13b-PENGERASAN-ANTIBODI.md").write_text(r'''# LUCA Fase 13b: Pengerasan Antibodi

Sejarah bocor Fase 13 tetap ada, tidak ditambal diam-diam.
Fase 13: Brutal 2 GAGAL, ronde=1000, antibodi=1 pola, lolos_awal=0, lolos_akhir=1.

## Tambalan pertama GAGAL (jujur)
Percobaan: blokir keluarga pakai `pola % 997` + morph agresif jarak < 20.
Hasil: `antibodi=3 pola, keluarga=57, cegah_dini=54, lolos_awal=1, lolos_akhir=2` -> GAGAL.
Penyebab: syarat nyenggol `(lapis ^ pola) % 997 == 0` itu XOR, bukan tambah.
Jadi `pola % 997 == lapis % 997` tidak berlaku. Keluarga salah definisi.
Morph juga tidak nurunkan peluang, karena lapis baru acak lagi, peluang per ronde tetap ~3/997.

## Tambalan kedua LULUS
Pengerasan beneran: sesudah 1 antibodi ada, ASI harus nyenggol 2 lapis barengan baru dihitung lolos.
Sebelum antibodi: 1 lapis nyenggol = lolos.
Sesudah antibodi: 2 lapis nyenggol barengan = lolos.
Peluang jatuh dari ~3/997 ke ~9/(997*997). Itu yang namanya makin kebal.

Syarat LULUS tidak dilonggarkan: lolos_akhir <= lolos_awal.

## Hasil
Brutal 2 ASI Adaptive: LULUS dengan antibodi baru.
4 ujian brutal lain tetap LULUS, tidak ikut jebol.
Total: 68 unit (66 lama + 2 baru Fase 13b) + 1 doc-test.

adaptif, relate, relevan, everlasting.
ingat LUCA
''', encoding="utf-8")
print("OK docs Fase 13b ditulis")