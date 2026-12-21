// SPDX-License-Identifier: Apache-2.0
//! The entropy boundary: [`Rng`] and the [`CryptoRng`] marker.

use crate::Error;

/// Entropy source: fills buffers with unpredictable bytes.
///
/// Fallible by design — the caller decides how to degrade. Two shapes are
/// runtime: the source is **absent in this configuration**
/// ([`Error::Unsupported`]: this CPU has no entropy instruction, this build has
/// no `FEAT_RNG`) or it **fails** ([`Error::Failed`]: the instruction exhausted
/// its retries, the OS call errored). A third shape is *not* runtime, and each
/// backend says where it happens: when the backend cannot be built for a target
/// at all (wasm without the `wasm_js` feature of its dependency), the build stops
/// with a `compile_error!` instead of a call returning `Err`.
///
/// Implementations must fill `buf` completely or return [`Error`].
pub trait Rng {
    /// Fill `buf` with random bytes.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Unsupported`] when no source exists in this
    /// configuration, [`Error::Failed`] when the source failed. On error
    /// nothing is guaranteed about `buf`; on success it is fully filled.
    fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), Error>;

    /// Random `u64` (little-endian, from [`Rng::try_fill`]).
    ///
    /// # Cost
    ///
    /// One source call per value — one trip to the OS or one instruction
    /// sequence. A caller that needs many values fills a buffer once with
    /// [`Rng::try_fill`] instead of asking for them one by one.
    ///
    /// # Errors
    ///
    /// Propagates [`Rng::try_fill`] errors.
    fn try_next_u64(&mut self) -> Result<u64, Error> {
        let mut bytes = [0u8; 8];
        self.try_fill(&mut bytes)?;
        Ok(u64::from_le_bytes(bytes))
    }

    /// Random `u32` (little-endian, from [`Rng::try_fill`]).
    ///
    /// # Cost
    ///
    /// One source call per value, like [`Rng::try_next_u64`] — four bytes do
    /// not make it cheaper.
    ///
    /// # Errors
    ///
    /// Propagates [`Rng::try_fill`] errors.
    fn try_next_u32(&mut self) -> Result<u32, Error> {
        let mut bytes = [0u8; 4];
        self.try_fill(&mut bytes)?;
        Ok(u32::from_le_bytes(bytes))
    }

    /// Random `[u8; N]` (from [`Rng::try_fill`]).
    ///
    /// # Cost
    ///
    /// One source call, and **`N` bytes on the caller's stack**: on a
    /// small-stack target (a Cortex-M class part) keep `N` small or fill a
    /// borrowed buffer through [`Rng::try_fill`] instead.
    ///
    /// # Errors
    ///
    /// Propagates [`Rng::try_fill`] errors.
    ///
    /// The `Self: Sized` bound keeps [`Rng`] dyn compatible: this is the trait's
    /// only generic member and without the bound `dyn Rng` would not compile,
    /// which would rule out choosing or degrading the source at runtime.
    /// Concrete types lose nothing; through a trait object, fill with
    /// [`Rng::try_fill`] instead.
    fn try_fill_array<const N: usize>(&mut self) -> Result<[u8; N], Error>
    where
        Self: Sized,
    {
        let mut bytes = [0u8; N];
        self.try_fill(&mut bytes)?;
        Ok(bytes)
    }
}

/// Marker: the source produces cryptographically secure randomness.
///
/// Only implement for sources whose output is suitable for secrets (keys,
/// nonces, salts). Deterministic PRNGs (module `seeded`) must NOT implement
/// it.
pub trait CryptoRng: Rng {}

#[cfg(test)]
mod tests {
    use super::{Error, Rng};

    /// Minimal source for the dispatch tests: no allocator and no `std` here —
    /// the core is `no_std` **and** `no_alloc`.
    struct Counting {
        next: u8,
    }

    impl Rng for Counting {
        fn try_fill(&mut self, buf: &mut [u8]) -> Result<(), Error> {
            for byte in buf.iter_mut() {
                *byte = self.next;
                self.next = self.next.wrapping_add(1);
            }
            Ok(())
        }
    }

    /// Fills through a trait object. This compiles only while [`Rng`] is dyn
    /// compatible, which is what the `Self: Sized` bound on
    /// [`Rng::try_fill_array`] protects: picking — or degrading — the source at
    /// runtime needs `dyn Rng`.
    fn fill_through_trait_object(source: &mut dyn Rng, buf: &mut [u8]) -> Result<(), Error> {
        source.try_fill(buf)
    }

    #[test]
    fn a_trait_object_can_fill() {
        let mut source = Counting { next: 1 };
        let mut buf = [0u8; 4];
        fill_through_trait_object(&mut source, &mut buf).unwrap();
        assert_eq!(buf, [1, 2, 3, 4]);
    }

    /// The const-generic helper stays usable on concrete types: the bound only
    /// keeps it out of trait objects.
    #[test]
    fn the_array_helper_remains_available_on_sized_types() {
        let mut source = Counting { next: 7 };
        assert_eq!(source.try_fill_array::<2>().unwrap(), [7, 8]);
    }
}
