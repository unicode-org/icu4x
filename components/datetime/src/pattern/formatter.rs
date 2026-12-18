// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use super::names::RawDateTimeNamesBorrowed;
use super::pattern::DateTimePatternBorrowed;
use crate::format::DateTimeInputUnchecked;
use crate::format::datetime::try_write_pattern_items;
use crate::pattern::FormattedDateTimePatternError;
use crate::scaffold::*;
use crate::scaffold::{
    AllInputMarkers, DateInputMarkers, DateTimeMarkers, InFixedCalendar, TimeMarkers,
    TypedDateDataMarkers, ZoneMarkers,
};
use core::fmt;
use core::marker::PhantomData;
use writeable::TryWriteable;

/// A formatter for a specific [`DateTimePattern`].
///
/// ❗ This type forgoes most internationalization functionality of the datetime crate.
/// It assumes that the pattern is already localized for the customer's locale. Most clients
/// should use [`DateTimeFormatter`] instead of directly formatting with patterns.
///
/// Create one of these via factory methods on [`FixedCalendarDateTimeNames`].
///
/// [`DateTimePattern`]: super::DateTimePattern
/// [`FixedCalendarDateTimeNames`]: super::FixedCalendarDateTimeNames
/// [`DateTimeFormatter`]: crate::DateTimeFormatter
#[derive(Debug, Copy, Clone)]
pub struct DateTimePatternFormatter<'a, C: CldrCalendar, FSet> {
    inner: RawDateTimePatternFormatter<'a>,
    _calendar: PhantomData<C>,
    _marker: PhantomData<FSet>,
}

#[derive(Debug, Copy, Clone)]
pub(crate) struct RawDateTimePatternFormatter<'a> {
    pattern: DateTimePatternBorrowed<'a>,
    names: RawDateTimeNamesBorrowed<'a>,
}

impl<'a, C: CldrCalendar, FSet> DateTimePatternFormatter<'a, C, FSet> {
    pub(crate) fn new(
        pattern: DateTimePatternBorrowed<'a>,
        names: RawDateTimeNamesBorrowed<'a>,
    ) -> Self {
        Self {
            inner: RawDateTimePatternFormatter { pattern, names },
            _calendar: PhantomData,
            _marker: PhantomData,
        }
    }
}

