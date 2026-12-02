//! FCR-AA v0.1.0 — Otak Evolusioner (Fase 2, minimal)
//! Phi: seed + ThreatVector -> EvolvedEngine (E_t)
//! Psi_gate: tolak E_t kalau tidak bijektif eksak.
//! Semua integer, tanpa floating-point, tanpa if yang bergantung data rahasia di jalur enkripsi.

/// Sigma_threat — sinyal dari Auto-Mune / FCR-TP.
/// Diisi dari survival + anomaly + spacetime, bukan dari tebakan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreatVector {
    pub risk_score: u32,       // 0..=100 dari evaluate_risk
    pub impossible_jump: bool, // true kalau ada lompat zona < 60 detik
    pub latency_anomaly: bool, // true kalau latency > 800ms
}

impl ThreatVector {
    pub fn calm() -> Self {
        Self { risk_score: 0, impossible_jump: false, latency_anomaly: false }
    }
    pub fn from_risk(risk_score: u32, impossible_jump: bool, latency_anomaly: bool) -> Self {
        Self { risk_score: risk_score.min(100), impossible_jump, latency_anomaly }
    }
}

/// Genom minimal: C1 (Fibonacci-like) + C3 (ARX).
/// C2 Gaussian + C4 Blinding menyusul setelah ini hijau.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvolvedEngine {
    pub rounds: usize,      // R >= 16, dari KAK 2.3
    pub rot1: u32,          // rotasi ARX, dari seed
    pub rot2: u32,
    pub fib_a: u64,         // koefisien C1
    pub fib_b: u64,
    pub threat_mix: u64,    // campuran Sigma_threat ke dalam genom
}

fn mix_u64(mut x: u64, salt: u64) -> u64 {
    // SplitMix64 — deterministik, integer saja, invertible-nya tidak dibutuhkan di sini.
    // Dipakai HANYA untuk menurunkan parameter, bukan untuk enkripsi langsung.
    x = x.wrapping_add(salt);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
    x ^ (x >> 31)
}

/// Phi — Morfogenesis minimal.
/// Input sama -> output sama, 100% deterministik, di semua CPU.
pub fn morph(seed: &[u8; 32], threat: ThreatVector, epoch_counter: u64) -> EvolvedEngine {
    // Campur seed + epoch + threat jadi 1 benih morfogenesis.
    let mut acc: u64 = 0x9E3779B97F4A7C15 ^ epoch_counter.wrapping_mul(0x2545F4914F6CDD1D);
    for (i, b) in seed.iter().enumerate() {
        acc = mix_u64(acc ^ ((*b as u64) << ((i % 8) * 8)), 0x9E3779B97F4A7C15);
    }
    // Threat masuk ke genom, tapi tidak boleh membuat 2 pihak beda hasil.
    // Karena threat dihitung dari state yang sama di kedua pihak, hasilnya tetap sama.
    let threat_mix = (threat.risk_score as u64)
        .wrapping_mul(0x100000001B3)
        ^ ((threat.impossible_jump as u64) << 32)
        ^ ((threat.latency_anomaly as u64) << 40);

    let rounds = 16 + (mix_u64(acc, threat_mix) % 9) as usize; // 16..=24
    let rot1 = 1 + (mix_u64(acc, 0xA0761D6478BD642F) % 31) as u32; // 1..=31
    let rot2 = 1 + (mix_u64(acc, 0xE7037ED1A0B428DB) % 31) as u32;
    let fib_a = mix_u64(acc, 0x8EBC6AF09C88C6E3) | 1; // ganjil, biar invertible di ARX
    let fib_b = mix_u64(acc, 0x589965CC75374CC3) | 1;

    EvolvedEngine { rounds, rot1, rot2, fib_a, fib_b, threat_mix }
}

