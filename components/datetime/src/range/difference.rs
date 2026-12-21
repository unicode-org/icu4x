// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#![cfg_attr(
    not(test),
    allow(
        unused,
        reason = "TODO(#5448): difference resolution is not yet used in non-test code"
    )
)]

use crate::format::DateTimeInputUnchecked;
use crate::options::SubsecondDigits;
use crate::provider::names::DayPeriodNames;
use icu_calendar::types::YearInfo;
use icu_time::Hour;

/// The greatest difference between two datetimes.
///
/// Ordered from smallest to largest difference.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Difference {
    /// No difference (inputs are identical).
    None,
    /// Difference in displayed fractional seconds (leads to fallback).
    Subsecond,
    /// Difference in second (leads to fallback).
    Second,
    /// Difference in minute.
    Minute,
    /// Difference in hour.
    Hour,
    /// Difference in flexible day period.
    DayPeriodB,
    /// Difference in standard day period (AM/PM).
    DayPeriodA,
    /// Difference in day.
    Day,
    /// Difference in month.
    Month,
    /// Difference in year.
    Year,
    /// Difference in era.
    Era,
    /// Incomparable difference (e.g., timezone difference, different calendars).
    Incomparable,
}

impl Difference {
    /// Returns whether the difference is in a time field (minute, hour, or day period).
    pub(crate) fn is_time_diff(self) -> bool {
        matches!(
            self,
            Self::Minute | Self::Hour | Self::DayPeriodB | Self::DayPeriodA
        )
    }
    /// Returns whether the difference is in a date field (day, month, year, era).
    pub(crate) fn is_date_diff(self) -> bool {
        matches!(self, Self::Day | Self::Month | Self::Year | Self::Era)
    }
}

/// Resolves the greatest difference between two datetimes.
///
/// If `dayperiod_names` is provided, it will be used to resolve flexible day periods (`B`).
/// If it is `None`, flexible day periods will be assumed to be the same, and only
/// standard AM/PM (`a`) will be compared.
///
/// If `subsecond_digits` is `Some`, fractional seconds are compared after truncating
/// to that many digits, matching subsecond formatting and ECMA-402
/// `PartitionDateTimeRangePattern`'s `[[FractionalSecondDigits]]` equality check
/// (<https://tc39.es/ecma402/#sec-partitiondatetimerangepattern>).
/// If it is `None`, subsecond differences are ignored.
pub(crate) fn resolve_difference(
    input1: &DateTimeInputUnchecked,
    input2: &DateTimeInputUnchecked,
    dayperiod_names: Option<&DayPeriodNames<'_>>,
    subsecond_digits: Option<SubsecondDigits>,
) -> Difference {
    if !input1.has_same_zone(input2) {
        return Difference::Incomparable;
    }

    // Compare Date fields
    match (input1.year, input2.year) {
        (Some(YearInfo::Era(e1)), Some(YearInfo::Era(e2))) => {
            if e1.era != e2.era {
                return Difference::Era;
            }
            if e1.year != e2.year {
                return Difference::Year;
            }
        }
        (Some(YearInfo::Cyclic(c1)), Some(YearInfo::Cyclic(c2))) => {
            if c1.related_iso != c2.related_iso {
                return Difference::Year;
            }
        }
        (None, None) => {}
        _ => {
            // One input has a year and the other does not (Some/None mismatch),
            // or they have different year types (e.g., Era vs Cyclic).
            // This is a major structural difference, so we fall back to Era
            // (the largest date-specific difference).
            return Difference::Era;
        }
    }

    let month1 = input1.month.map(|m| m.to_input());
    let month2 = input2.month.map(|m| m.to_input());
    if month1 != month2 {
        // This also catches the Some != None case in case
        // one input chooses to not use month codes. This is
        // expected: date time formatting typically needs month codes
        // to work and "unspecified" should count as a difference.
        return Difference::Month;
    }

    if input1.day_of_month != input2.day_of_month || input1.weekday != input2.weekday {
        return Difference::Day;
    }

    // Compare Time fields
    match (input1.hour, input2.hour) {
        (Some(h1), Some(h2)) => {
            if h1 != h2 {
                // Check standard AM/PM (DayPeriodA)
                let ampm1 = h1.number() < 12;
                let ampm2 = h2.number() < 12;
                if ampm1 != ampm2 {
                    return Difference::DayPeriodA;
                }

                // Check flexible day period (DayPeriodB)
                if dayperiod_names.is_some_and(|dp| has_flexible_day_period_difference(dp, h1, h2))
                {
                    return Difference::DayPeriodB;
                }
                return Difference::Hour;
            }
        }
        (None, None) => {}
        _ => {
            // One input has an hour and the other does not (Some/None mismatch).
            return Difference::Hour;
        }
    }

    if input1.minute != input2.minute {
        return Difference::Minute;
    }

    if input1.second != input2.second {
        return Difference::Second;
    }

    if let Some(digits) = subsecond_digits {
        match (input1.subsecond, input2.subsecond) {
            (Some(ns1), Some(ns2)) => {
                let divisor = digits.nanosecond_divisor();
                // Only treat a subsecond difference as a real difference if it is actually going to be displayed
                if ns1.number() / divisor != ns2.number() / divisor {
                    return Difference::Subsecond;
                }
            }
            (None, None) => {}
            _ => return Difference::Subsecond,
        }
    }

    Difference::None
}

