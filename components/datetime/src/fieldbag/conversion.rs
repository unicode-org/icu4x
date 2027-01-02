// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use super::*;
use crate::fieldsets::builder;
use crate::options;

fn fieldbag_to_length(bag: &DateTimeFieldBag) -> Option<options::Length> {
    // Get all of the fields that are possibly non-numeric.
    let DateTimeFieldBag {
        // ignore era, since it is handled in `YearStyle`
        era: _,
        year: _,
        month,
        day: _,
        weekday,
        day_period,
        hour_kind: _,
        hour: _,
        minute: _,
        second: _,
        fractional_second_digits: _,
        // ignore time zone name, since it has its own length
        time_zone_name: _,
    } = *bag;
    // If any of the fields are Long, use a Long length.
    // Otherwise, month length takes precedence (since month distinguishes Long, Medium, and Short,
    // while weekday is abbreviated in both Medium and Short for composite field sets).
    // Otherwise, if weekday or day_period is Short or Narrow, use a Medium length
    // (standalone `Weekday::Narrow` -> `E::short()` is handled in `fieldbag_to_fieldset`).
    // Else, use the default length.
    if matches!(month, Some(Month::Long))
        || matches!(weekday, Some(Weekday::Long))
        || matches!(day_period, Some(DayPeriod::FlexibleLong))
    {
        Some(options::Length::Long)
    } else if matches!(month, Some(Month::Short | Month::Narrow)) {
        Some(options::Length::Medium)
    } else if matches!(month, Some(Month::Numeric | Month::TwoDigit)) {
        Some(options::Length::Short)
    } else if matches!(weekday, Some(Weekday::Short | Weekday::Narrow))
        || matches!(
            day_period,
            Some(DayPeriod::FlexibleShort | DayPeriod::FlexibleNarrow)
        )
    {
        Some(options::Length::Medium)
    } else {
        None
    }
}

fn fieldbag_to_date_fields(bag: &DateTimeFieldBag) -> Option<builder::DateFields> {
    // Get all of the date fields.
    let DateTimeFieldBag {
        era,
        year,
        month,
        day,
        weekday,
        // day period and lower are not date fields
        day_period: _,
        hour_kind: _,
        hour: _,
        minute: _,
        second: _,
        fractional_second_digits: _,
        time_zone_name: _,
    } = *bag;
    /// Internal struct for readability of the match
    struct DateFieldBag {
        pub era: Option<Era>,
        pub year: Option<Year>,
        pub month: Option<Month>,
        pub day: Option<Day>,
        pub weekday: Option<Weekday>,
    }
    let date_field_bag = DateFieldBag {
        era,
        year,
        month,
        day,
        weekday,
    };
    // Select the best DateFields for the fields present in the bag, filling in missing
    // internal fields if necessary.
    match date_field_bag {
        // No fields: return None
        DateFieldBag {
            era: None,
            year: None,
            month: None,
            day: None,
            weekday: None,
        } => None,
        // Y: Era and/or Year
        DateFieldBag {
            era: _,
            year: _,
            month: None,
            day: None,
            weekday: None,
        } => Some(builder::DateFields::Y),
        // M: Month only
        DateFieldBag {
            era: None,
            year: None,
            month: _,
            day: None,
            weekday: None,
        } => Some(builder::DateFields::M),
        // YM: Month and (Era or Year)
        DateFieldBag {
            era: _,
            year: _,
            month: Some(_),
            day: None,
            weekday: None,
        } => Some(builder::DateFields::YM),
        // D: Day only
        DateFieldBag {
            era: None,
            year: None,
            month: None,
            day: Some(_),
            weekday: None,
        } => Some(builder::DateFields::D),
        // MD: Month and Day
        DateFieldBag {
            era: None,
            year: None,
            month: Some(_),
            day: Some(_),
            weekday: None,
        } => Some(builder::DateFields::MD),
        // YMD: Day and (Era or Year) and maybe Month
        DateFieldBag {
            era: _,
            year: _,
            month: _,
            day: Some(_),
            weekday: None,
        } => Some(builder::DateFields::YMD),
        // E: Weekday only
        DateFieldBag {
            era: None,
            year: None,
            month: None,
            day: None,
            weekday: Some(_),
        } => Some(builder::DateFields::E),
        // DE: Day and Weekday
        DateFieldBag {
            era: None,
            year: None,
            month: None,
            day: Some(_),
            weekday: Some(_),
        } => Some(builder::DateFields::DE),
        // MDE: Month and Weekday and maybe Day
        DateFieldBag {
            era: None,
            year: None,
            month: Some(_),
            day: _,
            weekday: Some(_),
        } => Some(builder::DateFields::MDE),
        // YMDE: Weekday and maybe Day and maybe Month and (Era or Year)
        DateFieldBag {
            era: _,
            year: _,
            month: _,
            day: _,
            weekday: Some(_),
        } => Some(builder::DateFields::YMDE),
    }
}

