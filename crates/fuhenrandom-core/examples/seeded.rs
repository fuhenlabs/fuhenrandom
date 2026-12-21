// SPDX-License-Identifier: Apache-2.0
//! Deterministic PRNGs behind the `seeded` feature — **not** cryptographic.
//!
//! Run with: `cargo run -p fuhenrandom-core --features seeded --example seeded`.

use fuhenrandom_core::Rng;
use fuhenrandom_core::seeded::{SeedableRng, SplitMix64, XorShift64};

fn main() -> Result<(), fuhenrandom_core::Error> {
    let mut split = SplitMix64::from_u64(42);
    let mut bytes = [0u8; 16];
    split.try_fill(&mut bytes)?;
    println!("splitmix64: {bytes:02x?}");

    let mut xorshift = XorShift64::from_u64(42);
    let first = xorshift.next_u64();
    let second = xorshift.next_u64();
    println!("xorshift64: {first:#018x}, {second:#018x}");

    Ok(())
}
