// SPDX-License-Identifier: Apache-2.0
//! The crate's **feature catalogue** — the classification of every feature the
//! manifest declares.
//!
//! `fuhenrandom-core` is the entropy **seam** — the contract a backend
//! implements — plus exactly one optional capability:
//!
//! - [`features::FEATURES`] classifies every feature the manifest declares: the
//!   empty `default`, and the single capability `seeded`;
//! - [`possible::POSSIBLE`] records the combinations that must compile: the bare
//!   contract, and the contract with the deterministic PRNGs;
//! - [`impossible::IMPOSSIBLE`] is **empty** because one independent capability
//!   creates neither a disjunction («at least one of these») nor a mutual
//!   exclusion («these two cannot coexist»).
//!
//! `std` and `alloc` are *environment requirements*, not capabilities, and this
//! crate needs neither: it is `no_std` and `no_alloc` by design. When a new
//! capability appears it is added here **and** classified in the same act — an
//! unclassified feature is a defect, not an exception.
//!
//! The catalogue is the single source of the crate's feature matrix, of the
//! features table and of the list published in `package.metadata.docs.rs`.
//! While the quality suite does not implement the catalogue checks, it is
//! maintained **by hand** — the rule is in force now, not when the tool lands.

pub mod features;
pub mod impossible;
pub mod possible;

pub use features::{Class, FEATURES, Feature};
pub use impossible::{IMPOSSIBLE, Impossible};
pub use possible::{POSSIBLE, Possible};