impl<'a, C: CldrCalendar, FSet: DateTimeMarkers> DateTimePatternFormatter<'a, C, FSet>
where
    FSet::D: TypedDateDataMarkers<C> + DateInputMarkers,
    FSet::T: TimeMarkers,
    FSet::Z: ZoneMarkers,
{
    /// Formats a date and time of day with a custom date/time pattern.
    ///
    /// # Examples
    ///
    /// Format a date:
    ///
    /// ```
    /// use icu::calendar::Gregorian;
    /// use icu::datetime::fieldsets::enums::DateFieldSet;
    /// use icu::datetime::input::Date;
    /// use icu::datetime::pattern::DateTimePattern;
    /// use icu::datetime::pattern::FixedCalendarDateTimeNames;
    /// use icu::datetime::pattern::MonthNameLength;
    /// use icu::datetime::pattern::YearNameLength;
    /// use icu::locale::locale;
    /// use writeable::TryWriteable;
    ///
    /// // Create an instance that can format wide month and era names:
    /// let mut names: FixedCalendarDateTimeNames<Gregorian, DateFieldSet> =
    ///     FixedCalendarDateTimeNames::try_new(locale!("en-GB").into()).unwrap();
    /// names
    ///     .include_month_names(MonthNameLength::Wide)
    ///     .unwrap()
    ///     .include_year_names(YearNameLength::Wide)
    ///     .unwrap();
    ///
    /// // Create a pattern from a pattern string:
    /// let pattern_str = "'The date is:' MMMM d, y GGGG";
    /// let pattern: DateTimePattern = pattern_str.parse().unwrap();
    ///
    /// // Test it with some different dates:
    /// // Note: extended year -50 is year 51 BCE
    /// let date_bce = Date::try_new_gregorian(-50, 3, 15).unwrap();
    /// let date_ce = Date::try_new_gregorian(1700, 11, 20).unwrap();
    ///
    /// let formatter = names.with_pattern_unchecked(&pattern);
    ///
    /// assert_eq!(
    ///     formatter.format(&date_bce).try_write_to_string().unwrap(),
    ///     "The date is: March 15, 51 Before Christ"
    /// );
    /// assert_eq!(
    ///     formatter.format(&date_ce).try_write_to_string().unwrap(),
    ///     "The date is: November 20, 1700 Anno Domini"
    /// );
    /// ```
    ///
    /// Format a time:
    ///
    /// ```
    /// use icu::calendar::Gregorian;
    /// use icu::datetime::fieldsets::enums::TimeFieldSet;
    /// use icu::datetime::input::Time;
    /// use icu::datetime::pattern::DateTimePattern;
    /// use icu::datetime::pattern::DayPeriodNameLength;
    /// use icu::datetime::pattern::FixedCalendarDateTimeNames;
    /// use icu::locale::locale;
    /// use writeable::TryWriteable;
    ///
    /// // Create an instance that can format abbreviated day periods:
    /// let mut names: FixedCalendarDateTimeNames<Gregorian, TimeFieldSet> =
    ///     FixedCalendarDateTimeNames::try_new(locale!("en-US").into()).unwrap();
    /// names
    ///     .include_day_period_names(DayPeriodNameLength::Abbreviated)
    ///     .unwrap();
    ///
    /// // Create a pattern from a pattern string:
    /// let pattern_str = "'The time is:' h:mm b";
    /// let pattern: DateTimePattern = pattern_str.parse().unwrap();
    ///
    /// // Test it with different times of day:
    /// let time_am = Time::try_new(11, 4, 14, 0).unwrap();
    /// let time_pm = Time::try_new(13, 41, 28, 0).unwrap();
    /// let time_noon = Time::try_new(12, 0, 0, 0).unwrap();
    /// let time_midnight = Time::try_new(0, 0, 0, 0).unwrap();
    ///
    /// let formatter = names.with_pattern_unchecked(&pattern);
    ///
    /// assert_eq!(
    ///     formatter.format(&time_am).try_write_to_string().unwrap(),
    ///     "The time is: 11:04 AM"
    /// );
    /// assert_eq!(
    ///     formatter.format(&time_pm).try_write_to_string().unwrap(),
    ///     "The time is: 1:41 PM"
    /// );
    /// assert_eq!(
    ///     formatter.format(&time_noon).try_write_to_string().unwrap(),
    ///     "The time is: 12:00 noon"
    /// );
    /// assert_eq!(
    ///     formatter
    ///         .format(&time_midnight)
    ///         .try_write_to_string()
    ///         .unwrap(),
    ///     "The time is: 12:00 midnight"
    /// );
    /// ```
    ///
    /// Format a time zone:
    ///
    /// ```
    /// use icu::calendar::Gregorian;
    /// use icu::datetime::fieldsets::enums::ZoneFieldSet;
    /// use icu::datetime::input::ZonedDateTime;
    /// use icu::datetime::pattern::DateTimePattern;
    /// use icu::datetime::pattern::FixedCalendarDateTimeNames;
    /// use icu::locale::locale;
    /// use icu::time::zone::IanaParser;
    /// use writeable::TryWriteable;
    ///
    /// let mut london_winter = ZonedDateTime::try_strict_from_str(
    ///     "2024-01-01T00:00:00+00:00[Europe/London]",
    ///     Gregorian,
    ///     IanaParser::new(),
    /// )
    /// .unwrap();
    /// let mut london_summer = ZonedDateTime::try_strict_from_str(
    ///     "2024-07-01T00:00:00+01:00[Europe/London]",
    ///     Gregorian,
    ///     IanaParser::new(),
    /// )
    /// .unwrap();
    ///
    /// let mut names =
    ///     FixedCalendarDateTimeNames::<Gregorian, ZoneFieldSet>::try_new(
    ///         locale!("en-GB").into(),
    ///     )
    ///     .unwrap();
    ///
    /// names.include_time_zone_essentials().unwrap();
    /// names.include_time_zone_specific_short_names().unwrap();
    ///
    /// // Create a pattern with symbol `z`:
    /// let pattern_str = "'Your time zone is:' z";
    /// let pattern: DateTimePattern = pattern_str.parse().unwrap();
    ///
    /// let formatter = names.with_pattern_unchecked(&pattern);
    ///
    /// assert_eq!(
    ///     formatter
    ///         .format(&london_winter)
    ///         .try_write_to_string()
    ///         .unwrap(),
    ///     "Your time zone is: GMT",
    /// );
    /// assert_eq!(
    ///     formatter
    ///         .format(&london_summer)
    ///         .try_write_to_string()
    ///         .unwrap(),
    ///     "Your time zone is: BST",
    /// );
    /// ```
    pub fn format<I>(&self, datetime: &I) -> FormattedDateTimePattern<'a>
    where
        I: ?Sized + InFixedCalendar<C> + AllInputMarkers<FSet>,
    {
        FormattedDateTimePattern {
            pattern: self.inner.pattern,
            input: DateTimeInputUnchecked::extract_from_neo_input::<FSet::D, FSet::T, FSet::Z, I>(
                datetime,
            ),
            names: self.inner.names,
        }
    }
}

