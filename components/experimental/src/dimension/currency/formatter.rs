// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use core::fmt::Display;

use super::super::provider::currency::{
    compact::CurrencyCompactShortV1,
    essentials::{
        CurrencyEssentials, CurrencyEssentialsV1, SymbolEdgeLetters, is_alpha_next_to_number,
    },
    extended::CurrencyExtendedDataV1,
    fractions::{CurrencyFractionsV1, FractionInfo, Rounding},
    no_currency::{CurrencyPatternsNoCurrency, CurrencyPatternsNoCurrencyV1},
    patterns::CurrencyPatternsDataV1,
    symbols::{CurrencyDecimalSymbolsV1, CurrencySymbolWidth, CurrencySymbolsV1},
};
use super::CurrencyType;
use fixed_decimal::{
    Decimal as FixedDecimal, RoundingIncrement, Sign, SignedRoundingMode, UnsignedRoundingMode,
};
use icu_decimal::preferences::CompactDecimalFormatterPreferences;
use icu_decimal::{
    AbstractFormatter, CompactDecimalFormatter, DecimalFormatter, DecimalFormatterPreferences,
};
use icu_locale_core::preferences::{define_preferences, prefs_convert};
use icu_plurals::{PluralRules, PluralRulesPreferences};
use icu_provider::prelude::*;
use tinystr::TinyAsciiStr;
use writeable::Writeable;

use super::options::{CurrencyFormatterOptions, CurrencySign, CurrencyUsage};

extern crate alloc;

define_preferences!(
    /// The preferences for currency formatting.
    [Copy]
    CurrencyFormatterPreferences,
    {
        /// The user's preferred numbering system.
        ///
        /// Corresponds to the `-u-nu` in Unicode Locale Identifier.
        numbering_system: crate::dimension::preferences::NumberingSystem
    }
);

prefs_convert!(CurrencyFormatterPreferences, DecimalFormatterPreferences, {
    numbering_system
});
prefs_convert!(CurrencyFormatterPreferences, PluralRulesPreferences);
prefs_convert!(
    CurrencyFormatterPreferences,
    CompactDecimalFormatterPreferences,
    { numbering_system }
);

#[derive(Debug)]
pub(crate) enum CurrencyFormatterData {
    /// Formats using the ISO currency code while following the symbol pattern.
    IsoCodeSymbol {
        essential: DataPayload<CurrencyEssentialsV1>,
        iso_code: TinyAsciiStr<3>,
    },
    /// Formats using the ISO currency code while following the name pattern.
    IsoCodeName {
        patterns: DataPayload<CurrencyPatternsDataV1>,
        iso_code: TinyAsciiStr<3>,
        plural_rules: PluralRules,
    },
    Symbol {
        essential: DataPayload<CurrencyEssentialsV1>,
        symbol: DataPayload<CurrencySymbolsV1>,
    },
    Name {
        extended: DataPayload<CurrencyExtendedDataV1>,
        patterns: DataPayload<CurrencyPatternsDataV1>,
        plural_rules: PluralRules,
    },
    NoCurrency {
        patterns: DataPayload<CurrencyPatternsNoCurrencyV1>,
    },
}

/// Determines the behavior when the locale's symbol is intentionally empty (U+200B as a
/// CLDR hack, stored as `""` by datagen). See CLDR-19771 and CLDR-19798.
///
/// Right now, decimal currency formatting uses [`Self::NoCurrency`] (`12,345$67`).
/// TODO(#8454): Compact currency formatting uses [`Self::IsoCode`]
/// (`"1,3\u{a0}mil\u{a0}PTE"`) until CLDR-19798 is fixed.
#[derive(Debug, Clone, Copy)]
pub(crate) enum EmptySymbolFallback {
    /// Use the no-currency pattern.
    NoCurrency,
    /// Use the ISO code, so that the currency is not omitted.
    IsoCode,
}

/// A formatter for monetary values.
///
/// [`CurrencyFormatter`] supports:
///   1. Rendering in the locale's currency system.
///   2. Locale-sensitive grouping separator positions.
///
/// Read more about the options in the [`super::options`] module.
#[derive(Debug)]
pub struct CurrencyFormatter<V: AbstractFormatter> {
    value_formatter: V,
    currency_data: CurrencyFormatterData,
    /// The short compact currency patterns, which only the compact short formatters
    /// for a symbol or an ISO code have.
    compact_patterns: Option<DataPayload<CurrencyCompactShortV1>>,
    options: CurrencyFormatterOptions,
    fraction_info: FractionInfo,
}

impl<V: AbstractFormatter> CurrencyFormatter<V> {
    #[cfg(feature = "compiled_data")]
    pub(crate) fn try_new_essential(
        value_formatter: V,
        prefs: CurrencyFormatterPreferences,
        currency: CurrencyType,
        width: CurrencySymbolWidth,
        options: CurrencyFormatterOptions,
        empty_symbol_fallback: EmptySymbolFallback,
    ) -> Result<Self, DataError> {
        Self::try_new_essential_unstable(
            &crate::provider::Baked,
            value_formatter,
            prefs,
            currency,
            width,
            options,
            empty_symbol_fallback,
        )
    }

    pub(crate) fn try_new_essential_unstable<D>(
        provider: &D,
        value_formatter: V,
        prefs: CurrencyFormatterPreferences,
        currency: CurrencyType,
        width: CurrencySymbolWidth,
        options: CurrencyFormatterOptions,
        empty_symbol_fallback: EmptySymbolFallback,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyEssentialsV1>
            + DataProvider<CurrencySymbolsV1>
            + DataProvider<CurrencyPatternsNoCurrencyV1>
            + DataProvider<CurrencyFractionsV1>,
    {
        let locale = CurrencyEssentialsV1::make_locale(prefs.locale_preferences);
        let decimal_prefs = DecimalFormatterPreferences::from(&prefs);

        let req_id = decimal_prefs.nu_id(&locale);
        let default_id = DataIdentifierBorrowed::for_locale(&locale);
        let ids = req_id.into_iter().chain(core::iter::once(default_id));
        let essential = load_with_fallback::<CurrencyEssentialsV1>(provider, ids.clone())?.payload;
        let fractions: DataPayload<CurrencyFractionsV1> =
            provider.load(Default::default())?.payload;
        let fraction_info = fractions.get().resolve(currency);
        let currency_data = match DataProvider::<CurrencySymbolsV1>::load(
            provider,
            DataRequest {
                id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                    CurrencySymbolsV1::make_attributes(currency, width, &mut Default::default()),
                    &locale,
                ),
                ..Default::default()
            },
        )
        .allow_identifier_not_found()?
        {
            Some(res) if res.payload.get().is_iso_code() => CurrencyFormatterData::IsoCodeSymbol {
                essential,
                iso_code: currency.iso_code(),
            },
            // The locale intentionally has no symbol for this currency (CLDR's U+200B
            // ZERO WIDTH SPACE); see `EmptySymbolFallback`. This is different from a
            // missing entry (`None`), which falls back to the ISO code.
            Some(res) if res.payload.get().is_no_currency() => match empty_symbol_fallback {
                EmptySymbolFallback::NoCurrency => {
                    let patterns =
                        load_with_fallback::<CurrencyPatternsNoCurrencyV1>(provider, ids)?.payload;
                    CurrencyFormatterData::NoCurrency { patterns }
                }
                EmptySymbolFallback::IsoCode => CurrencyFormatterData::IsoCodeSymbol {
                    essential,
                    iso_code: currency.iso_code(),
                },
            },
            Some(res) => CurrencyFormatterData::Symbol {
                essential,
                symbol: res.payload,
            },
            None => CurrencyFormatterData::IsoCodeSymbol {
                essential,
                iso_code: currency.iso_code(),
            },
        };

        Ok(Self {
            value_formatter,
            currency_data,
            compact_patterns: None,
            options,
            fraction_info,
        })
    }

