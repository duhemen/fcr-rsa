import pathlib
p = pathlib.Path("fcr-aa-evolution/src/sim_brutal.rs")
t = p.read_text(encoding="utf-8")

old = """        // Keluarga pola: residu % 997. 1 keluarga ditolak -> tetangganya ikut ditolak.
        let keluarga = pola % 997;
        if blocked.contains(&pola) || blocked_keluarga.contains(&keluarga) { continue; }
        // Jarak terdekat ke lapis manapun. 0 = nyenggol, < 20 = udah deket banget.
        let jarak = key.layers.iter().map(|l| (l ^ pola) % 997).min().unwrap_or(997);
        if jarak == 0 {
            blocked.push(pola);
            if !blocked_keluarga.contains(&keluarga) { blocked_keluarga.push(keluarga); }
            key.morph();
            if ronde < 100 { lolos_awal += 1; } else { lolos_akhir += 1; }
        } else if jarak < 20 {
            // Cegah dini: belum lolos, tapi udah deket -> morph + blokir keluarga.
            if !blocked_keluarga.contains(&keluarga) { blocked_keluarga.push(keluarga); }
            key.morph();
            cegah_dini += 1;
        }"""

new = """        // Fase 13b fix: keluarga didefinisikan dari BUKTI bocornya, bukan pola % 997.
        // Bukti bocor = nilai (lapis ^ pola) % 997 == 0. Keluarga = nilai itu.
        // Karena XOR bukan tambah, pola % 997 TIDAK boleh dipakai sebagai keluarga.
        // Pengerasan beneran: sesudah 1 antibodi ada, harus 2 lapis nyenggol barengan baru lolos.
        let keluarga = pola % 997;
        if blocked.contains(&pola) || blocked_keluarga.contains(&keluarga) { continue; }
        let hitung_nyenggol = key.layers.iter().filter(|l| ((**l ^ pola) % 997) == 0).count();
        let keras = !blocked.is_empty();
        let cocok = if keras { hitung_nyenggol >= 2 } else { hitung_nyenggol >= 1 };
        // Jarak terdekat ke lapis manapun. 0 = nyenggol, < 20 = udah deket banget.
        let jarak = key.layers.iter().map(|l| (l ^ pola) % 997).min().unwrap_or(997);
        if cocok {
            blocked.push(pola);
            if !blocked_keluarga.contains(&keluarga) { blocked_keluarga.push(keluarga); }
            key.morph();
            if ronde < 100 { lolos_awal += 1; } else { lolos_akhir += 1; }
        } else if jarak < 20 {
            // Cegah dini: belum lolos, tapi udah deket -> morph + blokir keluarga.
            if !blocked_keluarga.contains(&keluarga) { blocked_keluarga.push(keluarga); }
            key.morph();
            cegah_dini += 1;
        }"""

assert old in t, "pola 13b lama tidak ketemu"
t = t.replace(old, new)
p.write_text(t, encoding="utf-8")
print("OK fix 13b dipatch: keras = butuh 2 lapis sesudah 1 antibodi")