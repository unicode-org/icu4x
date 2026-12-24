// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[diplomat::bridge]
#[diplomat::abi_rename = "icu4x_{0}_mv1"]
pub mod ffi {
    use alloc::boxed::Box;

    use crate::unstable::decimal::ffi::DecimalGroupingStrategy;
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use crate::unstable::errors::ffi::DataError;
    use crate::unstable::fixed_decimal::ffi::Decimal;
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use crate::unstable::locale_core::ffi::Locale;
    use crate::unstable::parts::ffi::Parts;
    #[cfg(feature = "buffer_provider")]
    use crate::unstable::provider::ffi::DataProvider;
    use diplomat_runtime::DiplomatOption;
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use icu_decimal::options::CompactDecimalFormatterOptions;
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use icu_decimal::preferences::CompactDecimalFormatterPreferences;

    use writeable::Writeable;

    /// An error due to an incorrect exponent passed to [`CompactDecimalFormatter::format_with_exponent`].
    #[derive(Debug, PartialEq, Eq)]
    #[diplomat::rust_link(icu::decimal::error::CompactExponentError, Struct, compact)]
    #[diplomat::attr(auto, error)]
    pub struct CompactExponentError;

    /// A bag of options defining how numbers will be formatted by [`CompactDecimalFormatter`].
    #[diplomat::rust_link(icu::decimal::options::CompactDecimalFormatterOptions, Struct)]
    #[diplomat::rust_link(
        icu::decimal::options::CompactDecimalFormatterOptions::default,
        FnInStruct,
        hidden
    )]
    #[diplomat::attr(supports = non_exhaustive_structs, rename = "CompactDecimalFormatterOptions")]
    pub struct CompactDecimalFormatterOptionsV1 {
        /// When to render grouping separators.
        ///
        /// Default is [`DecimalGroupingStrategy::Min2`].
        pub grouping_strategy: DiplomatOption<DecimalGroupingStrategy>,
    }

    /// An ICU4X `CompactDecimalFormatter` object capable of formatting a [`Decimal`] as a
    /// locale-sensitive compact number string (e.g. `1.2K` or `1.2 thousand`).
    #[diplomat::opaque]
    #[diplomat::rust_link(icu::decimal::CompactDecimalFormatter, Struct)]
    pub struct CompactDecimalFormatter(pub icu_decimal::CompactDecimalFormatter);

    impl CompactDecimalFormatter {
        /// Creates a new short [`CompactDecimalFormatter`] from compiled locale data and an options bag.
        #[diplomat::rust_link(icu::decimal::CompactDecimalFormatter::try_new_short, FnInStruct)]
        #[diplomat::attr(all(supports = fallible_constructors, supports = named_constructors), named_constructor = "short")]
        #[diplomat::attr(all(supports = non_exhaustive_structs, any(not(supports = named_constructors), demo_gen)), rename = "create_short")]
        #[diplomat::demo(default_constructor)]
        #[cfg(feature = "compiled_data")]
        pub fn create_short_v1(
            locale: &Locale,
            options: CompactDecimalFormatterOptionsV1,
        ) -> Result<Box<CompactDecimalFormatter>, DataError> {
            let prefs = CompactDecimalFormatterPreferences::from(&locale.0);
            let mut rust_options = CompactDecimalFormatterOptions::default();
            if let Some(grouping_strategy) = options.grouping_strategy.into_option() {
                rust_options.grouping_strategy = Some(grouping_strategy.into());
            }
            Ok(Box::new(CompactDecimalFormatter(
                icu_decimal::CompactDecimalFormatter::try_new_short(prefs, rust_options)?,
            )))
        }

        /// Creates a new short [`CompactDecimalFormatter`] using a particular data source.
        #[diplomat::rust_link(icu::decimal::CompactDecimalFormatter::try_new_short, FnInStruct)]
        #[diplomat::attr(all(supports = fallible_constructors, supports = named_constructors), named_constructor = "short_with_provider")]
        #[diplomat::attr(all(supports = non_exhaustive_structs, any(not(supports = named_constructors), demo_gen)), rename = "create_short_with_provider")]
        #[cfg(feature = "buffer_provider")]
        pub fn create_short_v1_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            options: CompactDecimalFormatterOptionsV1,
        ) -> Result<Box<CompactDecimalFormatter>, DataError> {
            let prefs = CompactDecimalFormatterPreferences::from(&locale.0);
            let mut rust_options = CompactDecimalFormatterOptions::default();
            if let Some(grouping_strategy) = options.grouping_strategy.into_option() {
                rust_options.grouping_strategy = Some(grouping_strategy.into());
            }
            Ok(Box::new(CompactDecimalFormatter(
                icu_decimal::CompactDecimalFormatter::try_new_short_with_buffer_provider(
                    provider.get()?,
                    prefs,
                    rust_options,
                )?,
            )))
        }

        /// Creates a new long [`CompactDecimalFormatter`] from compiled locale data and an options bag.
        #[diplomat::rust_link(icu::decimal::CompactDecimalFormatter::try_new_long, FnInStruct)]
        #[diplomat::attr(all(supports = fallible_constructors, supports = named_constructors), named_constructor = "long")]
        #[diplomat::attr(all(supports = non_exhaustive_structs, any(not(supports = named_constructors), demo_gen)), rename = "create_long")]
        #[cfg(feature = "compiled_data")]
        pub fn create_long_v1(
            locale: &Locale,
            options: CompactDecimalFormatterOptionsV1,
        ) -> Result<Box<CompactDecimalFormatter>, DataError> {
            let prefs = CompactDecimalFormatterPreferences::from(&locale.0);
            let mut rust_options = CompactDecimalFormatterOptions::default();
            if let Some(grouping_strategy) = options.grouping_strategy.into_option() {
                rust_options.grouping_strategy = Some(grouping_strategy.into());
            }
            Ok(Box::new(CompactDecimalFormatter(
                icu_decimal::CompactDecimalFormatter::try_new_long(prefs, rust_options)?,
            )))
        }

        /// Creates a new long [`CompactDecimalFormatter`] using a particular data source.
        #[diplomat::rust_link(icu::decimal::CompactDecimalFormatter::try_new_long, FnInStruct)]
        #[diplomat::attr(all(supports = fallible_constructors, supports = named_constructors), named_constructor = "long_with_provider")]
        #[diplomat::attr(all(supports = non_exhaustive_structs, any(not(supports = named_constructors), demo_gen)), rename = "create_long_with_provider")]
        #[cfg(feature = "buffer_provider")]
        pub fn create_long_v1_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            options: CompactDecimalFormatterOptionsV1,
        ) -> Result<Box<CompactDecimalFormatter>, DataError> {
            let prefs = CompactDecimalFormatterPreferences::from(&locale.0);
            let mut rust_options = CompactDecimalFormatterOptions::default();
            if let Some(grouping_strategy) = options.grouping_strategy.into_option() {
                rust_options.grouping_strategy = Some(grouping_strategy.into());
            }
            Ok(Box::new(CompactDecimalFormatter(
                icu_decimal::CompactDecimalFormatter::try_new_long_with_buffer_provider(
                    provider.get()?,
                    prefs,
                    rust_options,
                )?,
            )))
        }

        /// Formats a [`Decimal`] by automatically scaling and rounding it.
        #[diplomat::rust_link(icu::decimal::CompactDecimalFormatter::format, FnInStruct)]
        #[diplomat::rust_link(
            icu::decimal::CompactDecimalFormatter::format_to_string,
            FnInStruct,
            hidden
        )]
        pub fn format(&self, value: &Decimal, write: &mut diplomat_runtime::DiplomatWrite) {
            let _infallible = self.0.format(&value.0).write_to(write);
        }

        /// Formats a [`Decimal`] by automatically scaling and rounding it, recording part spans into [`Parts`].
        #[diplomat::rust_link(icu::decimal::CompactDecimalFormatter::format, FnInStruct)]
        #[diplomat::attr(not(supports = utf8_strings), disable)]
        pub fn format_to_parts(
            &self,
            value: &Decimal,
            parts: &mut Parts,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) {
            let _infallible =
                crate::unstable::parts::write_to_parts(&self.0.format(&value.0), parts, write);
        }

        /// Formats a [`Decimal`] by automatically scaling and rounding it as UTF-16, recording part spans into [`Parts`].
        #[diplomat::rust_link(icu::decimal::CompactDecimalFormatter::format, FnInStruct)]
        #[diplomat::attr(not(any(supports = utf8_strings, kotlin)), rename = "format_to_parts")]
        #[diplomat::attr(kotlin, rename = "formatToParts")]
        #[diplomat::attr(supports = utf8_strings, rename = "format_to_parts16")]
        #[diplomat::cfg(supports = utf16_writeables)]
        #[diplomat::attr(demo_gen, disable)]
        pub fn format_to_parts_utf16(
            &self,
            value: &Decimal,
            parts: &mut Parts,
            write: &mut diplomat_runtime::DiplomatWrite16,
        ) {
            let _infallible = crate::unstable::parts::write_to_parts_utf16(
                &self.0.format(&value.0),
                parts,
                write,
            );
        }

        /// Formats a pre-scaled [`Decimal`] significand together with its compact `exponent`
        /// using the locale's compact pattern for that magnitude.
        ///
        /// `exponent` must match the value returned by [`Self::compact_exponent_for_magnitude`]
        /// for the unscaled number's base-10 magnitude; otherwise this returns
        /// [`CompactExponentError`].
        #[diplomat::rust_link(
            icu::decimal::CompactDecimalFormatter::format_with_exponent,
            FnInStruct
        )]
        pub fn format_with_exponent(
            &self,
            significand: &Decimal,
            exponent: u8,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), CompactExponentError> {
            let formatted = self
                .0
                .format_with_exponent(&significand.0, exponent)
                .map_err(|_| CompactExponentError)?;
            let _infallible = formatted.write_to(write);
            Ok(())
        }

        /// Formats a pre-scaled [`Decimal`] significand together with its compact `exponent`,
        /// recording part spans into [`Parts`].
        ///
        /// `exponent` must match the value returned by [`Self::compact_exponent_for_magnitude`]
        /// for the unscaled number's base-10 magnitude; otherwise this returns
        /// [`CompactExponentError`].
        #[diplomat::rust_link(
            icu::decimal::CompactDecimalFormatter::format_with_exponent,
            FnInStruct
        )]
        #[diplomat::attr(not(supports = utf8_strings), disable)]
        pub fn format_with_exponent_to_parts(
            &self,
            significand: &Decimal,
            exponent: u8,
            parts: &mut Parts,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), CompactExponentError> {
            let formatted = self
                .0
                .format_with_exponent(&significand.0, exponent)
                .map_err(|_| CompactExponentError)?;
            let _infallible = crate::unstable::parts::write_to_parts(&formatted, parts, write);
            Ok(())
        }

        /// Formats a pre-scaled [`Decimal`] significand together with its compact `exponent`
        /// as UTF-16, recording part spans into [`Parts`].
        ///
        /// `exponent` must match the value returned by [`Self::compact_exponent_for_magnitude`]
        /// for the unscaled number's base-10 magnitude; otherwise this returns
        /// [`CompactExponentError`].
        #[diplomat::rust_link(
            icu::decimal::CompactDecimalFormatter::format_with_exponent,
            FnInStruct
        )]
        #[diplomat::attr(not(any(supports = utf8_strings, kotlin)), rename = "format_with_exponent_to_parts")]
        #[diplomat::attr(kotlin, rename = "formatWithExponentToParts")]
        #[diplomat::attr(supports = utf8_strings, rename = "format_with_exponent_to_parts16")]
        #[diplomat::cfg(supports = utf16_writeables)]
        #[diplomat::attr(demo_gen, disable)]
        pub fn format_with_exponent_to_parts_utf16(
            &self,
            significand: &Decimal,
            exponent: u8,
            parts: &mut Parts,
            write: &mut diplomat_runtime::DiplomatWrite16,
        ) -> Result<(), CompactExponentError> {
            let formatted = self
                .0
                .format_with_exponent(&significand.0, exponent)
                .map_err(|_| CompactExponentError)?;
            let _infallible =
                crate::unstable::parts::write_to_parts_utf16(&formatted, parts, write);
            Ok(())
        }

        /// Returns the compact decimal exponent that should be used for a number of
        /// the given magnitude when using this formatter.
        #[diplomat::rust_link(
            icu::decimal::CompactDecimalFormatter::compact_exponent_for_magnitude,
            FnInStruct
        )]
        pub fn compact_exponent_for_magnitude(&self, magnitude: i16) -> u8 {
            self.0.compact_exponent_for_magnitude(magnitude)
        }
    }
}
