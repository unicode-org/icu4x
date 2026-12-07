// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use icu_calendar::Date;
use icu_datetime::fieldsets;
use icu_datetime::input::{DateTime, Time};
use icu_datetime::parts as datetime_parts;
use icu_datetime::range::{DateRangeFormatter, FixedCalendarDateRangeFormatter};
use icu_decimal::parts as decimal_parts;
use icu_locale_core::locale;
use writeable::{assert_writeable_eq, assert_writeable_parts_eq};

#[test]
fn test_date_range_gregorian() {
    let start = DateTime {
        date: Date::try_new_gregorian(2023, 12, 22).unwrap(),
        time: Time::try_new(9, 0, 0, 0).unwrap(),
    };
    let end_same_day = DateTime {
        date: Date::try_new_gregorian(2023, 12, 22).unwrap(),
        time: Time::try_new(17, 0, 0, 0).unwrap(),
    };
    let end_next_day = DateTime {
        date: Date::try_new_gregorian(2023, 12, 23).unwrap(),
        time: Time::try_new(17, 0, 0, 0).unwrap(),
    };
    let end_next_month = DateTime {
        date: Date::try_new_gregorian(2024, 1, 5).unwrap(),
        time: Time::try_new(17, 0, 0, 0).unwrap(),
    };

    // 1. Date-only range (YMD medium)
    {
        let fmt = FixedCalendarDateRangeFormatter::try_new(
            locale!("en").into(),
            fieldsets::YMD::medium(),
        )
        .unwrap();

        // Same day: should format as single date
        assert_writeable_eq!(fmt.format(&start, &end_same_day), "Dec 22, 2023");

        // Next day: day diff (uses thin spaces around en-dash)
        assert_writeable_eq!(
            fmt.format(&start, &end_next_day),
            "Dec 22\u{2009}–\u{2009}23, 2023"
        );

        // Next month: month/year diff (falls back to full range fallback since year differs)
        assert_writeable_eq!(
            fmt.format(&start, &end_next_month),
            "Dec 22, 2023\u{2009}–\u{2009}Jan 5, 2024"
        );
    }

    // 2. Time-only range (HM)
    {
        let fmt =
            FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fieldsets::T::hm())
                .unwrap();

        // Same day, different time (different day period AM/PM)
        assert_writeable_eq!(
            fmt.format(&start.time, &end_same_day.time),
            "9:00\u{202f}AM\u{2009}–\u{2009}5:00\u{202f}PM"
        );

        // Same day, different time (same day period AM)
        let end_same_am = Time::try_new(11, 0, 0, 0).unwrap();
        assert_writeable_eq!(
            fmt.format(&start.time, &end_same_am),
            "9:00\u{2009}–\u{2009}11:00\u{202f}AM"
        );

        // Different day: time-only formatter with date diff.
        // Should fall back to formatting both times fully.
        assert_writeable_eq!(
            fmt.format(&start, &end_next_day),
            "9:00\u{202f}AM\u{2009}–\u{2009}5:00\u{202f}PM"
        );
    }

    // 3. Date and Time range (YMD + HM and YMDT medium)
    {
        let fmt_hm = FixedCalendarDateRangeFormatter::try_new(
            locale!("en").into(),
            fieldsets::YMD::medium().with_time_hm(),
        )
        .unwrap();

        // Same day, different time: only time differs.
        // Case 3: Mixed range, only time differs. Date formatted once, glued to time range.
        assert_writeable_eq!(
            fmt_hm.format(&start, &end_same_day),
            "Dec 22, 2023, 9:00\u{202f}AM\u{2009}–\u{2009}5:00\u{202f}PM"
        );

        let fmt = FixedCalendarDateRangeFormatter::try_new(
            locale!("en").into(),
            fieldsets::YMDT::medium(),
        )
        .unwrap();

        // Same day, different time with seconds precision: CLDR has no `hms` interval
        // pattern, so fallback preserves seconds rather than dropping them.
        assert_writeable_eq!(
            fmt.format(&start, &end_same_day),
            "Dec 22, 2023, 9:00:00\u{202f}AM\u{2009}–\u{2009}Dec 22, 2023, 5:00:00\u{202f}PM"
        );

        // Different day, different time: date differs.
        // Case 4: Mixed range, date differs. Falls back to full range fallback.
        assert_writeable_eq!(
            fmt.format(&start, &end_next_day),
            "Dec 22, 2023, 9:00:00\u{202f}AM\u{2009}–\u{2009}Dec 23, 2023, 5:00:00\u{202f}PM"
        );
    }

    // 4. Edge Case: Date-only formatter with time difference
    {
        let fmt = FixedCalendarDateRangeFormatter::try_new(
            locale!("en").into(),
            fieldsets::YMD::medium(),
        )
        .unwrap();

        // Date-only formatter, but input has time diff (date is same).
        // Should format as a single date (no range).
        assert_writeable_eq!(fmt.format(&start, &end_same_day), "Dec 22, 2023");
    }
}

