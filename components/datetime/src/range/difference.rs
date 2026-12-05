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
use core::cmp::Ordering;
use icu_calendar::types::YearInfo;
use icu_time::Hour;

/// The greatest difference between two datetimes.
///
/// Ordered from smallest to largest difference.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Difference {
    /// No difference (inputs are identical).
    None,
    /// Difference in fractional seconds at the most significant differing digit
    /// (leads to fallback when displayed).
    ///
    /// Ordered from finest ([`SubsecondDigits::S9`], nanoseconds) to coarsest
    /// ([`SubsecondDigits::S1`], tenths of a second), matching truncation-based
    /// subsecond formatting.
    Subsecond(SubsecondDigits),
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
    /// Returns a numeric rank ordered from smallest difference (`None`) to largest (`Incomparable`).
    const fn rank(self) -> u8 {
        match self {
            Self::None => 0,
            // Smaller SubsecondDigits (e.g. S1 = tenths) is a coarser difference than S9 (nanoseconds).
            Self::Subsecond(digits) => 10 - digits as u8,
            Self::Second => 10,
            Self::Minute => 11,
            Self::Hour => 12,
            Self::DayPeriodB => 13,
            Self::DayPeriodA => 14,
            Self::Day => 15,
            Self::Month => 16,
            Self::Year => 17,
            Self::Era => 18,
            Self::Incomparable => 19,
        }
    }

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

