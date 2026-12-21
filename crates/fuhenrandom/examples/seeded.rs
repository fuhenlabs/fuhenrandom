// SPDX-License-Identifier: Apache-2.0
//! Deterministic PRNGs re-exported by the facade behind `seeded`.
//!
//! Run with: `cargo run -p fuhenrandom --features seeded --example seeded`.

use fuhenrandom::Rng;
use fuhenrandom::seeded::{SeedableRng, SplitMix64, XorShift64};

fn main() -> Result<(), fuhenrandom::Error> {
    let mut split = SplitMix64::from_u64(42);
    let mut bytes = [0u8; 16];
    split.try_fill(&mut bytes)?;
    println!("splitmix64: {bytes:02x?}");

    let mut xorshift = XorShift64::from_u64(42);
    let next = xorshift.try_next_u64()?;
    println!("xorshift64: {next:#018x}");
    Ok(())
}
