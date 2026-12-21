// SPDX-License-Identifier: Apache-2.0
// fuhenrandom/crates/fuhenrandom-baremetal/src/lib.rs
#![doc = include_str!("../.fuhenaudit/readmes/assets/banner.svg")]
//! `fuhenrandom-baremetal` — the **bare-metal entropy backend**: the
//! random-number instruction of the architecture this build targets.
//!
//! # Why this is one crate and not one crate per architecture
//!
//! Every architecture here implements the *same* contract ([`Rng`], plus the
//! [`CryptoRng`] marker) and exposes the *same* API; the only thing that changes
//! is which instruction runs. The dividing line, stated here in full so this
//! file stands on its own: a **crate** is what has its own contract, its own
//! public API or an independent life; a **feature** is a compilation mode of
//! the same contract. Nothing in this set has an independent life — the
//! `x86_64` instruction is never used *from* an `aarch64` build, and no
//! consumer chooses an architecture, the target does. So it is **one crate
//! with `cfg`**, selected by the target and never by a feature.
//!
//! # The instructions
//!
//! | `target_arch` | source | notes |
//! |---|---|---|
//! | `x86_64` | `RDRAND` (`_rdrand64_step`) | checked with `CPUID` leaf 1, `ECX[30]`; absent source returns `Error::Unsupported` |
//! | `aarch64` | `RNDR` (`mrs`) | needs `FEAT_RNG` (`-C target-feature=+rand`); otherwise `Error::Unsupported`, never a trap |
//! | any other | — | named [`compile_error!`]: Cortex-M and RISC-V have **no** entropy instruction at all |
//!
//! Both live sources retry a bounded number of times per word (RDRAND can
//! transiently report failure under load; `RNDR` reports failure in
//! `PSTATE.NZCV`), and exhaust the budget into [`Error::Failed`]: **ten**
//! attempts per word for `RDRAND`, from Intel's DRNG implementation guide, and
//! **five** for Arm's `RNDR`.
//!
//! # What this backend cannot do
//!
//! Cortex-M (`thumbv*`), RISC-V and any other architecture without an entropy
//! instruction get a **named** `compile_error!`, never a stub: the entropy
//! source there is a SoC peripheral only the integrator knows, so the
//! integrator implements [`Rng`] over it — the core *is* the contract, and this
//! crate would only pretend.
//!
//! The assembly in this project lives here and nowhere else: the `-core` is
//! portable and stays free of `unsafe`.
//!
//! The core's API is re-exported below, so a consumer of this backend never
//! adds the `-core` crate to its own manifest.

#![no_std]
#![deny(missing_docs)]

pub mod features_catalog;

pub use fuhenrandom_core::*;

// One list, used once: a reader has to be able to see, in one place, which
// architectures this crate claims.
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
compile_error!(
    "`fuhenrandom-baremetal` knows the entropy instruction of x86_64 (RDRAND) and \
     aarch64 (RNDR); this target is neither, so there is no instruction to execute. \
     Cortex-M and RISC-V have no entropy instruction at all: implement \
     `fuhenrandom_core::Rng` over your platform's TRNG — the core is the contract — \
     or measure this architecture's source and add it here: the two architectures \
     named above are the whole set of targets this crate covers."
);

/// The architecture's entropy source: a zero-sized handle.
///
/// Implements [`Rng`] with the CPU's own random-number instruction, so it also
/// implements [`CryptoRng`]. Construction is free and infallible; the *source*
/// can still be absent at runtime (no `RDRAND` in this CPU, no `FEAT_RNG` in
/// this build), which is exactly why the contract is fallible.
#[derive(Debug, Clone, Copy, Default)]
pub struct ArchRng;

impl ArchRng {
    /// A new handle to the architecture's entropy instruction.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl Rng for ArchRng {
    fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), Error> {
        for chunk in buf.chunks_mut(8) {
            let word = next_word()?.to_ne_bytes();
            chunk.copy_from_slice(&word[..chunk.len()]);
        }
        Ok(())
    }
}

impl CryptoRng for ArchRng {}

/// Fill `buf` from the architecture's entropy instruction: [`ArchRng`]
/// specialised to a free function.
///
/// # Errors
///
/// [`Error::Unsupported`] when this build/CPU has no such instruction,
/// [`Error::Failed`] when the instruction exhausted its retry budget.
pub fn fill(buf: &mut [u8]) -> Result<(), Error> {
    ArchRng.try_fill(buf)
}

/// Attempts per word, from Intel's DRNG implementation guide.
#[cfg(target_arch = "x86_64")]
const RETRY_LIMIT: usize = 10;

/// Attempts per word, from the Arm `RNDR` documentation.
#[cfg(all(target_arch = "aarch64", target_feature = "rand"))]
const RETRY_LIMIT: usize = 5;

/// One word from the architecture's entropy instruction.
///
/// # Errors
///
/// [`Error::Unsupported`] when this CPU does not implement `RDRAND`,
/// [`Error::Failed`] when every attempt reported failure.
#[cfg(target_arch = "x86_64")]
fn next_word() -> Result<u64, Error> {
    if !has_rdrand() {
        return Err(Error::Unsupported);
    }
    for _ in 0..RETRY_LIMIT {
        let mut value = 0u64;
        // `has_rdrand` established that this CPU implements RDRAND; `rdrand64` enables the
        // instruction in this compilation unit with its `target_feature` attribute.
        // SAFETY: RDRAND is present (guarded by the CPUID query above) and the call only writes `value`.
        if unsafe { rdrand64(&mut value) } == 1 {
            return Ok(value);
        }
    }
    Err(Error::Failed)
}