impl PartialOrd for Difference {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Difference {
    fn cmp(&self, other: &Self) -> Ordering {
        self.rank().cmp(&other.rank())
    }
}
/// Resolves the greatest difference between two datetimes.
///
/// If `dayperiod_names` is provided, it will be used to resolve flexible day periods (`B`).
/// If it is `None`, flexible day periods will be assumed to be the same, and only
/// standard AM/PM (`a`) will be compared.
pub(crate) fn resolve_difference(
    input1: &DateTimeInputUnchecked,
    input2: &DateTimeInputUnchecked,
    dayperiod_names: Option<&DayPeriodNames<'_>>,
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

    if input1.day_of_month != input2.day_of_month {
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

    match (input1.subsecond, input2.subsecond) {
        (Some(ns1), Some(ns2)) => {
            if let Some(digits) = resolve_subsecond_difference(ns1.number(), ns2.number()) {
                return Difference::Subsecond(digits);
            }
        }
        (None, None) => {}
        _ => {
            // One input has subseconds and the other does not (Some/None mismatch).
            // Treat as the coarsest subsecond difference so any subsecond precision
            // formats as a range while second-or-coarser precision still collapses.
            return Difference::Subsecond(SubsecondDigits::S1);
        }
    }

    Difference::None
}

/// Returns the most significant fractional digit position where `ns1` and `ns2` differ,
/// or `None` if they are equal.
///
/// Since subsecond formatting truncates lower-precision digits, two nanosecond values
/// produce the same displayed output at precision `d` if and only if their most significant
/// differing digit is finer than `d`.
fn resolve_subsecond_difference(ns1: u32, ns2: u32) -> Option<SubsecondDigits> {
    if ns1 == ns2 {
        return None;
    }
    const DIVISORS: [(u32, SubsecondDigits); 8] = [
        (100_000_000, SubsecondDigits::S1),
        (10_000_000, SubsecondDigits::S2),
        (1_000_000, SubsecondDigits::S3),
        (100_000, SubsecondDigits::S4),
        (10_000, SubsecondDigits::S5),
        (1_000, SubsecondDigits::S6),
        (100, SubsecondDigits::S7),
        (10, SubsecondDigits::S8),
    ];
    for (divisor, digits) in DIVISORS {
        if ns1 / divisor != ns2 / divisor {
            return Some(digits);
        }
    }
    Some(SubsecondDigits::S9)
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
        assert_eq!(resolve_difference(&input1, &input2, None), Difference::None);
    }

    #[test]
    fn test_year_diff() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2025, 1, 15, 10, 30, 0);
        assert_eq!(resolve_difference(&input1, &input2, None), Difference::Year);
    }

    #[test]
    fn test_month_diff() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2024, 2, 15, 10, 30, 0);
        assert_eq!(
            resolve_difference(&input1, &input2, None),
            Difference::Month
        );
    }

    #[test]
    fn test_day_diff() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2024, 1, 16, 10, 30, 0);
        assert_eq!(resolve_difference(&input1, &input2, None), Difference::Day);
    }

    #[test]
    fn test_hour_diff_same_ampm() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2024, 1, 15, 11, 30, 0);
        assert_eq!(resolve_difference(&input1, &input2, None), Difference::Hour);
    }

    #[test]
    fn test_hour_diff_different_ampm() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2024, 1, 15, 22, 30, 0); // 10 PM
        assert_eq!(
            resolve_difference(&input1, &input2, None),
            Difference::DayPeriodA
        );
    }

    #[test]
    fn test_minute_diff() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2024, 1, 15, 10, 31, 0);
        assert_eq!(
            resolve_difference(&input1, &input2, None),
            Difference::Minute
        );
    }

    #[test]
    fn test_second_diff() {
        let input1 = create_input(2024, 1, 15, 10, 30, 0);
        let input2 = create_input(2024, 1, 15, 10, 30, 1);
        assert_eq!(
            resolve_difference(&input1, &input2, None),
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

        // Identical subseconds
        assert_eq!(
            resolve_difference(&with_ns(234_000_000), &with_ns(234_000_000), None),
            Difference::None
        );

        // Differ at each fractional digit S1..=S9
        let cases = [
            (100_000_000, 200_000_000, SubsecondDigits::S1),
            (199_999_999, 200_000_000, SubsecondDigits::S1),
            (230_000_000, 240_000_000, SubsecondDigits::S2),
            (234_000_000, 235_000_000, SubsecondDigits::S3),
            (234_500_000, 234_600_000, SubsecondDigits::S4),
            (234_560_000, 234_570_000, SubsecondDigits::S5),
            (234_567_000, 234_568_000, SubsecondDigits::S6),
            (234_567_800, 234_567_900, SubsecondDigits::S7),
            (234_567_890, 234_567_880, SubsecondDigits::S8),
            (234_567_890, 234_567_891, SubsecondDigits::S9),
            (0, 1, SubsecondDigits::S9),
        ];
        for (ns1, ns2, expected) in cases {
            assert_eq!(
                resolve_difference(&with_ns(ns1), &with_ns(ns2), None),
                Difference::Subsecond(expected),
                "ns1={ns1}, ns2={ns2}"
            );
        }

        // Some/None mismatch
        let mut without_ns = with_ns(0);
        without_ns.subsecond = None;
        assert_eq!(
            resolve_difference(&with_ns(0), &without_ns, None),
            Difference::Subsecond(SubsecondDigits::S1)
        );
    }

    #[test]
    fn test_difference_ordering() {
        let ordered = [
            Difference::None,
            Difference::Subsecond(SubsecondDigits::S9),
            Difference::Subsecond(SubsecondDigits::S8),
            Difference::Subsecond(SubsecondDigits::S7),
            Difference::Subsecond(SubsecondDigits::S6),
            Difference::Subsecond(SubsecondDigits::S5),
            Difference::Subsecond(SubsecondDigits::S4),
            Difference::Subsecond(SubsecondDigits::S3),
            Difference::Subsecond(SubsecondDigits::S2),
            Difference::Subsecond(SubsecondDigits::S1),
            Difference::Second,
            Difference::Minute,
            Difference::Hour,
            Difference::DayPeriodB,
            Difference::DayPeriodA,
            Difference::Day,
            Difference::Month,
            Difference::Year,
            Difference::Era,
            Difference::Incomparable,
        ];
        for pair in ordered.windows(2) {
            assert!(pair[0] < pair[1], "{:?} should be < {:?}", pair[0], pair[1]);
        }
    }

    #[test]
    fn test_timezone_diff() {
        let mut input1 = create_input(2024, 1, 15, 10, 30, 0);
        let mut input2 = create_input(2024, 1, 15, 10, 30, 0);
        input1.zone_offset = Some(icu_time::zone::UtcOffset::zero());
        input2.zone_offset = Some(icu_time::zone::UtcOffset::try_from_seconds(3600).unwrap());
        assert_eq!(
            resolve_difference(&input1, &input2, None),
            Difference::Incomparable
        );
    }
}
