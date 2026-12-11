// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use icu_provider::prelude::*;
use zerovec::ZeroMap;

icu_provider::data_marker!(
    /// Localized full calendar display names.
    CalendarNamesV1,
    "calendar/names/v1",
    CalendarNamesData<'static>,
);

/// Localized full names keyed by canonical Unicode calendar identifier.
///
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. While the serde representation of data structs is guaranteed
/// to be stable, their Rust representation might not be. Use with caution.
/// </div>
#[derive(Debug, PartialEq, Clone, yoke::Yokeable, zerofrom::ZeroFrom)]
#[yoke(prove_covariance_manually)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[cfg_attr(feature = "datagen", derive(serde::Serialize, databake::Bake))]
#[cfg_attr(feature = "datagen", databake(path = icu_calendar::provider))]
pub struct CalendarNamesData<'data> {
    /// Maps Unicode `ca` values such as `gregory` and `islamic-umalqura` to names.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub names: ZeroMap<'data, str, str>,
}

icu_provider::data_struct!(CalendarNamesData<'_>, #[cfg(feature = "datagen")]);