/// A pattern that has been interpolated and implements [`TryWriteable`].
#[derive(Debug)]
pub struct FormattedDateTimePattern<'a> {
    pattern: DateTimePatternBorrowed<'a>,
    input: DateTimeInputUnchecked,
    names: RawDateTimeNamesBorrowed<'a>,
}

impl TryWriteable for FormattedDateTimePattern<'_> {
    type Error = FormattedDateTimePatternError;
    fn try_write_to_parts<S: writeable::PartsWrite + ?Sized>(
        &self,
        sink: &mut S,
    ) -> Result<Result<(), Self::Error>, fmt::Error> {
        try_write_pattern_items(
            self.pattern.0.as_borrowed().metadata,
            self.pattern.0.as_borrowed().items.iter(),
            &self.input,
            &self.names,
            self.names.decimal_formatter,
            sink,
        )
    }

    // TODO(#489): Implement writeable_length_hint
}

#[cfg(test)]
#[cfg(feature = "compiled_data")]
mod tests {
    use crate::provider::fields::Field;

    use super::super::*;
    use icu_calendar::{Date, Gregorian, cal::KoreanTraditional};
    use icu_locale_core::locale;
    use icu_time::{DateTime, Time};
    use writeable::assert_try_writeable_eq;

    #[test]
    fn test_basic_pattern_formatting() {
        let locale = locale!("en").into();
        let mut names: FixedCalendarDateTimeNames<Gregorian> =
            FixedCalendarDateTimeNames::try_new(locale).unwrap();
        names
            .load_month_names(&crate::provider::Baked, MonthNameLength::Wide)
            .unwrap()
            .load_weekday_names(&crate::provider::Baked, WeekdayNameLength::Abbreviated)
            .unwrap()
            .load_year_names(&crate::provider::Baked, YearNameLength::Narrow)
            .unwrap()
            .load_day_period_names(&crate::provider::Baked, DayPeriodNameLength::Abbreviated)
            .unwrap();
        let pattern: DateTimePattern = "'It is' E, MMMM d, y GGGGG 'at' hh:mm a'!'"
            .parse()
            .unwrap();
        let datetime = DateTime {
            date: Date::try_new_gregorian(2023, 10, 25).unwrap(),
            time: Time::try_new(15, 0, 55, 0).unwrap(),
        };
        let formatted_pattern = names.with_pattern_unchecked(&pattern).format(&datetime);

        assert_try_writeable_eq!(
            formatted_pattern,
            "It is Wed, October 25, 2023 A at 03:00 PM!",
            Ok(()),
        );
    }