#[test]
fn test_date_range_any_calendar_dynamic_conversion() {
    let start = DateTime {
        date: Date::try_new_gregorian(2023, 12, 22).unwrap(),
        time: Time::try_new(9, 0, 0, 0).unwrap(),
    };
    let end_next_day = DateTime {
        date: Date::try_new_gregorian(2023, 12, 23).unwrap(),
        time: Time::try_new(17, 0, 0, 0).unwrap(),
    };

    // Explicitly request Buddhist calendar in the locale
    let fmt =
        DateRangeFormatter::try_new(locale!("th-u-ca-buddhist").into(), fieldsets::YMD::medium())
            .unwrap();

    // Gregorian input should be dynamically converted to Buddhist (2023 -> 2566)
    // Thai day range pattern has no spaces around en-dash: "22–23 ธ.ค. 2566"
    assert_writeable_eq!(fmt.format(&start, &end_next_day), "22–23 ธ.ค. 2566");
}

#[test]
fn test_date_range_timezone() {
    use icu_calendar::Date;
    use icu_datetime::fieldsets;
    use icu_datetime::input::Time;
    use icu_datetime::range::FixedCalendarDateRangeFormatter;
    use icu_locale_core::locale;
    use icu_time::zone::UtcOffset;
    use icu_time::{TimeZone, ZonedDateTime};
    use writeable::assert_writeable_eq;

    let zone1 = TimeZone::from_iana_id("Europe/Paris")
        .with_offset(Some(UtcOffset::try_from_seconds(3600).unwrap())); // UTC+1
    let zone2 = TimeZone::from_iana_id("Europe/Athens")
        .with_offset(Some(UtcOffset::try_from_seconds(7200).unwrap())); // UTC+2

    let start = ZonedDateTime {
        date: Date::try_new_gregorian(2023, 12, 22).unwrap(),
        time: Time::try_new(9, 0, 0, 0).unwrap(),
        zone: zone1,
    };
    let end = ZonedDateTime {
        date: Date::try_new_gregorian(2023, 12, 22).unwrap(),
        time: Time::try_new(17, 0, 0, 0).unwrap(),
        zone: zone2,
    };

    // YMDT with zone
    let fmt = FixedCalendarDateRangeFormatter::try_new(
        locale!("en").into(),
        fieldsets::YMDT::medium().with_zone(fieldsets::zone::LocalizedOffsetShort),
    )
    .unwrap();

    // Since timezones differ, it must fall back to formatting both sides fully and gluing them.
    assert_writeable_eq!(
        fmt.format(&start, &end),
        "Dec 22, 2023, 9:00:00\u{202f}AM GMT+1\u{2009}–\u{2009}Dec 22, 2023, 5:00:00\u{202f}PM GMT+2"
    );
}

#[test]
fn test_date_range_hebrew_leap() {
    use icu_calendar::Date;
    use icu_calendar::cal::Hebrew;
    use icu_datetime::fieldsets;
    use icu_datetime::input::{DateTime, Time};
    use icu_datetime::range::FixedCalendarDateRangeFormatter;
    use icu_locale_core::locale;
    use writeable::assert_writeable_eq;

    // 2011 was a Hebrew leap year (5771).
    // 2011-03-04 is 28 Adar I 5771.
    // 2011-04-03 is 28 Adar II 5771.
    let start_greg = Date::try_new_gregorian(2011, 3, 4).unwrap();
    let end_greg = Date::try_new_gregorian(2011, 4, 3).unwrap();

    let start = DateTime {
        date: start_greg.to_calendar(Hebrew),
        time: Time::try_new(9, 0, 0, 0).unwrap(),
    };
    let end = DateTime {
        date: end_greg.to_calendar(Hebrew),
        time: Time::try_new(17, 0, 0, 0).unwrap(),
    };

    let fmt =
        FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fieldsets::YMD::medium())
            .unwrap();

    // Should format as a range spanning Adar I and Adar II.
    assert_writeable_eq!(
        fmt.format(&start, &end),
        "28 Adar I\u{2009}–\u{2009}28 Adar II 5771"
    );
}

