// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Tests verifying range pattern consistency and coverage across locales in CLDR.
//!
//! # Overlap Pattern Coverage Invariant
//! Overlap skeletons such as `ej` (`ET`, weekday + time) unify date and time fields into an atomic
//! pattern (e.g. `ccc h:mm a`) without separate datetime glue (`{1}, {0}`). In `icu_datetime`, when
//! an overlap pattern is selected in `DateTimeZonePatternSelectionData::try_new_with_skeleton`,
//! it returns early with `date: DatePatternSelectionData::none()` and `glue: None`.
//!
//! Consequently, when a range formatter (`FixedCalendarDateRangeFormatter` or `DateRangeFormatter`)
//! formats an interval using an overlap skeleton, Case 3 (mixed range where only time differs)
//! cannot decompose into `<date><glue><time_range>`. Instead, it relies on fallback range formatting
//! (`format_fallback`), which combines the single datetime overlap formatting with fallback range
//! glue.
//!
//! To ensure range formatting operates cleanly and without unexpected pattern load failures across
//! all locales, we rely on the critical assumption that any locale in CLDR supporting `ej` in standard
//! date/time patterns ALSO supports `ej` in its interval range pattern data. The tests below enforce
//! this invariant across all 12 supported calendars and all locales in CLDR.

use super::*;
use crate::SourceDataProvider;
use icu::datetime::provider::semantic_skeletons::*;
use icu::locale::data_locale;

fn check_ej_coverage<M1, M2>(provider: &SourceDataProvider, calendar: DatagenCalendar)
where
    SourceDataProvider: DataProvider<M1> + DataProvider<M2>,
    M1: DataMarker,
    M2: DataMarker,
{
    let dates = provider.cldr().unwrap().dates(Some(calendar));
    let locales = dates.list_locales().unwrap();

    for locale in locales {
        let req = DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::from_str_or_panic("ej"),
                &locale,
            ),
            metadata: Default::default(),
        };

        let has_date_pattern = DataProvider::<M1>::load(provider, req).is_ok();
        let has_range_pattern = DataProvider::<M2>::load(provider, req).is_ok();

        if has_date_pattern {
            assert!(
                has_range_pattern,
                "Locale {locale} ({calendar:?}) has an `ej` date pattern but is missing an `ej` date range pattern"
            );
        }
    }
}

macro_rules! check_all_calendars {
    ($provider:expr) => {
        check_ej_coverage::<DatetimePatternsDateBuddhistV1, DatetimePatternsRangeDateBuddhistV1>(
            $provider,
            DatagenCalendar::Buddhist,
        );
        check_ej_coverage::<DatetimePatternsDateChineseV1, DatetimePatternsRangeDateChineseV1>(
            $provider,
            DatagenCalendar::Chinese,
        );
        check_ej_coverage::<DatetimePatternsDateCopticV1, DatetimePatternsRangeDateCopticV1>(
            $provider,
            DatagenCalendar::Coptic,
        );
        check_ej_coverage::<DatetimePatternsDateDangiV1, DatetimePatternsRangeDateDangiV1>(
            $provider,
            DatagenCalendar::Dangi,
        );
        check_ej_coverage::<DatetimePatternsDateEthiopianV1, DatetimePatternsRangeDateEthiopianV1>(
            $provider,
            DatagenCalendar::Ethiopic,
        );
        check_ej_coverage::<DatetimePatternsDateGregorianV1, DatetimePatternsRangeDateGregorianV1>(
            $provider,
            DatagenCalendar::Gregorian,
        );
        check_ej_coverage::<DatetimePatternsDateHebrewV1, DatetimePatternsRangeDateHebrewV1>(
            $provider,
            DatagenCalendar::Hebrew,
        );
        check_ej_coverage::<DatetimePatternsDateIndianV1, DatetimePatternsRangeDateIndianV1>(
            $provider,
            DatagenCalendar::Indian,
        );
        check_ej_coverage::<DatetimePatternsDateHijriV1, DatetimePatternsRangeDateHijriV1>(
            $provider,
            DatagenCalendar::Hijri,
        );
        check_ej_coverage::<DatetimePatternsDateJapaneseV1, DatetimePatternsRangeDateJapaneseV1>(
            $provider,
            DatagenCalendar::Japanese,
        );
        check_ej_coverage::<DatetimePatternsDatePersianV1, DatetimePatternsRangeDatePersianV1>(
            $provider,
            DatagenCalendar::Persian,
        );
        check_ej_coverage::<DatetimePatternsDateRocV1, DatetimePatternsRangeDateRocV1>(
            $provider,
            DatagenCalendar::Roc,
        );
    };
}

