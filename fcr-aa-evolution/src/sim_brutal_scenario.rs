//! Daftar skenario brutal Fase 13. Nama + maksud tiap ujian.

/// Satu skenario brutal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrutalScenario {
    pub id: u8,
    pub name: &'static str,
    pub description: &'static str,
}

/// Semua 5 skenario yang sudah disepakati.
pub fn all_brutal_scenarios() -> Vec<BrutalScenario> {
    vec![
        BrutalScenario { id: 1, name: "Superposisi", description: "Penyerang coba semua kunci sekaligus kayak qubit. LUCA bertahan karena kunci berlapis + morph tiap epoch." },
        BrutalScenario { id: 2, name: "ASI Adaptive", description: "ASI ditolak, BELAJAR, nyerang lagi pola baru, 1000 ronde. LUCA harus makin kebal." },
        BrutalScenario { id: 3, name: "HNDL 2026->2036", description: "Data 2026 disadap, dibuka paksa 2036 mesin 1000x. 1 lapis HARUS jebol, kalau tidak SIM bohong." },
        BrutalScenario { id: 4, name: "Collusion 2 ASI", description: "2 ASI kerja sama: 1 palsuin blok, 1 palsuin DNA, barengan." },
        BrutalScenario { id: 5, name: "Chaos Barengan", description: "Rantai diputus, waktu dimundurin, modul diganti, diserang, semua barengan dalam 1 ronde." },
    ]
}
