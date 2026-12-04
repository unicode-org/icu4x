// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Data provider struct definitions for this ICU4X component.
//!
//! Read more about data providers: [`icu_provider`]

use alloc::borrow::Cow;
use icu_pattern::{DoublePlaceholderPattern, MultiNamedPlaceholderPattern};
use icu_provider::prelude::*;
use zerovec::VarZeroCow;

icu_provider::data_marker!(
    /// `DecimalPercentV1`
    DecimalPercentV1,
    PercentEssentials<'static>
);

#[derive(Clone, PartialEq, Debug, yoke::Yokeable, zerofrom::ZeroFrom)]
#[cfg_attr(feature = "datagen", derive(serde::Serialize, databake::Bake))]
#[cfg_attr(feature = "datagen", databake(path = icu_experimental::dimension::provider::percent))]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
/// A struct including the essentials to create a Percent.
///
/// If an `approximate` or `explicit plus` are required, use the negative pattern as explained below:
/// <https://www.unicode.org/reports/tr35/tr35-numbers.html#approximate-number-formatting>
/// <https://www.unicode.org/reports/tr35/tr35-numbers.html#explicit-plus-signs>
pub struct PercentEssentials<'data> {
    #[cfg_attr(feature = "serde", serde(borrow))]
    /// Represents the standard pattern for signed percents.
    /// NOTE: placeholder `{0}` is the place of the percent value,
    ///       placeholder `{1}` is the place of the plus, minus, or approximate sign,
    ///       placeholder `{2}` is the place of the percent sign.
    pub signed_pattern: VarZeroCow<'data, MultiNamedPlaceholderPattern>,

    #[cfg_attr(feature = "serde", serde(borrow))]
    /// Represents the standard pattern for unsigned percents.
    /// NOTE: placeholder `{0}` is the place of the percent value,
    ///       placeholder `{1}` is the place of the percent sign.
    pub unsigned_pattern: VarZeroCow<'data, DoublePlaceholderPattern>,

    #[cfg_attr(feature = "serde", serde(borrow))]
    /// The localized percent sign.
    pub percent_sign: Cow<'data, str>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    /// The localized approximate sign.
    pub approximately_sign: Cow<'data, str>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    /// The localized minus sign.
    pub minus_sign: Cow<'data, str>,
    #[cfg_attr(feature = "serde", serde(borrow))]
    /// The localized plus sign.
    pub plus_sign: Cow<'data, str>,
}

icu_provider::data_struct!(PercentEssentials<'_>, #[cfg(feature = "datagen")]);
