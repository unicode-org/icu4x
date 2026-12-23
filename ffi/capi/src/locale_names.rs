// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[diplomat::bridge]
#[diplomat::abi_rename = "icu4x_{0}_mv1"]
pub mod ffi {
    use alloc::boxed::Box;

    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use crate::unstable::errors::ffi::DataError;
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use crate::unstable::locale_core::ffi::Locale;
    #[cfg(feature = "buffer_provider")]
    use crate::unstable::provider::ffi::DataProvider;
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use diplomat_runtime::DiplomatUnvalidatedUtf8;

    #[diplomat::rust_link(icu::locale::names::LanguageDisplay, Enum)]
    #[diplomat::enum_convert(icu_locale::names::LanguageDisplay, needs_wildcard)]
    #[non_exhaustive]
    pub enum LanguageDisplayUnstable {
        #[diplomat::attr(auto, default)]
        Dialect,
        Standard,
    }

    /// Strategy for handling missing display names in [`LocaleNamesUnstable`].
    #[non_exhaustive]
    #[derive(PartialEq, Eq)]
    pub enum LocaleNamesFallbackUnstable {
        /// Fall back to the raw BCP-47 subtag or partially formatted identifier.
        #[diplomat::attr(auto, default)]
        Code,
        /// Do not fall back; return `None` or [`DataError::IdentifierNotFound`] when any subtag
        /// lacks a localized display name.
        None,
    }

    ///
    /// This struct holds free functions for loading display names for languages, scripts,
    /// regions, and language identifiers.
    #[diplomat::opaque]
    #[diplomat::rust_link(icu::locale::names::RegionDisplayName, Struct)]
    #[diplomat::rust_link(icu::locale::names::ScriptDisplayName, Struct)]
    #[diplomat::rust_link(icu::locale::names::VariantDisplayName, Struct)]
    #[diplomat::rust_link(icu::locale::names::LanguageIdentifierDisplayName, Struct)]
    pub struct LocaleNamesUnstable;