/// Range version of `test_minute_optional_hour_cycle` from `simple_test` (PR #8237)
#[test]
fn test_minute_optional_hour_cycle() {
    use icu_datetime::options::TimePrecision;
    use icu_datetime::range::NoCalendarRangeFormatter;

    let time = Time::try_new(7, 0, 0, 0).unwrap();
    let time_hour_diff = Time::try_new(8, 0, 0, 0).unwrap();
    let time_minute_diff = Time::try_new(7, 15, 0, 0).unwrap();

    let fs = fieldsets::T::short().with_time_precision(TimePrecision::MinuteOptional);

    // en-US (default h12): zero minutes omitted
    let fmt_en = NoCalendarRangeFormatter::try_new(locale!("en-US").into(), fs).unwrap();
    assert_writeable_eq!(
        fmt_en.format(&time, &time_hour_diff),
        "7\u{2009}–\u{2009}8\u{202f}AM"
    );
    assert_writeable_eq!(
        fmt_en.format(&time, &time_minute_diff),
        // The range pattern takes precedence here
        "7:00\u{2009}–\u{2009}7:15\u{202f}AM"
    );

    // fr (default h23): zero minutes retained
    let fmt_fr = NoCalendarRangeFormatter::try_new(locale!("fr").into(), fs).unwrap();
    assert_writeable_eq!(
        fmt_fr.format(&time, &time_hour_diff),
        "07:00\u{2009}–\u{2009}08:00"
    );
    assert_writeable_eq!(
        fmt_fr.format(&time, &time_minute_diff),
        "07:00\u{2009}–\u{2009}07:15"
    );

    // en-US with -u-hc-h23 override: zero minutes retained
    let fmt_en_h23 =
        NoCalendarRangeFormatter::try_new(locale!("en-US-u-hc-h23").into(), fs).unwrap();
    assert_writeable_eq!(
        fmt_en_h23.format(&time, &time_hour_diff),
        "07:00\u{2009}–\u{2009}08:00"
    );
    assert_writeable_eq!(
        fmt_en_h23.format(&time, &time_minute_diff),
        "07:00\u{2009}–\u{2009}07:15"
    );

    // fr with -u-hc-h12 override: zero minutes omitted
    let fmt_fr_12 = NoCalendarRangeFormatter::try_new(locale!("fr-u-hc-h12").into(), fs).unwrap();
    assert_writeable_eq!(
        fmt_fr_12.format(&time, &time_hour_diff),
        "7\u{2009}–\u{2009}8\u{202f}AM"
    );
    assert_writeable_eq!(
        fmt_fr_12.format(&time, &time_minute_diff),
        // The range pattern takes precedence here
        "7:00\u{2009}–\u{2009}7:15\u{202f}AM"
    );

    // fr with -u-hc-h11 override: zero minutes omitted
    let fmt_fr_h11 = NoCalendarRangeFormatter::try_new(locale!("fr-u-hc-h11").into(), fs).unwrap();
    assert_writeable_eq!(
        fmt_fr_h11.format(&time, &time_hour_diff),
        "7\u{2009}–\u{2009}8\u{202f}AM"
    );
    assert_writeable_eq!(
        fmt_fr_h11.format(&time, &time_minute_diff),
        // The range pattern takes precedence here
        "7:00\u{2009}–\u{2009}7:15\u{202f}AM"
    );

    // en-US with -u-hc-c24 override: zero minutes retained
    let fmt_en_c24 =
        NoCalendarRangeFormatter::try_new(locale!("en-US-u-hc-c24").into(), fs).unwrap();
    assert_writeable_eq!(
        fmt_en_c24.format(&time, &time_hour_diff),
        "07:00\u{2009}–\u{2009}08:00"
    );
    assert_writeable_eq!(
        fmt_en_c24.format(&time, &time_minute_diff),
        "07:00\u{2009}–\u{2009}07:15"
    );

    // fr with -u-hc-c12 override: zero minutes omitted
    let fmt_fr_c12 = NoCalendarRangeFormatter::try_new(locale!("fr-u-hc-c12").into(), fs).unwrap();
    assert_writeable_eq!(
        fmt_fr_c12.format(&time, &time_hour_diff),
        "7\u{2009}–\u{2009}8\u{202f}AM"
    );
    assert_writeable_eq!(
        fmt_fr_c12.format(&time, &time_minute_diff),
        // The range pattern takes precedence here
        "7:00\u{2009}–\u{2009}7:15\u{202f}AM"
    );
}

#[test]
fn test_date_range_ej() {
    use icu_calendar::Date;
    use icu_datetime::fieldsets;
    use icu_datetime::input::{DateTime, Time};
    use icu_datetime::range::{DateRangeFormatter, FixedCalendarDateRangeFormatter};
    use icu_locale_core::locale;
    use writeable::assert_writeable_eq;

    let start_greg = Date::try_new_gregorian(2024, 8, 9).unwrap(); // Friday
    let end_greg = Date::try_new_gregorian(2024, 8, 10).unwrap(); // Saturday

    let start = DateTime {
        date: start_greg,
        time: Time::try_new(20, 40, 0, 0).unwrap(),
    };
    let end_same_day = DateTime {
        date: start_greg,
        time: Time::try_new(21, 50, 0, 0).unwrap(),
    };
    let end_next_day = DateTime {
        date: end_greg,
        time: Time::try_new(21, 50, 0, 0).unwrap(),
    };

    let fs = fieldsets::E::short().with_time_hm();

    let fmt = FixedCalendarDateRangeFormatter::try_new(locale!("en-US").into(), fs).unwrap();
    let any_cal_fmt = DateRangeFormatter::try_new(locale!("en-US").into(), fs).unwrap();

    // Overlap patterns like `ej` (weekday + time) operate as unified date-time patterns
    // without independent date and glue separation in `DateTimeZonePatternSelectionData`.
    // When range formatting is invoked, both formatters cleanly produce the expected
    // fallback range output without field conflicts.
    //
    // Note: This behavior relies on the assumption that any locale in CLDR supporting `ej` in
    // date/time patterns also defines corresponding interval range pattern data. This invariant
    // is verified across all locales and calendars in datagen tests:
    // `icu_provider_source::datetime::range_patterns::tests`.
    assert_writeable_eq!(
        fmt.format(&start, &end_same_day),
        "Fri 8:40\u{202f}PM\u{2009}–\u{2009}Fri 9:50\u{202f}PM"
    );
    assert_writeable_eq!(
        fmt.format(&start, &end_next_day),
        "Fri 8:40\u{202f}PM\u{2009}–\u{2009}Sat 9:50\u{202f}PM"
    );

    assert_writeable_eq!(
        any_cal_fmt.format(&start, &end_same_day),
        "Fri 8:40\u{202f}PM\u{2009}–\u{2009}Fri 9:50\u{202f}PM"
    );
    assert_writeable_eq!(
        any_cal_fmt.format(&start, &end_next_day),
        "Fri 8:40\u{202f}PM\u{2009}–\u{2009}Sat 9:50\u{202f}PM"
    );
}

