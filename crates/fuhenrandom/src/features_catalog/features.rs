// SPDX-License-Identifier: Apache-2.0
//! Classification of every feature of this crate: what a feature *is*, never
//! how it happens to be built.

/// The class a feature belongs to. Every feature has exactly one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// A capability the consumer chooses — here, the deterministic seeded
    /// PRNGs.
    Capacity,
    /// Picks between interchangeable providers of the *same* contract. The
    /// provider is named — the one declared exception, and only a facade may
    /// use it — because the consumer addresses the provider by its module
    /// path, and the two providers coexist rather than exclude each other.
    ImplementationSelector,
    /// A requirement of the environment rather than of the consumer. None
    /// here: the facade is `no_std` like the contract beneath it and no
    /// capability is target-bound.
    Environment,
    /// Exists for the parameter battery / model checking only. None here:
    /// the crate declares no test feature, because its battery needs no mock
    /// and a feature that activates nothing would only widen the manifest.
    Test,
}

/// One feature of the crate, as declared in `Cargo.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Feature {
    /// The feature name, exactly as the manifest spells it.
    pub name: &'static str,
    /// Its class — exactly one per feature.
    pub class: Class,
    /// For an implementation selector, the provider being chosen. `None`
    /// everywhere else.
    pub selects: Option<&'static str>,
    /// Whether the feature belongs to the `default` set.
    pub default: bool,
    /// The target the feature requires, when it is environment-bound.
    pub target: Option<&'static str>,
}

/// The classification of every feature declared in `Cargo.toml`.
///
/// `default` is empty and the contract is not a feature: the contract is what
/// this facade exists to publish. `seeded` is a capability; `getrandom` and
/// `baremetal` are additive provider selectors, each named after the provider
/// under the declared facade exception. The engine type is published as
/// `Engine` inside each provider's module, and no neutral `fuhenrandom::Engine`
/// path exists because with two providers it would depend on which feature is
/// off — features unify across the whole graph.
pub const FEATURES: &[Feature] = &[
    Feature {
        name: "seeded",
        class: Class::Capacity,
        selects: None,
        default: false,
        target: None,
    },
    Feature {
        name: "getrandom",
        class: Class::ImplementationSelector,
        selects: Some("getrandom"),
        default: false,
        target: None,
    },
    Feature {
        name: "baremetal",
        class: Class::ImplementationSelector,
        selects: Some("baremetal"),
        default: false,
        target: None,
    },
];
