// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Data provider struct definitions for the compact currency patterns.

use icu_decimal::provider::CompactPatterns;
use icu_pattern::DoublePlaceholder;
use icu_provider::prelude::*;

icu_provider::data_marker!(
    /// Provides the short compact currency patterns, such as `¤0K`.
    ///
    /// This data is keyed by locale (with an optional numbering system marker attribute), not by currency.
    CurrencyCompactShortV1,
    CurrencyCompactPatterns<'static>,
);

/// Compact currency patterns data struct.
///
/// The patterns have the number in `{0}` and the currency in `{1}`.
///
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. While the serde representation of data structs is guaranteed
/// to be stable, their Rust representation might not be. Use with caution.
/// </div>
#[derive(Clone, PartialEq, Debug, yoke::Yokeable, zerofrom::ZeroFrom)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[cfg_attr(feature = "datagen", derive(serde::Serialize, databake::Bake))]
#[cfg_attr(feature = "datagen", databake(path = icu_experimental::dimension::provider::currency::compact))]
#[yoke(prove_covariance_manually)]
pub struct CurrencyCompactPatterns<'data> {
    /// The standard patterns.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub standard: CompactPatterns<'data, DoublePlaceholder>,

    /// The `alphaNextToNumber` patterns, for a currency symbol with a letter next to the
    /// number (`USD 12K` instead of `USD12K`).
    ///
    /// This is empty if the locale has no such patterns. Otherwise it has a pattern
    /// wherever `standard` has one, which is the standard pattern where CLDR has no
    /// `alphaNextToNumber` pattern.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub alpha_next_to_number: CompactPatterns<'data, DoublePlaceholder>,
}

icu_provider::data_struct!(CurrencyCompactPatterns<'_>, #[cfg(feature = "datagen")]);