// Tests documenting issues when date range formatting falls back to `root` (`und`).
//
// TODO(#8359): Implement a fix and enable these tests.
//
// When a locale or calendar lacks custom interval patterns in CLDR, locale fallback walks up
// the hierarchy to `root` (`und`). CLDR's `root` defines interval patterns using English/ISO conventions
// (e.g. `y MMM d–d`, `G y-MM-dd–y-MM-dd`). This causes two major categories of problems:
//
// 1. Missing Names: The `root` range pattern often contains
//    symbols/lengths (such as `MMM` or `G`) that were not loaded by the single `DateTimeFormatter`
//    (e.g., `zh` whose single date pattern uses numeric month `M`, or `YMD::long()` which loads
//    `MMMM` but not `MMM`). This can lead to violations of assumptions.
//
// 2. Incorrect patterns: `root` patterns impose YMD order on
//    locales that use Day-Month-Year (such as German, French, Spanish). The results
//    will be incorrect, and, importantly, not consistent with the results of regular date
//    formatting, which can be confusing.

/// Chinese (zh) with `YMD::medium()`:
/// Single date pattern is "y年M月d日" (numeric month 'M').
/// Single `DateTimeFormatter` only loads numeric month data, not abbreviated month names ("MMM").
/// But range pattern falls back to `root` (`und`), which specifies "y MMM d–d".
/// When executing the `root` pattern, `FormattedSingleSide` fails with `NamesNotLoaded`.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "unexpected error in FormattedSingleSide: NamesNotLoaded")]
fn test_root_fallback_names_not_loaded_zh() {
    use icu_calendar::Date;
    use icu_datetime::fieldsets;
    use icu_datetime::input::{DateTime, Time};
    use icu_datetime::range::DateRangeFormatter;
    use icu_locale_core::locale;

    let start = DateTime {
        date: Date::try_new_gregorian(2023, 12, 22).unwrap(),
        time: Time::try_new(9, 0, 0, 0).unwrap(),
    };
    let end_day = DateTime {
        date: Date::try_new_gregorian(2023, 12, 23).unwrap(),
        time: Time::try_new(17, 0, 0, 0).unwrap(),
    };

    let fmt_zh =
        DateRangeFormatter::try_new(locale!("zh").into(), fieldsets::YMD::medium()).unwrap();
    let _ = fmt_zh.format(&start, &end_day).to_string();
}

/// Spanish with Hebrew calendar (es-u-ca-hebrew) and `YMD::long()`:
/// Single `DateTimeFormatter` for `YMD::long()` loads full month names ("MMMM"), and the
/// matched `GyMMMd` range pattern is adjusted from "MMM" to "MMMM" during datagen (#8070, #8533).
#[test]
fn test_root_fallback_names_not_loaded_es_hebrew() {
    use icu_calendar::Date;
    use icu_datetime::fieldsets;
    use icu_datetime::input::{DateTime, Time};
    use icu_datetime::range::DateRangeFormatter;
    use icu_locale_core::locale;
    use writeable::assert_writeable_eq;

    let start = DateTime {
        date: Date::try_new_gregorian(2023, 12, 22).unwrap(),
        time: Time::try_new(9, 0, 0, 0).unwrap(),
    };
    let end_day = DateTime {
        date: Date::try_new_gregorian(2023, 12, 23).unwrap(),
        time: Time::try_new(17, 0, 0, 0).unwrap(),
    };

    let fmt_es_hebrew =
        DateRangeFormatter::try_new(locale!("es-u-ca-hebrew").into(), fieldsets::YMD::long())
            .unwrap();
    assert_writeable_eq!(
        fmt_es_hebrew.format(&start, &end_day),
        "10–11 de tevet de 5784 AM"
    );
}

/// German with Buddhist calendar (de-u-ca-buddhist) and `YMD::long()`:
/// Single `DateTimeFormatter` for `YMD::long()` loads full month names ("MMMM"), and the
/// matched `GyMMMd` range pattern is adjusted from "MMM" to "MMMM" during datagen (#8070, #8533).
/// Note: the field order still comes from CLDR root fallback (#8359).
#[test]
fn test_root_fallback_names_not_loaded_de_buddhist() {
    use icu_calendar::Date;
    use icu_datetime::fieldsets;
    use icu_datetime::input::{DateTime, Time};
    use icu_datetime::range::DateRangeFormatter;
    use icu_locale_core::locale;
    use writeable::assert_writeable_eq;

    let start = DateTime {
        date: Date::try_new_gregorian(2023, 12, 22).unwrap(),
        time: Time::try_new(9, 0, 0, 0).unwrap(),
    };
    let end_day = DateTime {
        date: Date::try_new_gregorian(2023, 12, 23).unwrap(),
        time: Time::try_new(17, 0, 0, 0).unwrap(),
    };

    let fmt_de_buddhist =
        DateRangeFormatter::try_new(locale!("de-u-ca-buddhist").into(), fieldsets::YMD::long())
            .unwrap();
    assert_writeable_eq!(
        fmt_de_buddhist.format(&start, &end_day),
        "BE 2566 Dezember 22–23"
    );
}

