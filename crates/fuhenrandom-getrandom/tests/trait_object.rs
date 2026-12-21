// SPDX-License-Identifier: Apache-2.0
//! Consumer-side check: this test adds **only** the backend crate, so it also
//! covers the cross-validation that the backend's re-export work left open —
//! the core's API reaches a consumer through the backend, without the `-core`
//! crate appearing in a manifest (family import rule).
//!
//! It exercises the seam through a trait object. The core's own battery can only
//! cover `&mut dyn Rng`: it is `no_std` **and** `no_alloc`, so it cannot box
//! anything. Here the test binary links `std`, which is what makes the boxed
//! forms checkable at all.

use fuhenrandom_getrandom::{CryptoRng, Error, Rng, SystemRng};

/// Picking — or degrading — the source at runtime goes through this shape.
fn fill_through(source: &mut dyn Rng, buf: &mut [u8]) -> Result<(), Error> {
    source.try_fill(buf)
}

#[test]
fn a_borrowed_trait_object_fills() {
    let mut source = SystemRng::new();
    let mut buf = [0u8; 32];
    fill_through(&mut source, &mut buf).unwrap();
    assert_ne!(buf, [0u8; 32], "the system source fills the buffer");
}

#[test]
fn a_boxed_trait_object_fills() {
    let mut source: Box<dyn Rng> = Box::new(SystemRng::new());
    let mut buf = [0u8; 16];
    source.try_fill(&mut buf).unwrap();
    assert_ne!(buf, [0u8; 16], "the boxed source fills the buffer");
}

#[test]
fn the_crypto_marker_survives_the_box() {
    let mut source: Box<dyn CryptoRng> = Box::new(SystemRng::new());
    let mut buf = [0u8; 8];
    source.try_fill(&mut buf).unwrap();
    assert_ne!(buf, [0u8; 8], "a boxed crypto source fills the buffer");
}
