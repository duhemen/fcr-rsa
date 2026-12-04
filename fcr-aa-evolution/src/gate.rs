//! Independent Verification Gate — checklist formal, bukan self-certifying.
//! Gate ini TIDAK mengesahkan keamanan LUCA. Gate ini hanya menolak kandidat
//! yang bukti-buktinya tidak lengkap: primitive bukan standar, signature gagal,
//! lineage putus, atau evidence pack kosong.
//! Keputusan lolos = semua checklist terpenuhi. Satu saja gagal = tolak.
//! adaptif, relate, relevan, everlasting.

/// Bukti yang harus dibawa kandidat sebelum boleh hidup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateEvidence {
    /// Primitive produksi = standar yang sudah diaudit publik (SHA-256 / Ed25519 / ChaCha20Poly1305).
    pub primitive_standard: bool,
    /// Signature CGC / heartbeat lolos verify.
    pub signature_ok: bool,
    /// Lineage nyambung: prev_hash / parent hash cocok, tidak putus.
    pub lineage_ok: bool,
    /// Evidence pack ada isinya: hasil uji + metrik, bukan klaim kosong.
    pub evidence_present: bool,
}

impl GateEvidence {
    pub fn all_ok() -> Self {
        Self { primitive_standard: true, signature_ok: true, lineage_ok: true, evidence_present: true }
    }
}

/// Hasil Gate: Ok = boleh lanjut ke CGC / Shadow. Err = alasan penolakan, wajib dicatat ke Decision Lineage.
pub fn independent_gate_check(evidence: &GateEvidence) -> Result<(), &'static str> {
    if !evidence.primitive_standard {
        return Err("Gate: primitive bukan standar yang sudah diaudit publik — tolak");
    }
    if !evidence.signature_ok {
        return Err("Gate: signature gagal verify — tolak");
    }
    if !evidence.lineage_ok {
        return Err("Gate: lineage putus — tolak");
    }
    if !evidence.evidence_present {
        return Err("Gate: evidence pack kosong — klaim tanpa bukti, tolak");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luca_gate_lolos_kalau_semua_bukti_ok() {
        assert!(independent_gate_check(&GateEvidence::all_ok()).is_ok());
    }

    #[test]
    fn luca_gate_tolak_satu_per_satu() {
        let base = GateEvidence::all_ok();
        let mut e = base;
        e.primitive_standard = false;
        assert!(independent_gate_check(&e).is_err());
        let mut e = base;
        e.signature_ok = false;
        assert!(independent_gate_check(&e).is_err());
        let mut e = base;
        e.lineage_ok = false;
        assert!(independent_gate_check(&e).is_err());
        let mut e = base;
        e.evidence_present = false;
        assert!(independent_gate_check(&e).is_err());
        // Semua gagal sekaligus juga tetap tolak, bukan lolos diam-diam.
        let none = GateEvidence { primitive_standard: false, signature_ok: false, lineage_ok: false, evidence_present: false };
        assert!(independent_gate_check(&none).is_err());
    }
}
