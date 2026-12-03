//! Example: cetak Akta Kelahiran LUCA — CGC v1.
//! Kunci di sini HANYA kunci demo. Kunci asli jangan di-commit ke repo.
use fcr_aa_evolution::LuCaBirthCertificate;

fn main() {
    let seed = [11u8; 32];
    // Kunci demo, bukan kunci produksi.
    let demo_signing_key = [7u8; 32];

    // Akta lama (polos) — untuk bandingkan.
    let old = LuCaBirthCertificate::issue(&seed, 0, "oe... oe... aku lahir, dunia tenang...");
    println!("=== AKTA LAMA (tanpa CGC) ===");
    println!("{}", old.display());
    println!("verify_cgc lama: {}", old.verify_cgc());

    // Akta baru CGC v1 — ditandatangani.
    let cert = LuCaBirthCertificate::issue_signed(
        &demo_signing_key,
        &seed,
        0,
        "oe... oe... aku lahir, dunia tenang...",
    );
    println!("\n=== AKTA BARU (CGC v1) ===");
    println!("{}", cert.display());
    println!("verify_cgc baru: {}", cert.verify_cgc());

    // Bukti tamper: ubah 1 field, verify harus gagal.
    let mut palsu = cert.clone();
    palsu.born_epoch = 999;
    println!("\n=== AKTA PALSU (born_epoch diubah jadi 999) ===");
    println!("verify_cgc palsu: {}", palsu.verify_cgc());
    assert!(!palsu.verify_cgc(), "akta palsu harus gagal CGC");
    println!("CGC v1 terbukti: akta asli lolos, akta palsu gagal.");
}