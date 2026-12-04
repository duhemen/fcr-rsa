//! LUCA-SIM runner: cargo run --example luca_sim
//! adaptif, relate, relevan, everlasting.
use fcr_aa_evolution::{run_all, format_report, SimScenario};

fn main() {
    println!("LUCA-SIM: Pembuktian jargon, bukan klaim.");
    for s in SimScenario::all() {
        println!("- {}", s.title());
    }
    println!();
    let outcomes = run_all();
    println!("{}", format_report(&outcomes));
}