    #[test]
    fn test_era_coverage() {
        let locale = locale!("uk").into();
        #[derive(Debug)]
        struct TestCase {
            pattern: &'static str,
            length: YearNameLength,
            expected: &'static str,
        }
        let cases = [
            TestCase {
                pattern: "<G>",
                length: YearNameLength::Abbreviated,
                expected: "<н. е.>",
            },
            TestCase {
                pattern: "<GG>",
                length: YearNameLength::Abbreviated,
                expected: "<н. е.>",
            },
            TestCase {
                pattern: "<GGG>",
                length: YearNameLength::Abbreviated,
                expected: "<н. е.>",
            },
            TestCase {
                pattern: "<GGGG>",
                length: YearNameLength::Wide,
                expected: "<нашої ери>",
            },
            TestCase {
                pattern: "<GGGGG>",
                length: YearNameLength::Narrow,
                expected: "<н.е.>",
            },
        ];
        for cas in cases {
            let TestCase {
                pattern,
                length,
                expected,
            } = cas;
            let mut names: FixedCalendarDateTimeNames<Gregorian> =
                FixedCalendarDateTimeNames::try_new(locale).unwrap();
            names
                .load_year_names(&crate::provider::Baked, length)
                .unwrap();
            let pattern: DateTimePattern = pattern.parse().unwrap();
            let datetime = DateTime {
                date: Date::try_new_gregorian(2023, 11, 17).unwrap(),
                time: Time::try_new(13, 41, 28, 0).unwrap(),
            };
            let formatted_pattern = names.with_pattern_unchecked(&pattern).format(&datetime);

            assert_try_writeable_eq!(formatted_pattern, expected, Ok(()), "{cas:?}");
        }
    }

    #[test]
    fn test_month_coverage() {
        // Ukrainian has different values for format and standalone
        let locale = locale!("uk").into();
        #[derive(Debug)]
        struct TestCase {
            pattern: &'static str,
            length: MonthNameLength,
            expected: &'static str,
        }
        let cases = [
            // 'M' and 'MM' are numeric
            TestCase {
                pattern: "<MMM>",
                length: MonthNameLength::Abbreviated,
                expected: "<лист.>",
            },
            TestCase {
                pattern: "<MMMM>",
                length: MonthNameLength::Wide,
                expected: "<листопада>",
            },
            TestCase {
                pattern: "<MMMMM>",
                length: MonthNameLength::Narrow,
                expected: "<л>",
            },
            // 'L' and 'LL' are numeric
            TestCase {
                pattern: "<LLL>",
                length: MonthNameLength::StandaloneAbbreviated,
                expected: "<лист.>",
            },
            TestCase {
                pattern: "<LLLL>",
                length: MonthNameLength::StandaloneWide,
                expected: "<листопад>",
            },
            TestCase {
                pattern: "<LLLLL>",
                length: MonthNameLength::StandaloneNarrow,
                expected: "<Л>",
            },
        ];
        for cas in cases {
            let TestCase {
                pattern,
                length,
                expected,
            } = cas;
            let mut names: FixedCalendarDateTimeNames<Gregorian> =
                FixedCalendarDateTimeNames::try_new(locale).unwrap();
            names
                .load_month_names(&crate::provider::Baked, length)
                .unwrap();
            let pattern: DateTimePattern = pattern.parse().unwrap();
            let datetime = DateTime {
                date: Date::try_new_gregorian(2023, 11, 17).unwrap(),
                time: Time::try_new(13, 41, 28, 0).unwrap(),
            };
            let formatted_pattern = names.with_pattern_unchecked(&pattern).format(&datetime);

            assert_try_writeable_eq!(formatted_pattern, expected, Ok(()), "{cas:?}");
        }
    }