    impl LocaleNamesUnstable {
        // --- Region ---

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::RegionDisplayName::new_light_with_fallback,
            FnInStruct
        )]
        #[diplomat::rust_link(icu::locale::names::RegionDisplayName::try_new_light, FnInStruct)]
        #[diplomat::rust_link(icu::locale::names::RegionDisplayName::write_to, FnInStruct, hidden)]
        #[diplomat::rust_link(icu::locale::names::RegionDisplayName::to_string, FnInStruct, hidden)]
        #[diplomat::rust_link(icu::locale::names::RegionDisplayNameBorrowed, Struct, hidden)]
        #[diplomat::rust_link(
            icu::locale::names::RegionDisplayNameBorrowed::write_to,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::locale::names::RegionDisplayNameBorrowed::to_string,
            FnInStruct,
            hidden
        )]
        pub fn for_region_light(
            locale: &Locale,
            region: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Option<()> {
            let region = super::parse_region(region);
            super::write_subtag_compiled(
                fallback,
                || icu_locale::names::RegionDisplayName::try_new_light((&locale.0).into(), region),
                || {
                    icu_locale::names::RegionDisplayName::new_light_with_fallback(
                        (&locale.0).into(),
                        region,
                    )
                },
                write,
            )
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::RegionDisplayName::new_light_with_fallback,
            FnInStruct
        )]
        pub fn for_region_light_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            region: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let region = super::parse_region(region);
            super::write_subtag_with_provider(
                fallback,
                || {
                    icu_locale::names::RegionDisplayName::try_new_light_with_buffer_provider(
                        provider.get()?,
                        (&locale.0).into(),
                        region,
                    )
                },
                region,
                write,
            )
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::RegionDisplayName::new_tiny_with_fallback,
            FnInStruct
        )]
        #[diplomat::rust_link(icu::locale::names::RegionDisplayName::try_new_tiny, FnInStruct)]
        pub fn for_region_tiny(
            locale: &Locale,
            region: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Option<()> {
            let region = super::parse_region(region);
            super::write_subtag_compiled(
                fallback,
                || icu_locale::names::RegionDisplayName::try_new_tiny((&locale.0).into(), region),
                || {
                    icu_locale::names::RegionDisplayName::new_tiny_with_fallback(
                        (&locale.0).into(),
                        region,
                    )
                },
                write,
            )
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::RegionDisplayName::new_tiny_with_fallback,
            FnInStruct
        )]
        pub fn for_region_tiny_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            region: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let region = super::parse_region(region);
            super::write_subtag_with_provider(
                fallback,
                || {
                    icu_locale::names::RegionDisplayName::try_new_tiny_with_buffer_provider(
                        provider.get()?,
                        (&locale.0).into(),
                        region,
                    )
                },
                region,
                write,
            )
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::RegionDisplayName::new_short_tiny_with_fallback,
            FnInStruct
        )]
        #[diplomat::rust_link(
            icu::locale::names::RegionDisplayName::try_new_short_tiny,
            FnInStruct
        )]
        pub fn for_region_short_tiny(
            locale: &Locale,
            region: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Option<()> {
            let region = super::parse_region(region);
            super::write_subtag_compiled(
                fallback,
                || {
                    icu_locale::names::RegionDisplayName::try_new_short_tiny(
                        (&locale.0).into(),
                        region,
                    )
                },
                || {
                    icu_locale::names::RegionDisplayName::new_short_tiny_with_fallback(
                        (&locale.0).into(),
                        region,
                    )
                },
                write,
            )
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::RegionDisplayName::new_short_tiny_with_fallback,
            FnInStruct
        )]
        pub fn for_region_short_tiny_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            region: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let region = super::parse_region(region);
            super::write_subtag_with_provider(
                fallback,
                || {
                    icu_locale::names::RegionDisplayName::try_new_short_tiny_with_buffer_provider(
                        provider.get()?,
                        (&locale.0).into(),
                        region,
                    )
                },
                region,
                write,
            )
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::RegionDisplayName::new_short_light_with_fallback,
            FnInStruct
        )]
        #[diplomat::rust_link(
            icu::locale::names::RegionDisplayName::try_new_short_light,
            FnInStruct
        )]
        pub fn for_region_short_light(
            locale: &Locale,
            region: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Option<()> {
            let region = super::parse_region(region);
            super::write_subtag_compiled(
                fallback,
                || {
                    icu_locale::names::RegionDisplayName::try_new_short_light(
                        (&locale.0).into(),
                        region,
                    )
                },
                || {
                    icu_locale::names::RegionDisplayName::new_short_light_with_fallback(
                        (&locale.0).into(),
                        region,
                    )
                },
                write,
            )
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::RegionDisplayName::new_short_light_with_fallback,
            FnInStruct
        )]
        pub fn for_region_short_light_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            region: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let region = super::parse_region(region);
            super::write_subtag_with_provider(
                fallback,
                || {
                    icu_locale::names::RegionDisplayName::try_new_short_light_with_buffer_provider(
                        provider.get()?,
                        (&locale.0).into(),
                        region,
                    )
                },
                region,
                write,
            )
        }

        // --- Script ---

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::ScriptDisplayName::new_light_with_fallback,
            FnInStruct
        )]
        #[diplomat::rust_link(icu::locale::names::ScriptDisplayName::try_new_light, FnInStruct)]
        #[diplomat::rust_link(icu::locale::names::ScriptDisplayName::write_to, FnInStruct, hidden)]
        #[diplomat::rust_link(icu::locale::names::ScriptDisplayName::to_string, FnInStruct, hidden)]
        #[diplomat::rust_link(icu::locale::names::ScriptDisplayNameBorrowed, Struct, hidden)]
        #[diplomat::rust_link(
            icu::locale::names::ScriptDisplayNameBorrowed::write_to,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::locale::names::ScriptDisplayNameBorrowed::to_string,
            FnInStruct,
            hidden
        )]
        pub fn for_script_light(
            locale: &Locale,
            script: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Option<()> {
            let script = super::parse_script(script);
            super::write_subtag_compiled(
                fallback,
                || icu_locale::names::ScriptDisplayName::try_new_light((&locale.0).into(), script),
                || {
                    icu_locale::names::ScriptDisplayName::new_light_with_fallback(
                        (&locale.0).into(),
                        script,
                    )
                },
                write,
            )
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::ScriptDisplayName::new_light_with_fallback,
            FnInStruct
        )]
        pub fn for_script_light_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            script: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let script = super::parse_script(script);
            super::write_subtag_with_provider(
                fallback,
                || {
                    icu_locale::names::ScriptDisplayName::try_new_light_with_buffer_provider(
                        provider.get()?,
                        (&locale.0).into(),
                        script,
                    )
                },
                script,
                write,
            )
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::ScriptDisplayName::new_tiny_with_fallback,
            FnInStruct
        )]
        #[diplomat::rust_link(icu::locale::names::ScriptDisplayName::try_new_tiny, FnInStruct)]
        pub fn for_script_tiny(
            locale: &Locale,
            script: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Option<()> {
            let script = super::parse_script(script);
            super::write_subtag_compiled(
                fallback,
                || icu_locale::names::ScriptDisplayName::try_new_tiny((&locale.0).into(), script),
                || {
                    icu_locale::names::ScriptDisplayName::new_tiny_with_fallback(
                        (&locale.0).into(),
                        script,
                    )
                },
                write,
            )
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::ScriptDisplayName::new_tiny_with_fallback,
            FnInStruct
        )]
        pub fn for_script_tiny_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            script: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let script = super::parse_script(script);
            super::write_subtag_with_provider(
                fallback,
                || {
                    icu_locale::names::ScriptDisplayName::try_new_tiny_with_buffer_provider(
                        provider.get()?,
                        (&locale.0).into(),
                        script,
                    )
                },
                script,
                write,
            )
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::ScriptDisplayName::new_heavy_with_fallback,
            FnInStruct
        )]
        #[diplomat::rust_link(icu::locale::names::ScriptDisplayName::try_new_heavy, FnInStruct)]
        pub fn for_script_heavy(
            locale: &Locale,
            script: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Option<()> {
            let script = super::parse_script(script);
            super::write_subtag_compiled(
                fallback,
                || icu_locale::names::ScriptDisplayName::try_new_heavy((&locale.0).into(), script),
                || {
                    icu_locale::names::ScriptDisplayName::new_heavy_with_fallback(
                        (&locale.0).into(),
                        script,
                    )
                },
                write,
            )
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::ScriptDisplayName::new_heavy_with_fallback,
            FnInStruct
        )]
        pub fn for_script_heavy_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            script: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let script = super::parse_script(script);
            super::write_subtag_with_provider(
                fallback,
                || {
                    icu_locale::names::ScriptDisplayName::try_new_heavy_with_buffer_provider(
                        provider.get()?,
                        (&locale.0).into(),
                        script,
                    )
                },
                script,
                write,
            )
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::ScriptDisplayName::new_short_heavy_with_fallback,
            FnInStruct
        )]
        #[diplomat::rust_link(
            icu::locale::names::ScriptDisplayName::try_new_short_heavy,
            FnInStruct
        )]
        pub fn for_script_short_heavy(
            locale: &Locale,
            script: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Option<()> {
            let script = super::parse_script(script);
            super::write_subtag_compiled(
                fallback,
                || {
                    icu_locale::names::ScriptDisplayName::try_new_short_heavy(
                        (&locale.0).into(),
                        script,
                    )
                },
                || {
                    icu_locale::names::ScriptDisplayName::new_short_heavy_with_fallback(
                        (&locale.0).into(),
                        script,
                    )
                },
                write,
            )
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::ScriptDisplayName::new_short_heavy_with_fallback,
            FnInStruct
        )]
        pub fn for_script_short_heavy_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            script: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let script = super::parse_script(script);
            super::write_subtag_with_provider(
                fallback,
                || {
                    icu_locale::names::ScriptDisplayName::try_new_short_heavy_with_buffer_provider(
                        provider.get()?,
                        (&locale.0).into(),
                        script,
                    )
                },
                script,
                write,
            )
        }

        // --- Variant ---

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::VariantDisplayName::new_heavy_with_fallback,
            FnInStruct
        )]
        #[diplomat::rust_link(icu::locale::names::VariantDisplayName::try_new_heavy, FnInStruct)]
        #[diplomat::rust_link(icu::locale::names::VariantDisplayName::write_to, FnInStruct, hidden)]
        #[diplomat::rust_link(
            icu::locale::names::VariantDisplayName::to_string,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(icu::locale::names::VariantDisplayNameBorrowed, Struct, hidden)]
        #[diplomat::rust_link(
            icu::locale::names::VariantDisplayNameBorrowed::write_to,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::locale::names::VariantDisplayNameBorrowed::to_string,
            FnInStruct,
            hidden
        )]
        pub fn for_variant_heavy(
            locale: &Locale,
            variant: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Option<()> {
            let variant = super::parse_variant(variant);
            super::write_subtag_compiled(
                fallback,
                || {
                    icu_locale::names::VariantDisplayName::try_new_heavy(
                        (&locale.0).into(),
                        variant,
                    )
                },
                || {
                    icu_locale::names::VariantDisplayName::new_heavy_with_fallback(
                        (&locale.0).into(),
                        variant,
                    )
                },
                write,
            )
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::VariantDisplayName::new_heavy_with_fallback,
            FnInStruct
        )]
        pub fn for_variant_heavy_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            variant: &DiplomatUnvalidatedUtf8,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let variant = super::parse_variant(variant);
            super::write_subtag_with_provider(
                fallback,
                || {
                    icu_locale::names::VariantDisplayName::try_new_heavy_with_buffer_provider(
                        provider.get()?,
                        (&locale.0).into(),
                        variant,
                    )
                },
                variant,
                write,
            )
        }

        // --- Language Identifier ---

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_light,
            FnInStruct
        )]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayNameOptions,
            Struct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierNameFallbackError,
            Struct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayNameBorrowed,
            Struct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayNameBorrowed::to_string,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayNameBorrowed::write_to,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayNameBorrowed::try_write_to,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayNameBorrowed::writeable_length_hint,
            FnInStruct,
            hidden
        )]
        pub fn for_language_identifier_light(
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_light(
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_light,
            FnInStruct
        )]
        pub fn for_language_identifier_light_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_light_with_buffer_provider(
                provider.get()?,
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_tiny,
            FnInStruct
        )]
        pub fn for_language_identifier_tiny(
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_tiny(
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_tiny,
            FnInStruct
        )]
        pub fn for_language_identifier_tiny_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_tiny_with_buffer_provider(
                provider.get()?,
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_short_light,
            FnInStruct
        )]
        pub fn for_language_identifier_short_light(
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name =
                icu_locale::names::LanguageIdentifierDisplayName::try_new_short_light(
                    (&locale.0).into(),
                    langid,
                    options,
                )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_short_light,
            FnInStruct
        )]
        pub fn for_language_identifier_short_light_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_short_light_with_buffer_provider(
                provider.get()?,
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_long_light,
            FnInStruct
        )]
        pub fn for_language_identifier_long_light(
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name =
                icu_locale::names::LanguageIdentifierDisplayName::try_new_long_light(
                    (&locale.0).into(),
                    langid,
                    options,
                )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_long_light,
            FnInStruct
        )]
        pub fn for_language_identifier_long_light_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_long_light_with_buffer_provider(
                provider.get()?,
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_menu_light,
            FnInStruct
        )]
        pub fn for_language_identifier_menu_light(
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name =
                icu_locale::names::LanguageIdentifierDisplayName::try_new_menu_light(
                    (&locale.0).into(),
                    langid,
                    options,
                )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_menu_light,
            FnInStruct
        )]
        pub fn for_language_identifier_menu_light_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_menu_light_with_buffer_provider(
                provider.get()?,
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_short_menu_light,
            FnInStruct
        )]
        pub fn for_language_identifier_short_menu_light(
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name =
                icu_locale::names::LanguageIdentifierDisplayName::try_new_short_menu_light(
                    (&locale.0).into(),
                    langid,
                    options,
                )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_short_menu_light,
            FnInStruct
        )]
        pub fn for_language_identifier_short_menu_light_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_short_menu_light_with_buffer_provider(
                provider.get()?,
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_heavy,
            FnInStruct
        )]
        pub fn for_language_identifier_heavy(
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_heavy(
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_heavy,
            FnInStruct
        )]
        pub fn for_language_identifier_heavy_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_heavy_with_buffer_provider(
                provider.get()?,
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_short_heavy,
            FnInStruct
        )]
        pub fn for_language_identifier_short_heavy(
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name =
                icu_locale::names::LanguageIdentifierDisplayName::try_new_short_heavy(
                    (&locale.0).into(),
                    langid,
                    options,
                )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_short_heavy,
            FnInStruct
        )]
        pub fn for_language_identifier_short_heavy_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_short_heavy_with_buffer_provider(
                provider.get()?,
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_long_heavy,
            FnInStruct
        )]
        pub fn for_language_identifier_long_heavy(
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name =
                icu_locale::names::LanguageIdentifierDisplayName::try_new_long_heavy(
                    (&locale.0).into(),
                    langid,
                    options,
                )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_long_heavy,
            FnInStruct
        )]
        pub fn for_language_identifier_long_heavy_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_long_heavy_with_buffer_provider(
                provider.get()?,
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_menu_heavy,
            FnInStruct
        )]
        pub fn for_language_identifier_menu_heavy(
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name =
                icu_locale::names::LanguageIdentifierDisplayName::try_new_menu_heavy(
                    (&locale.0).into(),
                    langid,
                    options,
                )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_menu_heavy,
            FnInStruct
        )]
        pub fn for_language_identifier_menu_heavy_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_menu_heavy_with_buffer_provider(
                provider.get()?,
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "compiled_data")]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_short_menu_heavy,
            FnInStruct
        )]
        pub fn for_language_identifier_short_menu_heavy(
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name =
                icu_locale::names::LanguageIdentifierDisplayName::try_new_short_menu_heavy(
                    (&locale.0).into(),
                    langid,
                    options,
                )?;
            super::write_langid_display_name(display_name, fallback, write)
        }

        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        #[diplomat::rust_link(
            icu::locale::names::LanguageIdentifierDisplayName::try_new_short_menu_heavy,
            FnInStruct
        )]
        pub fn for_language_identifier_short_menu_heavy_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            langid: &Locale,
            language_display: LanguageDisplayUnstable,
            fallback: LocaleNamesFallbackUnstable,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let (langid, options) = super::langid_and_options(langid, language_display);
            let display_name = icu_locale::names::LanguageIdentifierDisplayName::try_new_short_menu_heavy_with_buffer_provider(
                provider.get()?,
                (&locale.0).into(),
                langid,
                options,
            )?;
            super::write_langid_display_name(display_name, fallback, write)
        }
    }
}

