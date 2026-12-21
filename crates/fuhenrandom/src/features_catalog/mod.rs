// SPDX-License-Identifier: Apache-2.0
//! The crate's **feature catalogue**: as data, the classification of every
//! feature, the combinations that MUST compile and the ones that MUST fail
//! with their `compile_error!`.
//!
//! The facade's `default` is empty, the contract (`fuhenrandom-core`) is an
//! unconditional dependency rather than a feature, `seeded` is a capability,
//! and `getrandom` / `baremetal` are additive provider selectors.
//!
//! - `features::FEATURES` classifies the capability and both providers;
//! - `possible::POSSIBLE` records the combinations the crate offers;
//! - `impossible::IMPOSSIBLE` is empty: every declared combination must
//!   compile, because providers are additive and no capability needs a provider.
//!
//! The catalogue is the single source of the crate's feature matrix, of the
//! `package.metadata.docs.rs` list and of the generated `FEATURES-CATALOG.md`.
//! Present implies complete: every feature the manifest declares appears here.
//!
//! It is contract, not commentary: widening or changing an entry changes the
//! public feature table and is treated as the API change it is.

pub mod features;
pub mod impossible;
pub mod possible;

pub use features::{Class, FEATURES, Feature};
pub use impossible::{IMPOSSIBLE, Impossible};
pub use possible::{POSSIBLE, Possible};