#[test]
fn test_fieldbag_to_date_fields_all_cases() {
    use builder::DateFields;

    let cases = [
        ("", None),
        ("E", Some(DateFields::E)),
        ("d", Some(DateFields::D)),
        ("dE", Some(DateFields::DE)),
        ("M", Some(DateFields::M)),
        ("ME", Some(DateFields::MDE)), // implied d
        ("Md", Some(DateFields::MD)),
        ("MdE", Some(DateFields::MDE)),
        ("y", Some(DateFields::Y)),
        ("yE", Some(DateFields::YMDE)),  // implied M, d
        ("yd", Some(DateFields::YMD)),   // implied M
        ("ydE", Some(DateFields::YMDE)), // implied M
        ("yM", Some(DateFields::YM)),
        ("yME", Some(DateFields::YMDE)), // implied d
        ("yMd", Some(DateFields::YMD)),
        ("yMdE", Some(DateFields::YMDE)),
        // Both G and y imply a Year field
        ("G", Some(DateFields::Y)),
        ("GE", Some(DateFields::YMDE)),  // implied M, d
        ("Gd", Some(DateFields::YMD)),   // implied M
        ("GdE", Some(DateFields::YMDE)), // implied M
        ("GM", Some(DateFields::YM)),
        ("GME", Some(DateFields::YMDE)), // implied d
        ("GMd", Some(DateFields::YMD)),
        ("GMdE", Some(DateFields::YMDE)),
        ("Gy", Some(DateFields::Y)),
        ("GyE", Some(DateFields::YMDE)),  // implied M, d
        ("Gyd", Some(DateFields::YMD)),   // implied M
        ("GydE", Some(DateFields::YMDE)), // implied M
        ("GyM", Some(DateFields::YM)),
        ("GyME", Some(DateFields::YMDE)), // implied d
        ("GyMd", Some(DateFields::YMD)),
        ("GyMdE", Some(DateFields::YMDE)),
    ];

    for (skeleton, expected) in cases {
        let bag = DateTimeFieldBag::try_from_skeleton(skeleton).unwrap();
        let actual = fieldbag_to_date_fields(&bag);
        assert_eq!(actual, expected, "{skeleton:?} {bag:?}");
    }
}

fn fieldbag_to_time_precision(bag: &DateTimeFieldBag) -> Option<options::TimePrecision> {
    // Note: This takes the smallest field and uses it as the time precision, which may
    // "fill in" fields of greater magnitude, even if they aren't in the bag.
    if let Some(digits) = bag.fractional_second_digits {
        let ssd = match digits {
            FractionalSecondDigits::F1 => options::SubsecondDigits::S1,
            FractionalSecondDigits::F2 => options::SubsecondDigits::S2,
            FractionalSecondDigits::F3 => options::SubsecondDigits::S3,
        };
        Some(options::TimePrecision::Subsecond(ssd))
    } else if bag.second.is_some() {
        Some(options::TimePrecision::Second)
    } else if bag.minute.is_some() {
        Some(options::TimePrecision::Minute)
    } else if bag.hour.is_some() || bag.day_period.is_some() {
        // TODO(#487): ICU4X does not yet have a standalone day-period field set without an
        // hour field. Promote standalone `day_period` (e.g. "B") to hour precision so it
        // produces a valid time field set. Standalone `hour_kind` without `hour` is ignored,
        // matching skeleton serialization and ECMA-402 `CreateDateTimeFormat`.
        Some(options::TimePrecision::Hour)
    } else {
        None
    }
}

fn fieldbag_to_zone_style(bag: &DateTimeFieldBag) -> Option<builder::ZoneStyle> {
    match bag.time_zone_name {
        Some(TimeZoneName::ShortSpecific) => Some(builder::ZoneStyle::SpecificShort),
        Some(TimeZoneName::LongSpecific) => Some(builder::ZoneStyle::SpecificLong),
        Some(TimeZoneName::ShortOffset) => Some(builder::ZoneStyle::LocalizedOffsetShort),
        Some(TimeZoneName::LongOffset) => Some(builder::ZoneStyle::LocalizedOffsetLong),
        Some(TimeZoneName::ShortGeneric) => Some(builder::ZoneStyle::GenericShort),
        Some(TimeZoneName::LongGeneric) => Some(builder::ZoneStyle::GenericLong),
        Some(TimeZoneName::Location) => Some(builder::ZoneStyle::Location),
        Some(TimeZoneName::ExemplarCity) => Some(builder::ZoneStyle::ExemplarCity),
        None => None,
    }
}