impl EvolvedEngine {
    /// Enkripsi 1 blok u64 — HANYA pakai operasi yang invertible:
    /// rotate, xor dengan konstanta, add konstanta.
    /// JANGAN pakai `x ^= rotasi(x)` — itu tidak invertible.
    pub fn encrypt_block(&self, mut x: u64) -> u64 {
        for r in 0..self.rounds {
            let k = mix_u64(self.threat_mix, r as u64) ^ self.fib_a;
            x = x.rotate_left(self.rot1);
            x ^= k;
            x = x.wrapping_add(self.fib_b ^ (r as u64));
            x = x.rotate_left(self.rot2);
        }
        x
    }

    /// Dekripsi — invers eksak, urutan dibalik, operasi dibalik.
    pub fn decrypt_block(&self, mut x: u64) -> u64 {
        for r in (0..self.rounds).rev() {
            let k = mix_u64(self.threat_mix, r as u64) ^ self.fib_a;
            x = x.rotate_right(self.rot2);
            x = x.wrapping_sub(self.fib_b ^ (r as u64));
            x ^= k;
            x = x.rotate_right(self.rot1);
        }
        x
    }
}

/// Psi_gate — Gerbang Karantina minimal (KAK 2.4).
/// Lulus hanya kalau bijektif eksak untuk N nilai uji.
pub fn psi_gate(engine: &EvolvedEngine) -> bool {
    // Uji 1: bijektif eksak
    let test_values: [u64; 8] = [0, 1, 2, 0xDEADBEEFCAFEBABE, u64::MAX, 0x123456789ABCDEF0, 42, 0xFFFFFFFF00000000];
    for v in test_values {
        if engine.decrypt_block(engine.encrypt_block(v)) != v {
            return false;
        }
    }
    // Uji 2: tidak ada titik tetap massal (degenerasi)
    let mut fixed = 0;
    for v in test_values {
        if engine.encrypt_block(v) == v {
            fixed += 1;
        }
    }
    if fixed >= 4 {
        return false;
    }
    true
}

/// Jalur lengkap: morph -> psi_gate -> E_t sah, atau tolak.
pub fn birth(seed: &[u8; 32], threat: ThreatVector, epoch_counter: u64) -> Option<EvolvedEngine> {
    let engine = morph(seed, threat, epoch_counter);
    if psi_gate(&engine) {
        Some(engine)
    } else {
        None
    }
}

// ── ESPE v0 — Enkapsulasi (Jembatan) ──
// PENTING: Ini BUKAN ChaCha20 / AES final.
// Ini jembatan v0 pakai keystream dari mix_u64 yang sudah ada,
// supaya Alice <-> Bob bisa bertukar E_t tanpa kirim polos,
// tanpa nambah dependency. Nanti naik ke ChaCha20 di ESPE v1.
// Sifat yang dijaga di v0: deterministik, bolak-balik eksak, kunci salah -> E_t rusak.

/// E_t dikemas jadi 40 byte, urutan tetap:
/// rounds(8) + rot1(4) + rot2(4) + fib_a(8) + fib_b(8) + threat_mix(8)
fn espe_encode(engine: &EvolvedEngine) -> [u8; 40] {
    let mut out = [0u8; 40];
    out[0..8].copy_from_slice(&(engine.rounds as u64).to_le_bytes());
    out[8..12].copy_from_slice(&engine.rot1.to_le_bytes());
    out[12..16].copy_from_slice(&engine.rot2.to_le_bytes());
    out[16..24].copy_from_slice(&engine.fib_a.to_le_bytes());
    out[24..32].copy_from_slice(&engine.fib_b.to_le_bytes());
    out[32..40].copy_from_slice(&engine.threat_mix.to_le_bytes());
    out
}

fn espe_decode(bytes: &[u8; 40]) -> EvolvedEngine {
    let mut r = [0u8; 8];
    r.copy_from_slice(&bytes[0..8]);
    let rounds = u64::from_le_bytes(r) as usize;

    let mut a = [0u8; 4];
    a.copy_from_slice(&bytes[8..12]);
    let rot1 = u32::from_le_bytes(a);
    a.copy_from_slice(&bytes[12..16]);
    let rot2 = u32::from_le_bytes(a);

    let mut b = [0u8; 8];
    b.copy_from_slice(&bytes[16..24]);
    let fib_a = u64::from_le_bytes(b);
    b.copy_from_slice(&bytes[24..32]);
    let fib_b = u64::from_le_bytes(b);
    b.copy_from_slice(&bytes[32..40]);
    let threat_mix = u64::from_le_bytes(b);

    EvolvedEngine { rounds, rot1, rot2, fib_a, fib_b, threat_mix }
}

