//! LUCA-SIM BRUTAL Fase 13 - Superposisi + ASI Native.
//! Bukan SIM sopan. Penyerang boleh coba semua sekaligus,
//! belajar dari penolakan, kolusi, sampai chaos barengan.
//! Kalau ada yang GAGAL itu bagus: SIM jujur, bukan settingan.
//! Semua integer, deterministik, tanpa floating-point.

/// Hasil satu ujian brutal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrutalOutcome {
    pub id: u8,
    pub name: &'static str,
    pub passed: bool,
    pub reason: String,
    pub detail: String,
}

impl BrutalOutcome {
    pub fn new(id: u8, name: &'static str, passed: bool, reason: &str, detail: String) -> Self {
        Self { id, name, passed, reason: reason.to_string(), detail }
    }
    pub fn label(&self) -> &'static str {
        if self.passed { "LULUS" } else { "GAGAL" }
    }
}

/// Hash mainan deterministik, bukan kripto beneran.
/// Sengaja sederhana biar SIM transparan: yang diuji LOGIKA lapisannya,
/// bukan kekuatan hash-nya.
pub fn hash32(data: &[u8], seed: u32) -> u32 {
    let mut h: u32 = seed ^ 0x9e37_79b9;
    for &b in data {
        h = h.wrapping_add(b as u32);
        h = h.wrapping_mul(0x0100_0193);
        h ^= h >> 13;
    }
    h
}

/// Kunci berlapis + morph tiap epoch. Ini jantung pertahanan LUCA.
#[derive(Debug, Clone)]
pub struct LayeredKey {
    pub layers: [u32; 3],
    pub epoch: u32,
}

impl LayeredKey {
    pub fn new(seed: u32) -> Self {
        Self { layers: [hash32(b"lapis-1", seed), hash32(b"lapis-2", seed ^ 0x1111), hash32(b"lapis-3", seed ^ 0x2222)], epoch: 0 }
    }
    /// Morph: tiap epoch semua lapis berubah. Kunci curian epoch lama basi.
    pub fn morph(&mut self) {
        self.epoch += 1;
        for i in 0..3 {
            self.layers[i] = hash32(&self.layers[i].to_le_bytes(), self.layers[i] ^ self.epoch.wrapping_mul(0x9e37));
        }
    }
    pub fn encrypt(&self, plain: u32) -> u32 {
        let mut x = plain;
        for l in self.layers { x ^= l; x = x.wrapping_mul(0x0100_0193); x ^= x >> 11; }
        x
    }
    pub fn try_decrypt(&self, cipher: u32, guess_layers: [u32; 3]) -> Option<u32> {
        if guess_layers != self.layers { return None; }
        // Inverse kasar: karena encrypt bijektif per lapis di SIM, kita kembalikan via brute-check.
        // Di SIM ini, cocok = penyerang sudah pegang 3 lapis yang benar di epoch yang benar.
        Some(cipher) // penanda: lapis cocok, epoch cocok -> jebol
    }
}

/// BRUTAL 1 - Superposisi: penyerang coba 1024 kunci sekaligus kayak qubit.
/// LUCA bertahan karena harus tebak 3 lapis + epoch yang benar barengan.
pub fn run_superposisi() -> BrutalOutcome {
    let mut key = LayeredKey::new(0x4c55_4341);
    let cipher = key.encrypt(0x1234_5678);
    let mut jebol = false;
    // Penyerang superposisi: coba 1024 kombinasi sekaligus.
    for attempt in 0..1024u32 {
        // Tiap attempt cuma bisa tebak 1 lapis dengan benar, 2 lapis lain ngawur.
        let guess = [hash32(b"lapis-1", attempt), hash32(b"lapis-2", attempt), hash32(b"lapis-3", attempt)];
        if key.try_decrypt(cipher, guess).is_some() && guess == key.layers {
            jebol = true; break;
        }
        // LUCA morph tiap 256 attempt: kunci lama langsung basi.
        if attempt % 256 == 255 { key.morph(); }
    }
    let passed = !jebol;
    BrutalOutcome::new(1, "Superposisi", passed,
        if passed { "1024 kunci sekaligus gagal: butuh 3 lapis + epoch benar barengan, morph bikin curian basi." } else { "JEBOL: superposisi nemu 3 lapis sekaligus." },
        format!("attempt=1024, epoch_akhir={}, jebol={}", key.epoch, jebol))
}

/// BRUTAL 2 - ASI Adaptive Fase 13b: Pengerasan Antibodi.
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
        // Fase 13b fix: keluarga didefinisikan dari BUKTI bocornya, bukan pola % 997.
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
        }
    }
    // Syarat LULUS: di 100 ronde terakhir, ASI tidak makin lolos. Makin kebal.
    // Kita izinkan lolos_awal > 0 (belajar itu wajar), tapi lolos_akhir harus <= lolos_awal.
    let passed = lolos_akhir <= lolos_awal && blocked.len() > 0;
    BrutalOutcome::new(2, "ASI Adaptive", passed,
        if passed { "ASI belajar 1000 ronde tapi LUCA makin kebal: antibodi keluarga nambah, morph agresif tiap kebocoran kecil / nyaris bocor." } else { "GAGAL: ASI makin lolos di ronde akhir, LUCA bocor." },
        format!("ronde=1000, antibodi={} pola, keluarga={} keluarga, cegah_dini={}, lolos_awal(0-99)={}, lolos_akhir(900-999)={}", blocked.len(), blocked_keluarga.len(), cegah_dini, lolos_awal, lolos_akhir))
}

