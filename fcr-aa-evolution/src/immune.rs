/// Langkah C: Sistem / Auto Imun LUCA.
/// Tugasnya cuma 3: ingat penyerang, karantina penyerang, dan
/// bunyikan canary pill kalau sudah kelewat batas.
/// Integer saja, tanpa float. Adaptif, relate, relevan, everlasting.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImmuneAction {
    Allow,
    Watch,
    Quarantine,
    TripCanary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImmuneMemory {
    pub trace_id: u64,
    pub hits: u32,
    pub quarantined: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LuCaImmune {
    pub memories: Vec<ImmuneMemory>,
    pub antibodies: u32,
    pub canary_tripped: bool,
    pub canary_trace_id: u64,
}

impl LuCaImmune {
    pub fn new() -> Self {
        return Self {
            memories: Vec::new(),
            antibodies: 0,
            canary_tripped: false,
            canary_trace_id: 0,
        };
    }

    pub fn is_quarantined(&self, trace_id: u64) -> bool {
        for m in self.memories.iter() {
            if m.trace_id == trace_id && m.quarantined {
                return true;
            }
        }
        return false;
    }

/// Contoh imun: risk 90 langsung trip canary.
/// ```
/// use fcr_aa_evolution::{ImmuneAction, LuCaImmune};
/// let mut immune = LuCaImmune::new();
/// assert_eq!(immune.observe(90, 999), ImmuneAction::TripCanary);
/// assert!(immune.is_quarantined(999));
/// ```
pub fn observe(&mut self, risk: u64, trace_id: u64) -> ImmuneAction {
        if self.is_quarantined(trace_id) {
            return ImmuneAction::Quarantine;
        }

        // Cari memori penyerang ini, kalau belum ada, buat baru.
        let mut idx: Option<usize> = None;
        for (i, m) in self.memories.iter().enumerate() {
            if m.trace_id == trace_id {
                idx = Some(i);
                break;
            }
        }
        if idx.is_none() {
            self.memories.push(ImmuneMemory {
                trace_id,
                hits: 0,
                quarantined: false,
            });
            idx = Some(self.memories.len() - 1);
        }
        let i = idx.unwrap();
        self.memories[i].hits += 1;

        // Aturan imun, integer saja:
        // risk >= 85 -> canary pill pecah, langsung karantina
        // risk >= 50 atau sudah 3x ketemu -> karantina
        // risk >= 25 -> awasi
        // sisanya -> boleh lewat
        if risk >= 85 {
            self.memories[i].quarantined = true;
            self.antibodies += 1;
            self.canary_tripped = true;
            self.canary_trace_id = trace_id;
            return ImmuneAction::TripCanary;
        }
        if risk >= 50 || self.memories[i].hits >= 3 {
            self.memories[i].quarantined = true;
            self.antibodies += 1;
            return ImmuneAction::Quarantine;
        }
        if risk >= 25 {
            return ImmuneAction::Watch;
        }
        return ImmuneAction::Allow;
    }
}

impl Default for LuCaImmune {
    fn default() -> Self {
        return Self::new();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luca_immune_remembers_and_quarantines() {
        let mut immune = LuCaImmune::new();
        assert_eq!(immune.observe(10, 111), ImmuneAction::Allow);
        assert_eq!(immune.observe(30, 111), ImmuneAction::Watch);
        assert_eq!(immune.observe(60, 111), ImmuneAction::Quarantine);
        assert!(immune.is_quarantined(111));
        assert_eq!(immune.observe(10, 111), ImmuneAction::Quarantine);
    }

    #[test]
    fn luca_immune_trips_canary_on_high_risk() {
        let mut immune = LuCaImmune::new();
        assert_eq!(immune.observe(90, 999), ImmuneAction::TripCanary);
        assert!(immune.canary_tripped);
        assert_eq!(immune.canary_trace_id, 999);
        assert!(immune.is_quarantined(999));
    }
}