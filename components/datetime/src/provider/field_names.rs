// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Data markers for date and time field display names.
//!
//! <div class="stab unstable">
//! 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
//! including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
//! Use with caution.
//!
//! Graduation tracking issue: [issue #8958](https://github.com/unicode-org/icu4x/issues/8958).
//! </div>

use zerovec::VarZeroCow;

icu_provider::data_marker!(
    /// Localized long date and time field display names (`displayName` in CLDR `dateFields.json`).
    ///
    /// This marker is sparse relative to [`DatetimeFieldNamesShortV1`]: entries that match the
    /// resolved `Short` fallback value are omitted.
    ///
    /// The marker attribute is the CLDR field key (`era`, `year`, `quarter`, `month`, `week`,
    /// `weekday`, `day`, `dayperiod`, `hour`, `minute`, `second`, or `zone`).
    ///
    /// <div class="stab unstable">
    /// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
    /// including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
    /// Use with caution.
    ///
    /// Graduation tracking issue: [issue #8958](https://github.com/unicode-org/icu4x/issues/8958).
    /// </div>
    DatetimeFieldNamesLongV1,
    "datetime/field/names/long/v1",
    VarZeroCow<'static, str>,
    #[cfg(feature = "datagen")]
    attributes_domain = "datetime_field_names",
);

icu_provider::data_marker!(
    /// Localized short date and time field display names (`{field}-short` in CLDR `dateFields.json`).
    ///
    /// The marker attribute is the CLDR field key (`era`, `year`, `quarter`, `month`, `week`,
    /// `weekday`, `day`, `dayperiod`, `hour`, `minute`, `second`, or `zone`).
    ///
    /// <div class="stab unstable">
    /// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
    /// including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
    /// Use with caution.
    ///
    /// Graduation tracking issue: [issue #8958](https://github.com/unicode-org/icu4x/issues/8958).
    /// </div>
    DatetimeFieldNamesShortV1,
    "datetime/field/names/short/v1",
    VarZeroCow<'static, str>,
    #[cfg(feature = "datagen")]
    attributes_domain = "datetime_field_names",
);

icu_provider::data_marker!(
    /// Localized narrow date and time field display names (`{field}-narrow` in CLDR `dateFields.json`).
    ///
    /// This marker is sparse relative to [`DatetimeFieldNamesShortV1`]: entries that match the
    /// resolved `Short` fallback value are omitted.
    ///
    /// The marker attribute is the CLDR field key (`era`, `year`, `quarter`, `month`, `week`,
    /// `weekday`, `day`, `dayperiod`, `hour`, `minute`, `second`, or `zone`).
    ///
    /// <div class="stab unstable">
    /// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
    /// including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
    /// Use with caution.
    ///
    /// Graduation tracking issue: [issue #8958](https://github.com/unicode-org/icu4x/issues/8958).
    /// </div>
    DatetimeFieldNamesNarrowV1,
    "datetime/field/names/narrow/v1",
    VarZeroCow<'static, str>,
    #[cfg(feature = "datagen")]
    attributes_domain = "datetime_field_names",
);
