// SPDX-License-Identifier: Apache-2.0
#![doc = include_str!("../.fuhenaudit/readmes/assets/banner.svg")]
//! Universal entropy boundary — core.
//!
//! 100% `no_std` **and** `no_alloc`: the smallest portable surface for
//! randomness, usable from bare-metal to servers. This is the *contract*; the
//! environment-specific implementations live in sibling backend crates.
//!
//! The core defines the abstractions — the public contract:
//! - [`Rng`]: fallible entropy source (a source can be unavailable or fail;
//!   the caller decides how to degrade);
//! - [`CryptoRng`]: marker for sources whose output is suitable for secrets
//!   (keys, nonces, salts);
//! - [`Error`]: source-agnostic failure ([`Error::Unsupported`] /
//!   [`Error::Failed`]).
//!
//! Backends live in sibling crates (`fuhenrandom-getrandom` for OS, WASI and
//! wasm; `fuhenrandom-baremetal` for the CPU's own instruction) and implement
//! these traits: this crate never names them and never imports a concrete
//! source. The API above is the stable contract — swapping the source behind a
//! backend changes no signature here.
//!
//! Deterministic, non-cryptographic PRNGs are opt-in via the `seeded`
//! feature (module `seeded`: `SeedableRng`, `SplitMix64`, `XorShift64`); the
//! catalogue in [`features_catalog`] classifies every feature the manifest
//! declares, with the combinations that must compile.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod error;
pub mod features_catalog;
pub mod rng;
#[cfg(feature = "seeded")]
pub mod seeded;

pub use error::Error;
pub use rng::{CryptoRng, Rng};
