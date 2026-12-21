// SPDX-License-Identifier: Apache-2.0
//! The combinations that MUST fail, and the `compile_error!` they must
//! produce.

/// A combination of features that must not compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Impossible {
    /// Short label of the combination.
    pub name: &'static str,
    /// The feature list that must be rejected.
    pub features: &'static [&'static str],
    /// The exact text the crate's `compile_error!` must print.
    pub error: &'static str,
    /// The target the rejection is conditioned on, when it is target-bound.
    pub target: Option<&'static str>,
}

/// The declared impossible combinations: none, because the crate declares no
/// feature that could conflict.
pub const IMPOSSIBLE: &[Impossible] = &[];
