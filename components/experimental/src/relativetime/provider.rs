// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

// Provider structs must be stable
#![allow(clippy::exhaustive_structs, clippy::exhaustive_enums)]

//! Data provider struct definitions for this ICU4X component.
//!
//! Read more about data providers: [`icu_provider`]

#[cfg(feature = "datagen")]
use core::fmt::Debug;
use icu_pattern::SinglePlaceholderPattern;
use icu_plurals::provider::PluralElementsPackedCow;
use icu_provider::prelude::*;
use zerovec::VarZeroVec;

icu_provider::data_marker!(
    /// `RelativetimeSecondLongV1`
    ///
    /// Sparse relative to [`RelativetimeSecondShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeSecondLongV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeSecondShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeSecondShortV1`
    RelativetimeSecondShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `RelativetimeSecondNarrowV1`
    ///
    /// Sparse relative to [`RelativetimeSecondShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeSecondNarrowV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeSecondShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeMinuteLongV1`
    ///
    /// Sparse relative to [`RelativetimeMinuteShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeMinuteLongV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeMinuteShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeMinuteShortV1`
    RelativetimeMinuteShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `RelativetimeMinuteNarrowV1`
    ///
    /// Sparse relative to [`RelativetimeMinuteShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeMinuteNarrowV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeMinuteShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeHourLongV1`
    ///
    /// Sparse relative to [`RelativetimeHourShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeHourLongV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeHourShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeHourShortV1`
    RelativetimeHourShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `RelativetimeHourNarrowV1`
    ///
    /// Sparse relative to [`RelativetimeHourShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeHourNarrowV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeHourShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeDayLongV1`
    ///
    /// Sparse relative to [`RelativetimeDayShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeDayLongV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeDayShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeDayShortV1`
    RelativetimeDayShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `RelativetimeDayNarrowV1`
    ///
    /// Sparse relative to [`RelativetimeDayShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeDayNarrowV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeDayShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeWeekLongV1`
    ///
    /// Sparse relative to [`RelativetimeWeekShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeWeekLongV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeWeekShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeWeekShortV1`
    RelativetimeWeekShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `RelativetimeWeekNarrowV1`
    ///
    /// Sparse relative to [`RelativetimeWeekShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeWeekNarrowV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeWeekShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeMonthLongV1`
    ///
    /// Sparse relative to [`RelativetimeMonthShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeMonthLongV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeMonthShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeMonthShortV1`
    RelativetimeMonthShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `RelativetimeMonthNarrowV1`
    ///
    /// Sparse relative to [`RelativetimeMonthShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeMonthNarrowV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeMonthShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeQuarterLongV1`
    ///
    /// Sparse relative to [`RelativetimeQuarterShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeQuarterLongV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeQuarterShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeQuarterShortV1`
    RelativetimeQuarterShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `RelativetimeQuarterNarrowV1`
    ///
    /// Sparse relative to [`RelativetimeQuarterShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeQuarterNarrowV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeQuarterShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeYearLongV1`
    ///
    /// Sparse relative to [`RelativetimeYearShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeYearLongV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeYearShortV1::INFO,
    )),
);
icu_provider::data_marker!(
    /// `RelativetimeYearShortV1`
    RelativetimeYearShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `RelativetimeYearNarrowV1`
    ///
    /// Sparse relative to [`RelativetimeYearShortV1`]: entries identical
    /// to the `Short` marker across the locale fallback chain may be omitted.
    RelativetimeYearNarrowV1,
    RelativeTimePatternData<'static>,
    #[cfg(feature = "datagen")]
    overlay_base = Some(icu_provider::marker::OverlayBase::always(
        &RelativetimeYearShortV1::INFO,
    )),
);

/// Relative time format  data struct.
#[derive(Debug, Clone, PartialEq, yoke::Yokeable, zerofrom::ZeroFrom)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[cfg_attr(feature = "datagen", derive(serde::Serialize, databake::Bake))]
#[cfg_attr(feature = "datagen", databake(path = icu_experimental::relativetime::provider))]
#[yoke(prove_covariance_manually)]
pub struct RelativeTimePatternData<'data> {
    /// Index of offset 0 within `relatives` (so offset `i` is stored at `i + zero_index`).
    pub zero_index: u8,
    /// Mapping for relative times with unique names (e.g. `["yesterday", "today", "tomorrow"]`).
    /// Empty strings indicate missing entries in the contiguous range.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub relatives: VarZeroVec<'data, str>,
    /// How to display times in the past.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub past: PluralElementsPackedCow<'data, SinglePlaceholderPattern>,
    /// How to display times in the future.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub future: PluralElementsPackedCow<'data, SinglePlaceholderPattern>,
}

impl<'data> RelativeTimePatternData<'data> {
    /// Returns the relative time string for `offset` (e.g. `-1` for `"yesterday"`), if present.
    pub fn get_relative(&self, offset: i8) -> Option<&str> {
        let idx = usize::from(self.zero_index).wrapping_add_signed(isize::from(offset));
        self.relatives.as_slice().get(idx).filter(|s| !s.is_empty())
    }
}

icu_provider::data_struct!(RelativeTimePatternData<'_>, #[cfg(feature = "datagen")]);