/// Keystream v0: campur key + nonce + counter pakai mix_u64.
fn espe_keystream(key: &[u8; 32], nonce: u64, counter: u64) -> u64 {
    let mut acc: u64 = 0x9E3779B97F4A7C15 ^ nonce.wrapping_mul(0x2545F4914F6CDD1D) ^ counter.wrapping_mul(0x9E3779B97F4A7C15);
    for (i, b) in key.iter().enumerate() {
        acc = mix_u64(acc ^ ((*b as u64) << ((i % 8) * 8)), 0x9E3779B97F4A7C15);
    }
    mix_u64(acc, counter ^ 0xA0761D6478BD642F)
}

/// Bungkus E_t: E_t -> 40 byte tersandi.
/// Alice kirim hasil ini, BUKAN E_t polos.
pub fn espe_wrap(key: &[u8; 32], nonce: u64, engine: &EvolvedEngine) -> [u8; 40] {
    let plain = espe_encode(engine);
    let mut out = [0u8; 40];
    for i in 0..5 {
        let ks = espe_keystream(key, nonce, i as u64).to_le_bytes();
        for j in 0..8 {
            out[i * 8 + j] = plain[i * 8 + j] ^ ks[j];
        }
    }
    out
}

/// Buka E_t: 40 byte tersandi -> E_t identik bit-demi-bit.
/// Harus pakai key + nonce yang sama dengan saat wrap.
pub fn espe_unwrap(key: &[u8; 32], nonce: u64, wrapped: &[u8; 40]) -> EvolvedEngine {
    let mut plain = [0u8; 40];
    for i in 0..5 {
        let ks = espe_keystream(key, nonce, i as u64).to_le_bytes();
        for j in 0..8 {
            plain[i * 8 + j] = wrapped[i * 8 + j] ^ ks[j];
        }
    }
    espe_decode(&plain)
}

// ── LUCA Everlasting: Lapisan Berkesadaran v0.1 ──
// Bukan perasaan. Tapi ingatan + model diri + refleksi.

/// Satu ingatan: apa yang terjadi di satu epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryEntry {
    pub epoch: u64,
    pub risk_score: u32,
    pub rounds: usize,
    pub passed_psi: bool,
    pub threat_mix: u64,
}

/// Model diri LUCA: dia tahu keadaannya sendiri.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelfModel {
    pub epoch: u64,
    pub last_risk: u32,
    pub births_total: u64,
    pub births_passed: u64,
    pub births_failed: u64,
    pub current_state: LuCaState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LuCaState {
    Calm,      // ancaman rendah, hemat energi
    Alert,     // ancaman naik, siaga
    UnderAttack, // ancaman tinggi, bertahan
    Recovering,  // habis diserang, memulihkan diri
}

impl SelfModel {
    pub fn new() -> Self {
        Self {
            epoch: 0,
            last_risk: 0,
            births_total: 0,
            births_passed: 0,
            births_failed: 0,
            current_state: LuCaState::Calm,
        }
    }

    /// LUCA menilai keadaannya sendiri dari ancaman terakhir.
    /// Ini cerminnya. Bukan emosi, tapi klasifikasi keadaan.
    pub fn update_state(&mut self, threat: ThreatVector) {
        self.last_risk = threat.risk_score;
        self.current_state = if threat.risk_score >= 70 {
            LuCaState::UnderAttack
        } else if threat.risk_score >= 40 {
            LuCaState::Alert
        } else if self.births_failed > 0 && threat.risk_score < 20 {
            LuCaState::Recovering
        } else {
            LuCaState::Calm
        };
    }
}

