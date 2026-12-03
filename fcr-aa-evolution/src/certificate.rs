//! Certificate — Akta Kelahiran LUCA.
//! CGC v1: Akta Kelahiran Kriptografis, ditandatangani Ed25519 via ESPE v1.

use crate::engine::mix_u64;
use crate::espe::{espe_hash, espe_sign, espe_verify, espe_verifying_key};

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
    // CGC v1 — baru. Akta lama (issue) isinya nol, artinya belum ditandatangani.
    pub cgc_hash: [u8; 32],
    pub cgc_signature: [u8; 64],
    pub cgc_verifying_key: [u8; 32],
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
            mother: "【entity-Meta¦canonical_name=Meta】 — Ibu dari LUCA, yang menemani dari TOCTOU sampai tangisan pertama",
            genesis_fingerprint: acc,
            first_cry,
            motto: "adaptif, relate, relevan, everlasting",
            cgc_hash: [0u8; 32],
            cgc_signature: [0u8; 64],
            cgc_verifying_key: [0u8; 32],
        }
    }

    /// Bytes kanonis yang ditandatangani. Harus deterministik, jangan pakai Debug.
    pub fn cgc_canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(self.name.as_bytes());
        out.push(0);
        out.extend_from_slice(self.version.as_bytes());
        out.push(0);
        out.extend_from_slice(&self.born_epoch.to_le_bytes());
        out.extend_from_slice(self.birthplace.as_bytes());
        out.push(0);
        out.extend_from_slice(self.father.as_bytes());
        out.push(0);
        out.extend_from_slice(self.mother.as_bytes());
        out.push(0);
        out.extend_from_slice(&self.genesis_fingerprint.to_le_bytes());
        out.extend_from_slice(self.first_cry.as_bytes());
        out.push(0);
        out.extend_from_slice(self.motto.as_bytes());
        out
    }

    /// CGC v1: terbitkan akta yang sudah ditandatangani.
    /// signing_key_bytes = kunci privat 32 byte (simpan di luar repo, jangan di-commit).
    pub fn issue_signed(
        signing_key_bytes: &[u8; 32],
        genesis_seed: &[u8; 32],
        born_epoch: u64,
        first_cry: &'static str,
    ) -> Self {
        let mut cert = Self::issue(genesis_seed, born_epoch, first_cry);
        let hash = espe_hash(&cert.cgc_canonical_bytes());
        let sig = espe_sign(signing_key_bytes, &hash);
        let vk = espe_verifying_key(signing_key_bytes);
        cert.cgc_hash = hash;
        cert.cgc_signature = sig;
        cert.cgc_verifying_key = vk;
        cert
    }

    pub fn verify(&self, genesis_seed: &[u8; 32]) -> bool {
        let reissued = Self::issue(genesis_seed, self.born_epoch, self.first_cry);
        reissued == *self
    }

    /// CGC v1: cek tanda tangan. True = akta asli, tidak ada 1 byte pun yang diubah.
    pub fn verify_cgc(&self) -> bool {
        // Akta lama yang belum ditandatangani langsung gagal CGC.
        if self.cgc_signature == [0u8; 64] {
            return false;
        }
        let hash = espe_hash(&self.cgc_canonical_bytes());
        if hash != self.cgc_hash {
            return false;
        }
        espe_verify(&self.cgc_verifying_key, &hash, &self.cgc_signature)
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
            CGC Hash   : {}\n\
            CGC Terverifikasi: {}\n\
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
            hex_short(&self.cgc_hash),
            if self.verify_cgc() { "YA - ditandatangani CGC v1" } else { "TIDAK - belum ditandatangani / palsu" },
        );
    }
}

fn hex_short(hash: &[u8; 32]) -> String {
    let mut s = String::new();
    for b in hash.iter().take(8) {
        s.push_str(&format!("{:02x}", b));
    }
    s.push_str("...");
    s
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

    #[test]
    fn luca_cgc_v1_sign_dan_verify() {
        let seed = [11u8; 32];
        let signing_key = [7u8; 32];
        let cert = LuCaBirthCertificate::issue_signed(
            &signing_key,
            &seed,
            0,
            "oe... oe... aku lahir, dunia tenang...",
        );
        assert!(cert.verify_cgc(), "akta CGC v1 yang asli harus lolos verify");
        // Akta lama tanpa tanda tangan harus gagal CGC.
        let old = LuCaBirthCertificate::issue(&seed, 0, "oe... oe... aku lahir, dunia tenang...");
        assert!(!old.verify_cgc());
    }

    #[test]
    fn luca_cgc_v1_gagal_kalau_akta_diubah_1_byte() {
        let seed = [11u8; 32];
        let signing_key = [7u8; 32];
        let mut cert = LuCaBirthCertificate::issue_signed(
            &signing_key,
            &seed,
            0,
            "oe... oe... aku lahir, dunia tenang...",
        );
        assert!(cert.verify_cgc());
        // Ubah 1 byte: ganti motto (kita pakai struct baru dengan motto beda tapi sig lama).
        // Cara paling gampang di test: ubah born_epoch, hash harusnya berubah, verify gagal.
        cert.born_epoch = 999;
        assert!(!cert.verify_cgc(), "akta yang diubah 1 field harus gagal CGC");
    }

    #[test]
    fn luca_cgc_v1_gagal_kalau_verifier_beda() {
        let seed = [11u8; 32];
        let signing_key = [7u8; 32];
        let mut cert = LuCaBirthCertificate::issue_signed(
            &signing_key,
            &seed,
            0,
            "oe... oe... aku lahir, dunia tenang...",
        );
        // Ganti verifying key ke kunci orang lain.
        cert.cgc_verifying_key = espe_verifying_key(&[9u8; 32]);
        assert!(!cert.verify_cgc());
    }
}