    #[cfg(feature = "compiled_data")]
    pub(crate) fn try_new_code_internal(
        value_formatter: V,
        prefs: CurrencyFormatterPreferences,
        currency: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError> {
        let locale = CurrencyEssentialsV1::make_locale(prefs.locale_preferences);
        let decimal_prefs = DecimalFormatterPreferences::from(&prefs);

        let req_id = decimal_prefs.nu_id(&locale);
        let default_id = DataIdentifierBorrowed::for_locale(&locale);
        let ids = req_id.into_iter().chain(core::iter::once(default_id));
        let essential =
            load_with_fallback::<CurrencyEssentialsV1>(&crate::provider::Baked, ids.clone())?
                .payload;
        let fractions: DataPayload<CurrencyFractionsV1> =
            crate::provider::Baked.load(Default::default())?.payload;
        let fraction_info = fractions.get().resolve(currency);

        Ok(Self {
            value_formatter,
            currency_data: CurrencyFormatterData::IsoCodeSymbol {
                essential,
                iso_code: currency.iso_code(),
            },
            compact_patterns: None,
            options,
            fraction_info,
        })
    }

    pub(crate) fn try_new_code_internal_unstable<D>(
        provider: &D,
        value_formatter: V,
        prefs: CurrencyFormatterPreferences,
        currency: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError>
    where
        D: ?Sized + DataProvider<CurrencyEssentialsV1> + DataProvider<CurrencyFractionsV1>,
    {
        let locale = CurrencyEssentialsV1::make_locale(prefs.locale_preferences);
        let decimal_prefs = DecimalFormatterPreferences::from(&prefs);

        let req_id = decimal_prefs.nu_id(&locale);
        let default_id = DataIdentifierBorrowed::for_locale(&locale);
        let ids = req_id.into_iter().chain(core::iter::once(default_id));
        let essential = load_with_fallback::<CurrencyEssentialsV1>(provider, ids.clone())?.payload;
        let fractions: DataPayload<CurrencyFractionsV1> =
            provider.load(Default::default())?.payload;
        let fraction_info = fractions.get().resolve(currency);

        Ok(Self {
            value_formatter,
            currency_data: CurrencyFormatterData::IsoCodeSymbol {
                essential,
                iso_code: currency.iso_code(),
            },
            compact_patterns: None,
            options,
            fraction_info,
        })
    }

    #[cfg(feature = "compiled_data")]
    pub(crate) fn try_new_name_internal(
        value_formatter: V,
        prefs: CurrencyFormatterPreferences,
        currency: CurrencyType,
    ) -> Result<Self, DataError> {
        let locale = CurrencyPatternsDataV1::make_locale(prefs.locale_preferences);
        let iso_code = currency.iso_code();
        let marker_attributes =
            DataMarkerAttributes::try_from_str(iso_code.as_str()).map_err(|_| {
                DataErrorKind::IdentifierNotFound
                    .into_error()
                    .with_debug_context("failed to get data marker attribute from a `CurrencyType`")
            })?;
        // According to UTS #35, if no displayName is found, the currency code itself should be used.
        // https://www.unicode.org/reports/tr35/tr35-numbers.html#Plural_Rules_in_Currency_Formatting
        let extended_opt = crate::provider::Baked
            .load(DataRequest {
                id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                    marker_attributes,
                    &locale,
                ),
                ..Default::default()
            })
            .allow_identifier_not_found()?
            .map(|res| res.payload);

        let patterns = crate::provider::Baked
            .load(DataRequest {
                id: DataIdentifierBorrowed::for_locale(&locale),
                ..Default::default()
            })?
            .payload;
        let fractions: DataPayload<CurrencyFractionsV1> =
            crate::provider::Baked.load(Default::default())?.payload;
        let fraction_info = fractions.get().resolve(currency);
        let plural_rules = PluralRules::try_new_cardinal((&prefs).into())?;

        let currency_data = match extended_opt {
            Some(extended) => CurrencyFormatterData::Name {
                extended,
                patterns,
                plural_rules,
            },
            None => CurrencyFormatterData::IsoCodeName {
                patterns,
                iso_code: currency.iso_code(),
                plural_rules,
            },
        };

        Ok(Self {
            value_formatter,
            currency_data,
            compact_patterns: None,
            options: Default::default(),
            fraction_info,
        })
    }

    pub(crate) fn try_new_name_internal_unstable<D>(
        provider: &D,
        value_formatter: V,
        prefs: CurrencyFormatterPreferences,
        currency: CurrencyType,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyExtendedDataV1>
            + DataProvider<CurrencyPatternsDataV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_plurals::provider::PluralsCardinalV1>,
    {
        let locale = CurrencyPatternsDataV1::make_locale(prefs.locale_preferences);
        let iso_code = currency.iso_code();
        let marker_attributes =
            DataMarkerAttributes::try_from_str(iso_code.as_str()).map_err(|_| {
                DataErrorKind::IdentifierNotFound
                    .into_error()
                    .with_debug_context("failed to get data marker attribute from a `CurrencyType`")
            })?;
        // According to UTS #35, if no displayName is found, the currency code itself should be used.
        // https://www.unicode.org/reports/tr35/tr35-numbers.html#Plural_Rules_in_Currency_Formatting
        let extended_opt = provider
            .load(DataRequest {
                id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                    marker_attributes,
                    &locale,
                ),
                ..Default::default()
            })
            .allow_identifier_not_found()?
            .map(|res| res.payload);

        let patterns = provider
            .load(DataRequest {
                id: DataIdentifierBorrowed::for_locale(&locale),
                ..Default::default()
            })?
            .payload;
        let fractions: DataPayload<CurrencyFractionsV1> =
            provider.load(Default::default())?.payload;
        let fraction_info = fractions.get().resolve(currency);
        let plural_rules = PluralRules::try_new_cardinal_unstable(provider, (&prefs).into())?;

        let currency_data = match extended_opt {
            Some(extended) => CurrencyFormatterData::Name {
                extended,
                patterns,
                plural_rules,
            },
            None => CurrencyFormatterData::IsoCodeName {
                patterns,
                iso_code: currency.iso_code(),
                plural_rules,
            },
        };

        Ok(Self {
            value_formatter,
            currency_data,
            compact_patterns: None,
            options: Default::default(),
            fraction_info,
        })
    }

    #[cfg(feature = "compiled_data")]
    pub(crate) fn try_new_no_currency_internal(
        value_formatter: V,
        prefs: CurrencyFormatterPreferences,
        currency: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError> {
        let locale = CurrencyEssentialsV1::make_locale(prefs.locale_preferences);
        let decimal_prefs = DecimalFormatterPreferences::from(&prefs);

        let req_id = decimal_prefs.nu_id(&locale);
        let default_id = DataIdentifierBorrowed::for_locale(&locale);
        let ids = req_id.into_iter().chain(core::iter::once(default_id));
        let patterns =
            load_with_fallback::<CurrencyPatternsNoCurrencyV1>(&crate::provider::Baked, ids)?
                .payload;
        let fractions: DataPayload<CurrencyFractionsV1> =
            crate::provider::Baked.load(Default::default())?.payload;
        let fraction_info = fractions.get().resolve(currency);

        Ok(Self {
            value_formatter,
            currency_data: CurrencyFormatterData::NoCurrency { patterns },
            compact_patterns: None,
            options,
            fraction_info,
        })
    }

    pub(crate) fn try_new_no_currency_internal_unstable<D>(
        provider: &D,
        value_formatter: V,
        prefs: CurrencyFormatterPreferences,
        currency: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError>
    where
        D: ?Sized + DataProvider<CurrencyPatternsNoCurrencyV1> + DataProvider<CurrencyFractionsV1>,
    {
        let locale = CurrencyEssentialsV1::make_locale(prefs.locale_preferences);
        let decimal_prefs = DecimalFormatterPreferences::from(&prefs);

        let req_id = decimal_prefs.nu_id(&locale);
        let default_id = DataIdentifierBorrowed::for_locale(&locale);
        let ids = req_id.into_iter().chain(core::iter::once(default_id));
        let patterns = load_with_fallback::<CurrencyPatternsNoCurrencyV1>(provider, ids)?.payload;
        let fractions: DataPayload<CurrencyFractionsV1> =
            provider.load(Default::default())?.payload;
        let fraction_info = fractions.get().resolve(currency);

        Ok(Self {
            value_formatter,
            currency_data: CurrencyFormatterData::NoCurrency { patterns },
            compact_patterns: None,
            options,
            fraction_info,
        })
    }
}

impl CurrencyFormatter<DecimalFormatter> {
    icu_provider::gen_buffer_data_constructors!(
        (
            prefs: CurrencyFormatterPreferences,
            currency_code: CurrencyType,
            options: CurrencyFormatterOptions
        ) -> error: DataError,
        functions: [
            try_new_symbol: skip,
            try_new_symbol_with_buffer_provider,
            try_new_symbol_unstable,
            Self
        ]
    );

    icu_provider::gen_buffer_data_constructors!(
        (
            prefs: CurrencyFormatterPreferences,
            currency_code: CurrencyType,
            options: CurrencyFormatterOptions
        ) -> error: DataError,
        functions: [
            try_new_symbol_narrow: skip,
            try_new_symbol_narrow_with_buffer_provider,
            try_new_symbol_narrow_unstable,
            Self
        ]
    );

    // We manually implement the compiled constructors because of the cross-crate dependency

    /// Creates a new [`CurrencyFormatter`] for formatting with short currency symbols from compiled locale data.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    #[cfg(feature = "compiled_data")]
    pub fn try_new_symbol(
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError> {
        Self::try_new_essential(
            DecimalFormatter::try_new_unstable(
                &WrappingProvider::baked(Some(currency_code)),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            CurrencySymbolsV1::SHORT,
            options,
            EmptySymbolFallback::NoCurrency,
        )
    }

    /// Creates a new [`CurrencyFormatter`] for formatting with narrow currency symbols from compiled locale data.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    #[cfg(feature = "compiled_data")]
    pub fn try_new_symbol_narrow(
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError> {
        Self::try_new_essential(
            DecimalFormatter::try_new_unstable(
                &WrappingProvider::baked(Some(currency_code)),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            CurrencySymbolsV1::NARROW,
            options,
            EmptySymbolFallback::NoCurrency,
        )
    }

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new_symbol)]
    pub fn try_new_symbol_unstable<D>(
        provider: &D,
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyEssentialsV1>
            + DataProvider<CurrencySymbolsV1>
            + DataProvider<CurrencyPatternsNoCurrencyV1>
            + DataProvider<CurrencyDecimalSymbolsV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>,
    {
        Self::try_new_essential_unstable(
            provider,
            DecimalFormatter::try_new_unstable(
                &WrappingProvider::new(provider, Some(currency_code)),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            CurrencySymbolsV1::SHORT,
            options,
            EmptySymbolFallback::NoCurrency,
        )
    }

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new_symbol_narrow)]
    pub fn try_new_symbol_narrow_unstable<D>(
        provider: &D,
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyEssentialsV1>
            + DataProvider<CurrencySymbolsV1>
            + DataProvider<CurrencyPatternsNoCurrencyV1>
            + DataProvider<CurrencyDecimalSymbolsV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>,
    {
        Self::try_new_essential_unstable(
            provider,
            DecimalFormatter::try_new_unstable(
                &WrappingProvider::new(provider, Some(currency_code)),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            CurrencySymbolsV1::NARROW,
            options,
            EmptySymbolFallback::NoCurrency,
        )
    }

    icu_provider::gen_buffer_data_constructors!(
        (
            prefs: CurrencyFormatterPreferences,
            currency_code: CurrencyType,
            options: CurrencyFormatterOptions
        ) -> error: DataError,
        functions: [
            try_new_code: skip,
            try_new_code_with_buffer_provider,
            try_new_code_unstable,
            Self
        ]
    );

    /// Creates a new [`CurrencyFormatter`] for formatting using the 3-letter ISO currency code from compiled locale data.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    /// ```
    /// use icu::experimental::dimension::currency::CurrencyType;
    /// use icu::experimental::dimension::currency::formatter::CurrencyFormatter;
    /// use icu::locale::locale;
    /// use icu::locale::preferences::extensions::unicode::keywords::currency;
    /// use writeable::assert_writeable_eq;
    ///
    /// let currency_preferences = locale!("en-US").into();
    /// let currency_code = currency!("USD");
    /// let fmt = CurrencyFormatter::try_new_code(
    ///     currency_preferences,
    ///     currency_code,
    ///     Default::default(),
    /// )
    /// .unwrap();
    /// let value = "12345.67".parse().unwrap();
    /// assert_writeable_eq!(
    ///     fmt.format_fixed_decimal(&value),
    ///     "USD\u{a0}12,345.67"
    /// );
    /// ```
    #[cfg(feature = "compiled_data")]
    pub fn try_new_code(
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError> {
        Self::try_new_code_internal(
            DecimalFormatter::try_new_unstable(
                &WrappingProvider::baked(Some(currency_code)),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            options,
        )
    }

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new_code)]
    pub fn try_new_code_unstable<D>(
        provider: &D,
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyEssentialsV1>
            + DataProvider<CurrencyDecimalSymbolsV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>,
    {
        Self::try_new_code_internal_unstable(
            provider,
            DecimalFormatter::try_new_unstable(
                &WrappingProvider::new(provider, Some(currency_code)),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            options,
        )
    }

    icu_provider::gen_buffer_data_constructors!(
        (prefs: CurrencyFormatterPreferences, currency_code: CurrencyType) -> error: DataError,
        functions: [
            try_new_name: skip,
            try_new_name_with_buffer_provider,
            try_new_name_unstable,
            Self
        ]
    );

    /// Creates a new [`CurrencyFormatter`] for formatting with full currency display names from compiled locale data.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    /// ```
    /// use icu::experimental::dimension::currency::CurrencyType;
    /// use icu::experimental::dimension::currency::formatter::CurrencyFormatter;
    /// use icu::locale::locale;
    /// use icu::locale::preferences::extensions::unicode::keywords::currency;
    /// use writeable::assert_writeable_eq;
    ///
    /// let currency_preferences = locale!("en-US").into();
    /// let currency_code = currency!("USD");
    /// let fmt =
    ///     CurrencyFormatter::try_new_name(currency_preferences, currency_code)
    ///         .unwrap();
    /// let value = "12345.67".parse().unwrap();
    /// assert_writeable_eq!(
    ///     fmt.format_fixed_decimal(&value),
    ///     "12,345.67 US dollars"
    /// );
    /// ```
    #[cfg(feature = "compiled_data")]
    pub fn try_new_name(
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
    ) -> Result<Self, DataError> {
        Self::try_new_name_internal(
            DecimalFormatter::try_new_unstable(
                &WrappingProvider::baked(Some(currency_code)),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
        )
    }

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new_name)]
    pub fn try_new_name_unstable<D>(
        provider: &D,
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyExtendedDataV1>
            + DataProvider<CurrencyPatternsDataV1>
            + DataProvider<CurrencyDecimalSymbolsV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>
            + DataProvider<icu_plurals::provider::PluralsCardinalV1>,
    {
        Self::try_new_name_internal_unstable(
            provider,
            DecimalFormatter::try_new_unstable(
                &WrappingProvider::new(provider, Some(currency_code)),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
        )
    }

    icu_provider::gen_buffer_data_constructors!(
        (prefs: CurrencyFormatterPreferences, currency_code: CurrencyType, options: CurrencyFormatterOptions) -> error: DataError,
        functions: [
            try_new_no_currency: skip,
            try_new_no_currency_with_buffer_provider,
            try_new_no_currency_unstable,
            Self
        ]
    );

    /// Creates a new [`CurrencyFormatter`] for formatting currency amounts without a currency symbol, code, or name from compiled locale data.
    ///
    /// The currency code is used to determine the number of decimal digits and rounding for the format.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    /// ```
    /// use icu::experimental::dimension::currency::CurrencyType;
    /// use icu::experimental::dimension::currency::formatter::CurrencyFormatter;
    /// use icu::locale::locale;
    /// use icu::locale::preferences::extensions::unicode::keywords::currency;
    /// use writeable::assert_writeable_eq;
    ///
    /// let currency_preferences = locale!("en-US").into();
    /// let currency_code = currency!("USD");
    /// let fmt = CurrencyFormatter::try_new_no_currency(
    ///     currency_preferences,
    ///     currency_code,
    ///     Default::default(),
    /// )
    /// .unwrap();
    /// let value = "12345.67".parse().unwrap();
    /// assert_writeable_eq!(fmt.format_fixed_decimal(&value), "12,345.67");
    /// ```
    #[cfg(feature = "compiled_data")]
    pub fn try_new_no_currency(
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError> {
        Self::try_new_no_currency_internal(
            DecimalFormatter::try_new_unstable(
                &WrappingProvider::baked(Some(currency_code)),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            options,
        )
    }

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new_no_currency)]
    pub fn try_new_no_currency_unstable<D>(
        provider: &D,
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyPatternsNoCurrencyV1>
            + DataProvider<CurrencyDecimalSymbolsV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>,
    {
        Self::try_new_no_currency_internal_unstable(
            provider,
            DecimalFormatter::try_new_unstable(
                &WrappingProvider::new(provider, Some(currency_code)),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            options,
        )
    }
}

/// Provides the decimal symbols for formatting amounts of a currency.
///
/// These are the first of the following that the locale has:
/// 1. the symbols of the currency (`PTE` in `pt-PT` has the decimal separator `$`),
/// 2. the symbols for all currencies (`fr-CH` has the decimal separator `.`),
/// 3. the standard decimal symbols.
///
/// TODO(#8454): Compact currency formatting passes no currency, which skips the first
/// step, until CLDR-19798 is fixed.
struct WrappingProvider<'a, D1: ?Sized, D2: ?Sized, D3: ?Sized>(
    &'a D1,
    &'a D2,
    &'a D3,
    Option<CurrencyType>,
);

impl<'a, D: ?Sized> WrappingProvider<'a, D, D, D> {
    fn new(provider: &'a D, currency: Option<CurrencyType>) -> Self {
        Self(provider, provider, provider, currency)
    }
}

#[cfg(feature = "compiled_data")]
impl
    WrappingProvider<
        'static,
        crate::provider::Baked,
        icu_decimal::provider::Baked,
        icu_plurals::provider::Baked,
    >
{
    /// Provides the compiled data.
    fn baked(currency: Option<CurrencyType>) -> Self {
        Self(
            &crate::provider::Baked,
            &icu_decimal::provider::Baked,
            &icu_plurals::provider::Baked,
            currency,
        )
    }
}

impl<
    D1: ?Sized + DataProvider<CurrencyDecimalSymbolsV1>,
    D2: ?Sized + DataProvider<icu_decimal::provider::DecimalSymbolsV1>,
    D3: ?Sized,
> DataProvider<icu_decimal::provider::DecimalSymbolsV1> for WrappingProvider<'_, D1, D2, D3>
{
    fn load(
        &self,
        req: DataRequest,
    ) -> Result<DataResponse<icu_decimal::provider::DecimalSymbolsV1>, DataError> {
        let nu =
            icu_decimal::provider::DecimalSymbolsV1::parse_attributes(req.id.marker_attributes);

        // The symbols of the currency, if there is one, then the symbols for all currencies.
        for currency in self.3.into_iter().map(Some).chain([None]) {
            if let Some(x) = self
                .0
                .load(DataRequest {
                    id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                        CurrencyDecimalSymbolsV1::make_attributes(
                            nu,
                            currency,
                            &mut Default::default(),
                        ),
                        req.id.locale,
                    ),
                    metadata: {
                        let mut m = req.metadata;
                        m.silent = true;
                        m
                    },
                })
                .allow_identifier_not_found()?
            {
                return Ok(x.cast());
            }
        }

        self.1.load(req)
    }
}

impl<D1: ?Sized, D2: ?Sized + DataProvider<icu_decimal::provider::DecimalDigitsV1>, D3: ?Sized>
    DataProvider<icu_decimal::provider::DecimalDigitsV1> for WrappingProvider<'_, D1, D2, D3>
{
    fn load(
        &self,
        req: DataRequest,
    ) -> Result<DataResponse<icu_decimal::provider::DecimalDigitsV1>, DataError> {
        self.1.load(req)
    }
}

impl<
    D1: ?Sized,
    D2: ?Sized + DataProvider<icu_decimal::provider::DecimalCompactShortV1>,
    D3: ?Sized,
> DataProvider<icu_decimal::provider::DecimalCompactShortV1> for WrappingProvider<'_, D1, D2, D3>
{
    fn load(
        &self,
        req: DataRequest,
    ) -> Result<DataResponse<icu_decimal::provider::DecimalCompactShortV1>, DataError> {
        self.1.load(req)
    }
}

impl<D1: ?Sized, D2: ?Sized + DataProvider<icu_decimal::provider::DecimalCompactLongV1>, D3: ?Sized>
    DataProvider<icu_decimal::provider::DecimalCompactLongV1> for WrappingProvider<'_, D1, D2, D3>
{
    fn load(
        &self,
        req: DataRequest,
    ) -> Result<DataResponse<icu_decimal::provider::DecimalCompactLongV1>, DataError> {
        self.1.load(req)
    }
}

impl<D1: ?Sized, D2: ?Sized, D3: ?Sized + DataProvider<icu_plurals::provider::PluralsCardinalV1>>
    DataProvider<icu_plurals::provider::PluralsCardinalV1> for WrappingProvider<'_, D1, D2, D3>
{
    fn load(
        &self,
        req: DataRequest,
    ) -> Result<DataResponse<icu_plurals::provider::PluralsCardinalV1>, DataError> {
        self.2.load(req)
    }
}

impl CurrencyFormatter<CompactDecimalFormatter> {
    /// Loads the short compact currency patterns, for the compact short formatters with
    /// a symbol or an ISO code.
    fn with_short_patterns<D>(
        mut self,
        provider: &D,
        prefs: CurrencyFormatterPreferences,
    ) -> Result<Self, DataError>
    where
        D: ?Sized + DataProvider<CurrencyCompactShortV1>,
    {
        let locale = CurrencyCompactShortV1::make_locale(prefs.locale_preferences);
        let decimal_prefs = DecimalFormatterPreferences::from(&prefs);
        let ids = decimal_prefs
            .nu_id(&locale)
            .into_iter()
            .chain([DataIdentifierBorrowed::for_locale(&locale)]);
        self.compact_patterns = Some(load_with_fallback(provider, ids)?.payload);
        Ok(self)
    }

    icu_provider::gen_buffer_data_constructors!(
        (
            prefs: CurrencyFormatterPreferences,
            currency_code: CurrencyType,
            options: CurrencyFormatterOptions
        ) -> error: DataError,
        functions: [
            try_new_compact_symbol: skip,
            try_new_compact_symbol_with_buffer_provider,
            try_new_compact_symbol_unstable,
            Self
        ]
    );

    icu_provider::gen_buffer_data_constructors!(
        (
            prefs: CurrencyFormatterPreferences,
            currency_code: CurrencyType,
            options: CurrencyFormatterOptions
        ) -> error: DataError,
        functions: [
            try_new_compact_symbol_narrow: skip,
            try_new_compact_symbol_narrow_with_buffer_provider,
            try_new_compact_symbol_narrow_unstable,
            Self
        ]
    );

    icu_provider::gen_buffer_data_constructors!(
        (
            prefs: CurrencyFormatterPreferences,
            currency_code: CurrencyType,
            options: CurrencyFormatterOptions
        ) -> error: DataError,
        functions: [
            try_new_compact_code: skip,
            try_new_compact_code_with_buffer_provider,
            try_new_compact_code_unstable,
            Self
        ]
    );

    icu_provider::gen_buffer_data_constructors!(
        (prefs: CurrencyFormatterPreferences, currency_code: CurrencyType) -> error: DataError,
        functions: [
            try_new_compact_name: skip,
            try_new_compact_name_with_buffer_provider,
            try_new_compact_name_unstable,
            Self
        ]
    );

    icu_provider::gen_buffer_data_constructors!(
        (
            prefs: CurrencyFormatterPreferences,
            currency_code: CurrencyType,
            options: CurrencyFormatterOptions
        ) -> error: DataError,
        functions: [
            try_new_compact_long_symbol: skip,
            try_new_compact_long_symbol_with_buffer_provider,
            try_new_compact_long_symbol_unstable,
            Self
        ]
    );

    icu_provider::gen_buffer_data_constructors!(
        (
            prefs: CurrencyFormatterPreferences,
            currency_code: CurrencyType,
            options: CurrencyFormatterOptions
        ) -> error: DataError,
        functions: [
            try_new_compact_long_symbol_narrow: skip,
            try_new_compact_long_symbol_narrow_with_buffer_provider,
            try_new_compact_long_symbol_narrow_unstable,
            Self
        ]
    );

    icu_provider::gen_buffer_data_constructors!(
        (
            prefs: CurrencyFormatterPreferences,
            currency_code: CurrencyType,
            options: CurrencyFormatterOptions
        ) -> error: DataError,
        functions: [
            try_new_compact_long_code: skip,
            try_new_compact_long_code_with_buffer_provider,
            try_new_compact_long_code_unstable,
            Self
        ]
    );

    icu_provider::gen_buffer_data_constructors!(
        (prefs: CurrencyFormatterPreferences, currency_code: CurrencyType) -> error: DataError,
        functions: [
            try_new_compact_long_name: skip,
            try_new_compact_long_name_with_buffer_provider,
            try_new_compact_long_name_unstable,
            Self
        ]
    );

    /// Creates a new [`CurrencyFormatter`] for compact short number formatting with short currency symbols from compiled locale data.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    #[cfg(feature = "compiled_data")]
    pub fn try_new_compact_symbol(
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError> {
        Self::try_new_essential(
            CompactDecimalFormatter::try_new_short_unstable(
                &WrappingProvider::baked(None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            CurrencySymbolsV1::SHORT,
            options,
            EmptySymbolFallback::IsoCode,
        )?
        .with_short_patterns(&crate::provider::Baked, prefs)
    }

    /// Creates a new [`CurrencyFormatter`] for compact short number formatting with narrow currency symbols from compiled locale data.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    #[cfg(feature = "compiled_data")]
    pub fn try_new_compact_symbol_narrow(
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError> {
        Self::try_new_essential(
            CompactDecimalFormatter::try_new_short_unstable(
                &WrappingProvider::baked(None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            CurrencySymbolsV1::NARROW,
            options,
            EmptySymbolFallback::IsoCode,
        )?
        .with_short_patterns(&crate::provider::Baked, prefs)
    }

    /// Creates a new [`CurrencyFormatter`] for compact short number formatting using the 3-letter ISO currency code from compiled locale data.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    #[cfg(feature = "compiled_data")]
    pub fn try_new_compact_code(
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError> {
        Self::try_new_code_internal(
            CompactDecimalFormatter::try_new_short_unstable(
                &WrappingProvider::baked(None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            options,
        )?
        .with_short_patterns(&crate::provider::Baked, prefs)
    }

    /// Creates a new [`CurrencyFormatter`] for compact short number formatting with full currency display names from compiled locale data.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    #[cfg(feature = "compiled_data")]
    pub fn try_new_compact_name(
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
    ) -> Result<Self, DataError> {
        Self::try_new_name_internal(
            CompactDecimalFormatter::try_new_short_unstable(
                &WrappingProvider::baked(None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
        )
    }

    /// Creates a new [`CurrencyFormatter`] for compact long number formatting with short currency symbols from compiled locale data.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    #[cfg(feature = "compiled_data")]
    pub fn try_new_compact_long_symbol(
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError> {
        Self::try_new_essential(
            CompactDecimalFormatter::try_new_long_unstable(
                &WrappingProvider::baked(None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            CurrencySymbolsV1::SHORT,
            options,
            EmptySymbolFallback::IsoCode,
        )
    }

    /// Creates a new [`CurrencyFormatter`] for compact long number formatting with narrow currency symbols from compiled locale data.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    #[cfg(feature = "compiled_data")]
    pub fn try_new_compact_long_symbol_narrow(
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError> {
        Self::try_new_essential(
            CompactDecimalFormatter::try_new_long_unstable(
                &WrappingProvider::baked(None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            CurrencySymbolsV1::NARROW,
            options,
            EmptySymbolFallback::IsoCode,
        )
    }

    /// Creates a new [`CurrencyFormatter`] for compact long number formatting using the 3-letter ISO currency code from compiled locale data.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    #[cfg(feature = "compiled_data")]
    pub fn try_new_compact_long_code(
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError> {
        Self::try_new_code_internal(
            CompactDecimalFormatter::try_new_long_unstable(
                &WrappingProvider::baked(None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            options,
        )
    }

    /// Creates a new [`CurrencyFormatter`] for compact long number formatting with full currency display names from compiled locale data.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    #[cfg(feature = "compiled_data")]
    pub fn try_new_compact_long_name(
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
    ) -> Result<Self, DataError> {
        Self::try_new_name_internal(
            CompactDecimalFormatter::try_new_long_unstable(
                &WrappingProvider::baked(None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
        )
    }

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new_compact_symbol)]
    pub fn try_new_compact_symbol_unstable<D>(
        provider: &D,
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyEssentialsV1>
            + DataProvider<CurrencyCompactShortV1>
            + DataProvider<CurrencySymbolsV1>
            + DataProvider<CurrencyPatternsNoCurrencyV1>
            + DataProvider<CurrencyDecimalSymbolsV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_decimal::provider::DecimalCompactShortV1>
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>
            + DataProvider<icu_plurals::provider::PluralsCardinalV1>,
    {
        Self::try_new_essential_unstable(
            provider,
            CompactDecimalFormatter::try_new_short_unstable(
                &WrappingProvider::new(provider, None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            CurrencySymbolsV1::SHORT,
            options,
            EmptySymbolFallback::IsoCode,
        )?
        .with_short_patterns(provider, prefs)
    }

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new_compact_symbol_narrow)]
    pub fn try_new_compact_symbol_narrow_unstable<D>(
        provider: &D,
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyEssentialsV1>
            + DataProvider<CurrencyCompactShortV1>
            + DataProvider<CurrencySymbolsV1>
            + DataProvider<CurrencyPatternsNoCurrencyV1>
            + DataProvider<CurrencyDecimalSymbolsV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_decimal::provider::DecimalCompactShortV1>
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>
            + DataProvider<icu_plurals::provider::PluralsCardinalV1>,
    {
        Self::try_new_essential_unstable(
            provider,
            CompactDecimalFormatter::try_new_short_unstable(
                &WrappingProvider::new(provider, None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            CurrencySymbolsV1::NARROW,
            options,
            EmptySymbolFallback::IsoCode,
        )?
        .with_short_patterns(provider, prefs)
    }

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new_compact_name)]
    pub fn try_new_compact_name_unstable<D>(
        provider: &D,
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyExtendedDataV1>
            + DataProvider<CurrencyPatternsDataV1>
            + DataProvider<CurrencyDecimalSymbolsV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>
            + DataProvider<icu_plurals::provider::PluralsCardinalV1>
            + DataProvider<icu_decimal::provider::DecimalCompactShortV1>,
    {
        Self::try_new_name_internal_unstable(
            provider,
            CompactDecimalFormatter::try_new_short_unstable(
                &WrappingProvider::new(provider, None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
        )
    }

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new_compact_long_symbol)]
    pub fn try_new_compact_long_symbol_unstable<D>(
        provider: &D,
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyEssentialsV1>
            + DataProvider<CurrencySymbolsV1>
            + DataProvider<CurrencyPatternsNoCurrencyV1>
            + DataProvider<CurrencyDecimalSymbolsV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_decimal::provider::DecimalCompactLongV1>
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>
            + DataProvider<icu_plurals::provider::PluralsCardinalV1>,
    {
        Self::try_new_essential_unstable(
            provider,
            CompactDecimalFormatter::try_new_long_unstable(
                &WrappingProvider::new(provider, None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            CurrencySymbolsV1::SHORT,
            options,
            EmptySymbolFallback::IsoCode,
        )
    }

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new_compact_long_symbol_narrow)]
    pub fn try_new_compact_long_symbol_narrow_unstable<D>(
        provider: &D,
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyEssentialsV1>
            + DataProvider<CurrencySymbolsV1>
            + DataProvider<CurrencyPatternsNoCurrencyV1>
            + DataProvider<CurrencyDecimalSymbolsV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_decimal::provider::DecimalCompactLongV1>
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>
            + DataProvider<icu_plurals::provider::PluralsCardinalV1>,
    {
        Self::try_new_essential_unstable(
            provider,
            CompactDecimalFormatter::try_new_long_unstable(
                &WrappingProvider::new(provider, None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            CurrencySymbolsV1::NARROW,
            options,
            EmptySymbolFallback::IsoCode,
        )
    }

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new_compact_long_name)]
    pub fn try_new_compact_long_name_unstable<D>(
        provider: &D,
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyExtendedDataV1>
            + DataProvider<CurrencyPatternsDataV1>
            + DataProvider<CurrencyDecimalSymbolsV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>
            + DataProvider<icu_plurals::provider::PluralsCardinalV1>
            + DataProvider<icu_decimal::provider::DecimalCompactLongV1>,
    {
        Self::try_new_name_internal_unstable(
            provider,
            CompactDecimalFormatter::try_new_long_unstable(
                &WrappingProvider::new(provider, None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
        )
    }

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new_compact_code)]
    pub fn try_new_compact_code_unstable<D>(
        provider: &D,
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyEssentialsV1>
            + DataProvider<CurrencyCompactShortV1>
            + DataProvider<CurrencyDecimalSymbolsV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_decimal::provider::DecimalCompactShortV1>
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>
            + DataProvider<icu_plurals::provider::PluralsCardinalV1>,
    {
        Self::try_new_code_internal_unstable(
            provider,
            CompactDecimalFormatter::try_new_short_unstable(
                &WrappingProvider::new(provider, None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            options,
        )?
        .with_short_patterns(provider, prefs)
    }

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new_compact_long_code)]
    pub fn try_new_compact_long_code_unstable<D>(
        provider: &D,
        prefs: CurrencyFormatterPreferences,
        currency_code: CurrencyType,
        options: CurrencyFormatterOptions,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<CurrencyEssentialsV1>
            + DataProvider<CurrencyDecimalSymbolsV1>
            + DataProvider<CurrencyFractionsV1>
            + DataProvider<icu_decimal::provider::DecimalCompactLongV1>
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>
            + DataProvider<icu_plurals::provider::PluralsCardinalV1>,
    {
        Self::try_new_code_internal_unstable(
            provider,
            CompactDecimalFormatter::try_new_long_unstable(
                &WrappingProvider::new(provider, None),
                (&prefs).into(),
                Default::default(),
            )?,
            prefs,
            currency_code,
            options,
        )
    }
}

impl<V: AbstractFormatter> CurrencyFormatter<V> {
    /// Formats a [`FixedDecimal`] value.
    ///
    /// # Examples
    /// ```
    /// use icu::experimental::dimension::currency::CurrencyType;
    /// use icu::experimental::dimension::currency::formatter::CurrencyFormatter;
    /// use icu::locale::locale;
    /// use icu::locale::preferences::extensions::unicode::keywords::currency;
    /// use writeable::assert_writeable_eq;
    ///
    /// let currency_preferences = locale!("en-US").into();
    /// let currency_code = currency!("USD");
    /// let fmt = CurrencyFormatter::try_new_symbol(
    ///     currency_preferences,
    ///     currency_code,
    ///     Default::default(),
    /// )
    /// .unwrap();
    /// let value = "12345.67".parse().unwrap();
    /// assert_writeable_eq!(fmt.format_fixed_decimal(&value), "$12,345.67");
    /// ```
    ///
    /// ```
    /// use icu::experimental::dimension::currency::CurrencyType;
    /// use icu::experimental::dimension::currency::formatter::CurrencyFormatter;
    /// use icu::locale::locale;
    /// use icu::locale::preferences::extensions::unicode::keywords::currency;
    /// use writeable::assert_writeable_eq;
    ///
    /// let currency_preferences = locale!("en-US").into();
    /// let currency_code = currency!("USD");
    /// let fmt = CurrencyFormatter::try_new_compact_symbol(
    ///     currency_preferences,
    ///     currency_code,
    ///     Default::default(),
    /// )
    /// .unwrap();
    /// let value = "12345.67".parse().unwrap();
    /// assert_writeable_eq!(fmt.format_fixed_decimal(&value), "$12K");
    /// ```
    ///
    /// ```
    /// use icu::experimental::dimension::currency::CurrencyType;
    /// use icu::experimental::dimension::currency::formatter::CurrencyFormatter;
    /// use icu::locale::locale;
    /// use icu::locale::preferences::extensions::unicode::keywords::currency;
    /// use writeable::assert_writeable_eq;
    ///
    /// let currency_preferences = locale!("en-US").into();
    /// let currency_code = currency!("USD");
    /// let fmt = CurrencyFormatter::try_new_compact_long_symbol(
    ///     currency_preferences,
    ///     currency_code,
    ///     Default::default(),
    /// )
    /// .unwrap();
    /// let value = "12345.67".parse().unwrap();
    /// assert_writeable_eq!(fmt.format_fixed_decimal(&value), "$12 thousand");
    /// ```
    pub fn format_fixed_decimal<'l>(
        &'l self,
        value: &'l FixedDecimal,
    ) -> impl Writeable + Display + 'l {
        // TODO(#8146): Evaluate if FixedDecimal is the correct input type or if we should use
        // an exact decimal/money representation.
        // Per UTS #35 (LDML Part 3: Numbers, Section 3.8, Rule 3 in Compact Number Formatting):
        // "If the element value of P is '0', then use the corresponding non-compact number formatting instead,"
        //
        // Specifically, when compact formatters handle uncompacted fallback values below 1,000 ("0" pattern):
        // * Per UTS #35: Suffix abbreviation and division steps ("K", "M") are skipped in favor of standard currency format.
        // * Per current ICU4X implementation: `CompactDecimalFormatter` trims trailing fractional zeros by default
        //   (rendering e.g. "$12" instead of "$12.00").
        // * Currency fraction precision is applied uniformly without type-level switches, relying on the underlying
        //   formatter (such as `CompactDecimalFormatter`) to handle magnitude-based trailing zero trimming.
        let rounded_value = apply_precision(value.clone(), self.fraction_info, self.options.usage);
        let sign = rounded_value.sign;
        let format_unsigned = |value| V::format_unsigned(&self.value_formatter, value);

        // The sign goes either on the whole pattern (`pattern_sign`) or on the number
        // alone (`number_sign`); the other one is `Sign::None`.
        let (formatted_value, pattern, currency_str, pattern_sign, number_sign) = match &self
            .currency_data
        {
            CurrencyFormatterData::IsoCodeSymbol {
                essential,
                iso_code,
            } => {
                let (formatted_value, pattern, sign) =
                    self.format_for_symbol(rounded_value, essential.get(), SymbolEdgeLetters::Both);
                (
                    formatted_value,
                    pattern,
                    iso_code.as_str(),
                    sign,
                    Sign::None,
                )
            }
            CurrencyFormatterData::IsoCodeName {
                patterns,
                iso_code,
                plural_rules,
            } => {
                let formatted_value = format_unsigned(rounded_value.absolute);
                let operands = V::plural_operands(&formatted_value);
                let pattern = patterns.get().get(operands, plural_rules);
                (
                    formatted_value,
                    pattern,
                    iso_code.as_str(),
                    Sign::None,
                    sign,
                )
            }
            CurrencyFormatterData::Symbol { essential, symbol } => {
                let symbol = symbol.get();
                let (formatted_value, pattern, sign) =
                    self.format_for_symbol(rounded_value, essential.get(), symbol.edge_letters());
                (formatted_value, pattern, symbol.as_str(), sign, Sign::None)
            }
            CurrencyFormatterData::Name {
                extended,
                patterns,
                plural_rules,
            } => {
                let formatted_value = format_unsigned(rounded_value.absolute);
                let operands = V::plural_operands(&formatted_value);
                let currency_str = extended.get().get(operands, plural_rules);
                let pattern = patterns.get().get(operands, plural_rules);
                (formatted_value, pattern, currency_str, Sign::None, sign)
            }
            CurrencyFormatterData::NoCurrency { patterns } => {
                let (pattern, sign) =
                    select_no_currency_pattern(patterns.get(), self.options.sign, sign);
                let formatted_value = format_unsigned(rounded_value.absolute);
                (formatted_value, pattern, "", sign, Sign::None)
            }
        };

        // Per UTS #35 (Section 3.2.1), when no explicit negative subpattern exists, the negative format
        // is formed by prepending the localized minus sign to the entire positive pattern (e.g., `-$12K`).
        // `format_sign` is applied as the outermost wrapper around the interpolated currency string.
        // (If an explicit negative pattern was selected, `pattern_sign` is `Sign::None` so this is a no-op).
        //
        // The name formats are different: UTS #35 (Currencies) formats the number with the
        // decimal pattern, then puts it in `{0}` of the unit pattern. The sign stays with
        // the number when the name comes first (`si`: `{1}{0}`).
        V::format_sign(
            &self.value_formatter,
            pattern.interpolate((
                V::format_sign(&self.value_formatter, formatted_value, number_sign),
                currency_str,
            )),
            pattern_sign,
        )
    }

    /// Formats the number for a symbol or an ISO code, and selects the pattern that puts
    /// them together. Returns the sign to put on the whole pattern.
    fn format_for_symbol<'l>(
        &'l self,
        value: FixedDecimal,
        essentials: &'l CurrencyEssentials<'_>,
        letters: SymbolEdgeLetters,
    ) -> (
        V::FormattedUnsigned<'l>,
        &'l icu_pattern::DoublePlaceholderPattern,
        Sign,
    ) {
        // UTS #35 (Compact Number Formats): a compact currency amount uses the short
        // currency pattern for its magnitude (`¤0K`), and an amount that has none uses
        // the standard currency pattern.
        //
        // CLDR has no compact accounting patterns, so an accounting amount keeps the
        // standard patterns around the compact number (`($12K)`).
        if let Some(patterns) = &self.compact_patterns
            && self.options.sign == CurrencySign::Standard
        {
            let patterns = patterns.get();
            let for_patterns = |patterns| {
                V::format_unsigned_for_patterns(&self.value_formatter, &value.absolute, patterns)
            };
            let (formatted_value, pattern) = for_patterns(&patterns.standard);
            let (pattern, sign) = match pattern {
                // TODO(#8933): use the negative subpattern (`sw` has `¤ elfu -0`).
                Some(pattern) if is_alpha_next_to_number(pattern, letters) => (
                    for_patterns(&patterns.alpha_next_to_number)
                        .1
                        .unwrap_or(pattern),
                    value.sign,
                ),
                Some(pattern) => (pattern, value.sign),
                None => {
                    select_essentials_pattern(essentials, self.options.sign, value.sign, letters)
                }
            };
            return (formatted_value, pattern, sign);
        }

        let (pattern, sign) =
            select_essentials_pattern(essentials, self.options.sign, value.sign, letters);
        let formatted_value = V::format_unsigned(&self.value_formatter, value.absolute);
        (formatted_value, pattern, sign)
    }
}

/// Selects the pattern for no-currency formatting for the given sign.
///
/// Returns [`Sign::None`] if an explicit negative pattern is matched (which already encodes the sign).
fn select_no_currency_pattern<'a>(
    patterns: &'a CurrencyPatternsNoCurrency<'_>,
    currency_sign: CurrencySign,
    sign: Sign,
) -> (&'a icu_pattern::DoublePlaceholderPattern, Sign) {
    if currency_sign == CurrencySign::Accounting {
        if sign == Sign::Negative
            && let Some(pattern) = patterns.get_negative_accounting()
        {
            return (pattern, Sign::None);
        }
        return (patterns.get_positive_accounting(), sign);
    }

    if sign == Sign::Negative
        && let Some(pattern) = patterns.get_negative()
    {
        return (pattern, Sign::None);
    }

    (patterns.get_positive(), sign)
}

/// Selects the pattern from the currency essentials for the given sign.
///
/// If an explicit negative pattern exists for a negative value, it is returned along with
/// [`Sign::None`]: such patterns already encode the sign (e.g. parentheses, or a minus sign
/// placed by the pattern), so the pattern is interpolated with the absolute value and no
/// sign is applied on top of it. Otherwise, per UTS #35 (LDML Part 3: Numbers, Section 3.2.1),
/// the positive pattern of the same category is returned with the original sign, and the sign is
/// rendered by the value formatter.
fn select_essentials_pattern<'a>(
    essentials: &'a CurrencyEssentials<'_>,
    currency_sign: CurrencySign,
    sign: Sign,
    letters: SymbolEdgeLetters,
) -> (&'a icu_pattern::DoublePlaceholderPattern, Sign) {
    let accounting = currency_sign == CurrencySign::Accounting;
    if sign == Sign::Negative {
        let negative_pattern = if accounting {
            essentials.get_negative_accounting(letters)
        } else {
            essentials.get_negative(letters)
        };
        if let Some(pattern) = negative_pattern {
            return (pattern, Sign::None);
        }
    }

    let positive_pattern = if accounting {
        essentials.get_positive_accounting(letters)
    } else {
        essentials.get_positive(letters)
    };
    (positive_pattern, sign)
}

// TODO: Discuss reusing the `load_with_fallback` helper from `icu_decimal`
// (or moving it to a shared location) instead of duplicating it here.
pub(crate) fn load_with_fallback<'a, M: DataMarker>(
    provider: &(impl DataProvider<M> + ?Sized),
    ids: impl Iterator<Item = DataIdentifierBorrowed<'a>>,
) -> Result<DataResponse<M>, DataError> {
    let mut ids = ids.peekable();

    while let Some(id) = ids.next() {
        if ids.peek().is_some() {
            if let Some(r) = provider
                .load(DataRequest {
                    id,
                    metadata: {
                        let mut m = DataRequestMetadata::default();
                        m.silent = true;
                        m
                    },
                })
                .allow_identifier_not_found()?
            {
                return Ok(r);
            }
        } else {
            return provider.load(DataRequest {
                id,
                metadata: DataRequestMetadata::default(),
            });
        }
    }

    Err(DataErrorKind::InvalidRequest.into_error())
}

pub(crate) fn apply_precision(
    value: FixedDecimal,
    info: FractionInfo,
    usage: CurrencyUsage,
) -> FixedDecimal {
    let (digits, rounding) = match usage {
        CurrencyUsage::Standard => (info.digits, info.rounding),
        // UTS #35: the cash values default to the standard ones.
        CurrencyUsage::Cash => (
            info.cash_digits.unwrap_or(info.digits),
            info.cash_rounding.unwrap_or(info.rounding),
        ),
    };
    let precision = digits as i16;

    let (magnitude, increment) = match rounding {
        Rounding::R50 => (-precision + 1, RoundingIncrement::MultiplesOf5),
        Rounding::R20 => (-precision + 1, RoundingIncrement::MultiplesOf2),
        Rounding::R5 => (-precision, RoundingIncrement::MultiplesOf5),
        Rounding::R1 => (-precision, RoundingIncrement::MultiplesOf1),
    };

    let mut rounded = value.rounded_with_mode_and_increment(
        magnitude,
        SignedRoundingMode::Unsigned(UnsignedRoundingMode::HalfExpand),
        increment,
    );
    // Rounding to 20 or 50 happens one digit higher, which drops the last fraction digit.
    rounded.pad_end(-precision);
    rounded
}
