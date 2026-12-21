// SPDX-License-Identifier: Apache-2.0
//! The combinations that MUST compile.

/// A combination of features that must compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Possible {
    /// Short label of the combination, as it appears in the verification
    /// report.
    pub name: &'static str,
    /// The exact feature list to hand to Cargo.
    pub features: &'static [&'static str],
    /// Why this is a combination that must compile.
    pub rationale: &'static str,
    /// The target it is verified on, when the combination is target-specific.
    pub target: Option<&'static str>,
}

/// The declared possible combinations.
pub const POSSIBLE: &[Possible] = &[
    Possible {
        name: "the bare contract",
        features: &[],
        rationale: "The empty default: the contract and nothing else, which is the minimum that makes the facade useful",
        target: None,
    },
    Possible {
        name: "the contract with the deterministic PRNGs",
        features: &["seeded"],
        rationale: "The deterministic seeded capability is independent of every provider and compiles over the contract alone",
        target: None,
    },
    Possible {
        name: "the system provider alone",
        features: &["getrandom"],
        rationale: "One provider module with the contract: its engine handle is published as Engine inside its module",
        target: None,
    },
    Possible {
        name: "the bare-metal provider alone",
        features: &["baremetal"],
        rationale: "One provider module with the contract: its engine handle is published as Engine inside its module",
        target: None,
    },
    Possible {
        name: "both providers together",
        features: &["getrandom", "baremetal"],
        rationale: "Providers are additive and addressable by module: they coexist and the feature count is a sum, never a product",
        target: None,
    },
    Possible {
        name: "the full surface",
        features: &["seeded", "getrandom", "baremetal"],
        rationale: "Cargo features are additive: every declared feature together must compile as one build",
        target: None,
    },
];