fn fieldbag_to_alignment(bag: &DateTimeFieldBag) -> Option<options::Alignment> {
    // Get all of the fields that have a numeric style.
    let DateTimeFieldBag {
        era: _,
        // ignore year, since two-digit year is handled in `YearStyle`
        year: _,
        month,
        day,
        weekday: _,
        day_period: _,
        hour_kind: _,
        hour,
        // ignore minute and second, since there is no meaningful difference between
        // numeric and two-digit
        minute: _,
        second: _,
        fractional_second_digits: _,
        time_zone_name: _,
    } = *bag;
    // If any of the fields are two-digit, set the fieldset to column alignment.
    if matches!(month, Some(Month::TwoDigit))
        || matches!(day, Some(Day::TwoDigit))
        || matches!(hour, Some(Hour::TwoDigit))
    {
        Some(options::Alignment::Column)
    } else {
        None
    }
}

fn fieldbag_to_year_style(bag: &DateTimeFieldBag) -> Option<options::YearStyle> {
    // Determine the year style based on the era and year fields.
    match bag.era {
        Some(_era) => Some(options::YearStyle::WithEra),
        None => match bag.year {
            Some(Year::Numeric) => Some(options::YearStyle::Full),
            Some(Year::TwoDigit) => Some(options::YearStyle::Auto),
            None => None,
        },
    }
}

/// Converts a [`DateTimeFieldBag`] into a [`builder::FieldSetBuilder`].
///
/// Includes special-case mappings such as standalone `Weekday::Narrow` → `E::short()`.
pub(crate) fn fieldbag_to_fieldset(bag: &DateTimeFieldBag) -> builder::FieldSetBuilder {
    // Standalone narrow weekday maps to `E::short()`.
    if matches!(
        bag,
        DateTimeFieldBag {
            era: None,
            year: None,
            month: None,
            day: None,
            weekday: Some(Weekday::Narrow),
            day_period: None,
            hour_kind: _,
            hour: None,
            minute: None,
            second: None,
            fractional_second_digits: None,
            time_zone_name: None,
        }
    ) {
        return builder::FieldSetBuilder {
            length: Some(options::Length::Short),
            date_fields: Some(builder::DateFields::E),
            time_precision: None,
            zone_style: None,
            alignment: None,
            year_style: None,
        };
    }
    let time_precision = fieldbag_to_time_precision(bag);
    let zone_style = fieldbag_to_zone_style(bag);
    let date_fields = match (fieldbag_to_date_fields(bag), time_precision, zone_style) {
        (Some(df), Some(_), _) | (Some(df), _, Some(_)) if df.is_calendar_period() => {
            // TODO(#8531): CalendarPeriod field sets (Y, M, YM) cannot currently be combined
            // with time or time zone in FieldSetBuilder (neither CalendarPeriod + Time nor
            // CalendarPeriod + Zone exists in CompositeFieldSet). Promote to YMD as interim
            // behavior so conversion to CompositeFieldSet remains infallible.
            Some(builder::DateFields::YMD)
        }
        (None, None, None) => {
            // When a DateTimeFieldBag has no date, time, or zone fields, default to
            // `DateFields::YMD` (matching ECMA-402's `Intl.DateTimeFormat` default and
            // ensuring `build_composite()` succeeds consistently with `to_composite_field_set`).
            Some(builder::DateFields::YMD)
        }
        (df, _, _) => df,
    };
    builder::FieldSetBuilder {
        length: fieldbag_to_length(bag),
        date_fields,
        time_precision,
        zone_style,
        alignment: fieldbag_to_alignment(bag),
        year_style: fieldbag_to_year_style(bag),
    }
}

