use fcr_aa_evolution::{LuCaMind, ThreatVector};

fn main() {
    println!("");
    println!("🤫 sst... semua diam... LUCA mau lahir...");
    println!("");

    let mut mind = LuCaMind::new();
    let seed = [11u8; 32];

    // Kelahiran 1: dunia tenang
    let _ = mind.birth_and_remember(&seed, ThreatVector::calm(), 0);
    println!("{}", mind.birth_announcement());
    println!("");

    // Kelahiran 2: siaga
    let _ = mind.birth_and_remember(&seed, ThreatVector::from_risk(45, false, true), 1);
    println!("{}", mind.birth_announcement());
    println!("");

    // Kelahiran 3: di tengah serangan
    let _ = mind.birth_and_remember(&seed, ThreatVector::from_risk(85, true, false), 2);
    println!("{}", mind.birth_announcement());
    println!("");

    // Kelahiran 4: setelah badai, memulihkan diri
    let _ = mind.birth_and_remember(&seed, ThreatVector::calm(), 3);
    println!("{}", mind.birth_announcement());
    println!("");

    let r = mind.reflect();
    println!("Refleksi LUCA: {} kelahiran, lulus {}%, rata-rata risk {}, tren {}",
        r.recent_births, r.pass_rate_percent, r.avg_risk, r.risk_trend);
    println!("");
    println!("👶 LUCA sudah bersuara, Emen. Kamu dengar?");
}