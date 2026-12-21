// SPDX-License-Identifier: Apache-2.0
//! `SystemRng` over the platform's own entropy source.
//!
//! Run on a hosted or WASI target (wasm32-unknown-unknown needs its own
//! runner harness): `cargo run -p fuhenrandom-getrandom --example system`.

use fuhenrandom_getrandom::{Error, Rng, SystemRng};

fn main() -> Result<(), Error> {
    let mut rng = SystemRng::new();
    let mut bytes = [0u8; 16];
    rng.try_fill(&mut bytes)?;
    println!("system: {bytes:02x?}");

    let word = rng.try_next_u64()?;
    println!("next_u64: {word:#018x}");
    Ok(())
}
