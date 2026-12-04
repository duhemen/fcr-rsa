//! cargo run --example luca_sim_brutal
use fcr_aa_evolution::{run_all_brutal, format_brutal_report, all_brutal_scenarios};

fn main() {
    println!("Skenario:");
    for s in all_brutal_scenarios() {
        println!("  {}. {} - {}", s.id, s.name, s.description);
    }
    println!();
    let out = run_all_brutal();
    println!("{}", format_brutal_report(&out));
}