#[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
fn parse_region(
    region: &diplomat_runtime::DiplomatUnvalidatedUtf8,
) -> icu_locale_core::subtags::Region {
    // TODO: Consider returning LocaleParseError or a dedicated DataError variant for invalid subtag syntax.
    icu_locale_core::subtags::Region::try_from_utf8(region)
        .unwrap_or(icu_locale_core::subtags::region!("ZZ"))
}

#[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
fn parse_script(
    script: &diplomat_runtime::DiplomatUnvalidatedUtf8,
) -> icu_locale_core::subtags::Script {
    // TODO: Consider returning LocaleParseError or a dedicated DataError variant for invalid subtag syntax.
    icu_locale_core::subtags::Script::try_from_utf8(script)
        .unwrap_or(icu_locale_core::subtags::script!("Zzzz"))
}

#[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
fn parse_variant(
    variant: &diplomat_runtime::DiplomatUnvalidatedUtf8,
) -> icu_locale_core::subtags::Variant {
    // TODO: Consider returning LocaleParseError or a dedicated DataError variant for invalid subtag syntax.
    icu_locale_core::subtags::Variant::try_from_utf8(variant)
        .unwrap_or(icu_locale_core::subtags::variant!("posix"))
}

#[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
fn langid_and_options(
    langid: &crate::unstable::locale_core::ffi::Locale,
    language_display: ffi::LanguageDisplayUnstable,
) -> (
    icu_locale_core::LanguageIdentifier,
    icu_locale::names::LanguageIdentifierDisplayNameOptions,
) {
    let mut options = icu_locale::names::LanguageIdentifierDisplayNameOptions::default();
    options.language_display = Some(language_display.into());
    (langid.0.id.clone(), options)
}

