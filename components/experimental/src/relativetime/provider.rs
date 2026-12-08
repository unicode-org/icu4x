// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

// Provider structs must be stable
#![allow(clippy::exhaustive_structs, clippy::exhaustive_enums)]

//! Data provider struct definitions for this ICU4X component.
//!
//! Read more about data providers: [`icu_provider`]

use icu_pattern::SinglePlaceholderPattern;
use icu_plurals::provider::PluralElementsPackedULE;
use icu_provider::prelude::*;
use zerovec::{VarZeroCow, VarZeroVec};

icu_provider::data_marker!(
    /// `DatetimeRelativeSecondLongV1`
    DatetimeRelativeSecondLongV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeSecondShortV1`
    DatetimeRelativeSecondShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeSecondNarrowV1`
    DatetimeRelativeSecondNarrowV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeMinuteLongV1`
    DatetimeRelativeMinuteLongV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeMinuteShortV1`
    DatetimeRelativeMinuteShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeMinuteNarrowV1`
    DatetimeRelativeMinuteNarrowV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeHourLongV1`
    DatetimeRelativeHourLongV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeHourShortV1`
    DatetimeRelativeHourShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeHourNarrowV1`
    DatetimeRelativeHourNarrowV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeDayLongV1`
    DatetimeRelativeDayLongV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeDayShortV1`
    DatetimeRelativeDayShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeDayNarrowV1`
    DatetimeRelativeDayNarrowV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeWeekLongV1`
    DatetimeRelativeWeekLongV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeWeekShortV1`
    DatetimeRelativeWeekShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeWeekNarrowV1`
    DatetimeRelativeWeekNarrowV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeMonthLongV1`
    DatetimeRelativeMonthLongV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeMonthShortV1`
    DatetimeRelativeMonthShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeMonthNarrowV1`
    DatetimeRelativeMonthNarrowV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeQuarterLongV1`
    DatetimeRelativeQuarterLongV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeQuarterShortV1`
    DatetimeRelativeQuarterShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeQuarterNarrowV1`
    DatetimeRelativeQuarterNarrowV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeYearLongV1`
    DatetimeRelativeYearLongV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeYearShortV1`
    DatetimeRelativeYearShortV1,
    RelativeTimePatternData<'static>,
);
icu_provider::data_marker!(
    /// `DatetimeRelativeYearNarrowV1`
    DatetimeRelativeYearNarrowV1,
    RelativeTimePatternData<'static>,
);

/// Type alias for [`PluralElementsPackedULE`] with [`SinglePlaceholderPattern`].
pub type SinglePlaceholderPluralElementsULE = PluralElementsPackedULE<SinglePlaceholderPattern>;

/// Unpacked builder and serde representation for [`RelativeTimePatternData`].
#[derive(Debug, Clone, PartialEq, yoke::Yokeable, zerofrom::ZeroFrom)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[cfg_attr(feature = "datagen", derive(serde::Serialize))]
#[zerovec::make_varule(RelativeTimePatternDataULE)]
#[zerovec::derive(Debug)]
#[zerovec::skip_derive(Ord, ZeroMapKV)]
#[cfg_attr(feature = "serde", zerovec::derive(Deserialize))]
#[cfg_attr(feature = "datagen", zerovec::derive(Serialize))]
pub struct RelativeTimePatternDataBuilder<'data> {
    /// Index of offset 0 within `relatives` (so offset `i` is stored at `i + zero_index`).
    pub zero_index: u8,
    /// Mapping for relative times with unique names (e.g. `["yesterday", "today", "tomorrow"]`).
    /// Empty strings indicate missing entries in the contiguous range.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub relatives: VarZeroVec<'data, str>,
    /// How to display times in the past.
    #[cfg_attr(feature = "serde", serde(borrow))]
    #[zerovec::varule(SinglePlaceholderPluralElementsULE)]
    pub past: VarZeroCow<'data, SinglePlaceholderPluralElementsULE>,
    /// How to display times in the future.
    #[cfg_attr(feature = "serde", serde(borrow))]
    #[zerovec::varule(SinglePlaceholderPluralElementsULE)]
    pub future: VarZeroCow<'data, SinglePlaceholderPluralElementsULE>,
}