/// Regression tests for range skeleton width adjustment (#8070) and the cases of #8533 fixed by it.
#[test]
fn test_date_range_skeleton_width_adjustments() {
    use icu_datetime::options::YearStyle;

    let start = Date::try_new_gregorian(2023, 12, 22).unwrap();
    let end_next_day = Date::try_new_gregorian(2023, 12, 23).unwrap();
    let end_prev_month = Date::try_new_gregorian(2023, 11, 22).unwrap();
    let end_next_year = Date::try_new_gregorian(2024, 1, 5).unwrap();

    // English YMD::long() (both DateRangeFormatter and FixedCalendarDateRangeFormatter)
    let fmt_en_ymd =
        DateRangeFormatter::try_new(locale!("en").into(), fieldsets::YMD::long()).unwrap();
    assert_writeable_eq!(
        fmt_en_ymd.format(&start, &end_next_day),
        "December 22\u{2009}–\u{2009}23, 2023"
    );
    assert_writeable_eq!(
        fmt_en_ymd.format(&end_prev_month, &start),
        "November 22\u{2009}–\u{2009}December 22, 2023"
    );
    assert_writeable_eq!(
        fmt_en_ymd.format(&start, &end_next_year),
        "December 22, 2023\u{2009}–\u{2009}January 5, 2024"
    );

    let fmt_en_ymd_fixed =
        FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fieldsets::YMD::long())
            .unwrap();
    assert_writeable_eq!(
        fmt_en_ymd_fixed.format(&start, &end_next_day),
        "December 22\u{2009}–\u{2009}23, 2023"
    );

    // English YMD::long() with era
    let fmt_en_ymd_era = FixedCalendarDateRangeFormatter::try_new(
        locale!("en").into(),
        fieldsets::YMD::long().with_year_style(YearStyle::WithEra),
    )
    .unwrap();
    assert_writeable_eq!(
        fmt_en_ymd_era.format(&start, &end_next_day),
        "December 22\u{2009}–\u{2009}23, 2023 AD"
    );

    // German and French YMD::long()
    let fmt_de_ymd =
        DateRangeFormatter::try_new(locale!("de").into(), fieldsets::YMD::long()).unwrap();
    assert_writeable_eq!(
        fmt_de_ymd.format(&start, &end_next_day),
        "22.–23. Dezember 2023"
    );
    assert_writeable_eq!(
        fmt_de_ymd.format(&end_prev_month, &start),
        "22. November\u{2009}–\u{2009}22. Dezember 2023"
    );
    assert_writeable_eq!(
        fmt_de_ymd.format(&start, &end_next_year),
        "22. Dezember 2023\u{2009}–\u{2009}5. Januar 2024"
    );

    let fmt_fr_ymd =
        DateRangeFormatter::try_new(locale!("fr").into(), fieldsets::YMD::long()).unwrap();
    assert_writeable_eq!(
        fmt_fr_ymd.format(&start, &end_next_day),
        "22–23 décembre 2023"
    );
    assert_writeable_eq!(
        fmt_fr_ymd.format(&end_prev_month, &start),
        "22 novembre\u{2009}–\u{2009}22 décembre 2023"
    );
    assert_writeable_eq!(
        fmt_fr_ymd.format(&start, &end_next_year),
        "22 décembre 2023\u{2009}–\u{2009}5 janvier 2024"
    );

    // Other long date fieldsets (MD, YM, YM+era, MDE, YMDE)
    let fmt_en_md =
        DateRangeFormatter::try_new(locale!("en").into(), fieldsets::MD::long()).unwrap();
    assert_writeable_eq!(
        fmt_en_md.format(&start, &end_next_day),
        "December 22\u{2009}–\u{2009}23"
    );

    let fmt_en_ym =
        FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fieldsets::YM::long())
            .unwrap();
    assert_writeable_eq!(
        fmt_en_ym.format(&end_prev_month, &start),
        "November\u{2009}–\u{2009}December 2023"
    );

    let fmt_en_ym_era = FixedCalendarDateRangeFormatter::try_new(
        locale!("en").into(),
        fieldsets::YM::long().with_year_style(YearStyle::WithEra),
    )
    .unwrap();
    assert_writeable_eq!(
        fmt_en_ym_era.format(&end_prev_month, &start),
        "November\u{2009}–\u{2009}December 2023 AD"
    );

    let fmt_en_mde =
        FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fieldsets::MDE::long())
            .unwrap();
    assert_writeable_eq!(
        fmt_en_mde.format(&start, &end_next_day),
        "Friday, December 22\u{2009}–\u{2009}Saturday, December 23"
    );

    let fmt_en_ymde =
        FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fieldsets::YMDE::long())
            .unwrap();
    assert_writeable_eq!(
        fmt_en_ymde.format(&start, &end_next_day),
        "Friday, December 22\u{2009}–\u{2009}Saturday, December 23, 2023"
    );

    // Short year width adjustment (`yy` for Auto vs `y` for Full)
    let fmt_en_ymd_short =
        FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fieldsets::YMD::short())
            .unwrap();
    assert_writeable_eq!(
        fmt_en_ymd_short.format(&start, &end_next_day),
        "12/22/23\u{2009}–\u{2009}12/23/23"
    );
    let fmt_en_ymd_short_full = FixedCalendarDateRangeFormatter::try_new(
        locale!("en").into(),
        fieldsets::YMD::short().with_year_style(YearStyle::Full),
    )
    .unwrap();
    assert_writeable_eq!(
        fmt_en_ymd_short_full.format(&start, &end_next_day),
        "12/22/2023\u{2009}–\u{2009}12/23/2023"
    );

    // Narrow era width adjustment (`GGGGG`) for Japanese calendar short date
    let fmt_en_jp_short =
        DateRangeFormatter::try_new(locale!("en-u-ca-japanese").into(), fieldsets::YMD::short())
            .unwrap();
    assert_writeable_eq!(
        fmt_en_jp_short.format(&start, &end_next_day),
        "12/22/5\u{2009}–\u{2009}12/23/5 R"
    );
}