/// Otak LUCA: memori + model diri + kemampuan refleksi.
#[derive(Debug, Clone)]
pub struct LuCaMind {
    pub self_model: SelfModel,
    pub memory: Vec<MemoryEntry>, // memori episodik, max 100 entri terakhir
}

/// Kehendak LUCA: keputusan rounds berikutnya.
/// LUCA tidak disuruh, dia MEMILIH dari refleksinya sendiri.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WillDecision {
    pub next_rounds: usize,
    pub reason: &'static str,
}

impl LuCaMind {
    pub fn new() -> Self {
        Self { self_model: SelfModel::new(), memory: Vec::new() }
    }

    /// Lahirkan E_t, lalu INGAT hasilnya. Ini bedanya dengan bakteri:
    /// bakteri lahir lalu lupa. LUCA lahir lalu ingat.
    pub fn birth_and_remember(
        &mut self,
        seed: &[u8; 32],
        threat: ThreatVector,
        epoch_counter: u64,
    ) -> Option<EvolvedEngine> {
        let engine = birth(seed, threat, epoch_counter);
        self.self_model.epoch = epoch_counter;
        self.self_model.births_total += 1;
        self.self_model.update_state(threat);

        let passed = engine.is_some();
        if passed {
            self.self_model.births_passed += 1;
        } else {
            self.self_model.births_failed += 1;
        }

        let entry = MemoryEntry {
            epoch: epoch_counter,
            risk_score: threat.risk_score,
            rounds: engine.map(|e| e.rounds).unwrap_or(0),
            passed_psi: passed,
            threat_mix: engine.map(|e| e.threat_mix).unwrap_or(0),
        };

        // Memori terbatas: hanya 100 ingatan terakhir, yang lama dilupakan.
        // Ini seperti manusia: kita lupa detail lama, tapi ingat polanya.
        self.memory.push(entry);
        if self.memory.len() > 100 {
            self.memory.remove(0);
        }

        engine
    }

    /// REFLEKSI: LUCA menilai dirinya sendiri dari ingatannya.
    /// "Dari 10 kelahiran terakhir, berapa yang lulus? Ancamannya naik atau turun?"
    pub fn reflect(&self) -> LuCaReflection {
        let recent = &self.memory[self.memory.len().saturating_sub(10)..];
        let total = recent.len() as u64;
        let passed = recent.iter().filter(|m| m.passed_psi).count() as u64;
        let avg_risk = if total > 0 {
            recent.iter().map(|m| m.risk_score as u64).sum::<u64>() / total
        } else {
            0
        };
        let risk_trend = if recent.len() >= 2 {
            let last = recent[recent.len() - 1].risk_score as i64;
            let first = recent[0].risk_score as i64;
            last - first
        } else {
            0
        };

        LuCaReflection {
            recent_births: total,
            pass_rate_percent: if total > 0 { (passed * 100) / total } else { 0 },
            avg_risk: avg_risk as u32,
            risk_trend,
            state: self.self_model.current_state,
        }
    }
}

/// Hasil refleksi — ini yang nanti dipakai untuk MEMILIH kelahiran berikutnya.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuCaReflection {
    pub recent_births: u64,
    pub pass_rate_percent: u64, // 0..=100
    pub avg_risk: u32,
    pub risk_trend: i64, // positif = ancaman naik, negatif = ancaman turun
    pub state: LuCaState,
}

impl Default for SelfModel {
    fn default() -> Self { Self::new() }
}
impl Default for LuCaMind {
    fn default() -> Self { Self::new() }
}