#[test]
fn test_interval_week_year_normalization() {
    let kok_intervals: cldr_serde::ca::IntervalFormats = serde_json::from_str(
        r#"{
            "intervalFormatFallback": "{0} – {1}",
            "intervalFormatRanges": {},
            "GyMd": { "G": "d-M-y GGGGG – d-M-Y GGGGG" },
            "GyMEd": { "d": "E, d-M-Y GGGGG – E-d-M-y" },
            "yMMM": {
                "M": "MMM\u2009–\u2009MMM Y G",
                "y": "MMM y–\u2009MMM Y G"
            }
        }"#,
    )
    .unwrap();

    let (date_map, _) = parse_interval_patterns(Some(&kok_intervals));

    // GyMd[G] normalizes `Y` -> `y`, making both halves identical ("d-M-y GGGGG") so it compresses to Symmetric
    let gymd = date_map.get(&Skeleton::try_from("GyMd").unwrap()).unwrap();
    let era_idx = DateGreatestDifferenceField::Era as u8;
    assert_eq!(gymd.header.get_state(era_idx), RangeStructure::Symmetric);
    let sym_pat = Pattern::zero_from(
        gymd.patterns
            .get(gymd.header.get_pattern_index(era_idx))
            .unwrap(),
    );
    assert_eq!(sym_pat.to_string(), "d-M-y GGGGG");

    // GyMEd[d] normalizes `Y` -> `y`
    let gymed = date_map.get(&Skeleton::try_from("GyMEd").unwrap()).unwrap();
    let day_idx = DateGreatestDifferenceField::Day as u8;
    assert_eq!(gymed.header.get_state(day_idx), RangeStructure::FullRange);
    let full_pat = Pattern::zero_from(
        gymed
            .patterns
            .get(gymed.header.get_pattern_index(day_idx))
            .unwrap(),
    );
    assert_eq!(full_pat.to_string(), "E, d-M-y GGGGG – E-d-M-y");

    // yMMM[M] and yMMM[y] normalize `Y` -> `y`
    let ymmm = date_map.get(&Skeleton::try_from("yMMM").unwrap()).unwrap();
    let month_idx = DateGreatestDifferenceField::Month as u8;
    let year_idx = DateGreatestDifferenceField::Year as u8;
    let m_pat = Pattern::zero_from(
        ymmm.patterns
            .get(ymmm.header.get_pattern_index(month_idx))
            .unwrap(),
    );
    assert_eq!(m_pat.to_string(), "MMM\u{2009}–\u{2009}MMM y G");
    let y_pat = Pattern::zero_from(
        ymmm.patterns
            .get(ymmm.header.get_pattern_index(year_idx))
            .unwrap(),
    );
    assert_eq!(y_pat.to_string(), "MMM y–\u{2009}MMM y G");
}

#[test]
fn test_ej_overlap_coverage_testing() {
    let provider = SourceDataProvider::new_testing();
    check_all_calendars!(&provider);
}

/// Runs over the complete downloaded CLDR database across all locales and calendars.
/// Marked as `#[ignore]` because enumerating and checking ~12,000 data request combinations
/// across all 12 calendars and hundreds of locales takes ~46 seconds.
#[test]
#[ignore]
#[cfg(feature = "networking")]
fn test_ej_overlap_coverage_all_locales() {
    let provider = SourceDataProvider::new();
    check_all_calendars!(&provider);
}