fn has_flexible_day_period_difference(
    dayperiod_names: &DayPeriodNames<'_>,
    hour1: Hour,
    hour2: Hour,
) -> bool {
    if let Some(rules) = dayperiod_names.day_period_rules() {
        return rules.name_offset(hour1) != rules.name_offset(hour2);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use icu_calendar::Date;
    use icu_time::Time;

    fn create_input(y: i32, m: u8, d: u8, hr: u8, min: u8, sec: u8) -> DateTimeInputUnchecked {
        let mut input = DateTimeInputUnchecked::default();
        let date = Date::try_new_iso(y, m, d).unwrap();
        input.set_date_fields_unchecked(date);
        let time = Time::try_new(hr, min, sec, 0).unwrap();
        input.set_time_fields(time);
        input
    }

    #[test]
    fn test_identical() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2024, 1, 15, 10, 30, 0);
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::None
        );
    }

    #[test]
    fn test_year_diff() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2025, 1, 15, 10, 30, 0);
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::Year
        );
    }

    #[test]
    fn test_month_diff() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2024, 2, 15, 10, 30, 0);
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::Month
        );
    }

    #[test]
    fn test_day_diff() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2024, 1, 16, 10, 30, 0);
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::Day
        );
    }

    #[test]
    fn test_hour_diff_same_ampm() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2024, 1, 15, 11, 30, 0);
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::Hour
        );
    }

    #[test]
    fn test_hour_diff_different_ampm() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2024, 1, 15, 22, 30, 0); // 10 PM
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::DayPeriodA
        );
    }

    #[test]
    fn test_minute_diff() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2024, 1, 15, 10, 31, 0);
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::Minute
        );
    }

    #[test]
    fn test_second_diff() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2024, 1, 15, 10, 30, 1);
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::Second
        );
    }

    #[test]
    fn test_subsecond_diff() {
        let with_ns = |ns: u32| {
            let mut input = DateTimeInputUnchecked::default();
            let date = Date::try_new_iso(2024, 1, 15).unwrap();
            input.set_date_fields_unchecked(date);
            let time = Time::try_new(10, 30, 3, ns).unwrap();
            input.set_time_fields(time);
            input
        };

        let a = with_ns(234_000_000);
        let b = with_ns(235_000_000);

        // Identical subseconds
        assert_eq!(
            resolve_difference(&a, &a, None, Some(SubsecondDigits::S9)),
            Difference::None
        );

        // Subsecond differences ignored when subsecond_digits is None
        assert_eq!(resolve_difference(&a, &b, None, None), Difference::None);

        // .234 vs .235: equal at S1..=S2, differs at S3..=S9
        for digits in [SubsecondDigits::S1, SubsecondDigits::S2] {
            assert_eq!(
                resolve_difference(&a, &b, None, Some(digits)),
                Difference::None,
                "{digits:?}"
            );
        }
        for digits in &SubsecondDigits::VALUES[2..] {
            assert_eq!(
                resolve_difference(&a, &b, None, Some(*digits)),
                Difference::Subsecond,
                "{digits:?}"
            );
        }

        // Carry boundary (.199_999_999 vs .200_000_000): None ignores, S1 differs
        let c1 = with_ns(199_999_999);
        let c2 = with_ns(200_000_000);
        assert_eq!(resolve_difference(&c1, &c2, None, None), Difference::None);
        assert_eq!(
            resolve_difference(&c1, &c2, None, Some(SubsecondDigits::S1)),
            Difference::Subsecond
        );

        // Nanosecond boundary (0 vs 1): S8 equal, S9 differs
        let z0 = with_ns(0);
        let z1 = with_ns(1);
        assert_eq!(
            resolve_difference(&z0, &z1, None, Some(SubsecondDigits::S8)),
            Difference::None
        );
        assert_eq!(
            resolve_difference(&z0, &z1, None, Some(SubsecondDigits::S9)),
            Difference::Subsecond
        );

        // Some/None mismatch
        let mut without_ns = with_ns(0);
        without_ns.subsecond = None;
        assert_eq!(
            resolve_difference(&with_ns(0), &without_ns, None, None),
            Difference::None
        );
        assert_eq!(
            resolve_difference(&with_ns(0), &without_ns, None, Some(SubsecondDigits::S1)),
            Difference::Subsecond
        );
    }

    #[test]
    fn test_timezone_diff() {
        let mut input1 = create_input(2024, 1, 15, 10, 30, 0);
        let mut input2 = create_input(2024, 1, 15, 10, 30, 0);
        input1.zone_offset = Some(icu_time::zone::UtcOffset::zero());
        input2.zone_offset = Some(icu_time::zone::UtcOffset::try_from_seconds(3600).unwrap());
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::Incomparable
        );
    }

    #[test]
    fn test_weekday_only_diff() {
        use icu_calendar::types::Weekday;
        let input1 = DateTimeInputUnchecked {
            weekday: Some(Weekday::Friday),
            ..Default::default()
        };
        let input2 = DateTimeInputUnchecked {
            weekday: Some(Weekday::Saturday),
            ..Default::default()
        };
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::Day
        );
    }

    #[test]
    fn test_weekday_only_same() {
        use icu_calendar::types::Weekday;
        let input1 = DateTimeInputUnchecked {
            weekday: Some(Weekday::Friday),
            ..Default::default()
        };
        let input2 = DateTimeInputUnchecked {
            weekday: Some(Weekday::Friday),
            ..Default::default()
        };
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::None
        );
    }

    #[test]
    fn test_weekday_only_with_time_diff() {
        use icu_calendar::types::Weekday;
        let mut input1 = DateTimeInputUnchecked {
            weekday: Some(Weekday::Friday),
            ..Default::default()
        };
        input1.set_time_fields(Time::try_new(20, 40, 0, 0).unwrap());
        let mut input2 = DateTimeInputUnchecked {
            weekday: Some(Weekday::Saturday),
            ..Default::default()
        };
        input2.set_time_fields(Time::try_new(21, 50, 0, 0).unwrap());
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::Day
        );
    }

    #[test]
    fn test_weekday_some_none_mismatch() {
        use icu_calendar::types::Weekday;
        let input1 = DateTimeInputUnchecked {
            weekday: Some(Weekday::Friday),
            ..Default::default()
        };
        let input2 = DateTimeInputUnchecked::default();
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::Day
        );
    }

    #[test]
    fn test_same_day_of_month_different_weekday() {
        use icu_calendar::types::{DayOfMonth, Weekday};
        let input1 = DateTimeInputUnchecked {
            day_of_month: Some(DayOfMonth(9)),
            weekday: Some(Weekday::Friday),
            ..Default::default()
        };
        let input2 = DateTimeInputUnchecked {
            day_of_month: Some(DayOfMonth(9)),
            weekday: Some(Weekday::Monday),
            ..Default::default()
        };
        assert_eq!(
            resolve_difference(&input1, &input2, None, None),
            Difference::Day
        );
    }
}