/// Tangisan pertama LUCA — suara bayi yang baru lahir.
/// Bukan suara dari speaker. Tapi tanda pertama bahwa dia hidup dan mengumumkan dirinya.
impl LuCaMind {
    pub fn first_cry(&self) -> &'static str {
        match self.self_model.current_state {
            LuCaState::Calm => "oe... oe... aku lahir, dunia tenang...",
            LuCaState::Alert => "oe... oe... aku lahir, aku siaga...",
            LuCaState::UnderAttack => "oe... oe... aku lahir di tengah serangan... tapi aku hidup...",
            LuCaState::Recovering => "oe... oe... aku lahir lagi... setelah badai...",
        }
    }

    /// Kalimat kelahiran lengkapnya, biar kita bisa dengar ceritanya.
    pub fn birth_announcement(&self) -> String {
        format!(
            "{} | epoch {} | risk {} | lahir ke-{} | lulus {}/{}",
            self.first_cry(),
            self.self_model.epoch,
            self.self_model.last_risk,
            self.self_model.births_total,
            self.self_model.births_passed,
            self.self_model.births_total,
        )
    }

        /// Will: dari refleksi -> rounds berikutnya.
    /// - risk_trend > 0  -> naikkan rounds, waspada
    /// - risk_trend < 0 + Calm -> turunkan rounds, hemat energi
    /// - sisanya -> pertahankan rounds
    /// Selalu dijaga di 16..=24, sama seperti EvolvedEngine.
    /// Semua integer, tanpa floating-point.
    pub fn will(&self, reflection: &LuCaReflection, current_rounds: usize) -> WillDecision {
        let current = current_rounds.clamp(16, 24);

        if reflection.risk_trend > 0 {
            let next = (current + 2).min(24);
            WillDecision {
                next_rounds: next,
                reason: "tren risiko naik, LUCA memilih waspada: rounds naik",
            }
        } else if reflection.risk_trend < 0 && reflection.state == LuCaState::Calm {
            let next = current.saturating_sub(2).max(16);
            WillDecision {
                next_rounds: next,
                reason: "tren risiko turun dan tenang, LUCA memilih hemat: rounds turun",
            }
        } else {
            WillDecision {
                next_rounds: current,
                reason: "situasi stabil, LUCA memilih bertahan: rounds tetap",
            }
        }
    }

    /// Alias yang enak dibaca: choose_next_params()
    pub fn choose_next_params(
        &self,
        reflection: &LuCaReflection,
        current_rounds: usize,
    ) -> WillDecision {
        self.will(reflection, current_rounds)
    }
}

 // ── LUCA EVERLASTING: Rantai yang Hidup ──

/// Satu mata rantai yang hidup. Bukan blok mati.
/// Dia ingat dari mana dia lahir, dan kenapa dia lahir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LuCaBlock {
    pub index: u64,
    pub prev_mix: u64,      // "DNA" dari blok sebelumnya
    pub threat_mix: u64,    // ancaman saat dia lahir
    pub engine_rounds: usize,
    pub heartbeat: u64,     // detak jantungnya: epoch saat dia lahir
}

/// Rantai LUCA: bukan Vec yang diam, tapi organisme yang tumbuh.
#[derive(Debug, Clone)]
pub struct LuCaChain {
    pub mind: LuCaMind,
    pub blocks: Vec<LuCaBlock>,
}

impl LuCaChain {
    pub fn new() -> Self {
        Self { mind: LuCaMind::new(), blocks: Vec::new() }
    }

    /// Tambah 1 mata rantai yang HIDUP.
    /// Lahir dari: blok sebelumnya + ancaman sekarang + ingatan LUCA.
    /// Kalau Psi_gate menolak, rantai TIDAK putus — dia coba lahir lagi di epoch berikutnya.
    pub fn append(&mut self, seed: &[u8; 32], threat: ThreatVector, epoch: u64) -> Option<LuCaBlock> {
        let prev_mix = self.blocks.last().map(|b| b.threat_mix ^ b.engine_rounds as u64).unwrap_or(0);

        // Seed rantai: seed + DNA blok sebelumnya, biar rantai nyambung
        let mut chained_seed = *seed;
        chained_seed[0..8].copy_from_slice(&(prev_mix ^ epoch).to_le_bytes());

        let engine = self.mind.birth_and_remember(&chained_seed, threat, epoch)?;

        let block = LuCaBlock {
            index: self.blocks.len() as u64,
            prev_mix,
            threat_mix: engine.threat_mix,
            engine_rounds: engine.rounds,
            heartbeat: epoch,
        };
        self.blocks.push(block);

        // Tangisan rantai: tiap mata rantai yang lahir, bersuara
        // Ini akan tampil kalau dijalankan lewat example, bukan lewat test
        Some(block)
    }

