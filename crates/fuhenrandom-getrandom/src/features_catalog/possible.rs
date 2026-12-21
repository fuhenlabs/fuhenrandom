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
pub const POSSIBLE: &[Possible] = &[Possible {
    name: "the bare default",
    features: &[],
    rationale: "The empty default: the backend as declared, with no capability to switch on",
    target: None,
}];
