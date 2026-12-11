// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use icu_locale_core::preferences::extensions::unicode::keywords::{
    CalendarAlgorithm, HijriCalendarAlgorithm,
};
use icu_provider::prelude::*;
use zerovec::VarZeroVec;

icu_provider::data_marker!(
    /// Localized full calendar display names.
    CalendarNamesV1,
    "calendar/names/v1",
    CalendarNamesData<'static>,
);

/// Localized full names of calendar systems, stored at fixed indices.
///
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. While the serde representation of data structs is guaranteed
/// to be stable, their Rust representation might not be. Use with caution.
/// </div>
#[derive(Debug, PartialEq, Clone, yoke::Yokeable, zerofrom::ZeroFrom)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[cfg_attr(feature = "datagen", derive(serde::Serialize, databake::Bake))]
#[cfg_attr(feature = "datagen", databake(path = icu_calendar::provider))]
pub struct CalendarNamesData<'data> {
    /// Names in the order of [`CalendarNamesData::CALENDARS`].
    ///
    /// An empty string means that the locale has no name for that calendar.
    /// The vector may be shorter than [`CalendarNamesData::CALENDARS`].
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub names: VarZeroVec<'data, str>,
}

icu_provider::data_struct!(CalendarNamesData<'_>, #[cfg(feature = "datagen")]);

impl CalendarNamesData<'_> {
    /// The calendars that have a slot in [`CalendarNamesData::names`], in index order.
    ///
    /// New calendars may only be appended to this list.
    pub const CALENDARS: [CalendarAlgorithm; 18] = [
        CalendarAlgorithm::Buddhist,
        CalendarAlgorithm::Chinese,
        CalendarAlgorithm::Coptic,
        CalendarAlgorithm::Dangi,
        CalendarAlgorithm::Ethioaa,
        CalendarAlgorithm::Ethiopic,
        CalendarAlgorithm::Gregory,
        CalendarAlgorithm::Hebrew,
        CalendarAlgorithm::Indian,
        CalendarAlgorithm::Hijri(None),
        CalendarAlgorithm::Hijri(Some(HijriCalendarAlgorithm::Umalqura)),
        CalendarAlgorithm::Hijri(Some(HijriCalendarAlgorithm::Tbla)),
        CalendarAlgorithm::Hijri(Some(HijriCalendarAlgorithm::Civil)),
        CalendarAlgorithm::Hijri(Some(HijriCalendarAlgorithm::Rgsa)),
        CalendarAlgorithm::Iso8601,
        CalendarAlgorithm::Japanese,
        CalendarAlgorithm::Persian,
        CalendarAlgorithm::Roc,
    ];

    /// Returns the index of `calendar` in [`CalendarNamesData::CALENDARS`].
    pub const fn index(calendar: CalendarAlgorithm) -> Option<usize> {
        Some(match calendar {
            CalendarAlgorithm::Buddhist => 0,
            CalendarAlgorithm::Chinese => 1,
            CalendarAlgorithm::Coptic => 2,
            CalendarAlgorithm::Dangi => 3,
            CalendarAlgorithm::Ethioaa => 4,
            CalendarAlgorithm::Ethiopic => 5,
            CalendarAlgorithm::Gregory => 6,
            CalendarAlgorithm::Hebrew => 7,
            CalendarAlgorithm::Indian => 8,
            CalendarAlgorithm::Hijri(None) => 9,
            CalendarAlgorithm::Hijri(Some(HijriCalendarAlgorithm::Umalqura)) => 10,
            CalendarAlgorithm::Hijri(Some(HijriCalendarAlgorithm::Tbla)) => 11,
            CalendarAlgorithm::Hijri(Some(HijriCalendarAlgorithm::Civil)) => 12,
            CalendarAlgorithm::Hijri(Some(HijriCalendarAlgorithm::Rgsa)) => 13,
            CalendarAlgorithm::Iso8601 => 14,
            CalendarAlgorithm::Japanese => 15,
            CalendarAlgorithm::Persian => 16,
            CalendarAlgorithm::Roc => 17,
            _ => return None,
        })
    }

    /// Returns the name of `calendar`, or `None` if it is missing.
    pub fn get(&self, calendar: CalendarAlgorithm) -> Option<&str> {
        self.names
            .get(Self::index(calendar)?)
            .filter(|name| !name.is_empty())
    }
}

#[test]
fn index_matches_calendars() {
    for (i, calendar) in CalendarNamesData::CALENDARS.into_iter().enumerate() {
        assert_eq!(CalendarNamesData::index(calendar), Some(i), "{calendar:?}");
    }
}
