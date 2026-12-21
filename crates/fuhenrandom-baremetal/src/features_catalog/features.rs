// SPDX-License-Identifier: Apache-2.0
//! Classification of every feature of this crate: it declares none beyond the
//! empty default.

/// The class a feature belongs to. Every feature has exactly one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// A capability the consumer chooses.
    Capacity,
    /// Picks between interchangeable providers of the same contract.
    ImplementationSelector,
    /// A requirement of the environment rather than of the consumer.
    Environment,
    /// Exists for the parameter battery / model checking only.
    Test,
}

/// One feature of the crate, as declared in `Cargo.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Feature {
    /// The feature name, exactly as the manifest spells it.
    pub name: &'static str,
    /// Its class — exactly one per feature.
    pub class: Class,
    /// For an implementation selector, the provider being chosen.
    pub selects: Option<&'static str>,
    /// Whether the feature belongs to the `default` set.
    pub default: bool,
    /// The target the feature requires, when it is environment-bound.
    pub target: Option<&'static str>,
}

/// The classification of every feature declared in `Cargo.toml`.
///
/// Empty: this crate declares no capability; its empty `default` is the whole
/// contract it publishes.
pub const FEATURES: &[Feature] = &[];
