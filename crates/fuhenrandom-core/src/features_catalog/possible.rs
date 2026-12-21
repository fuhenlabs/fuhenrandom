// SPDX-License-Identifier: Apache-2.0
//! The feature combinations the crate declares as **possible**: they must
//! compile, and step 7 of the daily protocol checks them.

/// One combination that must compile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Possible {
    /// The combination, read as one phrase of the domain.
    pub name: &'static str,
    /// The features it switches on.
    pub features: &'static [&'static str],
    /// Why it is worth declaring as a combination.
    pub rationale: &'static str,
    /// The target it is meant for, when it is target-specific.
    pub target: Option<&'static str>,
}

/// The combinations that must compile.
///
/// Two: the bare contract (the `default`, which is what a backend implements)
/// and the contract with the deterministic PRNGs, which is a valid build on
/// every target the core supports — the PRNGs are pure `core` arithmetic with no
/// I/O and no allocation.
pub const POSSIBLE: &[Possible] = &[
    Possible {
        name: "the bare contract",
        features: &[],
        rationale: "The default build: the seams alone (Rng, CryptoRng, Error), which a backend implements and the consumer picks by type",
        target: None,
    },
    Possible {
        name: "the contract with the deterministic PRNGs",
        features: &["seeded"],
        rationale: "Adds the non-cryptographic SplitMix64/XorShift64 streams, for tests, simulations and non-crypto identifiers",
        target: None,
    },
];
