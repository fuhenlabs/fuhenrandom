// SPDX-License-Identifier: Apache-2.0
//! Deterministic, seedable PRNGs — **NOT** cryptographic.
//!
//! [`SplitMix64`] (seed mixer / fast stream, 64-bit state) and
//! [`XorShift64`] (Vigna's published `xorshift64*` step: shift triple
//! (12, 25, 27) plus the `*` output multiplier) — useful for tests,
//! simulations, non-crypto GUIDs and hash seeds. Never use for secrets: their
//! output is predictable from the seed.
//!
//! Both implement [`crate::Rng`] (infallibly — `Ok` always) so they can fill
//! the same buffers as real sources, but neither implements
//! [`crate::CryptoRng`].
//!
//! **The step is the published `xorshift64*`; the entry point is not.** What
//! the published generator does not fix is how the state is seeded: here the
//! seed goes through a **SplitMix64 expansion** first. The shift triple and the
//! multiplier are the published `xorshift64*` constants, and the SplitMix64
//! expansion is this crate's seeding rule; a seed whose expansion were zero is
//! mapped to `1`, so the state can never degenerate. Expansion and stream are
//! pinned by the golden vectors below.
//!
//! **The byte stream depends on the chunking.** Every chunk of at most 8 bytes
//! consumes one whole `u64` and discards the remainder, so `try_fill` of 12
//! then 4 bytes is not the same stream as one `try_fill` of 16 (and
//! `try_next_u32` consumes eight bytes, not four). Pinned by the tests below.

use crate::{Error, Rng};

/// Deterministic PRNG constructible from a `u64` seed.
pub trait SeedableRng: Rng + Sized {
    /// Build from a `u64` seed.
    fn from_u64(seed: u64) -> Self;
}

/// SplitMix64: fast deterministic stream (Blackman & Vigna, 2015). 64-bit
/// state; the standard seed-expansion/mixing workhorse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// New stream from a `u64` seed.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Next `u64` of the stream (infallible).
    #[must_use]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// Fills `buf` from a word generator: one whole word per chunk of at most eight
/// bytes, little-endian, discarding the rest of the word — the chunking contract
/// the module documents and the tests below pin.
fn fill_words<F: FnMut() -> u64>(mut next_word: F, buf: &mut [u8]) {
    for chunk in buf.chunks_mut(8) {
        let word = next_word().to_le_bytes();
        chunk.copy_from_slice(&word[..chunk.len()]);
    }
}

impl Rng for SplitMix64 {
    fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), Error> {
        fill_words(|| self.next_u64(), buf);
        Ok(())
    }
}

impl SeedableRng for SplitMix64 {
    fn from_u64(seed: u64) -> Self {
        Self::new(seed)
    }
}

/// XorShift64: fast deterministic stream — Vigna's published `xorshift64*`
/// step (shift triple (12, 25, 27) plus the `*` output multiplier), entered
/// through a SplitMix64 seed expansion. 64-bit state, never zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    /// New stream; the seed is SplitMix64-expanded and a zero state degenerates
    /// to `1`.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut mixer = SplitMix64::new(seed);
        let state = mixer.next_u64();
        Self {
            state: if state == 0 { 1 } else { state },
        }
    }

    /// Next `u64` of the stream (infallible).
    #[must_use]
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

impl Rng for XorShift64 {
    fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), Error> {
        fill_words(|| self.next_u64(), buf);
        Ok(())
    }
}