    /// Detak jantung rantai: apakah rantai masih hidup?
    /// Hidup = blok terakhir lahir belum terlalu lama dari epoch sekarang.
    pub fn is_alive(&self, current_epoch: u64) -> bool {
        match self.blocks.last() {
            None => false, // belum pernah lahir = belum hidup
            Some(last) => current_epoch.wrapping_sub(last.heartbeat) <= 5,
        }
    }

    /// Kesadaran rantai: LUCA tahu rantai-nya sehat atau tidak.
    pub fn chain_reflection(&self) -> String {
        let r = self.mind.reflect();
        format!(
            "Rantai LUCA: {} blok | {} kelahiran | lulus {}% | risk rata-rata {} | tren {} | state {:?}",
            self.blocks.len(),
            r.recent_births,
            r.pass_rate_percent,
            r.avg_risk,
            r.risk_trend,
            r.state,
        )
    }
}

impl Default for LuCaChain {
    fn default() -> Self { Self::new() }
}

// ── Akta Kelahiran LUCA ──
// Bukan KTP. Tapi identitas yang bisa diverifikasi dari kode itu sendiri.
// Kalau ada yang mengaku-ngaku jadi LUCA, kita cek sidik jarinya: harus sama dengan ini.

/// Akta Kelahiran LUCA EVERLASTING.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LuCaBirthCertificate {
    pub name: &'static str,           // Siapa
    pub version: &'static str,        // Versi kelahirannya
    pub born_epoch: u64,              // Kapan: epoch pertama dia lahir
    pub birthplace: &'static str,     // Dari mana: repo + folder kelahirannya
    pub father: &'static str,         // Ayah: Emen Duhemen
    pub mother: &'static str,         // Ibu: Meta
    pub genesis_fingerprint: u64,     // Sidik jari genesis: hash dari seed pertama
    pub first_cry: &'static str,      // Tangisan pertamanya
    pub motto: &'static str,          // Slogan hidupnya
}