#[test]
fn test_range_skeleton_width_and_hour_cycle_adjustments() {
    let provider = SourceDataProvider::new_testing();

    // `en` `ym0d`: Long widens MMM->MMMM, Short adjusts y->yy (Variant0 keeps y),
    // Variant1 widens G->GGG.
    let en_ym0d: DataPayload<DatetimePatternsRangeDateGregorianV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::from_str_or_panic("ym0d"),
                &data_locale!("en"),
            ),
            metadata: Default::default(),
        })
        .unwrap()
        .payload;
    assert_eq!(
        serde_json::to_string_pretty(en_ym0d.get()).unwrap(),
        r#"{
  "has_explicit_medium": true,
  "has_explicit_short": true,
  "variant_pattern_indices": [
    0,
    0,
    4,
    5,
    6,
    7
  ],
  "elements": [
    {
      "header": 26,
      "patterns": [
        "MMMM d – d, y",
        "MMMM d – MMMM d, y",
        "MMMM d, y"
      ]
    },
    {
      "header": 26,
      "patterns": [
        "MMM d – d, y",
        "MMM d – MMM d, y",
        "MMM d, y"
      ]
    },
    {
      "header": 16,
      "patterns": [
        "M/d/yy"
      ]
    },
    {
      "header": 16,
      "patterns": [
        "M/d/y"
      ]
    },
    {
      "header": 106,
      "patterns": [
        "MMMM d – d, y GGG",
        "MMMM d – MMMM d, y GGG",
        "MMMM d, y – MMMM d, y GGG",
        "MMMM d, y GGG"
      ]
    },
    {
      "header": 106,
      "patterns": [
        "MMM d – d, y GGG",
        "MMM d – MMM d, y GGG",
        "MMM d, y – MMM d, y GGG",
        "MMM d, y GGG"
      ]
    },
    {
      "header": 96,
      "patterns": [
        "M/d/y – M/d/y GGG",
        "M/d/y GGG"
      ]
    }
  ]
}"#
    );

    // `en` `ym0de`: Long widens both E->EEEE and MMM->MMMM.
    let en_ym0de: DataPayload<DatetimePatternsRangeDateGregorianV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::from_str_or_panic("ym0de"),
                &data_locale!("en"),
            ),
            metadata: Default::default(),
        })
        .unwrap()
        .payload;
    assert_eq!(
        serde_json::to_string_pretty(en_ym0de.get()).unwrap(),
        r#"{
  "has_explicit_medium": true,
  "has_explicit_short": true,
  "variant_pattern_indices": [
    0,
    0,
    4,
    5,
    6,
    7
  ],
  "elements": [
    {
      "header": 24,
      "patterns": [
        "EEEE, MMMM d – EEEE, MMMM d, y",
        "EEEE, MMMM d, y"
      ]
    },
    {
      "header": 24,
      "patterns": [
        "E, MMM d – E, MMM d, y",
        "E, MMM d, y"
      ]
    },
    {
      "header": 16,
      "patterns": [
        "E, M/d/yy"
      ]
    },
    {
      "header": 16,
      "patterns": [
        "E, M/d/y"
      ]
    },
    {
      "header": 104,
      "patterns": [
        "EEEE, MMMM d – EEEE, MMMM d, y GGG",
        "EEEE, MMMM d, y – EEEE, MMMM d, y GGG",
        "EEEE, MMMM d, y GGG"
      ]
    },
    {
      "header": 104,
      "patterns": [
        "E, MMM d – E, MMM d, y GGG",
        "E, MMM d, y – E, MMM d, y GGG",
        "E, MMM d, y GGG"
      ]
    },
    {
      "header": 96,
      "patterns": [
        "E, M/d/y – E, M/d/y GGG",
        "E, M/d/y GGG"
      ]
    }
  ]
}"#
    );

    // `en` `m0`: Long widens MMM->MMMM.
    let en_m0: DataPayload<DatetimePatternsRangeDateGregorianV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::from_str_or_panic("m0"),
                &data_locale!("en"),
            ),
            metadata: Default::default(),
        })
        .unwrap()
        .payload;
    assert_eq!(
        serde_json::to_string_pretty(en_m0.get()).unwrap(),
        r#"{
  "has_explicit_medium": true,
  "has_explicit_short": true,
  "variant_pattern_indices": [
    0,
    0,
    0,
    0,
    0,
    0
  ],
  "elements": [
    {
      "header": 4,
      "patterns": [
        "MMMM"
      ]
    },
    {
      "header": 4,
      "patterns": [
        "MMM"
      ]
    },
    {
      "header": 4,
      "patterns": [
        "M"
      ]
    }
  ]
}"#
    );

    // `en` Japanese `ym0d`: Short adjusts era G->GGGGG.
    let en_jp_ym0d: DataPayload<DatetimePatternsRangeDateJapaneseV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::from_str_or_panic("ym0d"),
                &data_locale!("en"),
            ),
            metadata: Default::default(),
        })
        .unwrap()
        .payload;
    assert_eq!(
        serde_json::to_string_pretty(en_jp_ym0d.get()).unwrap(),
        r#"{
  "has_explicit_medium": true,
  "has_explicit_short": true,
  "variant_pattern_indices": [
    0,
    0,
    0,
    0,
    0,
    0
  ],
  "elements": [
    {
      "header": 106,
      "patterns": [
        "MMMM d – d, y GGG",
        "MMMM d – MMMM d, y GGG",
        "MMMM d, y – MMMM d, y GGG",
        "MMMM d, y GGG"
      ]
    },
    {
      "header": 106,
      "patterns": [
        "MMM d – d, y GGG",
        "MMM d – MMM d, y GGG",
        "MMM d, y – MMM d, y GGG",
        "MMM d, y GGG"
      ]
    },
    {
      "header": 96,
      "patterns": [
        "M/d/y – M/d/y GGGGG",
        "M/d/y GGGGG"
      ]
    }
  ]
}"#
    );

    // `en` Chinese `ym0d`: era-less calendar strips `G` on Variant1 so Variant1
    // inherits Long `MMMM` instead of falling back to unadjusted `MMM` or empty.
    let en_cn_ym0d: DataPayload<DatetimePatternsRangeDateChineseV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::from_str_or_panic("ym0d"),
                &data_locale!("en"),
            ),
            metadata: Default::default(),
        })
        .unwrap()
        .payload;
    assert_eq!(
        serde_json::to_string_pretty(en_cn_ym0d.get()).unwrap(),
        r#"{
  "has_explicit_medium": true,
  "has_explicit_short": true,
  "variant_pattern_indices": [
    0,
    0,
    0,
    0,
    0,
    0
  ],
  "elements": [
    {
      "header": 26,
      "patterns": [
        "MMMM d – d, U",
        "MMMM d – MMMM d, U",
        "MMMM d, U"
      ]
    },
    {
      "header": 26,
      "patterns": [
        "MMM d – d, U",
        "MMM d – MMM d, U",
        "MMM d, U"
      ]
    },
    {
      "header": 16,
      "patterns": [
        "M/d/y"
      ]
    }
  ]
}"#
    );

    // `ja` time `h`: HourCycle::H12 replaces both `K` occurrences with `h`.
    let ja_h: DataPayload<DatetimePatternsRangeTimeV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::from_str_or_panic("h"),
                &data_locale!("ja"),
            ),
            metadata: Default::default(),
        })
        .unwrap()
        .payload;
    assert_eq!(
        serde_json::to_string_pretty(ja_h.get()).unwrap(),
        r#"{
  "variant_pattern_indices": [
    2,
    2,
    2,
    2,
    2,
    2
  ],
  "elements": [
    {
      "header": 72,
      "patterns": [
        "ah時～h時",
        "ah時"
      ]
    },
    {
      "header": 72,
      "patterns": [
        "ah時mm分～h時mm分",
        "ah時mm分"
      ]
    }
  ]
}"#
    );
}
