// SPDX-License-Identifier: Apache-2.0
//! The published surface: every name the facade offers resolves, and the type
//! behind each name is the one the core or the provider defines — never a copy.

use core::any::type_name;

fn defined_in<T: ?Sized>() -> &'static str {
    type_name::<T>()
}

#[test]
fn the_root_contract_is_the_core_contract() {
    assert!(defined_in::<fuhenrandom::Error>().starts_with("fuhenrandom_core::"));
    let rng: Option<&dyn fuhenrandom::Rng> = None;
    let crypto: Option<&dyn fuhenrandom::CryptoRng> = None;
    assert!(rng.is_none() && crypto.is_none());
}

#[cfg(feature = "seeded")]
#[test]
fn the_seeded_module_is_the_core_module() {
    let name = defined_in::<fuhenrandom::seeded::SplitMix64>();
    assert!(name.starts_with("fuhenrandom_core::seeded::"), "{}", name);
    fn accepts_rng<R: fuhenrandom::Rng>(_: &R) {}
    accepts_rng(&fuhenrandom::seeded::SplitMix64::new(1));
}

#[cfg(feature = "getrandom")]
#[test]
fn the_getrandom_provider_publishes_its_uniform_engine() {
    assert_eq!(
        defined_in::<fuhenrandom::getrandom::Engine>(),
        defined_in::<fuhenrandom::getrandom::SystemRng>()
    );
    assert!(defined_in::<fuhenrandom::getrandom::Engine>().starts_with("fuhenrandom_getrandom::"));
    fn asserts<R: fuhenrandom::Rng + fuhenrandom::CryptoRng>() {}
    asserts::<fuhenrandom::getrandom::Engine>();
}

#[cfg(feature = "baremetal")]
#[test]
fn the_baremetal_provider_publishes_its_uniform_engine() {
    assert_eq!(
        defined_in::<fuhenrandom::baremetal::Engine>(),
        defined_in::<fuhenrandom::baremetal::ArchRng>()
    );
    assert!(defined_in::<fuhenrandom::baremetal::Engine>().starts_with("fuhenrandom_baremetal::"));
    fn asserts<R: fuhenrandom::Rng + fuhenrandom::CryptoRng>() {}
    asserts::<fuhenrandom::baremetal::Engine>();
}

#[test]
fn the_feature_catalogue_is_complete_and_impossible_is_empty() {
    assert_eq!(fuhenrandom::features_catalog::FEATURES.len(), 3);
    assert!(fuhenrandom::features_catalog::IMPOSSIBLE.is_empty());
    let default_on = fuhenrandom::features_catalog::FEATURES
        .iter()
        .filter(|feature| feature.default)
        .count();
    assert_eq!(default_on, 0, "the default set is empty");
}
