//! LUCA-Fase12: daftar skenario SIM 1-5.
//! Biar skenario tidak nyangkut di otak simulasi.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimScenario { Adaptif, Relate, Relevan, Everlasting, AiCryptanalyst }

impl SimScenario {
    pub fn all() -> [Self; 5] {
        [Self::Adaptif, Self::Relate, Self::Relevan, Self::Everlasting, Self::AiCryptanalyst]
    }
    pub fn title(&self) -> &'static str {
        match self {
            Self::Adaptif => "Ujian 1 Adaptif - Ganti Kunci di Tengah Jalan",
            Self::Relate => "Ujian 2 Relate - Putus di Tengah",
            Self::Relevan => "Ujian 3 Relevan - Mana yang Penting?",
            Self::Everlasting => "Ujian 4 Everlasting - Lompat 10 Tahun",
            Self::AiCryptanalyst => "Ujian 5 AI Cryptanalyst",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scenario_ada_5() { assert_eq!(SimScenario::all().len(), 5); }
    #[test]
    fn scenario_judul_tidak_kosong() {
        for s in SimScenario::all() { assert!(!s.title().is_empty()); }
    }
}
