// SPDX-License-Identifier: Apache-2.0
//! The `baremetal` provider through the facade: trait handle and free function.
//!
//! With its default (no provider) features the facade compiles on every
//! target; the `baremetal` feature pulls in the provider crate, which compiles
//! only on `x86_64` and `aarch64`. Runtime availability is still reported
//! through the fallible contract.
//!
//! Run with: `cargo run -p fuhenrandom --features baremetal --example baremetal`.

use fuhenrandom::Rng;
use fuhenrandom::baremetal::{ArchRng, Engine, fill};

fn main() {
    let mut engine: Engine = ArchRng::new();
    let mut bytes = [0u8; 16];
    match engine.try_fill(&mut bytes) {
        Ok(()) => println!("baremetal: {bytes:02x?}"),
        Err(error) => println!("baremetal: unavailable ({error})"),
    }

    let mut direct = [0u8; 8];
    match fill(&mut direct) {
        Ok(()) => println!("free function: {direct:02x?}"),
        Err(error) => println!("free function: unavailable ({error})"),
    }
}
