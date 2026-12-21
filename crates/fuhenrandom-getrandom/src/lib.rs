// SPDX-License-Identifier: Apache-2.0
#![doc = include_str!("../.fuhenaudit/readmes/assets/banner.svg")]
//! Backend: `fuhenrandom-core` implemented over the `getrandom` crate; the
//! pinned version lives in this crate's manifest, not here.
//!
//! [`SystemRng`] is a zero-sized handle to the platform entropy source:
//! - OS targets: `getrandom(2)` / `getentropy` / `BCryptGenRandom` / …;
//! - WASI preview1/2/3: `wasi:random/random` (native imports, no features);
//! - `wasm32-unknown-unknown` / `wasm32v1-none`: Web Crypto
//!   (`crypto.getRandomValues`) and Node `crypto` via the `wasm_js` feature.
//!
//! Bare-metal targets are not covered by `getrandom` unless a custom backend
//! is configured (without one the build stops with a `compile_error!`); the
//! sibling `fuhenrandom-baremetal` crate provides the CPU instruction on
//! x86_64 and aarch64, and other architectures implement [`Rng`] over their
//! TRNG.
//!
//! The core's API is re-exported below, so a consumer of this backend never
//! adds the `-core` crate to its own manifest.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod features_catalog;

pub use fuhenrandom_core::{CryptoRng, Error, Rng};

/// The platform's system entropy source.
///
/// Zero-sized, cheap to construct/copy. Implements [`Rng`] with
/// cryptographically secure randomness, so also [`CryptoRng`].
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemRng;

impl SystemRng {
    /// A new handle to the system entropy source.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Rng for SystemRng {
    fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), Error> {
        getrandom::fill(buf).map_err(map_error)
    }
}

impl CryptoRng for SystemRng {}

/// Maps a `getrandom::Error` into the core's own error type: the public API
/// never exposes `getrandom` types, and the core's
/// `Error` carries no cause on purpose — this mapping is everything that
/// crosses the seam (source unavailable vs source failed).
fn map_error(e: getrandom::Error) -> Error {
    if e == getrandom::Error::UNSUPPORTED {
        Error::Unsupported
    } else {
        Error::Failed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_buffers() {
        let mut rng = SystemRng::new();
        let mut buf = [0u8; 64];
        rng.try_fill(&mut buf).unwrap();
        // 64 random bytes are (with overwhelming probability) not all zero.
        assert_ne!(buf, [0u8; 64]);
    }

    #[test]
    fn two_fills_differ() {
        let mut rng = SystemRng::new();
        let mut a = [0u8; 32];
        let mut b = [0u8; 32];
        rng.try_fill(&mut a).unwrap();
        rng.try_fill(&mut b).unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn helpers_work() {
        let mut rng = SystemRng;
        assert_ne!(rng.try_next_u64().unwrap(), 0);
        let arr = rng.try_fill_array::<8>().unwrap();
        assert_ne!(arr, [0u8; 8]);
    }

    #[test]
    fn is_crypto() {
        fn assert_crypto<R: CryptoRng>(_: &R) {}
        assert_crypto(&SystemRng::new());
    }
}