#[test]
fn test_time_range_hour_cycle_adjustment() {
    use icu_datetime::range::NoCalendarRangeFormatter;

    let t0 = Time::try_new(0, 0, 0, 0).unwrap();
    let t1 = Time::try_new(0, 30, 0, 0).unwrap();

    // `ja-u-hc-h12` must use 1-based `h` (12:00–12:30) rather than 0-based `K` (0:00–0:30)
    // on both sides of the range pattern.
    let fmt = NoCalendarRangeFormatter::try_new(locale!("ja-u-hc-h12").into(), fieldsets::T::hm())
        .unwrap();
    assert_writeable_eq!(fmt.format(&t0, &t1), "午前12時00分～12時30分");
}

/// Regression tests verifying that range skeleton matching rejects matches with
/// missing or extra fields (#8070) rather than injecting unrequested fields (`de` -> `MEd`)
/// or dropping requested fields (`hms` -> `hm`).
#[test]
fn test_range_reject_missing_or_extra_fields() {
    use icu_datetime::range::NoCalendarRangeFormatter;

    let start_date = Date::try_new_gregorian(2023, 12, 22).unwrap(); // Friday
    let end_date = Date::try_new_gregorian(2023, 12, 23).unwrap(); // Saturday

    // `DE` (day + weekday): CLDR has no `Ed` interval pattern; must fall back to glue
    // rather than matching `MEd` and injecting a month field.
    let fmt_de_short =
        FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fieldsets::DE::short())
            .unwrap();
    assert_writeable_eq!(
        fmt_de_short.format(&start_date, &end_date),
        "22 Fri\u{2009}–\u{2009}23 Sat"
    );

    let fmt_de_long =
        FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fieldsets::DE::long())
            .unwrap();
    assert_writeable_eq!(
        fmt_de_long.format(&start_date, &end_date),
        "22 Friday\u{2009}–\u{2009}23 Saturday"
    );

    // `T::hms()`: CLDR has no `hms` interval pattern; must fall back to glue and preserve
    // seconds even when hours or minutes differ.
    let fmt_hms =
        NoCalendarRangeFormatter::try_new(locale!("en").into(), fieldsets::T::hms()).unwrap();
    let t1 = Time::try_new(9, 30, 10, 0).unwrap();
    let t2_min = Time::try_new(9, 45, 40, 0).unwrap();
    let t2_hour = Time::try_new(10, 30, 40, 0).unwrap();
    assert_writeable_eq!(
        fmt_hms.format(&t1, &t2_min),
        "9:30:10\u{202f}AM\u{2009}–\u{2009}9:45:40\u{202f}AM"
    );
    assert_writeable_eq!(
        fmt_hms.format(&t1, &t2_hour),
        "9:30:10\u{202f}AM\u{2009}–\u{2009}10:30:40\u{202f}AM"
    );
}