/// Converts a [`builder::FieldSetBuilder`] into a canonical [`DateTimeFieldBag`].
///
/// Includes special-case mappings such as standalone `E::short()` → `Weekday::Narrow`.
pub(crate) fn fieldset_to_fieldbag(fieldset: &builder::FieldSetBuilder) -> DateTimeFieldBag {
    // Standalone `E::short()` formats a narrow weekday.
    if matches!(
        fieldset,
        builder::FieldSetBuilder {
            length: Some(options::Length::Short),
            date_fields: Some(builder::DateFields::E),
            time_precision: None,
            zone_style: None,
            alignment: None,
            year_style: None,
        }
    ) {
        return DateTimeFieldBag {
            weekday: Some(Weekday::Narrow),
            ..DateTimeFieldBag::new()
        };
    }
    DateTimeFieldBag {
        era: match fieldset.year_style {
            Some(options::YearStyle::WithEra) => Some(Era::Short),
            _ => None,
        },
        year: match fieldset.date_fields {
            Some(date_fields) if date_fields.has_year() => match fieldset.year_style {
                Some(options::YearStyle::Auto) => Some(Year::TwoDigit),
                _ => Some(Year::Numeric),
            },
            _ => None,
        },
        month: match fieldset.date_fields {
            Some(date_fields) if date_fields.has_month() => match fieldset.length {
                Some(options::Length::Long) => Some(Month::Long),
                Some(options::Length::Medium) | None => Some(Month::Short),
                Some(options::Length::Short) => match fieldset.alignment {
                    Some(options::Alignment::Column) => Some(Month::TwoDigit),
                    Some(options::Alignment::Auto) | None => Some(Month::Numeric),
                },
            },
            _ => None,
        },
        day: match fieldset.date_fields {
            Some(date_fields) if date_fields.has_day() => match fieldset.alignment {
                Some(options::Alignment::Column) => Some(Day::TwoDigit),
                Some(options::Alignment::Auto) | None => Some(Day::Numeric),
            },
            _ => None,
        },
        weekday: match fieldset.date_fields {
            Some(date_fields) if date_fields.has_weekday() => match fieldset.length {
                Some(options::Length::Long) => Some(Weekday::Long),
                _ => Some(Weekday::Short),
            },
            _ => None,
        },
        // TODO(#487): Flexible day periods (`B`) are not yet supported in fieldsets;
        // once supported, map the fieldset's day period option back to `DayPeriod`.
        day_period: None,
        // TODO(#8714): FieldSetBuilder does not carry an hour-cycle preference (which lives on
        // `DateTimeFormatterPreferences::hour_cycle`), so `hour_kind` is left as `None`
        // (locale default `j`).
        hour_kind: None,
        hour: match fieldset.time_precision {
            Some(time_precision) if time_precision.has_hour() => match fieldset.alignment {
                Some(options::Alignment::Column) => Some(Hour::TwoDigit),
                Some(options::Alignment::Auto) | None => Some(Hour::Numeric),
            },
            _ => None,
        },
        minute: match fieldset.time_precision {
            Some(time_precision) if time_precision.has_minute() => match fieldset.alignment {
                Some(options::Alignment::Column) => Some(Minute::TwoDigit),
                Some(options::Alignment::Auto) | None => Some(Minute::Numeric),
            },
            _ => None,
        },
        second: match fieldset.time_precision {
            Some(time_precision) if time_precision.has_second() => match fieldset.alignment {
                Some(options::Alignment::Column) => Some(Second::TwoDigit),
                Some(options::Alignment::Auto) | None => Some(Second::Numeric),
            },
            _ => None,
        },
        fractional_second_digits: match fieldset.time_precision {
            // Requires https://github.com/rust-lang/rust/issues/51114:
            // Some(time_precision) if let Some(ssd) = time_precision.has_subsecond() => match ssd {
            Some(time_precision) => match time_precision.has_subsecond() {
                Some(options::SubsecondDigits::S1) => Some(FractionalSecondDigits::F1),
                Some(options::SubsecondDigits::S2) => Some(FractionalSecondDigits::F2),
                Some(_) => Some(FractionalSecondDigits::F3),
                None => None,
            },
            _ => None,
        },
        time_zone_name: match fieldset.zone_style {
            Some(builder::ZoneStyle::SpecificShort) => Some(TimeZoneName::ShortSpecific),
            Some(builder::ZoneStyle::SpecificLong) => Some(TimeZoneName::LongSpecific),
            Some(builder::ZoneStyle::LocalizedOffsetShort) => Some(TimeZoneName::ShortOffset),
            Some(builder::ZoneStyle::LocalizedOffsetLong) => Some(TimeZoneName::LongOffset),
            Some(builder::ZoneStyle::GenericShort) => Some(TimeZoneName::ShortGeneric),
            Some(builder::ZoneStyle::GenericLong) => Some(TimeZoneName::LongGeneric),
            Some(builder::ZoneStyle::Location) => Some(TimeZoneName::Location),
            Some(builder::ZoneStyle::ExemplarCity) => Some(TimeZoneName::ExemplarCity),
            None => None,
        },
    }
}
