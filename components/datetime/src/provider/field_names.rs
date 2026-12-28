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
//! Graduation tracking issue: [issue #9102](https://github.com/unicode-org/icu4x/issues/9102).
//! </div>

use zerovec::VarZeroCow;

macro_rules! field_name_markers {
    ($(($field_doc:literal, $long:ident, $long_path:literal, $short:ident, $short_path:literal, $narrow:ident, $narrow_path:literal)),+ $(,)?) => {
        $(
            icu_provider::data_marker!(
                #[doc = concat!("Localized long ", $field_doc, " field display names (`displayName` in CLDR `dateFields.json`).")]
                ///
                /// This marker is sparse relative to the corresponding `Short` marker: entries that match
                /// the resolved `Short` fallback value are omitted (see
                /// <https://github.com/unicode-org/icu4x/issues/9063>).
                ///
                /// <div class="stab unstable">
                /// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
                /// including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
                /// Use with caution.
                ///
                /// Graduation tracking issue: [issue #9102](https://github.com/unicode-org/icu4x/issues/9102).
                /// </div>
                $long,
                $long_path,
                VarZeroCow<'static, str>,
            );

            icu_provider::data_marker!(
                #[doc = concat!("Localized short ", $field_doc, " field display names (`-short` `displayName` in CLDR `dateFields.json`).")]
                ///
                /// <div class="stab unstable">
                /// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
                /// including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
                /// Use with caution.
                ///
                /// Graduation tracking issue: [issue #9102](https://github.com/unicode-org/icu4x/issues/9102).
                /// </div>
                $short,
                $short_path,
                VarZeroCow<'static, str>,
            );

            icu_provider::data_marker!(
                #[doc = concat!("Localized narrow ", $field_doc, " field display names (`-narrow` `displayName` in CLDR `dateFields.json`).")]
                ///
                /// This marker is sparse relative to the corresponding `Short` marker: entries that match
                /// the resolved `Short` fallback value are omitted (see
                /// <https://github.com/unicode-org/icu4x/issues/9063>).
                ///
                /// <div class="stab unstable">
                /// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
                /// including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
                /// Use with caution.
                ///
                /// Graduation tracking issue: [issue #9102](https://github.com/unicode-org/icu4x/issues/9102).
                /// </div>
                $narrow,
                $narrow_path,
                VarZeroCow<'static, str>,
            );
        )+
    };
}

field_name_markers!(
    (
        "era",
        DatetimeFieldNamesEraLongV1,
        "datetime/field/names/era/long/v1",
        DatetimeFieldNamesEraShortV1,
        "datetime/field/names/era/short/v1",
        DatetimeFieldNamesEraNarrowV1,
        "datetime/field/names/era/narrow/v1"
    ),
    (
        "year",
        DatetimeFieldNamesYearLongV1,
        "datetime/field/names/year/long/v1",
        DatetimeFieldNamesYearShortV1,
        "datetime/field/names/year/short/v1",
        DatetimeFieldNamesYearNarrowV1,
        "datetime/field/names/year/narrow/v1"
    ),
    (
        "quarter",
        DatetimeFieldNamesQuarterLongV1,
        "datetime/field/names/quarter/long/v1",
        DatetimeFieldNamesQuarterShortV1,
        "datetime/field/names/quarter/short/v1",
        DatetimeFieldNamesQuarterNarrowV1,
        "datetime/field/names/quarter/narrow/v1"
    ),
    (
        "month",
        DatetimeFieldNamesMonthLongV1,
        "datetime/field/names/month/long/v1",
        DatetimeFieldNamesMonthShortV1,
        "datetime/field/names/month/short/v1",
        DatetimeFieldNamesMonthNarrowV1,
        "datetime/field/names/month/narrow/v1"
    ),
    (
        "week of year",
        DatetimeFieldNamesWeekLongV1,
        "datetime/field/names/week/long/v1",
        DatetimeFieldNamesWeekShortV1,
        "datetime/field/names/week/short/v1",
        DatetimeFieldNamesWeekNarrowV1,
        "datetime/field/names/week/narrow/v1"
    ),
    (
        "weekday",
        DatetimeFieldNamesWeekdayLongV1,
        "datetime/field/names/weekday/long/v1",
        DatetimeFieldNamesWeekdayShortV1,
        "datetime/field/names/weekday/short/v1",
        DatetimeFieldNamesWeekdayNarrowV1,
        "datetime/field/names/weekday/narrow/v1"
    ),
    (
        "day",
        DatetimeFieldNamesDayLongV1,
        "datetime/field/names/day/long/v1",
        DatetimeFieldNamesDayShortV1,
        "datetime/field/names/day/short/v1",
        DatetimeFieldNamesDayNarrowV1,
        "datetime/field/names/day/narrow/v1"
    ),
    (
        "day period",
        DatetimeFieldNamesDayperiodLongV1,
        "datetime/field/names/dayperiod/long/v1",
        DatetimeFieldNamesDayperiodShortV1,
        "datetime/field/names/dayperiod/short/v1",
        DatetimeFieldNamesDayperiodNarrowV1,
        "datetime/field/names/dayperiod/narrow/v1"
    ),
    (
        "hour",
        DatetimeFieldNamesHourLongV1,
        "datetime/field/names/hour/long/v1",
        DatetimeFieldNamesHourShortV1,
        "datetime/field/names/hour/short/v1",
        DatetimeFieldNamesHourNarrowV1,
        "datetime/field/names/hour/narrow/v1"
    ),
    (
        "minute",
        DatetimeFieldNamesMinuteLongV1,
        "datetime/field/names/minute/long/v1",
        DatetimeFieldNamesMinuteShortV1,
        "datetime/field/names/minute/short/v1",
        DatetimeFieldNamesMinuteNarrowV1,
        "datetime/field/names/minute/narrow/v1"
    ),
    (
        "second",
        DatetimeFieldNamesSecondLongV1,
        "datetime/field/names/second/long/v1",
        DatetimeFieldNamesSecondShortV1,
        "datetime/field/names/second/short/v1",
        DatetimeFieldNamesSecondNarrowV1,
        "datetime/field/names/second/narrow/v1"
    ),
    (
        "time zone name",
        DatetimeFieldNamesZoneLongV1,
        "datetime/field/names/zone/long/v1",
        DatetimeFieldNamesZoneShortV1,
        "datetime/field/names/zone/short/v1",
        DatetimeFieldNamesZoneNarrowV1,
        "datetime/field/names/zone/narrow/v1"
    ),
);
