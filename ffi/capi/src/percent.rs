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
    #[cfg(feature = "unstable")]
    use crate::unstable::parts::ffi::Parts;
    #[cfg(feature = "buffer_provider")]
    use crate::unstable::provider::ffi::DataProvider;
    use diplomat_runtime::DiplomatOption;
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use icu_decimal::options::DecimalFormatterOptions;
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use icu_experimental::dimension::percent::formatter::PercentFormatterPreferences;
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use icu_experimental::dimension::percent::options::PercentFormatterOptions;

    use writeable::Writeable;

    /// Configuration for how a percentage is displayed by [`PercentFormatter`].
    #[diplomat::rust_link(icu::experimental::dimension::percent::options::Display, Enum)]
    #[diplomat::enum_convert(
        icu_experimental::dimension::percent::options::Display,
        needs_wildcard
    )]
    #[non_exhaustive]
    pub enum PercentDisplay {
        /// Format the percent with the standard formatting for the locale (e.g. `123%`).
        #[diplomat::attr(auto, default)]
        Standard,
        /// Format the percent as an approximate value (e.g. `~123%`).
        Approximate,
        /// Format the percent with an explicit sign (e.g. `+123%`).
        ExplicitSign,
    }

    /// A bag of options defining how percentages will be formatted by [`PercentFormatter`].
    #[diplomat::rust_link(
        icu::experimental::dimension::percent::options::PercentFormatterOptions,
        Struct
    )]
    #[diplomat::rust_link(
        icu::experimental::dimension::percent::options::PercentFormatterOptions::default,
        FnInStruct,
        hidden
    )]
    #[diplomat::attr(supports = non_exhaustive_structs, rename = "PercentFormatterOptions")]
    pub struct PercentFormatterOptionsV1 {
        /// How to display the percent sign and sign prefix.
        pub display: DiplomatOption<PercentDisplay>,
        /// When to render grouping separators.
        pub grouping_strategy: DiplomatOption<DecimalGroupingStrategy>,
    }

    /// An ICU4X `PercentFormatter` object capable of formatting a [`Decimal`] as a
    /// locale-sensitive percentage string.
    #[diplomat::opaque]
    #[diplomat::rust_link(
        icu::experimental::dimension::percent::formatter::PercentFormatter,
        Struct
    )]
    #[diplomat::rust_link(
        icu::experimental::dimension::percent::format::FormattedPercent,
        Struct,
        hidden
    )]
    pub struct PercentFormatter(
        pub  icu_experimental::dimension::percent::formatter::PercentFormatter<
            icu_decimal::DecimalFormatter,
        >,
    );

    impl PercentFormatter {
        /// Creates a new [`PercentFormatter`] from compiled locale data and an options bag.
        #[diplomat::rust_link(
            icu::experimental::dimension::percent::formatter::PercentFormatter::try_new,
            FnInStruct
        )]
        #[diplomat::rust_link(
            icu::experimental::dimension::percent::formatter::PercentFormatter::try_new_with_decimal_formatter,
            FnInStruct,
            hidden
        )]
        #[diplomat::attr(supports = fallible_constructors, constructor)]
        #[diplomat::attr(supports = non_exhaustive_structs, rename = "create")]
        #[cfg(feature = "compiled_data")]
        pub fn create_v1(
            locale: &Locale,
            options: PercentFormatterOptionsV1,
        ) -> Result<Box<PercentFormatter>, DataError> {
            let prefs = PercentFormatterPreferences::from(&locale.0);
            let mut percent_options = PercentFormatterOptions::default();
            if let Some(display) = options.display.into_option() {
                percent_options.display = display.into();
            }
            let mut decimal_options = DecimalFormatterOptions::default();
            decimal_options.grouping_strategy = options.grouping_strategy.into_converted_option();
            let decimal_formatter =
                icu_decimal::DecimalFormatter::try_new((&prefs).into(), decimal_options)?;
            Ok(Box::new(PercentFormatter(
                icu_experimental::dimension::percent::formatter::PercentFormatter::try_new_with_decimal_formatter(
                    prefs,
                    decimal_formatter,
                    percent_options,
                )?,
            )))
        }

        /// Creates a new [`PercentFormatter`] using a particular data source.
        #[diplomat::rust_link(
            icu::experimental::dimension::percent::formatter::PercentFormatter::try_new,
            FnInStruct
        )]
        #[diplomat::rust_link(
            icu::experimental::dimension::percent::formatter::PercentFormatter::try_new_with_decimal_formatter,
            FnInStruct,
            hidden
        )]
        #[diplomat::attr(all(supports = fallible_constructors, supports = named_constructors), named_constructor = "with_provider")]
        #[diplomat::attr(supports = non_exhaustive_structs, rename = "create_with_provider")]
        #[cfg(feature = "buffer_provider")]
        pub fn create_v1_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            options: PercentFormatterOptionsV1,
        ) -> Result<Box<PercentFormatter>, DataError> {
            use icu_provider::buf::AsDeserializingBufferProvider;

            let prefs = PercentFormatterPreferences::from(&locale.0);
            let mut percent_options = PercentFormatterOptions::default();
            if let Some(display) = options.display.into_option() {
                percent_options.display = display.into();
            }
            let mut decimal_options = DecimalFormatterOptions::default();
            decimal_options.grouping_strategy = options.grouping_strategy.into_converted_option();
            let buffer_provider = provider.get()?;
            let decimal_formatter = icu_decimal::DecimalFormatter::try_new_with_buffer_provider(
                buffer_provider,
                (&prefs).into(),
                decimal_options,
            )?;
            Ok(Box::new(PercentFormatter(
                icu_experimental::dimension::percent::formatter::PercentFormatter::try_new_with_decimal_formatter_unstable(
                    &buffer_provider.as_deserializing(),
                    prefs,
                    decimal_formatter,
                    percent_options,
                )?,
            )))
        }

        /// Formats a [`Decimal`] as a percentage string.
        #[diplomat::rust_link(
            icu::experimental::dimension::percent::formatter::PercentFormatter::format,
            FnInStruct
        )]
        #[diplomat::rust_link(
            icu::experimental::dimension::percent::format::FormattedPercent,
            Struct,
            hidden
        )]
        pub fn format(&self, value: &Decimal, write: &mut diplomat_runtime::DiplomatWrite) {
            let _infallible = self.0.format(&value.0).write_to(write);
        }

        /// Formats a [`Decimal`] as a percentage string, recording part spans into [`Parts`].
        #[diplomat::rust_link(
            icu::experimental::dimension::percent::formatter::PercentFormatter::format,
            FnInStruct
        )]
        #[diplomat::rust_link(
            icu::experimental::dimension::percent::format::FormattedPercent,
            Struct,
            hidden
        )]
        #[diplomat::attr(not(supports = utf8_strings), disable)]
        #[cfg(feature = "unstable")]
        pub fn format_to_parts(
            &self,
            value: &Decimal,
            parts: &mut Parts,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) {
            let _infallible =
                crate::unstable::parts::write_to_parts(&self.0.format(&value.0), parts, write);
        }

        /// Formats a [`Decimal`] as a UTF-16 percentage string, recording part spans into [`Parts`].
        #[diplomat::rust_link(
            icu::experimental::dimension::percent::formatter::PercentFormatter::format,
            FnInStruct
        )]
        #[diplomat::rust_link(
            icu::experimental::dimension::percent::format::FormattedPercent,
            Struct,
            hidden
        )]
        #[diplomat::attr(not(any(supports = utf8_strings, kotlin)), rename = "format_to_parts")]
        #[diplomat::attr(kotlin, rename = "formatToParts")]
        #[diplomat::attr(supports = utf8_strings, rename = "format_to_parts16")]
        #[diplomat::cfg(supports = utf16_writeables)]
        #[diplomat::attr(demo_gen, disable)]
        #[cfg(feature = "unstable")]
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
    }
}