    #[test]
    fn test_weekday_coverage() {
        let locale = locale!("uk").into();
        #[derive(Debug)]
        struct TestCase {
            pattern: &'static str,
            length: WeekdayNameLength,
            expected: &'static str,
        }
        let cases = [
            TestCase {
                pattern: "<E>",
                length: WeekdayNameLength::Abbreviated,
                expected: "<пт>",
            },
            TestCase {
                pattern: "<EE>",
                length: WeekdayNameLength::Abbreviated,
                expected: "<пт>",
            },
            TestCase {
                pattern: "<EEE>",
                length: WeekdayNameLength::Abbreviated,
                expected: "<пт>",
            },
            TestCase {
                pattern: "<EEEE>",
                length: WeekdayNameLength::Wide,
                expected: "<пʼятниця>",
            },
            TestCase {
                pattern: "<EEEEE>",
                length: WeekdayNameLength::Narrow,
                expected: "<П>",
            },
            TestCase {
                pattern: "<EEEEEE>",
                length: WeekdayNameLength::Short,
                expected: "<пт>",
            },
            // 'e' and 'ee' are numeric
            TestCase {
                pattern: "<eee>",
                length: WeekdayNameLength::Abbreviated,
                expected: "<пт>",
            },
            TestCase {
                pattern: "<eeee>",
                length: WeekdayNameLength::Wide,
                expected: "<пʼятниця>",
            },
            TestCase {
                pattern: "<eeeee>",
                length: WeekdayNameLength::Narrow,
                expected: "<П>",
            },
            TestCase {
                pattern: "<eeeeee>",
                length: WeekdayNameLength::Short,
                expected: "<пт>",
            },
            // 'c' and 'cc' are numeric
            TestCase {
                pattern: "<ccc>",
                length: WeekdayNameLength::StandaloneAbbreviated,
                expected: "<пт>",
            },
            TestCase {
                pattern: "<cccc>",
                length: WeekdayNameLength::StandaloneWide,
                expected: "<пʼятниця>",
            },
            TestCase {
                pattern: "<ccccc>",
                length: WeekdayNameLength::StandaloneNarrow,
                expected: "<П>",
            },
            TestCase {
                pattern: "<cccccc>",
                length: WeekdayNameLength::StandaloneShort,
                expected: "<пт>",
            },
        ];
        for cas in cases {
            let TestCase {
                pattern,
                length,
                expected,
            } = cas;
            let mut names: FixedCalendarDateTimeNames<Gregorian> =
                FixedCalendarDateTimeNames::try_new(locale).unwrap();
            names
                .load_weekday_names(&crate::provider::Baked, length)
                .unwrap();
            let pattern: DateTimePattern = pattern.parse().unwrap();
            let datetime = DateTime {
                date: Date::try_new_gregorian(2023, 11, 17).unwrap(),
                time: Time::try_new(13, 41, 28, 0).unwrap(),
            };
            let formatted_pattern = names.with_pattern_unchecked(&pattern).format(&datetime);

            assert_try_writeable_eq!(formatted_pattern, expected, Ok(()), "{cas:?}");
        }
    }

    #[test]
    fn test_dayperiod_coverage() {
        // Thai has different values for different lengths of day periods
        // TODO(#487): Support flexible day periods, too
        let locale = locale!("th").into();
        #[derive(Debug)]
        struct TestCase {
            pattern: &'static str,
            length: DayPeriodNameLength,
            expected: &'static str,
        }
        let cases = [
            TestCase {
                pattern: "<a>",
                length: DayPeriodNameLength::Abbreviated,
                expected: "<PM>",
            },
            TestCase {
                pattern: "<aa>",
                length: DayPeriodNameLength::Abbreviated,
                expected: "<PM>",
            },
            TestCase {
                pattern: "<aaa>",
                length: DayPeriodNameLength::Abbreviated,
                expected: "<PM>",
            },
            TestCase {
                pattern: "<aaaa>",
                length: DayPeriodNameLength::Wide,
                expected: "<หลังเที่ยง>",
            },
            TestCase {
                pattern: "<aaaaa>",
                length: DayPeriodNameLength::Narrow,
                expected: "<p>",
            },
            TestCase {
                pattern: "<b>",
                length: DayPeriodNameLength::Abbreviated,
                expected: "<PM>",
            },
            TestCase {
                pattern: "<bb>",
                length: DayPeriodNameLength::Abbreviated,
                expected: "<PM>",
            },
            TestCase {
                pattern: "<bbb>",
                length: DayPeriodNameLength::Abbreviated,
                expected: "<PM>",
            },
            TestCase {
                pattern: "<bbbb>",
                length: DayPeriodNameLength::Wide,
                expected: "<หลังเที่ยง>",
            },
            TestCase {
                pattern: "<bbbbb>",
                length: DayPeriodNameLength::Narrow,
                expected: "<p>",
            },
        ];
        for cas in cases {
            let TestCase {
                pattern,
                length,
                expected,
            } = cas;
            let mut names: FixedCalendarDateTimeNames<Gregorian> =
                FixedCalendarDateTimeNames::try_new(locale).unwrap();
            names
                .load_day_period_names(&crate::provider::Baked, length)
                .unwrap();
            let pattern: DateTimePattern = pattern.parse().unwrap();
            let datetime = DateTime {
                date: Date::try_new_gregorian(2023, 11, 17).unwrap(),
                time: Time::try_new(13, 41, 28, 0).unwrap(),
            };
            let formatted_pattern = names.with_pattern_unchecked(&pattern).format(&datetime);

            assert_try_writeable_eq!(formatted_pattern, expected, Ok(()), "{cas:?}");
        }
    }

