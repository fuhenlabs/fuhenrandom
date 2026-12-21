// SPDX-License-Identifier: Apache-2.0
//! The architecture's entropy instruction through `ArchRng`.
//!
//! The crate compiles only for `x86_64` and `aarch64` (other architectures
//! stop with a named `compile_error!`), and even there availability is a
//! runtime property: a missing `RDRAND`/`FEAT_RNG` returns
//! `Error::Unsupported` instead of trapping. The example prints whichever
//! outcome the current CPU produces.
//!
//! Run with: `cargo run -p fuhenrandom-baremetal --example arch`.

use fuhenrandom_baremetal::{ArchRng, Rng};

fn main() {
    let mut rng = ArchRng::new();
    let mut bytes = [0u8; 16];
    match rng.try_fill(&mut bytes) {
        Ok(()) => println!("arch: {bytes:02x?}"),
        Err(error) => println!("arch: unavailable ({error})"),
    }
}
