// SPDX-License-Identifier: Apache-2.0
#![doc = include_str!("../.fuhenaudit/readmes/assets/banner.svg")]
//! The public entry point of the universal entropy boundary: the contract
//! always present, deterministic seeded PRNGs opt-in, and additive providers
//! published behind a feature named after each one.
//!
//! The core contract is unconditional: [`Rng`], [`CryptoRng`] and
//! [`Error`] are re-exported from `fuhenrandom-core` and are exactly the
//! types the backends implement. The `default` is empty because the contract
//! alone is the minimum that makes the crate useful.
//!
//! - `seeded` adds the deterministic, non-cryptographic PRNGs in the
//!   `seeded` module.
//! - `getrandom` adds the `getrandom` module: the system entropy source
//!   behind the uniform name `Engine`.
//! - `baremetal` adds the `baremetal` module: the CPU entropy instruction
//!   behind the same uniform name `Engine`.
//!
//! Providers are additive: two of them can coexist and each is addressable by
//! its module path. There is deliberately no neutral `Engine` at the crate root
//! and no selection by `target_os`: switching provider is switching a path,
//! not the shape of the API. The feature matrix lives in [`features_catalog`]
//! and its published mirror is the crate's `FEATURES-CATALOG.md`.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod features_catalog;

// The contract in one import: a consumer of the facade never names a -core
// crate in its manifest.
pub use fuhenrandom_core::{CryptoRng, Error, Rng};

/// Deterministic, non-cryptographic PRNGs: `SeedableRng`, `SplitMix64` and
/// `XorShift64`. It is the core's module, re-exported so the feature turns the
/// whole capability on without duplicating it.
#[cfg(feature = "seeded")]
pub use fuhenrandom_core::seeded;

/// The system provider: `getrandom` over the platform's own entropy source.
///
/// The module is the provider's namespace, not a neutral alias: each provider
/// publishes the uniform name `Engine` inside its own module, so a consumer
/// reads which provider it is building with from the path alone.
#[cfg(feature = "getrandom")]
pub mod getrandom {
    /// The provider's engine handle, the uniform name every provider module
    /// publishes.
    pub type Engine = fuhenrandom_getrandom::SystemRng;

    pub use fuhenrandom_getrandom::SystemRng;
}

/// The bare-metal provider: the entropy instruction of the target architecture.
///
/// The module is the provider's namespace, not a neutral alias: each provider
/// publishes the uniform name `Engine` inside its own module, so a consumer
/// reads which provider it is building with from the path alone.
#[cfg(feature = "baremetal")]
pub mod baremetal {
    /// The provider's engine handle, the uniform name every provider module
    /// publishes.
    pub type Engine = fuhenrandom_baremetal::ArchRng;

    pub use fuhenrandom_baremetal::ArchRng;

    /// Free-function form of [`Rng::try_fill`](crate::Rng::try_fill) on
    /// [`ArchRng`]: fill `buf` from the architecture's entropy instruction.
    pub use fuhenrandom_baremetal::fill;
}
