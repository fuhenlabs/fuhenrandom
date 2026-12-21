// SPDX-License-Identifier: Apache-2.0
//! The crate's **feature catalogue**: as data, the classification of every
//! feature, the combinations that MUST compile and the ones that MUST fail.
//!
//! This backend declares no capability beyond its empty `default`, so
//! `FEATURES` and `IMPOSSIBLE` are empty and the single declared combination
//! is the default build.

pub mod features;
pub mod impossible;
pub mod possible;

pub use features::{Class, FEATURES, Feature};
pub use impossible::{IMPOSSIBLE, Impossible};
pub use possible::{POSSIBLE, Possible};
