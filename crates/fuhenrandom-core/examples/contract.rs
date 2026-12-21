// SPDX-License-Identifier: Apache-2.0
//! A hand-written `Rng` over a deterministic toy source, plus the trait helpers.
//!
//! The toy source is **not** cryptographic: it exists to show how a consumer
//! implements the contract and how the fallible helpers compose on top of it.
//! Real entropy comes from a backend crate (`fuhenrandom-getrandom` on hosted
//! targets, `fuhenrandom-baremetal` on x86_64/aarch64).
//!
//! Run with: `cargo run -p fuhenrandom-core --example contract`.

use fuhenrandom_core::{Error, Rng};

/// A deterministic toy source: a wrapping counter.
struct ToySource {
    next: u8,
}

impl Rng for ToySource {
    fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), Error> {
        for byte in buf.iter_mut() {
            *byte = self.next;
            self.next = self.next.wrapping_add(1);
        }
        Ok(())
    }
}

fn main() -> Result<(), Error> {
    let mut source = ToySource { next: 1 };

    let mut buf = [0u8; 8];
    source.try_fill(&mut buf)?;
    println!("fill:  {buf:02x?}");

    let word = source.try_next_u64()?;
    println!("u64:   {word:#018x}");

    let value = source.try_next_u32()?;
    println!("u32:   {value:#010x}");

    let array = source.try_fill_array::<4>()?;
    println!("array: {array:02x?}");

    Ok(())
}