#[test]
fn test_root_fallback_issues_field_order() {
    use icu_calendar::Date;
    use icu_datetime::fieldsets;
    use icu_datetime::input::{DateTime, Time};
    use icu_datetime::range::DateRangeFormatter;
    use icu_locale_core::locale;
    use writeable::assert_writeable_eq;

    let start = DateTime {
        date: Date::try_new_gregorian(2023, 12, 22).unwrap(),
        time: Time::try_new(9, 0, 0, 0).unwrap(),
    };
    let end_day = DateTime {
        date: Date::try_new_gregorian(2023, 12, 23).unwrap(),
        time: Time::try_new(17, 0, 0, 0).unwrap(),
    };

    // German (de) uses Day.Month.Year order (e.g. "22.12.2023").
    // For Buddhist calendar in YMD::medium(), `de` has no custom range pattern in CLDR.
    // Falling back to `root` uses the root pattern "G y-MM-dd – y-MM-dd" (ISO order with era first).
    let fmt_de_buddhist =
        DateRangeFormatter::try_new(locale!("de-u-ca-buddhist").into(), fieldsets::YMD::medium())
            .unwrap();
    // This produces "BE 2566-12-22 – 2566-12-23" instead of German Day-first order:
    assert_writeable_eq!(
        fmt_de_buddhist.format(&start, &end_day),
        "BE 2566-12-22\u{2009}–\u{2009}2566-12-23"
    );

    // Hebrew calendar in German:
    let fmt_de_hebrew =
        DateRangeFormatter::try_new(locale!("de-u-ca-hebrew").into(), fieldsets::YMD::medium())
            .unwrap();
    // This produces "AM 5784-04-10 – 5784-04-11" instead of German Day-first order:
    assert_writeable_eq!(
        fmt_de_hebrew.format(&start, &end_day),
        "AM 5784-04-10\u{2009}–\u{2009}5784-04-11"
    );
}
#[test]
fn test_date_range_parts() {
    assert_eq!(datetime_parts::RANGE_START.category, "datetimeRange");
    assert_eq!(datetime_parts::RANGE_START.value, "start");
    assert_eq!(datetime_parts::RANGE_END.category, "datetimeRange");
    assert_eq!(datetime_parts::RANGE_END.value, "end");
    assert_eq!(datetime_parts::YEAR.category, "datetime");

    let start = DateTime {
        date: Date::try_new_gregorian(2023, 12, 22).unwrap(),
        time: Time::try_new(9, 0, 0, 0).unwrap(),
    };
    let end_same_day = DateTime {
        date: Date::try_new_gregorian(2023, 12, 22).unwrap(),
        time: Time::try_new(17, 0, 0, 0).unwrap(),
    };
    let end_next_day = DateTime {
        date: Date::try_new_gregorian(2023, 12, 23).unwrap(),
        time: Time::try_new(17, 0, 0, 0).unwrap(),
    };

    {
        let fmt = FixedCalendarDateRangeFormatter::try_new(
            locale!("en").into(),
            fieldsets::YMD::medium(),
        )
        .unwrap();

        // Same day: no parts annotations since everything is shared.
        assert_writeable_parts_eq!(
            fmt.format(&start, &end_same_day),
            "Dec 22, 2023",
            [
                (0, 3, datetime_parts::MONTH),
                (4, 6, decimal_parts::INTEGER),
                (4, 6, datetime_parts::DAY),
                (8, 12, decimal_parts::INTEGER),
                (8, 12, datetime_parts::YEAR),
            ]
        );

        // TODO: this should only mark "22" and "23" as not shared,
        // but might need to modify split_on_repeated_field to return
        // the specific fields that are duplicated.
        assert_writeable_parts_eq!(
            fmt.format(&start, &end_next_day),
            "Dec 22\u{2009}–\u{2009}23, 2023",
            [
                (0, 15, datetime_parts::RANGE_START),
                (0, 3, datetime_parts::MONTH),
                (4, 6, decimal_parts::INTEGER),
                (4, 6, datetime_parts::DAY),
                (15, 23, datetime_parts::RANGE_END),
                (15, 17, decimal_parts::INTEGER),
                (15, 17, datetime_parts::DAY),
                (19, 23, decimal_parts::INTEGER),
                (19, 23, datetime_parts::YEAR),
            ]
        );
    }

    {
        let fmt_hm = FixedCalendarDateRangeFormatter::try_new(
            locale!("en").into(),
            fieldsets::YMD::medium().with_time_hm(),
        )
        .unwrap();

        // Same day, different time: only time differs.
        // Date part is shared, time part is not shared.
        assert_writeable_parts_eq!(
            fmt_hm.format(&start, &end_same_day),
            "Dec 22, 2023, 9:00\u{202f}AM\u{2009}–\u{2009}5:00\u{202f}PM",
            [
                (0, 3, datetime_parts::MONTH),
                (4, 6, decimal_parts::INTEGER),
                (4, 6, datetime_parts::DAY),
                (8, 12, decimal_parts::INTEGER),
                (8, 12, datetime_parts::YEAR),
                (14, 23, datetime_parts::RANGE_START),
                (14, 15, decimal_parts::INTEGER),
                (14, 15, datetime_parts::HOUR),
                (16, 18, decimal_parts::INTEGER),
                (16, 18, datetime_parts::MINUTE),
                (21, 23, datetime_parts::DAY_PERIOD),
                (32, 41, datetime_parts::RANGE_END),
                (32, 33, decimal_parts::INTEGER),
                (32, 33, datetime_parts::HOUR),
                (34, 36, decimal_parts::INTEGER),
                (34, 36, datetime_parts::MINUTE),
                (39, 41, datetime_parts::DAY_PERIOD)
            ]
        );

        let fmt = FixedCalendarDateRangeFormatter::try_new(
            locale!("en").into(),
            fieldsets::YMDT::medium(),
        )
        .unwrap();

        // Different day, different time: date differs.
        // Only the range separator is shared.
        assert_writeable_parts_eq!(
            fmt.format(&start, &end_next_day),
            "Dec 22, 2023, 9:00:00\u{202f}AM\u{2009}–\u{2009}Dec 23, 2023, 5:00:00\u{202f}PM",
            [
                (0, 26, datetime_parts::RANGE_START),
                (0, 3, datetime_parts::MONTH),
                (4, 6, decimal_parts::INTEGER),
                (4, 6, datetime_parts::DAY),
                (8, 12, decimal_parts::INTEGER),
                (8, 12, datetime_parts::YEAR),
                (14, 15, decimal_parts::INTEGER),
                (14, 15, datetime_parts::HOUR),
                (16, 18, decimal_parts::INTEGER),
                (16, 18, datetime_parts::MINUTE),
                (19, 21, decimal_parts::INTEGER),
                (19, 21, datetime_parts::SECOND),
                (24, 26, datetime_parts::DAY_PERIOD),
                (35, 61, datetime_parts::RANGE_END),
                (35, 38, datetime_parts::MONTH),
                (39, 41, decimal_parts::INTEGER),
                (39, 41, datetime_parts::DAY),
                (43, 47, decimal_parts::INTEGER),
                (43, 47, datetime_parts::YEAR),
                (49, 50, decimal_parts::INTEGER),
                (49, 50, datetime_parts::HOUR),
                (51, 53, decimal_parts::INTEGER),
                (51, 53, datetime_parts::MINUTE),
                (54, 56, decimal_parts::INTEGER),
                (54, 56, datetime_parts::SECOND),
                (59, 61, datetime_parts::DAY_PERIOD)
            ]
        );
    }
}