#[cfg(feature = "compiled_data")]
fn write_subtag_compiled<T: writeable::Writeable>(
    fallback: ffi::LocaleNamesFallbackUnstable,
    try_new: impl FnOnce() -> Result<T, icu_provider::DataError>,
    new_with_fallback: impl FnOnce() -> T,
    write: &mut diplomat_runtime::DiplomatWrite,
) -> Option<()> {
    match fallback {
        ffi::LocaleNamesFallbackUnstable::Code => {
            let _infallible = new_with_fallback().write_to(write);
            Some(())
        }
        ffi::LocaleNamesFallbackUnstable::None => {
            let display_name = try_new().ok()?;
            let _infallible = display_name.write_to(write);
            Some(())
        }
    }
}

#[cfg(feature = "buffer_provider")]
fn write_subtag_with_provider<T: writeable::Writeable, S: writeable::Writeable>(
    fallback: ffi::LocaleNamesFallbackUnstable,
    try_new: impl FnOnce() -> Result<T, icu_provider::DataError>,
    subtag: S,
    write: &mut diplomat_runtime::DiplomatWrite,
) -> Result<(), crate::unstable::errors::ffi::DataError> {
    match try_new() {
        Ok(display_name) => {
            let _infallible = display_name.write_to(write);
            Ok(())
        }
        Err(e)
            if e.kind == icu_provider::DataErrorKind::IdentifierNotFound
                && fallback == ffi::LocaleNamesFallbackUnstable::Code =>
        {
            let _infallible = subtag.write_to(write);
            Ok(())
        }
        Err(e) => Err(e.into()),
    }
}

#[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
fn write_langid_display_name(
    display_name: icu_locale::names::LanguageIdentifierDisplayName,
    fallback: ffi::LocaleNamesFallbackUnstable,
    write: &mut diplomat_runtime::DiplomatWrite,
) -> Result<(), crate::unstable::errors::ffi::DataError> {
    use writeable::{TryWriteable, Writeable};

    let borrowed = display_name.as_borrowed();
    match fallback {
        ffi::LocaleNamesFallbackUnstable::Code => {
            let _infallible = borrowed.write_to(write);
            Ok(())
        }
        ffi::LocaleNamesFallbackUnstable::None => match borrowed.try_write_to(write) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(_)) | Err(_) => Err(crate::unstable::errors::ffi::DataError::IdentifierNotFound),
        },
    }
}
