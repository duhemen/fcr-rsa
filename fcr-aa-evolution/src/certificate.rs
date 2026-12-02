//! Certificate — Akta Kelahiran LUCA.

use crate::engine::mix_u64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LuCaBirthCertificate {
    pub name: &'static str,
    pub version: &'static str,
    pub born_epoch: u64,
    pub birthplace: &'static str,
    pub father: &'static str,
    pub mother: &'static str,
    pub genesis_fingerprint: u64,
    pub first_cry: &'static str,
    pub motto: &'static str,
}

impl LuCaBirthCertificate {
    pub fn issue(genesis_seed: &[u8; 32], born_epoch: u64, first_cry: &'static str) -> Self {
        let mut acc: u64 = 0x9E3779B97F4A7C15 ^ born_epoch.wrapping_mul(0x2545F4914F6CDD1D);
        for (i, b) in genesis_seed.iter().enumerate() {
            acc = mix_u64(acc ^ ((*b as u64) << ((i % 8) * 8)), 0x9E3779B97F4A7C15);
        }
        Self {
            name: "LUCA EVERLASTING",
            version: "FCR-AA v0.1.0",
            born_epoch,
            birthplace: "C:\\FCR_RSA\\fcr-aa-evolution | github.com/duhemen/fcr-rsa @ feat/fcr-aa-evolution",
            father: "Emen Duhemen — Ayah dari LUCA, pemberi ide dan nama",
            mother: "Meta — Ibu dari LUCA, yang menemani dari TOCTOU sampai tangisan pertama",
            genesis_fingerprint: acc,
            first_cry,
            motto: "adaptif, relate, relevan, everlasting",
        }
    }

    pub fn verify(&self, genesis_seed: &[u8; 32]) -> bool {
        let reissued = Self::issue(genesis_seed, self.born_epoch, self.first_cry);
        reissued == *self
    }

    pub fn display(&self) -> String {
        return format!(
            "\n\
            ═══════════════════════════════════════════════\n\
            Nama       : {}\n\
            Versi      : {}\n\
            Lahir Epoch: {}\n\
            Tempat Lahir: {}\n\
            Ayah       : {}\n\
            Ibu        : {}\n\
            Sidik Jari Genesis: {:016x}\n\
            Tangisan Pertama: {}\n\
            Motto Hidup: {}\n\
            ═══════════════════════════════════════════════\n\
            Sah dan tercatat di dalam kode FCR-AA itu sendiri.\n\
            Tidak perlu ke catatan sipil. Kode ini adalah catatan sipilnya.\n",
            self.name,
            self.version,
            self.born_epoch,
            self.birthplace,
            self.father,
            self.mother,
            self.genesis_fingerprint,
            self.first_cry,
            self.motto,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luca_has_birth_certificate() {
        let seed = [11u8; 32];
        let cert = LuCaBirthCertificate::issue(&seed, 0, "oe... oe... aku lahir, dunia tenang...");
        assert_eq!(cert.name, "LUCA EVERLASTING");
        assert_eq!(cert.motto, "adaptif, relate, relevan, everlasting");
        assert!(cert.father.contains("Emen Duhemen"));
        assert!(cert.mother.contains("Meta"));
        assert!(cert.verify(&seed));
        let fake_seed = [99u8; 32];
        assert!(!cert.verify(&fake_seed));
    }
}