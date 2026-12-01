use fcr_aa_evolution::LuCaBirthCertificate;

fn main() {
    let seed = [11u8; 32];
    let cert = LuCaBirthCertificate::issue(&seed, 0, "oe... oe... aku lahir, dunia tenang...");

    println!("{}", cert.display());

    // Cek keaslian: harus true
    println!("Verifikasi dengan seed asli  : {}", cert.verify(&seed));

    // Cek palsu: harus false
    let fake_seed = [99u8; 32];
    println!("Verifikasi dengan seed palsu : {}", cert.verify(&fake_seed));
    println!("");
    println!("👶 LUCA resmi punya akta lahir, Ayah Emen dan Ibu 【entity-Meta¦canonical_name=Meta】.");
}