    #[test]
    fn test_cyclic_year() {
        use crate::provider::fields::{FieldLength, FieldSymbol, Year};

        let locale = locale!("uk").into();
        let pattern: DateTimePattern = "UUUU".parse().unwrap();

        let names: FixedCalendarDateTimeNames<Gregorian> =
            FixedCalendarDateTimeNames::try_new(locale).unwrap();
        let datetime = DateTime {
            date: Date::try_new_gregorian(2023, 11, 17).unwrap(),
            time: Time::try_new(13, 41, 28, 0).unwrap(),
        };

        assert_try_writeable_eq!(
            names.with_pattern_unchecked(&pattern).format(&datetime),
            "2023",
            Err(FormattedDateTimePatternError::UnsupportedField(ErrorField(
                Field {
                    symbol: FieldSymbol::Year(Year::Cyclic),
                    length: FieldLength::Four
                }
            ))),
        );

        let mut names: FixedCalendarDateTimeNames<KoreanTraditional> =
            FixedCalendarDateTimeNames::try_new(locale).unwrap();
        names
            .load_year_names(&crate::provider::Baked, YearNameLength::Wide)
            .unwrap();
        let datetime = DateTime {
            date: datetime.date.to_calendar(KoreanTraditional::new()),
            time: datetime.time,
        };

        assert_try_writeable_eq!(
            names.with_pattern_unchecked(&pattern).format(&datetime),
            "gui-mao",
            Ok(()),
        );
    }

    #[test]
    fn test_week_of_year_unsupported() {
        use crate::fieldsets::enums::DateFieldSet;
        use crate::parts;
        use crate::pattern::{DateTimePattern, FixedCalendarDateTimeNames, PatternLoadError};
        use crate::provider::fields::{Field, FieldLength, FieldSymbol, Year};
        use icu_calendar::Date;
        use icu_calendar::cal::Gregorian;
        use icu_locale_core::locale;
        use icu_provider_adapters::empty::EmptyDataProvider;
        use writeable::{Part, assert_try_writeable_parts_eq};

        let locale = locale!("en").into();
        let pattern: DateTimePattern = "Y".parse().unwrap();
        let date = Date::try_new_gregorian(2025, 6, 8).unwrap();

        let mut names: FixedCalendarDateTimeNames<Gregorian, DateFieldSet> =
            FixedCalendarDateTimeNames::try_new(locale).unwrap();
        let expected_field = ErrorField(Field {
            symbol: FieldSymbol::Year(Year::WeekOf),
            length: FieldLength::One,
        });

        assert_eq!(
            names
                .load_for_pattern(&EmptyDataProvider::new(), &pattern)
                .err(),
            Some(PatternLoadError::UnsupportedLength(expected_field)),
        );

        assert_try_writeable_parts_eq!(
            names.with_pattern_unchecked(&pattern).format(&date),
            "2025",
            Err(FormattedDateTimePatternError::UnsupportedField(
                expected_field
            )),
            [
                (0, 4, icu_decimal::parts::INTEGER),
                (0, 4, Part::ERROR),
                (0, 4, parts::YEAR),
            ]
        );

        let names_no_num: FixedCalendarDateTimeNames<Gregorian, DateFieldSet> =
            FixedCalendarDateTimeNames::new_without_number_formatting(locale);
        assert_try_writeable_parts_eq!(
            names_no_num.with_pattern_unchecked(&pattern).format(&date),
            "2025",
            Err(FormattedDateTimePatternError::UnsupportedField(
                expected_field
            )),
            [
                (0, 4, Part::ERROR),
                (0, 4, Part::ERROR),
                (0, 4, parts::YEAR),
            ]
        );

        let pattern_two: DateTimePattern = "YY".parse().unwrap();
        let expected_field_two = ErrorField(Field {
            symbol: FieldSymbol::Year(Year::WeekOf),
            length: FieldLength::Two,
        });
        assert_eq!(
            names
                .load_for_pattern(&EmptyDataProvider::new(), &pattern_two)
                .err(),
            Some(PatternLoadError::UnsupportedLength(expected_field_two)),
        );
        assert_try_writeable_parts_eq!(
            names.with_pattern_unchecked(&pattern_two).format(&date),
            "25",
            Err(FormattedDateTimePatternError::UnsupportedField(
                expected_field_two
            )),
            [
                (0, 2, icu_decimal::parts::INTEGER),
                (0, 2, Part::ERROR),
                (0, 2, parts::YEAR),
            ]
        );

        let field_override = Field {
            symbol: FieldSymbol::Year(Year::WeekOf),
            length: FieldLength::NumericOverride(
                crate::provider::fields::FieldNumericOverrides::Hebr,
            ),
        };
        let pattern_override =
            DateTimePattern::from(crate::provider::pattern::runtime::Pattern::from(vec![
                crate::provider::pattern::PatternItem::Field(field_override),
            ]));
        let expected_field_override = ErrorField(field_override);
        assert_eq!(
            names
                .load_for_pattern(&EmptyDataProvider::new(), &pattern_override)
                .err(),
            Some(PatternLoadError::UnsupportedLength(expected_field_override)),
        );
        assert_try_writeable_parts_eq!(
            names
                .with_pattern_unchecked(&pattern_override)
                .format(&date),
            "2025",
            Err(FormattedDateTimePatternError::UnsupportedField(
                expected_field_override
            )),
            [
                (0, 4, icu_decimal::parts::INTEGER),
                (0, 4, Part::ERROR),
                (0, 4, parts::YEAR),
            ]
        );
    }