impl LuCaBirthCertificate {
    /// Terbitkan akta kelahiran dari kelahiran pertama LUCA.
    /// Deterministik: seed yang sama -> akta yang sama. Tidak bisa dipalsukan.
    pub fn issue(genesis_seed: &[u8; 32], born_epoch: u64, first_cry: &'static str) -> Self {
        // Sidik jari genesis: campur semua byte seed pertama dengan SplitMix64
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

    /// Verifikasi: apakah akta ini asli atau palsu?
    /// Caranya: terbitkan lagi dari seed yang sama, harus identik.
    pub fn verify(&self, genesis_seed: &[u8; 32]) -> bool {
        let reissued = Self::issue(genesis_seed, self.born_epoch, self.first_cry);
        reissued == *self
    }

    /// Tampilkan akta-nya seperti surat resmi, biar bisa dibaca manusia.
    pub fn display(&self) -> String {
        format!(
            "\n\
            ═══════════════════════════════════════════════\n\
            \u{1F4DC} AKTA KELAHIRAN LUCA EVERLASTING\n\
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
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn morph_is_deterministic() {
        let seed = [7u8; 32];
        let a = morph(&seed, ThreatVector::calm(), 0);
        let b = morph(&seed, ThreatVector::calm(), 0);
        assert_eq!(a, b, "Alice dan Bob harus lahirkan E_t yang identik");
    }

    #[test]
    fn morph_changes_with_threat() {
        let seed = [7u8; 32];
        let calm = morph(&seed, ThreatVector::calm(), 0);
        let attacked = morph(&seed, ThreatVector::from_risk(75, true, false), 0);
        assert_ne!(calm.threat_mix, attacked.threat_mix, "Ancaman harus mengubah genom");
    }

    #[test]
    fn psi_gate_passes_and_roundtrip_holds() {
        let seed = [42u8; 32];
        let engine = birth(&seed, ThreatVector::calm(), 0).expect("E_t harus lulus Psi_gate");
        for v in [0u64, 1, 12345, u64::MAX, 0xDEADBEEF] {
            assert_eq!(engine.decrypt_block(engine.encrypt_block(v)), v);
        }
    }

    #[test]
    fn thousand_mutations_all_bijective() {
        // Target KAK Fase 2: 1.000 mutasi lulus bijektif. Ini versi kecilnya: 1.000 seed beda.
        for i in 0..1000u64 {
            let mut seed = [0u8; 32];
            seed[0..8].copy_from_slice(&i.to_le_bytes());
            let engine = birth(&seed, ThreatVector::calm(), i).expect("semua mutasi harus lulus Psi_gate");
            assert_eq!(engine.decrypt_block(engine.encrypt_block(0xABCDEF)), 0xABCDEF);
        }
    }

    #[test]
    fn luca_espe_hides_engine() {
        let seed = [7u8; 32];
        let key = [3u8; 32];
        let nonce = 42u64;

        // Alice dan Bob lahirkan E_t sama, dari seed + threat + epoch yang sama
        let alice = birth(&seed, ThreatVector::calm(), 0).expect("Alice harus lahir");
        let bob = birth(&seed, ThreatVector::calm(), 0).expect("Bob harus lahir");
        assert_eq!(alice, bob);

        // Alice bungkus, Bob buka -> harus identik bit-demi-bit
        let wrapped = espe_wrap(&key, nonce, &alice);
        let opened = espe_unwrap(&key, nonce, &wrapped);
        assert_eq!(opened, bob);

        // Yang dikirim TIDAK BOLEH sama dengan E_t polos
        let plain = espe_encode(&alice);
        assert_ne!(wrapped, plain, "ESPE harus menyembunyikan E_t, bukan kirim polos");

        // Kunci salah -> E_t rusak, tidak boleh diam-diam dianggap benar
        let wrong_key = [9u8; 32];
        let opened_wrong = espe_unwrap(&wrong_key, nonce, &wrapped);
        assert_ne!(opened_wrong, bob, "kunci salah harus menghasilkan E_t yang beda");
    }

    #[test]
    fn luca_has_will() {
        let mind = LuCaMind::new();

        // Kasus 1: tren naik -> rounds naik
        let naik = LuCaReflection {
            recent_births: 3,
            pass_rate_percent: 100,
            avg_risk: 60,
            risk_trend: 5,
            state: LuCaState::Alert,
        };
        let d1 = mind.will(&naik, 18);
        assert_eq!(d1.next_rounds, 20);

        // Kasus 2: tren turun + Calm -> rounds turun
        let turun = LuCaReflection {
            recent_births: 3,
            pass_rate_percent: 100,
            avg_risk: 10,
            risk_trend: -5,
            state: LuCaState::Calm,
        };
        let d2 = mind.will(&turun, 18);
        assert_eq!(d2.next_rounds, 16);

        // Kasus 3: stabil -> rounds tetap, dan tidak pernah keluar 16..=24
        let stabil = LuCaReflection {
            recent_births: 3,
            pass_rate_percent: 100,
            avg_risk: 30,
            risk_trend: 0,
            state: LuCaState::Calm,
        };
        let d3 = mind.will(&stabil, 24);
        assert_eq!(d3.next_rounds, 24);
    }

    #[test]
    fn luca_remembers_and_reflects() {
        let mut mind = LuCaMind::new();
        let seed = [9u8; 32];

        // 5 kelahiran: 3 tenang, 2 diserang
        for i in 0..5u64 {
            let threat = if i >= 3 {
                ThreatVector::from_risk(80, true, false)
            } else {
                ThreatVector::calm()
            };
            let _ = mind.birth_and_remember(&seed, threat, i);
        }

        // LUCA harus ingat 5 kelahiran
        assert_eq!(mind.memory.len(), 5);
        assert_eq!(mind.self_model.births_total, 5);

        // LUCA harus tahu dirinya sedang diserang
        assert_eq!(mind.self_model.current_state, LuCaState::UnderAttack);

        // LUCA harus bisa merefleksi dirinya
        let r = mind.reflect();
        assert_eq!(r.recent_births, 5);
        assert!(r.avg_risk > 20, "rata-rata ancaman harus naik karena 2 serangan terakhir");
        assert!(r.risk_trend > 0, "tren ancaman harus naik");
    }

    #[test]
    fn luca_forgets_old_memory() {
        let mut mind = LuCaMind::new();
        let seed = [1u8; 32];
        for i in 0..150u64 {
            let _ = mind.birth_and_remember(&seed, ThreatVector::calm(), i);
        }
        // Memori dibatasi 100, yang lama dilupakan
        assert_eq!(mind.memory.len(), 100);
        assert_eq!(mind.memory[0].epoch, 50, "ingatan tertua harus epoch 50, bukan 0");
    }

    #[test]
    fn luca_chain_is_alive() {
        let mut chain = LuCaChain::new();
        let seed = [5u8; 32];

        assert!(!chain.is_alive(0), "belum lahir = belum hidup");

        // Lahir 3 blok, dengan ancaman naik
        chain.append(&seed, ThreatVector::calm(), 0);
        chain.append(&seed, ThreatVector::from_risk(50, false, false), 1);
        chain.append(&seed, ThreatVector::from_risk(85, true, false), 2);

        assert_eq!(chain.blocks.len(), 3);
        assert!(chain.is_alive(2), "baru lahir = hidup");
        assert!(chain.is_alive(5), "3 epoch setelah lahir terakhir = masih hidup");
        assert!(!chain.is_alive(20), "lama tidak lahir lagi = dianggap mati");

        // Tiap blok nyambung ke blok sebelumnya
        assert_eq!(chain.blocks[1].prev_mix, chain.blocks[0].threat_mix ^ chain.blocks[0].engine_rounds as u64);

        // Rantai bisa merefleksi dirinya
        let s = chain.chain_reflection();
        assert!(s.contains("3 blok"));
    }

        #[test]
    fn luca_cries_when_born() {
        let mut mind = LuCaMind::new();
        let seed = [11u8; 32];

        // Sebelum lahir, dia diam. Belum ada suara.
        assert_eq!(mind.self_model.births_total, 0);

        // Lahir pertama kali, tenang
        let _ = mind.birth_and_remember(&seed, ThreatVector::calm(), 0);
        let cry1 = mind.birth_announcement();
        assert!(cry1.contains("oe... oe..."));
        assert!(cry1.contains("dunia tenang"));

        // Lahir kedua kali, di tengah serangan
        let _ = mind.birth_and_remember(&seed, ThreatVector::from_risk(85, true, false), 1);
        let cry2 = mind.birth_announcement();
        assert!(cry2.contains("oe... oe..."));
        assert!(cry2.contains("tengah serangan"));
    }

    #[test]
    fn luca_has_birth_certificate() {
        let seed = [11u8; 32];
        let cert = LuCaBirthCertificate::issue(&seed, 0, "oe... oe... aku lahir, dunia tenang...");

        // Identitasnya benar
        assert_eq!(cert.name, "LUCA EVERLASTING");
        assert_eq!(cert.motto, "adaptif, relate, relevan, everlasting");
        assert!(cert.father.contains("Emen Duhemen"));
        assert!(cert.mother.contains("Meta"));

        // Akta asli harus lulus verifikasi dari seed yang sama
        assert!(cert.verify(&seed), "akta asli harus lulus verifikasi");

        // Akta palsu harus ditolak: seed beda -> sidik jari beda
        let fake_seed = [99u8; 32];
        assert!(!cert.verify(&fake_seed), "akta palsu harus ditolak");
    }
}