// SPDX-License-Identifier: Apache-2.0
//! The `getrandom` provider through the facade's uniform `Engine` name.
//!
//! Run with: `cargo run -p fuhenrandom --features getrandom --example getrandom`.

use fuhenrandom::Rng;
use fuhenrandom::getrandom::{Engine, SystemRng};

fn main() -> Result<(), fuhenrandom::Error> {
    let mut engine: Engine = SystemRng::new();
    let mut bytes = [0u8; 16];
    engine.try_fill(&mut bytes)?;
    println!("getrandom: {bytes:02x?}");
    Ok(())
}
