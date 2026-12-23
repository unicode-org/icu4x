// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[diplomat::bridge]
#[diplomat::abi_rename = "icu4x_{0}_mv1"]
pub mod ffi {
    use alloc::boxed::Box;
    #[cfg(feature = "buffer_provider")]
    use core::fmt::Write as _;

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

    /// Strategy for handling missing currency display names in [`CurrencyDisplayName`].
    #[non_exhaustive]
    #[derive(PartialEq, Eq)]
    pub enum CurrencyDisplayNameFallback {
        /// Fall back to the normalized uppercase ISO 4217 currency code.
        #[diplomat::attr(auto, default)]
        Code,
        /// Do not fall back; return [`CurrencyDisplayNameError::DataIdentifierNotFound`] when no
        /// localized display name exists for the currency code.
        None,
    }

    /// Errors returned when resolving a currency display name with [`CurrencyDisplayName`].
    #[diplomat::rust_link(icu_provider::DataError, Struct, compact)]
    #[diplomat::rust_link(icu_provider::DataErrorKind, Enum, compact)]
    #[derive(PartialEq, Eq, Debug)]
    #[repr(C)]
    #[non_exhaustive]
    #[diplomat::attr(auto, error)]
    pub enum CurrencyDisplayNameError {
        Unknown = 0x00,

        /// The currency code is not a valid 3-letter ASCII alphabetic ISO 4217 code.
        InvalidCurrencyCode = 0x8_01,

        DataMarkerNotFound = 0x01,
        DataIdentifierNotFound = 0x02,
        DataInvalidRequest = 0x03,
        DataInconsistentData = 0x04,
        DataDowncast = 0x05,
        DataDeserialize = 0x06,
        DataCustom = 0x07,
        DataIo = 0x08,
    }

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
    pub struct CurrencyDisplayName;

    impl CurrencyDisplayName {
        /// Looks up the localized display name for an ISO 4217 currency code using compiled data.
        #[diplomat::rust_link(
            icu::experimental::dimension::currency::display_name::CurrencyDisplayName::new_with_fallback,
            FnInStruct
        )]
        #[diplomat::rust_link(
            icu::experimental::dimension::currency::display_name::CurrencyDisplayName::try_new,
            FnInStruct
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
        pub fn for_code(
            locale: &Locale,
            currency_code: &DiplomatUnvalidatedUtf8,
            fallback: CurrencyDisplayNameFallback,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), CurrencyDisplayNameError> {
            let currency = CurrencyType::try_from_utf8(currency_code)
                .map_err(|_| CurrencyDisplayNameError::InvalidCurrencyCode)?;
            let prefs = CurrencyDisplayNamePreferences::from(&locale.0);
            match fallback {
                CurrencyDisplayNameFallback::Code => {
                    let _infallible =
                        RustCurrencyDisplayName::new_with_fallback(prefs, currency).write_to(write);
                    Ok(())
                }
                CurrencyDisplayNameFallback::None => {
                    let name = RustCurrencyDisplayName::try_new(prefs, currency)?;
                    let _infallible = name.write_to(write);
                    Ok(())
                }
            }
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
        pub fn for_code_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            currency_code: &DiplomatUnvalidatedUtf8,
            fallback: CurrencyDisplayNameFallback,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), CurrencyDisplayNameError> {
            let currency = CurrencyType::try_from_utf8(currency_code)
                .map_err(|_| CurrencyDisplayNameError::InvalidCurrencyCode)?;
            let prefs = CurrencyDisplayNamePreferences::from(&locale.0);
            match RustCurrencyDisplayName::try_new_with_buffer_provider(
                provider.get()?,
                prefs,
                currency,
            ) {
                Ok(name) => {
                    let _infallible = name.write_to(write);
                    Ok(())
                }
                Err(e)
                    if e.kind == icu_provider::DataErrorKind::IdentifierNotFound
                        && fallback == CurrencyDisplayNameFallback::Code =>
                {
                    let _infallible = write.write_str(currency.iso_code().as_str());
                    Ok(())
                }
                Err(e) => Err(e.into()),
            }
        }
    }
}

impl From<icu_provider::DataError> for ffi::CurrencyDisplayNameError {
    fn from(e: icu_provider::DataError) -> Self {
        match e.kind {
            icu_provider::DataErrorKind::MarkerNotFound => Self::DataMarkerNotFound,
            icu_provider::DataErrorKind::IdentifierNotFound => Self::DataIdentifierNotFound,
            icu_provider::DataErrorKind::InvalidRequest => Self::DataInvalidRequest,
            icu_provider::DataErrorKind::InconsistentData(..) => Self::DataInconsistentData,
            icu_provider::DataErrorKind::Downcast(..) => Self::DataDowncast,
            icu_provider::DataErrorKind::Deserialize => Self::DataDeserialize,
            icu_provider::DataErrorKind::Custom => Self::DataCustom,
            #[cfg(all(
                feature = "provider_fs",
                not(any(target_arch = "wasm32", target_os = "none"))
            ))]
            icu_provider::DataErrorKind::Io(..) => Self::DataIo,
            _ => Self::Unknown,
        }
    }
}