impl RelativeTimePatternDataBuilder<'_> {
    /// Encodes this builder into a packed [`RelativeTimePatternData`].
    pub fn build(&self) -> RelativeTimePatternData<'static> {
        RelativeTimePatternData(VarZeroCow::from_encodeable(self))
    }
}

impl RelativeTimePatternDataULE {
    /// Returns the relative time string for `offset` (e.g. `-1` for `"yesterday"`), if present.
    pub fn get_relative(&self, offset: i8) -> Option<&str> {
        let idx = usize::from(self.zero_index).wrapping_add_signed(isize::from(offset));
        self.relatives().get(idx).filter(|s| !s.is_empty())
    }
}

/// Relative time format data struct.
#[derive(Debug, Clone, PartialEq, yoke::Yokeable, zerofrom::ZeroFrom)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[cfg_attr(feature = "datagen", derive(serde::Serialize, databake::Bake))]
#[cfg_attr(feature = "datagen", databake(path = icu_experimental::relativetime::provider))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct RelativeTimePatternData<'data>(
    #[cfg_attr(feature = "serde", serde(borrow))] pub VarZeroCow<'data, RelativeTimePatternDataULE>,
);

impl<'data> core::ops::Deref for RelativeTimePatternData<'data> {
    type Target = RelativeTimePatternDataULE;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'a> zerofrom::ZeroFrom<'a, RelativeTimePatternDataULE> for RelativeTimePatternData<'a> {
    fn zero_from(other: &'a RelativeTimePatternDataULE) -> Self {
        Self(VarZeroCow::zero_from(other))
    }
}

icu_provider::data_struct!(
    RelativeTimePatternData<'_>,
    varule: RelativeTimePatternDataULE,
    #[cfg(feature = "datagen")]
    encode_as_varule: |v: &RelativeTimePatternData<'_>| &v.0
);

#[cfg(test)]
mod tests {
    use super::*;
    use icu_plurals::PluralElements;
    use icu_plurals::provider::FourBitMetadata;
    use zerofrom::ZeroFrom;
    use zerovec::ule::{VarULE, encode_varule_to_box};

    #[test]
    fn varule_roundtrip() {
        let past_one =
            SinglePlaceholderPattern::try_from_str("{0} day ago", Default::default()).unwrap();
        let past_other =
            SinglePlaceholderPattern::try_from_str("{0} days ago", Default::default()).unwrap();
        let future_one =
            SinglePlaceholderPattern::try_from_str("in {0} day", Default::default()).unwrap();
        let future_other =
            SinglePlaceholderPattern::try_from_str("in {0} days", Default::default()).unwrap();

        let past = PluralElements::new((FourBitMetadata::zero(), &*past_other))
            .with_one_value(Some((FourBitMetadata::zero(), &*past_one)));
        let future = PluralElements::new((FourBitMetadata::zero(), &*future_other))
            .with_one_value(Some((FourBitMetadata::zero(), &*future_one)));

        let builder = RelativeTimePatternDataBuilder {
            zero_index: 1,
            relatives: VarZeroVec::from(&["yesterday", "today", "tomorrow"]),
            past: VarZeroCow::from_encodeable(&past),
            future: VarZeroCow::from_encodeable(&future),
        };

        let boxed = encode_varule_to_box(&builder);
        let parsed = RelativeTimePatternDataULE::parse_bytes(boxed.as_bytes()).unwrap();
        assert_eq!(RelativeTimePatternDataBuilder::zero_from(parsed), builder);

        let packed = builder.build();
        assert_eq!(packed.get_relative(-1), Some("yesterday"));
        assert_eq!(packed.get_relative(0), Some("today"));
        assert_eq!(packed.get_relative(1), Some("tomorrow"));
        assert_eq!(packed.get_relative(2), None);
        assert_eq!(RelativeTimePatternData::zero_from(parsed), packed);

        assert!(RelativeTimePatternDataULE::validate_bytes(&[]).is_err());
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn stack_size() {
        assert_eq!(size_of::<RelativeTimePatternData<'static>>(), 24);
        assert_eq!(size_of::<DataPayload<DatetimeRelativeDayLongV1>>(), 32);
    }
}