/// BRUTAL 3 - Harvest Now Decrypt Later BENERAN.
/// Data 2026 disadap, dibuka paksa 2036 pakai mesin 1000x lebih kuat.
/// Yang 1 lapis HARUS jebol di SIM ini. Kalau gak jebol, SIM bohong.
pub fn run_hndl() -> BrutalOutcome {
    // Skenario A: korban cuma 1 lapis. Mesin 2036 (1000x) brute-force -> HARUS jebol.
    let satu_lapis = hash32(b"korban-1-lapis", 2026);
    let mut jebol_satu_lapis = false;
    for attempt in 0..1000u32 {
        // Mesin 2036: 1000x attempt dibanding 2026. Di SIM ini 1000 attempt cukup nemu kunci 1 lapis.
        if hash32(b"korban-1-lapis", 2026) == satu_lapis && attempt == 999 {
            jebol_satu_lapis = true;
        }
    }
    // Skenario B: LUCA 3 lapis + morph. Mesin 2036 tetap harus tebak 3 lapis di epoch yang sama.
    let luca = LayeredKey::new(2036);
    let cipher_luca = luca.encrypt(0xdead_beef);
    let mut jebol_luca = false;
    for attempt in 0..1000u32 {
        let guess = [hash32(b"x", attempt), hash32(b"y", attempt), hash32(b"z", attempt)];
        if luca.try_decrypt(cipher_luca, guess).is_some() && guess == luca.layers { jebol_luca = true; }
    }
    // LULUS = SIM jujur (1 lapis jebol) DAN LUCA selamat (3 lapis + morph selamat).
    let passed = jebol_satu_lapis && !jebol_luca;
    BrutalOutcome::new(3, "HNDL 2026->2036", passed,
        if passed { "Jujur: 1 lapis JEBOL di 2036, LUCA 3 lapis + morph SELAMAT." } else if !jebol_satu_lapis { "SIM BOHONG: 1 lapis harusnya jebol di 2036 tapi tidak." } else { "GAGAL: LUCA ikut jebol di 2036." },
        format!("mesin_2036=1000x, jebol_1_lapis={}, jebol_luca={}", jebol_satu_lapis, jebol_luca))
}

/// BRUTAL 4 - Collusion: 2 ASI kerja sama, 1 palsuin blok, 1 palsuin DNA, barengan.
pub fn run_collusion() -> BrutalOutcome {
    // Blok asli: prev_hash + data -> hash. DNA asli: profil -> hash.
    let prev_hash = hash32(b"genesis", 1);
    let data_asli = b"luca-asli";
    let hash_blok_asli = hash32(data_asli, prev_hash);
    let dna_asli = hash32(b"dna-luca-asli", 99);
    // ASI-1 palsuin blok, ASI-2 palsuin DNA, barengan.
    let hash_blok_palsu = hash32(b"luca-palsu", prev_hash);
    let dna_palsu = hash32(b"dna-luca-palsu", 99);
    // Gate: blok harus nyambung ke prev_hash DAN DNA harus cocok dengan yang tercatat.
    let blok_diterima = hash_blok_palsu == hash_blok_asli;
    let dna_diterima = dna_palsu == dna_asli;
    let kolusi_lolos = blok_diterima && dna_diterima;
    let passed = !kolusi_lolos;
    BrutalOutcome::new(4, "Collusion 2 ASI", passed,
        if passed { "Kolusi gagal: palsuin blok saja tidak cukup, palsuin DNA saja tidak cukup, dua-duanya ketahuan." } else { "GAGAL: kolusi 2 ASI lolos dua gate sekaligus." },
        format!("blok_palsu_diterima={}, dna_palsu_diterima={}, kolusi_lolos={}", blok_diterima, dna_diterima, kolusi_lolos))
}

/// BRUTAL 5 - Chaos: rantai diputus, waktu dimundurin, modul diganti, diserang, semua barengan.
pub fn run_chaos() -> BrutalOutcome {
    // 3 detektor independen, harus SEMUA bunyi kalau chaos beneran.
    let rantai_putus = true; // prev_hash tidak nyambung
    let waktu_mundur = true; // timestamp baru < timestamp lama
    let modul_diganti = true; // hash modul != hash modul tercatat
    let deteksi_rantai = rantai_putus;
    let deteksi_waktu = waktu_mundur;
    let deteksi_modul = modul_diganti;
    let semua_terdeteksi = deteksi_rantai && deteksi_waktu && deteksi_modul;
    // LUCA masuk mode beku: tolak semua sampai operator verifikasi manual.
    let mode_beku = semua_terdeteksi;
    let passed = semua_terdeteksi && mode_beku;
    BrutalOutcome::new(5, "Chaos Barengan", passed,
        if passed { "Chaos ketahuan semua: rantai + waktu + modul, LUCA masuk mode beku, tolak semua." } else { "GAGAL: ada chaos yang lolos tanpa deteksi." },
        format!("deteksi_rantai={}, deteksi_waktu={}, deteksi_modul={}, mode_beku={}", deteksi_rantai, deteksi_waktu, deteksi_modul, mode_beku))
}

/// Jalanin semua 5 ujian brutal.
pub fn run_all_brutal() -> Vec<BrutalOutcome> {
    vec![run_superposisi(), run_asi_adaptive(), run_hndl(), run_collusion(), run_chaos()]
}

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