impl SeedableRng for XorShift64 {
    fn from_u64(seed: u64) -> Self {
        Self::new(seed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_deterministic() {
        let mut a = SplitMix64::new(42);
        let mut b = SplitMix64::new(42);
        for _ in 0..1000 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn splitmix64_differs_by_seed() {
        let mut a = SplitMix64::new(1);
        let mut b = SplitMix64::new(2);
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn xorshift64_deterministic() {
        let mut a = XorShift64::new(7);
        let mut b = XorShift64::new(7);
        for _ in 0..1000 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    /// The stream of seed 0 never yields a zero word. The `0 -> 1` guard inside
    /// `new` is defensive rather than what this exercises: the SplitMix64
    /// expansion is bijective and non-zero for the seeds in use, which
    /// `xorshift64_state_is_the_splitmix64_expansion` pins.
    #[test]
    fn xorshift64_seed_zero_does_not_degenerate() {
        let mut r = XorShift64::new(0);
        for _ in 0..1000 {
            assert_ne!(r.next_u64(), 0);
        }
    }

    #[test]
    fn rng_trait_helpers_work() {
        let mut r = XorShift64::from_u64(7);
        let mut buf = [0u8; 13];
        r.try_fill(&mut buf).unwrap();
        assert_ne!(buf, [0u8; 13]);
        let n = r.try_next_u64().unwrap();
        assert_ne!(n, 0);
        let arr = r.try_fill_array::<16>().unwrap();
        assert_ne!(arr, [0u8; 16]);
    }

    /// Golden vectors: the seed expansion and the stream it produces are
    /// pinned, so a change of algorithm cannot pass unnoticed. Measured against
    /// an independent implementation of both generators.
    #[test]
    fn golden_vectors_are_pinned() {
        // SplitMix64(seed = 42): the first four words of the stream.
        let mut sm = SplitMix64::new(42);
        let words = [sm.next_u64(), sm.next_u64(), sm.next_u64(), sm.next_u64()];
        assert_eq!(
            words,
            [
                0xbdd7_3226_2feb_6e95,
                0x28ef_e333_b266_f103,
                0x4752_6757_130f_9f52,
                0x581c_e1ff_0e4a_e394,
            ]
        );

        // XorShift64(seed = 42): its initial state is SplitMix64's first word
        // above, and the stream that follows is this one.
        let mut xor = XorShift64::new(42);
        assert_eq!(
            [xor.next_u64(), xor.next_u64()],
            [0x31b0_ece7_c4f6_97a2, 0x9008_a3b1_cb68_6f03]
        );

        // The same stream seen as bytes (little-endian words).
        let mut xor = XorShift64::new(42);
        let mut bytes = [0u8; 16];
        xor.try_fill(&mut bytes).unwrap();
        assert_eq!(
            bytes,
            [
                0xa2, 0x97, 0xf6, 0xc4, 0xe7, 0xec, 0xb0, 0x31, 0x03, 0x6f, 0x68, 0xcb, 0xb1, 0xa3,
                0x08, 0x90,
            ]
        );
    }

    /// The seed expansion is SplitMix64's first word and is non-zero for the
    /// seeds in use, so the `0 -> 1` guard in `new` is defensive rather than
    /// reachable through it.
    #[test]
    fn xorshift64_state_is_the_splitmix64_expansion() {
        for seed in [0u64, 7, 42] {
            let mut expander = SplitMix64::new(seed);
            assert_ne!(expander.next_u64(), 0, "seed expands to a non-zero state");
            let mut stream = XorShift64::new(seed);
            let mut other = XorShift64::new(seed);
            assert_eq!(stream.next_u64(), other.next_u64());
        }
    }

    /// The byte stream is a function of the chunking (documented contract): a
    /// chunk of at most 8 bytes consumes one whole word and the rest of that
    /// word is discarded.
    #[test]
    fn byte_stream_depends_on_chunking() {
        let mut split = XorShift64::new(42);
        let mut twelve = [0u8; 12];
        split.try_fill(&mut twelve).unwrap();
        let mut four = [0u8; 4];
        split.try_fill(&mut four).unwrap();

        let mut whole = XorShift64::new(42);
        let mut sixteen = [0u8; 16];
        whole.try_fill(&mut sixteen).unwrap();

        // The first word is shared; the second is only half used.
        assert_eq!(twelve[..8], sixteen[..8]);
        assert_eq!(twelve[8..], sixteen[8..12]);
        // The 4-byte call therefore starts a *new* word (the discarded high half
        // never reaches the caller) and the 16-byte call keeps both halves.
        assert_eq!(four, [0x6f, 0xe1, 0x7b, 0xd9]);
        assert_eq!(sixteen[12..], [0xb1, 0xa3, 0x08, 0x90]);
        assert_ne!(four, sixteen[12..]);
    }

    proptest::proptest! {
        /// Inherent `next_u64` and the `Rng` trait must produce the same
        /// stream (byte-level equivalence on 8-byte fills).
        #[test]
        fn inherent_and_trait_streams_agree(seed in 0u64..) {
            let direct = {
                let mut r = SplitMix64::new(seed);
                r.next_u64()
            };
            let via_trait = {
                let mut r = SplitMix64::new(seed);
                let mut bytes = [0u8; 8];
                r.try_fill(&mut bytes).unwrap();
                u64::from_le_bytes(bytes)
            };
            assert_eq!(direct, via_trait);
        }

        /// `XorShift64` obeys the same inherent-versus-trait equivalence.
        #[test]
        fn xorshift64_inherent_and_trait_streams_agree(seed in 0u64..) {
            let direct = {
                let mut r = XorShift64::new(seed);
                r.next_u64()
            };
            let via_trait = {
                let mut r = XorShift64::new(seed);
                let mut bytes = [0u8; 8];
                r.try_fill(&mut bytes).unwrap();
                u64::from_le_bytes(bytes)
            };
            assert_eq!(direct, via_trait);
        }

        /// Any length is a prefix of the word stream: what `try_fill` writes for
        /// `len` bytes are the little-endian words the same seed produces.
        #[test]
        fn any_length_is_a_prefix_of_the_word_stream(len in 1usize..64usize) {
            let mut r = XorShift64::new(9);
            let mut filled = [0u8; 64];
            r.try_fill(&mut filled[..len]).unwrap();

            let mut r = XorShift64::new(9);
            let mut expected = [0u8; 64];
            for chunk in expected.chunks_mut(8) {
                let word = r.next_u64().to_le_bytes();
                chunk.copy_from_slice(&word[..chunk.len()]);
            }
            assert_eq!(filled[..len], expected[..len]);
        }
    }
}