/// Tests for CLDR Step 5 behavior:
/// "If a match is found from previous steps, compute the calendar field with the greatest
/// difference between start and end datetime. If there is no difference among any of the
/// fields in the pattern, format as a single date using availableFormats, and return."
#[test]
fn test_step_5_single_date_fallback() {
    use icu_calendar::Date;
    use icu_datetime::fieldsets;
    use icu_datetime::input::{DateTime, Time};
    use icu_datetime::options::TimePrecision;
    use icu_datetime::range::{FixedCalendarDateRangeFormatter, NoCalendarRangeFormatter};
    use icu_locale_core::locale;
    use writeable::assert_writeable_eq;

    // 1. Time range with minutes precision (T::hm()):
    // Differences in seconds (smaller than pattern precision) should format as single time.
    let fmt_t_hm =
        NoCalendarRangeFormatter::try_new(locale!("en").into(), fieldsets::T::hm()).unwrap();
    let t_930_10 = Time::try_new(9, 30, 10, 0).unwrap();
    let t_930_40 = Time::try_new(9, 30, 40, 0).unwrap();
    assert_writeable_eq!(fmt_t_hm.format(&t_930_10, &t_930_40), "9:30\u{202f}AM");

    // When minutes differ, it formats as a range.
    let t_945 = Time::try_new(9, 45, 0, 0).unwrap();
    assert_writeable_eq!(
        fmt_t_hm.format(&t_930_10, &t_945),
        "9:30\u{2009}–\u{2009}9:45\u{202f}AM"
    );

    // In contrast, when seconds ARE in the pattern (T::hms()), seconds diff should fall back
    // to the range pattern (gluing formatted sides) since seconds differ on screen.
    let fmt_t_hms =
        NoCalendarRangeFormatter::try_new(locale!("en").into(), fieldsets::T::hms()).unwrap();
    assert_writeable_eq!(
        fmt_t_hms.format(&t_930_10, &t_930_40),
        "9:30:10\u{202f}AM\u{2009}–\u{2009}9:30:40\u{202f}AM"
    );

    // 2. Time range with hour precision (T hour-only):
    // Differences in minutes should format as single time.
    let fmt_t_h = NoCalendarRangeFormatter::try_new(
        locale!("en").into(),
        fieldsets::T::short().with_time_precision(TimePrecision::Hour),
    )
    .unwrap();
    let t_14_10 = Time::try_new(14, 10, 0, 0).unwrap();
    let t_14_40 = Time::try_new(14, 40, 0, 0).unwrap();
    assert_writeable_eq!(fmt_t_h.format(&t_14_10, &t_14_40), "2\u{202f}PM");

    // When hours differ, it formats as a range.
    let t_16_40 = Time::try_new(16, 40, 0, 0).unwrap();
    assert_writeable_eq!(
        fmt_t_h.format(&t_14_10, &t_16_40),
        "2\u{2009}–\u{2009}4\u{202f}PM"
    );

    // 3. Date range with Year and Month (YM):
    // Differences in day should format as a single month.
    let fmt_ym =
        FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fieldsets::YM::medium())
            .unwrap();
    let d_2023_12_01 = Date::try_new_gregorian(2023, 12, 1).unwrap();
    let d_2023_12_15 = Date::try_new_gregorian(2023, 12, 15).unwrap();
    assert_writeable_eq!(fmt_ym.format(&d_2023_12_01, &d_2023_12_15), "Dec 2023");

    // When months differ, it formats as a range.
    let d_2023_05_01 = Date::try_new_gregorian(2023, 5, 1).unwrap();
    assert_writeable_eq!(
        fmt_ym.format(&d_2023_05_01, &d_2023_12_01),
        "May\u{2009}–\u{2009}Dec 2023"
    );

    // 4. Date range with Year only (Y):
    // Differences in month and day should format as a single year.
    let fmt_y =
        FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fieldsets::Y::medium())
            .unwrap();
    assert_writeable_eq!(fmt_y.format(&d_2023_05_01, &d_2023_12_15), "2023");

    // When years differ, it formats as a range.
    let d_2025_05_01 = Date::try_new_gregorian(2025, 5, 1).unwrap();
    assert_writeable_eq!(
        fmt_y.format(&d_2023_05_01, &d_2025_05_01),
        "2023\u{2009}–\u{2009}2025"
    );

    // 5. Mixed date-time range (YMDT):
    // With minutes time precision, differences in seconds format as a single datetime.
    let fmt_ymdt_hm = FixedCalendarDateRangeFormatter::try_new(
        locale!("en").into(),
        fieldsets::YMD::medium().with_time_hm(),
    )
    .unwrap();
    let dt_1 = DateTime {
        date: d_2023_12_01,
        time: t_930_10,
    };
    let dt_2 = DateTime {
        date: d_2023_12_01,
        time: t_930_40,
    };
    assert_writeable_eq!(
        fmt_ymdt_hm.format(&dt_1, &dt_2),
        "Dec 1, 2023, 9:30\u{202f}AM"
    );

    // When hours differ on the same day, formats time range.
    let dt_3 = DateTime {
        date: d_2023_12_01,
        time: Time::try_new(17, 30, 0, 0).unwrap(),
    };
    assert_writeable_eq!(
        fmt_ymdt_hm.format(&dt_1, &dt_3),
        "Dec 1, 2023, 9:30\u{202f}AM\u{2009}–\u{2009}5:30\u{202f}PM"
    );
}