/// `RDRAND` into `out`, returning the carry flag (1 = the value is valid).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "rdrand")]
fn rdrand64(out: &mut u64) -> i32 {
    core::arch::x86_64::_rdrand64_step(out)
}

/// Does this CPU implement `RDRAND`? `CPUID` leaf 1, `ECX[30]`.
#[cfg(target_arch = "x86_64")]
fn has_rdrand() -> bool {
    // `CPUID` is part of the x86_64 baseline, so this query is safe on every target this
    // crate compiles for (and the intrinsic is a safe function in this toolchain).
    core::arch::x86_64::__cpuid(1).ecx & (1 << 30) != 0
}

/// One word from `RNDR`.
///
/// # Errors
///
/// [`Error::Failed`] when every attempt reported failure.
#[cfg(all(target_arch = "aarch64", target_feature = "rand"))]
fn next_word() -> Result<u64, Error> {
    for _ in 0..RETRY_LIMIT {
        let mut value: u64;
        let mut nzcv: u64;
        // `RNDR` exists because this build enables FEAT_RNG (the `cfg` on this function
        // asserts `target_feature = "rand"`).
        // SAFETY: the two `mrs` reads only write their outputs, touch no memory and leave the flags as they were.
        unsafe {
            core::arch::asm!(
                "mrs {value}, RNDR",
                "mrs {nzcv}, NZCV",
                value = out(reg) value,
                nzcv = out(reg) nzcv,
                options(nostack, nomem),
            );
        }
        // A genuine number leaves PSTATE.NZCV at 0 (Arm ARM, RNDR).
        if nzcv == 0 {
            return Ok(value);
        }
    }
    Err(Error::Failed)
}

/// Without `FEAT_RNG` there is no instruction to execute: the contract says so
/// instead of faulting on an undefined-instruction trap.
#[cfg(all(target_arch = "aarch64", not(target_feature = "rand")))]
fn next_word() -> Result<u64, Error> {
    Err(Error::Unsupported)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The contract, on whichever CPU runs the test: either the instruction
    /// fills the buffer with something — and two fills differ — or the build/CPU
    /// declares the source unavailable. Both are the documented behaviour; a
    /// silent zero-filled `Ok` would not be.
    #[test]
    fn fills_or_declares_the_source_unavailable() {
        let mut first = [0u8; 32];
        // The seam is fallible: `Unsupported` (this CPU has no such instruction,
        // or this build has no FEAT_RNG) and `Failed` (the instruction exhausted
        // its retries) are both documented outcomes, so an error ends the test
        // here. `Error` is `#[non_exhaustive]`, which is why the check is
        // `is_err()` rather than a `match` over the current variants: a future
        // variant is tolerated by design.
        if ArchRng.try_fill(&mut first).is_err() {
            return;
        }
        assert_ne!(first, [0u8; 32], "a real source fills the buffer");
        let mut second = [0u8; 32];
        ArchRng.try_fill(&mut second).unwrap();
        assert_ne!(first, second, "two draws must differ");
    }

    /// On x86_64 the backend must agree with the CPU's own report: this is the
    /// test that can *prove* the instruction ran (the contract test above
    /// accepts an unavailable source by design). No `std` is involved — this is
    /// a `no_std` crate and the report comes from the crate's own CPUID query.
    #[cfg(target_arch = "x86_64")]
    #[test]
    fn backend_agrees_with_the_cpu_report() {
        let cpu_has_rdrand = has_rdrand();
        let mut buf = [0u8; 8];
        let outcome = ArchRng.try_fill(&mut buf);
        assert_eq!(
            outcome.is_ok(),
            cpu_has_rdrand,
            "the backend must agree with CPUID's own report"
        );
        if cpu_has_rdrand {
            assert_ne!(buf, [0u8; 8], "a real draw is not all zeros");
        }
    }

    /// Every length is accepted: the fill walks 8-byte chunks and the tail is
    /// taken from a fresh word (the same contract the core's PRNGs document).
    #[test]
    fn accepts_any_length() {
        for len in [0usize, 1, 7, 8, 9, 17, 64] {
            let mut buf = [0u8; 64];
            let outcome = ArchRng.try_fill(&mut buf[..len]);
            assert!(
                outcome.is_ok() || matches!(outcome, Err(Error::Unsupported | Error::Failed)),
                "length {len} produces a contract outcome"
            );
        }
    }

    /// The free function is the same path the trait takes.
    #[test]
    fn free_function_matches_the_trait() {
        let mut a = [0u8; 8];
        let mut b = [0u8; 8];
        let via_fn = fill(&mut a);
        let via_trait = ArchRng.try_fill(&mut b);
        assert_eq!(via_fn.is_ok(), via_trait.is_ok());
    }

    /// `ArchRng` is a crypto source by construction (the marker is the promise).
    #[test]
    fn is_crypto() {
        fn assert_crypto<R: CryptoRng>(_: &R) {}
        assert_crypto(&ArchRng::new());
    }
}
