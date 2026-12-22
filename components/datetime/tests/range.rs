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

    // 3. Date and Time range (YMDT medium)
    {
        let fmt = FixedCalendarDateRangeFormatter::try_new(
            locale!("en").into(),
            fieldsets::YMDT::medium(),
        )
        .unwrap();

        // Same day, different time: only time differs.
        // Case 3: Mixed range, only time differs. Date formatted once, glued to time range.
        assert_writeable_eq!(
            fmt.format(&start, &end_same_day),
            "Dec 22, 2023, 9:00\u{202f}AM\u{2009}–\u{2009}5:00\u{202f}PM"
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

/// Verifies that date range variant selection inspects both endpoints (for both
/// range patterns and fallback formatting) so an out-of-century or out-of-era
/// endpoint is not truncated or missing its era.
#[test]
fn test_date_range_end_date_variant() {
    use icu_datetime::options::YearStyle;

    let fmt_en_ymd_short =
        FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fieldsets::YMD::short())
            .unwrap();
    let fmt_en_ymd_medium =
        FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fieldsets::YMD::medium())
            .unwrap();
    let fmt_en_ymd_short_no_era = FixedCalendarDateRangeFormatter::try_new(
        locale!("en").into(),
        fieldsets::YMD::short().with_year_style(YearStyle::NoEra),
    )
    .unwrap();
    let fmt_en_ymdt_short = FixedCalendarDateRangeFormatter::try_new(
        locale!("en").into(),
        fieldsets::YMD::short().with_time_hm(),
    )
    .unwrap();

    let y2025 = Date::try_new_gregorian(2025, 1, 1).unwrap();
    let y2055 = Date::try_new_gregorian(2055, 1, 1).unwrap();
    let y2125 = Date::try_new_gregorian(2125, 1, 1).unwrap();
    let y1940 = Date::try_new_gregorian(1940, 1, 1).unwrap();
    let y0900 = Date::try_new_gregorian(900, 1, 1).unwrap();
    let y_bc100 = Date::try_new_gregorian(-99, 1, 1).unwrap();

    assert_writeable_eq!(
        fmt_en_ymd_short.format(&y2025, &y2055),
        "1/1/2025\u{2009}–\u{2009}1/1/2055"
    );
    assert_writeable_eq!(
        fmt_en_ymd_short.format(&y2025, &y2125),
        "1/1/2025\u{2009}–\u{2009}1/1/2125"
    );
    assert_writeable_eq!(
        fmt_en_ymd_short.format(&y1940, &y0900),
        "1/1/1940\u{2009}–\u{2009}1/1/900 AD"
    );
    assert_writeable_eq!(
        fmt_en_ymd_medium.format(&y1940, &y0900),
        "Jan 1, 1940\u{2009}–\u{2009}Jan 1, 900 AD"
    );
    // Standard vs. Variant1 (same era and Difference::Era)
    assert_writeable_eq!(
        fmt_en_ymd_short.format(&y2025, &y0900),
        "1/1/2025\u{2009}–\u{2009}1/1/900 AD"
    );
    assert_writeable_eq!(
        fmt_en_ymd_medium.format(&y2025, &y0900),
        "Jan 1, 2025\u{2009}–\u{2009}Jan 1, 900 AD"
    );
    assert_writeable_eq!(
        fmt_en_ymd_short.format(&y2025, &y_bc100),
        "1/1/2025 AD\u{2009}–\u{2009}1/1/100 BC"
    );
    assert_writeable_eq!(
        fmt_en_ymd_medium.format(&y2025, &y_bc100),
        "Jan 1, 2025 AD\u{2009}–\u{2009}Jan 1, 100 BC"
    );
    // YearStyle::NoEra never leaks an era, and uses full years on both sides in fallback
    assert_writeable_eq!(
        fmt_en_ymd_short_no_era.format(&y1940, &y0900),
        "1/1/1940\u{2009}–\u{2009}1/1/900"
    );
    assert_writeable_eq!(
        fmt_en_ymd_short_no_era.format(&y_bc100, &y2025),
        "1/1/100\u{2009}–\u{2009}1/1/2025"
    );
    assert_writeable_eq!(
        fmt_en_ymd_short_no_era.format(&y2025, &y_bc100),
        "1/1/2025\u{2009}–\u{2009}1/1/100"
    );

    // Fallback formatting (mixed date+time with date diff) also shares the stricter date variant
    let t = Time::try_new(9, 0, 0, 0).unwrap();
    let dt = |date| DateTime { date, time: t };
    assert_writeable_eq!(
        fmt_en_ymdt_short.format(&dt(y2025), &dt(y2055)),
        "1/1/2025, 9:00\u{202f}AM\u{2009}–\u{2009}1/1/2055, 9:00\u{202f}AM"
    );
    assert_writeable_eq!(
        fmt_en_ymdt_short.format(&dt(y2025), &dt(y2125)),
        "1/1/2025, 9:00\u{202f}AM\u{2009}–\u{2009}1/1/2125, 9:00\u{202f}AM"
    );
    assert_writeable_eq!(
        fmt_en_ymdt_short.format(&dt(y_bc100), &dt(y2025)),
        "1/1/100 BC, 9:00\u{202f}AM\u{2009}–\u{2009}1/1/2025 AD, 9:00\u{202f}AM"
    );
    assert_writeable_eq!(
        fmt_en_ymdt_short.format(&dt(y2025), &dt(y_bc100)),
        "1/1/2025 AD, 9:00\u{202f}AM\u{2009}–\u{2009}1/1/100 BC, 9:00\u{202f}AM"
    );
    assert_writeable_eq!(
        fmt_en_ymdt_short.format(&dt(y1940), &dt(y0900)),
        "1/1/1940 AD, 9:00\u{202f}AM\u{2009}–\u{2009}1/1/900 AD, 9:00\u{202f}AM"
    );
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

#[test]
fn test_date_range_weekday() {
    use icu_calendar::types::Weekday;
    use icu_time::ZonedDateTime;
    use icu_time::zone::{TimeZone, UtcOffset};

    let friday = Date::try_new_gregorian(2024, 8, 9).unwrap();
    let saturday = Date::try_new_gregorian(2024, 8, 10).unwrap();
    let next_friday = Date::try_new_gregorian(2024, 8, 16).unwrap();

    // 1. Standalone fieldsets::E (medium & long, FixedCalendar & AnyCalendar, Date & Weekday)
    {
        let fmt_med = FixedCalendarDateRangeFormatter::try_new(
            locale!("en-US").into(),
            fieldsets::E::medium(),
        )
        .unwrap();
        let any_fmt_med =
            DateRangeFormatter::try_new(locale!("en-US").into(), fieldsets::E::medium()).unwrap();

        assert_writeable_eq!(
            fmt_med.format(&friday, &saturday),
            "Fri\u{2009}–\u{2009}Sat"
        );
        assert_writeable_eq!(
            any_fmt_med.format(&friday, &saturday),
            "Fri\u{2009}–\u{2009}Sat"
        );
        assert_writeable_eq!(fmt_med.format(&friday, &friday), "Fri");
        assert_writeable_eq!(any_fmt_med.format(&friday, &friday), "Fri");
        assert_writeable_eq!(fmt_med.format(&friday, &next_friday), "Fri");
        assert_writeable_eq!(any_fmt_med.format(&friday, &next_friday), "Fri");
        assert_writeable_eq!(
            fmt_med.format(&Weekday::Friday, &Weekday::Saturday),
            "Fri\u{2009}–\u{2009}Sat"
        );
        assert_writeable_eq!(fmt_med.format(&Weekday::Friday, &Weekday::Friday), "Fri");
        assert_writeable_eq!(
            any_fmt_med.format(&Weekday::Friday, &Weekday::Saturday),
            "Fri\u{2009}–\u{2009}Sat"
        );
        assert_writeable_eq!(
            any_fmt_med.format(&Weekday::Friday, &Weekday::Friday),
            "Fri"
        );

        let fmt_long =
            FixedCalendarDateRangeFormatter::try_new(locale!("en-US").into(), fieldsets::E::long())
                .unwrap();
        let any_fmt_long =
            DateRangeFormatter::try_new(locale!("en-US").into(), fieldsets::E::long()).unwrap();

        assert_writeable_eq!(
            fmt_long.format(&friday, &saturday),
            "Friday\u{2009}–\u{2009}Saturday"
        );
        assert_writeable_eq!(
            any_fmt_long.format(&friday, &saturday),
            "Friday\u{2009}–\u{2009}Saturday"
        );
        assert_writeable_eq!(fmt_long.format(&friday, &friday), "Friday");
        assert_writeable_eq!(any_fmt_long.format(&friday, &friday), "Friday");
    }

    let fri_2040 = DateTime {
        date: friday,
        time: Time::try_new(20, 40, 0, 0).unwrap(),
    };
    let fri_2150 = DateTime {
        date: friday,
        time: Time::try_new(21, 50, 0, 0).unwrap(),
    };
    let sat_2040 = DateTime {
        date: saturday,
        time: Time::try_new(20, 40, 0, 0).unwrap(),
    };
    let sat_2150 = DateTime {
        date: saturday,
        time: Time::try_new(21, 50, 0, 0).unwrap(),
    };

    // 2. Overlap fieldsets::ET (en-US)
    {
        let fs = fieldsets::E::short().with_time_hm();
        let fmt = FixedCalendarDateRangeFormatter::try_new(locale!("en-US").into(), fs).unwrap();
        let any_fmt = DateRangeFormatter::try_new(locale!("en-US").into(), fs).unwrap();

        assert_writeable_eq!(
            fmt.format(&fri_2040, &sat_2040),
            "Fri 8:40\u{202f}PM\u{2009}–\u{2009}Sat 8:40\u{202f}PM"
        );
        assert_writeable_eq!(
            any_fmt.format(&fri_2040, &sat_2040),
            "Fri 8:40\u{202f}PM\u{2009}–\u{2009}Sat 8:40\u{202f}PM"
        );
        assert_writeable_eq!(fmt.format(&fri_2040, &fri_2040), "Fri 8:40\u{202f}PM");
        assert_writeable_eq!(any_fmt.format(&fri_2040, &fri_2040), "Fri 8:40\u{202f}PM");
    }

    // 3. Glued fieldsets::ET (en-US-u-hc-h23)
    {
        let fs = fieldsets::E::short().with_time_hm();
        let fmt =
            FixedCalendarDateRangeFormatter::try_new(locale!("en-US-u-hc-h23").into(), fs).unwrap();
        let any_fmt = DateRangeFormatter::try_new(locale!("en-US-u-hc-h23").into(), fs).unwrap();

        assert_writeable_eq!(fmt.format(&fri_2040, &fri_2040), "Fri, 20:40");
        assert_writeable_eq!(
            fmt.format(&fri_2040, &fri_2150),
            "Fri, 20:40\u{2009}–\u{2009}21:50"
        );
        assert_writeable_eq!(
            fmt.format(&fri_2040, &sat_2040),
            "Fri, 20:40\u{2009}–\u{2009}Sat, 20:40"
        );
        assert_writeable_eq!(
            fmt.format(&fri_2040, &sat_2150),
            "Fri, 20:40\u{2009}–\u{2009}Sat, 21:50"
        );

        assert_writeable_eq!(any_fmt.format(&fri_2040, &fri_2040), "Fri, 20:40");
        assert_writeable_eq!(
            any_fmt.format(&fri_2040, &fri_2150),
            "Fri, 20:40\u{2009}–\u{2009}21:50"
        );
        assert_writeable_eq!(
            any_fmt.format(&fri_2040, &sat_2040),
            "Fri, 20:40\u{2009}–\u{2009}Sat, 20:40"
        );
        assert_writeable_eq!(
            any_fmt.format(&fri_2040, &sat_2150),
            "Fri, 20:40\u{2009}–\u{2009}Sat, 21:50"
        );
    }

    // 4. Zone combos: Combo<E, Zone> and Combo<ET, Zone>
    {
        let zone = TimeZone::from_iana_id("Europe/Paris")
            .with_offset(Some(UtcOffset::try_from_seconds(3600).unwrap()));
        let z_fri_2040 = ZonedDateTime {
            date: fri_2040.date,
            time: fri_2040.time,
            zone,
        };
        let z_sat_2040 = ZonedDateTime {
            date: sat_2040.date,
            time: sat_2040.time,
            zone,
        };
        let z_sat_2150 = ZonedDateTime {
            date: sat_2150.date,
            time: sat_2150.time,
            zone,
        };

        let fmt_ez = FixedCalendarDateRangeFormatter::try_new(
            locale!("en-US").into(),
            fieldsets::E::medium().with_zone(fieldsets::zone::LocalizedOffsetShort),
        )
        .unwrap();
        assert_writeable_eq!(
            fmt_ez.format(&z_fri_2040, &z_sat_2040),
            "Fri GMT+1\u{2009}–\u{2009}Sat GMT+1"
        );
        assert_writeable_eq!(fmt_ez.format(&z_fri_2040, &z_fri_2040), "Fri GMT+1");

        let fmt_etz = FixedCalendarDateRangeFormatter::try_new(
            locale!("en-US").into(),
            fieldsets::E::medium()
                .with_time_hm()
                .with_zone(fieldsets::zone::LocalizedOffsetShort),
        )
        .unwrap();
        assert_writeable_eq!(
            fmt_etz.format(&z_fri_2040, &z_sat_2040),
            "Fri, 8:40\u{202f}PM GMT+1\u{2009}–\u{2009}Sat, 8:40\u{202f}PM GMT+1"
        );
        assert_writeable_eq!(
            fmt_etz.format(&z_fri_2040, &z_sat_2150),
            "Fri, 8:40\u{202f}PM GMT+1\u{2009}–\u{2009}Sat, 9:50\u{202f}PM GMT+1"
        );
        assert_writeable_eq!(
            fmt_etz.format(&z_fri_2040, &z_fri_2040),
            "Fri, 8:40\u{202f}PM GMT+1"
        );
    }

    // 5. Same month and day-of-month, different weekday (MDE)
    {
        let fri_aug_9_2024 = Date::try_new_gregorian(2024, 8, 9).unwrap();
        let sat_aug_9_2025 = Date::try_new_gregorian(2025, 8, 9).unwrap();
        let fmt_mde = FixedCalendarDateRangeFormatter::try_new(
            locale!("en-US").into(),
            fieldsets::MDE::medium(),
        )
        .unwrap();
        assert_writeable_eq!(
            fmt_mde.format(&fri_aug_9_2024, &sat_aug_9_2025),
            "Fri, Aug 9\u{2009}–\u{2009}Sat, Aug 9"
        );
    }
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
//    (e.g., `zh` whose single date pattern uses numeric month `M`). This can lead to violations
//    of assumptions.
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
fn test_date_range_long_month_es_hebrew() {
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
fn test_root_fallback_de_buddhist_long() {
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

    // Chinese calendar (era-less cyclic year): YearStyle::Auto, Full, and WithEra
    // all widen `MMM` -> `MMMM` consistently with single `YMD::long()`.
    for year_style in [YearStyle::Auto, YearStyle::Full, YearStyle::WithEra] {
        let fmt_en_cn = DateRangeFormatter::try_new(
            locale!("en-u-ca-chinese").into(),
            fieldsets::YMD::long().with_year_style(year_style),
        )
        .unwrap();
        assert_writeable_eq!(
            fmt_en_cn.format(&start, &end_next_day),
            "Eleventh Month 10\u{2009}–\u{2009}11, gui-mao"
        );
    }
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
        let fmt = FixedCalendarDateRangeFormatter::try_new(
            locale!("en").into(),
            fieldsets::YMDT::medium(),
        )
        .unwrap();

        // Same day, different time: only time differs.
        // Date part is shared, time part is not shared.
        assert_writeable_parts_eq!(
            fmt.format(&start, &end_same_day),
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

/// Regression tests for collapsing ranges that differ only in undisplayed subsecond digits
/// (e.g. test262 `intl402/DateTimeFormat/prototype/formatRange/date-same-returns-single-date.js`
/// and `formatRangeToParts/date-same-returns-single-date.js`).
#[test]
fn test_step_5_subsecond_collapse() {
    use icu_calendar::Gregorian;
    use icu_datetime::options::SubsecondDigits;
    use icu_datetime::range::NoCalendarRangeFormatter;

    #[track_caller]
    fn check_time(fs: fieldsets::T, start: Time, end: Time, expected: &str) {
        let fmt = NoCalendarRangeFormatter::try_new(locale!("en").into(), fs).unwrap();
        assert_writeable_eq!(fmt.format(&start, &end), expected);
    }

    #[track_caller]
    fn check_ymdt(
        fs: fieldsets::YMDT,
        start: &DateTime<Gregorian>,
        end: &DateTime<Gregorian>,
        expected: &str,
    ) {
        let fmt = FixedCalendarDateRangeFormatter::try_new(locale!("en").into(), fs).unwrap();
        assert_writeable_eq!(fmt.format(start, end), expected);
    }

    let date = Date::try_new_gregorian(2019, 8, 10).unwrap();
    let t_234 = Time::try_new(1, 2, 3, 234_000_000).unwrap();
    let t_235 = Time::try_new(1, 2, 3, 235_000_000).unwrap();
    let dt_234 = DateTime { date, time: t_234 };
    let dt_235 = DateTime { date, time: t_235 };

    // 1. TimePrecision::Second collapses when only subseconds differ (no RANGE_START/RANGE_END parts).
    let fmt_t_hms =
        NoCalendarRangeFormatter::try_new(locale!("en").into(), fieldsets::T::hms()).unwrap();
    assert_writeable_parts_eq!(
        fmt_t_hms.format(&t_234, &t_235),
        "1:02:03\u{202f}AM",
        [
            (0, 1, decimal_parts::INTEGER),
            (0, 1, datetime_parts::HOUR),
            (2, 4, decimal_parts::INTEGER),
            (2, 4, datetime_parts::MINUTE),
            (5, 7, decimal_parts::INTEGER),
            (5, 7, datetime_parts::SECOND),
            (10, 12, datetime_parts::DAY_PERIOD),
        ]
    );

    check_ymdt(
        fieldsets::YMD::medium().with_time_hms(),
        &dt_234,
        &dt_235,
        "Aug 10, 2019, 1:02:03\u{202f}AM",
    );

    // 2. TimePrecision::Subsecond collapses when differing digits are truncated away,
    // and formats as a range once displayed digits differ.
    check_time(
        fieldsets::T::hmss(SubsecondDigits::S1),
        t_234,
        t_235,
        "1:02:03.2\u{202f}AM",
    );
    check_time(
        fieldsets::T::hmss(SubsecondDigits::S2),
        t_234,
        t_235,
        "1:02:03.23\u{202f}AM",
    );
    check_time(
        fieldsets::T::hmss(SubsecondDigits::S3),
        t_234,
        t_235,
        "1:02:03.234\u{202f}AM\u{2009}–\u{2009}1:02:03.235\u{202f}AM",
    );
    check_time(
        fieldsets::T::hmss(SubsecondDigits::S4),
        t_234,
        t_235,
        "1:02:03.2340\u{202f}AM\u{2009}–\u{2009}1:02:03.2350\u{202f}AM",
    );

    // 3. Truncation boundary (.199_999_999 vs .200_000_000): differs at S1, collapses at Second.
    let t_199 = Time::try_new(1, 2, 3, 199_999_999).unwrap();
    let t_200 = Time::try_new(1, 2, 3, 200_000_000).unwrap();
    check_time(fieldsets::T::hms(), t_199, t_200, "1:02:03\u{202f}AM");
    check_time(
        fieldsets::T::hmss(SubsecondDigits::S1),
        t_199,
        t_200,
        "1:02:03.1\u{202f}AM\u{2009}–\u{2009}1:02:03.2\u{202f}AM",
    );

    // 4. Nanosecond boundary (0 vs 1 ns): collapses at S8, formats as range at S9.
    let t_0ns = Time::try_new(1, 2, 3, 0).unwrap();
    let t_1ns = Time::try_new(1, 2, 3, 1).unwrap();
    check_time(
        fieldsets::T::hmss(SubsecondDigits::S8),
        t_0ns,
        t_1ns,
        "1:02:03.00000000\u{202f}AM",
    );
    check_time(
        fieldsets::T::hmss(SubsecondDigits::S9),
        t_0ns,
        t_1ns,
        "1:02:03.000000000\u{202f}AM\u{2009}–\u{2009}1:02:03.000000001\u{202f}AM",
    );

    // 5. Mixed YMDT with subseconds.
    check_ymdt(
        fieldsets::YMD::medium().with_time_hmss(SubsecondDigits::S2),
        &dt_234,
        &dt_235,
        "Aug 10, 2019, 1:02:03.23\u{202f}AM",
    );
    check_ymdt(
        fieldsets::YMD::medium().with_time_hmss(SubsecondDigits::S3),
        &dt_234,
        &dt_235,
        "Aug 10, 2019, 1:02:03.234\u{202f}AM\u{2009}–\u{2009}Aug 10, 2019, 1:02:03.235\u{202f}AM",
    );
}

/// Regression test for <https://github.com/unicode-org/icu4x/issues/8816>
/// and <https://unicode-org.atlassian.net/browse/CLDR-19873>:
/// Konkani (`kok`) non-Gregorian interval patterns (`GyMd[G]` and `GyMEd[d]`)
/// use week-based year `Y` in CLDR 49; datagen normalizes `Y` to `y`.
#[test]
fn test_week_year_cldr_19873_range_regression() {
    use icu_datetime::options::YearStyle;

    // GyMd[G]: `d-M-y GGGGG – d-M-Y GGGGG` -> symmetric `d-M-y GGGGG – d-M-y GGGGG`
    let heisei_end = Date::try_new_gregorian(2019, 4, 30).unwrap();
    let reiwa_start = Date::try_new_gregorian(2019, 5, 1).unwrap();
    let fmt_ymd = DateRangeFormatter::try_new(
        locale!("kok-u-ca-japanese").into(),
        fieldsets::YMD::short().with_year_style(YearStyle::WithEra),
    )
    .unwrap();
    let era_range = fmt_ymd.format(&heisei_end, &reiwa_start);
    assert_writeable_eq!(era_range, "30-4-31 H\u{2009}–\u{2009}1-5-1 R");

    // GyMEd[d]: `E, d-M-Y GGGGG – E-d-M-y` -> `E, d-M-y GGGGG – E-d-M-y`
    let day_start = Date::try_new_gregorian(2025, 6, 8).unwrap();
    let day_end = Date::try_new_gregorian(2025, 6, 9).unwrap();
    let fmt_ymde = DateRangeFormatter::try_new(
        locale!("kok-u-ca-japanese").into(),
        fieldsets::YMDE::short().with_year_style(YearStyle::WithEra),
    )
    .unwrap();
    let day_range = fmt_ymde.format(&day_start, &day_end);
    assert_writeable_eq!(day_range, "आयतार, 8-6-7 R – सोमार-9-6-7");
}

#[test]
fn test_narrow_weekday_range() {
    let friday = Date::try_new_gregorian(2024, 8, 9).unwrap();

    // Standalone E::short() formats narrow weekday.
    let fmt_e_en =
        FixedCalendarDateRangeFormatter::try_new(locale!("en-US").into(), fieldsets::E::short())
            .unwrap();
    assert_writeable_eq!(fmt_e_en.format(&friday, &friday), "F");

    let fmt_e_zh =
        DateRangeFormatter::try_new(locale!("zh").into(), fieldsets::E::short()).unwrap();
    assert_writeable_eq!(fmt_e_zh.format(&friday, &friday), "五");

    // Glued ET::short() with custom hour cycle uses abbreviated weekdays (from Medium),
    // not narrow, in both single-datetime and TimeRangeMixed paths.
    let start = DateTime {
        date: friday,
        time: Time::try_new(20, 40, 0, 0).unwrap(),
    };
    let end_same_day = DateTime {
        date: friday,
        time: Time::try_new(21, 50, 0, 0).unwrap(),
    };
    let fmt_et_en_h23 = FixedCalendarDateRangeFormatter::try_new(
        locale!("en-US-u-hc-h23").into(),
        fieldsets::E::short().with_time_hm(),
    )
    .unwrap();
    assert_writeable_eq!(fmt_et_en_h23.format(&start, &start), "Fri, 20:40");
    assert_writeable_eq!(
        fmt_et_en_h23.format(&start, &end_same_day),
        "Fri, 20:40\u{2009}–\u{2009}21:50"
    );

    let fmt_et_fr_h23 = FixedCalendarDateRangeFormatter::try_new(
        locale!("fr-u-hc-h23").into(),
        fieldsets::E::short().with_time_hm(),
    )
    .unwrap();
    assert_writeable_eq!(fmt_et_fr_h23.format(&start, &start), "ven. 20:40");
    assert_writeable_eq!(
        fmt_et_fr_h23.format(&start, &end_same_day),
        "ven. 20:40\u{2009}–\u{2009}21:50"
    );
}

#[test]
fn test_time_range_hour_cycle_adjustment() {
    use icu_datetime::options::TimePrecision;
    use icu_datetime::range::NoCalendarRangeFormatter;

    let t0 = Time::try_new(0, 0, 0, 0).unwrap();
    let t1 = Time::try_new(0, 30, 0, 0).unwrap();
    let t2 = Time::try_new(1, 0, 0, 0).unwrap();
    let t_noon = Time::try_new(12, 0, 0, 0).unwrap();

    // `ja-u-hc-h12` must use 1-based `h` (12:00–12:30 / 12–1) rather than 0-based `K`
    // on both sides of the range pattern (FullRange and Symmetric).
    let fmt_ja_h12 =
        NoCalendarRangeFormatter::try_new(locale!("ja-u-hc-h12").into(), fieldsets::T::hm())
            .unwrap();
    assert_writeable_eq!(fmt_ja_h12.format(&t0, &t1), "午前12時00分～12時30分");
    assert_writeable_eq!(
        fmt_ja_h12.format(&t0, &t_noon),
        "午前12時00分～午後12時00分"
    );

    let fmt_ja_h12_hour = NoCalendarRangeFormatter::try_new(
        locale!("ja-u-hc-h12").into(),
        fieldsets::T::medium().with_time_precision(TimePrecision::Hour),
    )
    .unwrap();
    assert_writeable_eq!(fmt_ja_h12_hour.format(&t0, &t2), "午前12時～1時");

    // `ja-u-hc-h11`, `ja-JP-u-hc-c12`, and `en-u-hc-h11` share the `"h"` data payload
    // with `h12` and must apply `Hour::H11` at runtime (0-based midnight).
    let fmt_ja_h11 =
        NoCalendarRangeFormatter::try_new(locale!("ja-u-hc-h11").into(), fieldsets::T::hm())
            .unwrap();
    assert_writeable_eq!(fmt_ja_h11.format(&t0, &t1), "午前0時00分～0時30分");

    let fmt_ja_c12 =
        NoCalendarRangeFormatter::try_new(locale!("ja-JP-u-hc-c12").into(), fieldsets::T::hm())
            .unwrap();
    assert_writeable_eq!(fmt_ja_c12.format(&t0, &t1), "午前0時00分～0時30分");

    let fmt_en_h11 =
        NoCalendarRangeFormatter::try_new(locale!("en-u-hc-h11").into(), fieldsets::T::hm())
            .unwrap();
    assert_writeable_eq!(
        fmt_en_h11.format(&t0, &t1),
        "0:00\u{2009}–\u{2009}0:30\u{202f}AM"
    );
    assert_writeable_eq!(
        fmt_en_h11.format(&t0, &t_noon),
        "0:00\u{202f}AM\u{2009}–\u{2009}0:00\u{202f}PM"
    );

    // Mixed date+time ranges (`TimeRangeMixed`) must also apply runtime hour-cycle overrides.
    let date = Date::try_new_gregorian(2024, 8, 9).unwrap();
    let dt0 = DateTime { date, time: t0 };
    let dt1 = DateTime { date, time: t1 };

    let fmt_en_h11_ymdt = FixedCalendarDateRangeFormatter::try_new(
        locale!("en-u-hc-h11").into(),
        fieldsets::YMD::medium().with_time_hm(),
    )
    .unwrap();
    assert_writeable_eq!(
        fmt_en_h11_ymdt.format(&dt0, &dt1),
        "Aug 9, 2024, 0:00\u{2009}–\u{2009}0:30\u{202f}AM"
    );

    let fmt_ja_h12_ymdt = FixedCalendarDateRangeFormatter::try_new(
        locale!("ja-u-hc-h12").into(),
        fieldsets::YMD::medium().with_time_hm(),
    )
    .unwrap();
    assert_writeable_eq!(
        fmt_ja_h12_ymdt.format(&dt0, &dt1),
        "2024/08/09 午前12時00分～12時30分"
    );
}

#[test]
fn test_range_alignment_column() {
    use icu_datetime::options::Alignment;
    use icu_datetime::range::NoCalendarRangeFormatter;

    let d1 = Date::try_new_gregorian(2023, 1, 5).unwrap();
    let d2 = Date::try_new_gregorian(2023, 1, 9).unwrap();
    let fmt_md = FixedCalendarDateRangeFormatter::try_new(
        locale!("en").into(),
        fieldsets::MD::short().with_alignment(Alignment::Column),
    )
    .unwrap();
    assert_writeable_eq!(fmt_md.format(&d1, &d2), "01/05\u{2009}–\u{2009}01/09");

    let t1 = Time::try_new(5, 0, 0, 0).unwrap();
    let t2 = Time::try_new(6, 30, 0, 0).unwrap();
    let fmt_t = NoCalendarRangeFormatter::try_new(
        locale!("en").into(),
        fieldsets::T::hm().with_alignment(Alignment::Column),
    )
    .unwrap();
    assert_writeable_eq!(
        fmt_t.format(&t1, &t2),
        "05:00\u{2009}–\u{2009}06:30\u{202f}AM"
    );
}
