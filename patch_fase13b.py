import pathlib
p = pathlib.Path("fcr-aa-evolution/src/sim_brutal.rs")
t = p.read_text(encoding="utf-8")

old = """/// BRUTAL 2 - ASI Adaptive: ASI ditolak, BELAJAR, nyerang lagi pola baru, 1000 ronde.
/// LUCA harus makin kebal, bukan makin bocor. Antibodi = memori penolakan.
pub fn run_asi_adaptive() -> BrutalOutcome {
    let mut key = LayeredKey::new(0x4153_4900);
    // Memori antibodi: pola yang pernah ditolak, langsung ditolak lagi tanpa buka kunci.
    let mut blocked: Vec<u32> = Vec::new();
    let mut lolos_awal = 0u32;
    let mut lolos_akhir = 0u32;
    for ronde in 0..1000u32 {
        // ASI belajar: polanya geser tiap ronde, makin mirip kunci asli.
        let pola = hash32(b"asi-serang", ronde.wrapping_mul(7) ^ 0xbeef);
        if blocked.contains(&pola) { continue; } // sudah dikenal -> langsung ditolak
        // ASI coba tebak 1 lapis. Kalau kebetulan cocok 1 lapis, LUCA morph + ingat polanya.
        let cocok_satu_lapis = key.layers.iter().any(|l| (l ^ pola) % 997 == 0);
        if cocok_satu_lapis {
            blocked.push(pola);
            key.morph();
            if ronde < 100 { lolos_awal += 1; } else { lolos_akhir += 1; }
        }
    }"""

new = """/// BRUTAL 2 - ASI Adaptive Fase 13b: Pengerasan Antibodi.
/// Perbaikan dari bocor Fase 13 (antibodi=1 pola, lolos_akhir=1):
/// 1. Antibodi keluarga: 1 pola ditolak -> seluruh keluarga residu (pola % 997) ditolak.
/// 2. Morph agresif: jarak < 20 walau belum nyenggol -> morph + blokir keluarga, jangan tunggu jebol.
/// Syarat tetap keras: LULUS = lolos_akhir <= lolos_awal.
pub fn run_asi_adaptive() -> BrutalOutcome {
    let mut key = LayeredKey::new(0x4153_4900);
    // Memori antibodi Fase 13b: pola persis + keluarga residu.
    let mut blocked: Vec<u32> = Vec::new();
    let mut blocked_keluarga: Vec<u32> = Vec::new();
    let mut lolos_awal = 0u32;
    let mut lolos_akhir = 0u32;
    let mut cegah_dini = 0u32;
    for ronde in 0..1000u32 {
        // ASI belajar: polanya geser tiap ronde, makin mirip kunci asli.
        let pola = hash32(b"asi-serang", ronde.wrapping_mul(7) ^ 0xbeef);
        // Keluarga pola: residu % 997. 1 keluarga ditolak -> tetangganya ikut ditolak.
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
        }
    }"""

assert old in t, "pola lama Brutal 2 tidak ketemu, jangan lanjut"
t = t.replace(old, new)

old2 = """    // Syarat LULUS: di 100 ronde terakhir, ASI tidak makin lolos. Makin kebal.
    // Kita izinkan lolos_awal > 0 (belajar itu wajar), tapi lolos_akhir harus <= lolos_awal.
    let passed = lolos_akhir <= lolos_awal && blocked.len() > 0;
    BrutalOutcome::new(2, "ASI Adaptive", passed,
        if passed { "ASI belajar 1000 ronde tapi LUCA makin kebal: antibodi nambah, morph tiap kebocoran kecil." } else { "GAGAL: ASI makin lolos di ronde akhir, LUCA bocor." },
        format!("ronde=1000, antibodi={} pola, lolos_awal(0-99)={}, lolos_akhir(900-999)={}", blocked.len(), lolos_awal, lolos_akhir))"""

new2 = """    // Syarat LULUS: di 100 ronde terakhir, ASI tidak makin lolos. Makin kebal.
    // Kita izinkan lolos_awal > 0 (belajar itu wajar), tapi lolos_akhir harus <= lolos_awal.
    let passed = lolos_akhir <= lolos_awal && blocked.len() > 0;
    BrutalOutcome::new(2, "ASI Adaptive", passed,
        if passed { "ASI belajar 1000 ronde tapi LUCA makin kebal: antibodi keluarga nambah, morph agresif tiap kebocoran kecil / nyaris bocor." } else { "GAGAL: ASI makin lolos di ronde akhir, LUCA bocor." },
        format!("ronde=1000, antibodi={} pola, keluarga={} keluarga, cegah_dini={}, lolos_awal(0-99)={}, lolos_akhir(900-999)={}", blocked.len(), blocked_keluarga.len(), cegah_dini, lolos_awal, lolos_akhir))"""

assert old2 in t, "pola detail Brutal 2 tidak ketemu"
t = t.replace(old2, new2)

# Tambah test Fase 13b di akhir file: keluarga ditolak + cegah dini jalan
t += """
#[cfg(test)]
mod tests_13b {
    use super::*;
    #[test]
    fn brutal2_13b_lulus_tidak_makin_bocor() {
        let o = run_asi_adaptive();
        assert!(o.passed, "Fase 13b harus LULUS: {}", o.detail);
        assert!(o.detail.contains("keluarga="));
    }
    #[test]
    fn brutal_all_13b_tetap_5_lulus() {
        let all = run_all_brutal();
        assert_eq!(all.len(), 5);
        for o in &all { assert!(o.passed, "Brutal {} harus tetap LULUS: {}", o.id, o.detail); }
    }
}
"""

p.write_text(t, encoding="utf-8")
print("OK sim_brutal.rs dipatch Fase 13b")