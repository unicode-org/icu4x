// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[diplomat::bridge]
#[diplomat::abi_rename = "icu4x_{0}_mv1"]
pub mod ffi {
    use alloc::boxed::Box;

    #[cfg(feature = "buffer_provider")]
    use crate::unstable::errors::ffi::DataError;
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use crate::unstable::locale_core::ffi::Locale;
    #[cfg(feature = "buffer_provider")]
    use crate::unstable::provider::ffi::DataProvider;
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use diplomat_runtime::DiplomatUnvalidatedUtf8;
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use icu_experimental::dimension::currency::{
        CurrencyType,
        display_name::{
            CurrencyDisplayName as RustCurrencyDisplayName, CurrencyDisplayNamePreferences,
        },
    };
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use writeable::Writeable;

    /// An ICU4X object for looking up localized currency display names.
    ///
    /// CLDR provides a single standalone `displayName` per currency (used for ECMA-402
    /// `Intl.DisplayNames` `long`, `short`, and `narrow` styles alike; symbols are handled by
    /// `CurrencyFormatter`).
    #[diplomat::opaque]
    #[diplomat::rust_link(
        icu::experimental::dimension::currency::display_name::CurrencyDisplayName,
        Struct
    )]
    #[diplomat::rust_link(
        icu::experimental::dimension::currency::display_name::CurrencyDisplayNamePreferences,
        Struct,
        hidden
    )]
    #[diplomat::rust_link(icu::experimental::dimension::currency::CurrencyType, Struct, hidden)]
    pub struct CurrencyNamesUnstable;

    impl CurrencyNamesUnstable {
        /// Looks up the localized display name for an ISO 4217 currency code using compiled data.
        ///
        /// Returns `None` if the currency code is not valid 3-letter ASCII alphabetic or if the
        /// locale has no display name for the currency.
        #[diplomat::rust_link(
            icu::experimental::dimension::currency::display_name::CurrencyDisplayName::try_new,
            FnInStruct
        )]
        #[diplomat::rust_link(
            icu::experimental::dimension::currency::display_name::CurrencyDisplayName::new_with_fallback,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::experimental::dimension::currency::display_name::CurrencyDisplayName::write_to,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::experimental::dimension::currency::display_name::CurrencyDisplayName::to_string,
            FnInStruct,
            hidden
        )]
        #[cfg(feature = "compiled_data")]
        pub fn for_currency(
            locale: &Locale,
            currency: &DiplomatUnvalidatedUtf8,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Option<()> {
            let currency = CurrencyType::try_from_utf8(currency).ok()?;
            let prefs = CurrencyDisplayNamePreferences::from(&locale.0);
            let name = RustCurrencyDisplayName::try_new(prefs, currency).ok()?;
            let _infallible = name.write_to(write);
            Some(())
        }

        /// Looks up the localized display name for an ISO 4217 currency code using a particular
        /// data source.
        #[diplomat::rust_link(
            icu::experimental::dimension::currency::display_name::CurrencyDisplayName::try_new,
            FnInStruct
        )]
        #[diplomat::rust_link(
            icu::experimental::dimension::currency::display_name::CurrencyDisplayName::try_new_with_buffer_provider,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::experimental::dimension::currency::display_name::CurrencyDisplayName::try_new_unstable,
            FnInStruct,
            hidden
        )]
        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        pub fn for_currency_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            currency: &DiplomatUnvalidatedUtf8,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let currency =
                CurrencyType::try_from_utf8(currency).map_err(|_| DataError::InvalidRequest)?;
            let prefs = CurrencyDisplayNamePreferences::from(&locale.0);
            let name = RustCurrencyDisplayName::try_new_with_buffer_provider(
                provider.get()?,
                prefs,
                currency,
            )?;
            let _infallible = name.write_to(write);
            Ok(())
        }
    }
}
