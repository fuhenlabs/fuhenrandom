// SPDX-License-Identifier: Apache-2.0
//! Error type of the entropy boundary.

use core::fmt;

/// Failure of an entropy source.
///
/// Backends map their own errors into this type, so that swapping the source
/// behind a backend crate changes no signature here. Two variants on purpose:
/// an unavailable source ([`Error::Unsupported`],
/// platform/configuration problem) vs a failed one ([`Error::Failed`]).
///
/// **No cause crosses the seam.** The type deliberately carries no code, kind
/// or nested error: what a backend sees (the code a system call returned, an
/// instruction that exhausted its retries) is an implementation detail of that
/// backend, and surfacing it would make the seam source-specific — the very
/// thing it exists to prevent. The type is `#[non_exhaustive]` so a variant can
/// be added later without breaking callers: what a consumer may rely on is this
/// shape, not the current set of variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Error {
    /// No usable entropy source in this platform/configuration.
    Unsupported,
    /// The entropy source failed.
    Failed,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported => {
                f.write_str("no usable entropy source on this platform/configuration")
            }
            Self::Failed => f.write_str("entropy source failed"),
        }
    }
}

impl core::error::Error for Error {}