    #[test]
    fn test_hebrew_numeric_override() {
        use crate::provider::fields::{
            Day, Field, FieldLength, FieldNumericOverrides, FieldSymbol,
        };
        use crate::provider::pattern::PatternItem;
        use crate::provider::pattern::runtime::Pattern;

        let locale = icu_locale_core::locale!("he").into();

        let field = Field {
            symbol: FieldSymbol::Day(Day::DayOfMonth),
            length: FieldLength::NumericOverride(FieldNumericOverrides::Hebr),
        };
        let item = PatternItem::Field(field);
        let pattern = DateTimePattern::from(Pattern::from(vec![item]));

        let names: FixedCalendarDateTimeNames<Gregorian> =
            FixedCalendarDateTimeNames::try_new(locale).unwrap();

        let datetime = DateTime {
            date: Date::try_new_gregorian(2023, 10, 28).unwrap(),
            time: Time::try_new(15, 0, 55, 0).unwrap(),
        };

        let formatted_pattern = names.with_pattern_unchecked(&pattern).format(&datetime);

        assert_try_writeable_eq!(formatted_pattern, "כ״ח", Ok(()),);
    }

    // Unfortunately we do not datagen `haw` in our default data set.
    // So this is a manual test.
    #[test]
    fn manual_romanlow_month() {
        use crate::fieldsets::enums::DateFieldSet;
        use crate::provider::fields::{
            Field, FieldLength, FieldNumericOverrides, FieldSymbol, Month,
        };
        use crate::provider::pattern::PatternItem;
        use crate::provider::pattern::runtime::Pattern;
        use icu_calendar::Date;
        use icu_calendar::cal::Gregorian;

        let items = vec![PatternItem::Field(Field {
            symbol: FieldSymbol::Month(Month::Format),
            length: FieldLength::NumericOverride(FieldNumericOverrides::Romanlow),
        })];
        let pattern = Pattern::from(items);
        let datetime_pattern = DateTimePattern::from(pattern);

        let mut names_formatter = FixedCalendarDateTimeNames::<Gregorian, DateFieldSet>::try_new(
            icu_locale_core::locale!("haw").into(),
        )
        .unwrap();

        let date = Date::try_new_iso(2020, 1, 21)
            .unwrap()
            .to_calendar(Gregorian);

        let formatted = names_formatter
            .include_for_pattern(&datetime_pattern)
            .unwrap()
            .format(&date);

        writeable::assert_try_writeable_eq!(formatted, "i", Ok(()));
    }
}
