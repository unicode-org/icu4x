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
    use icu_calendar::{
        CalendarDisplayName,
        preferences::{CalendarAlgorithm, CalendarNamesPreferences},
    };
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use icu_locale_core::extensions::unicode::Value;
    #[cfg(any(feature = "compiled_data", feature = "buffer_provider"))]
    use writeable::Writeable;

    /// An ICU4X object for looking up localized display names for Unicode `-u-ca` calendar
    /// identifiers (such as `"gregory"`, `"buddhist"`, or `"islamic-umalqura"`).
    #[diplomat::opaque]
    #[diplomat::rust_link(icu::calendar::CalendarDisplayName, Struct)]
    #[diplomat::rust_link(icu::calendar::CalendarDisplayNameBorrowed, Struct, hidden)]
    #[diplomat::rust_link(icu::calendar::preferences::CalendarNamesPreferences, Struct, hidden)]
    pub struct CalendarNamesUnstable;

    impl CalendarNamesUnstable {
        /// Looks up the localized display name for a Unicode `-u-ca` calendar identifier using
        /// compiled data.
        ///
        /// Returns `None` if `calendar` is not a supported Unicode calendar identifier or if the
        /// locale has no display name for the calendar.
        #[diplomat::rust_link(icu::calendar::CalendarDisplayName::try_new, FnInStruct)]
        #[diplomat::rust_link(
            icu::calendar::CalendarDisplayName::new_with_fallback,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(icu::calendar::CalendarDisplayName::write_to, FnInStruct, hidden)]
        #[diplomat::rust_link(icu::calendar::CalendarDisplayName::to_string, FnInStruct, hidden)]
        #[diplomat::rust_link(
            icu::calendar::CalendarDisplayNameBorrowed::write_to,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::calendar::CalendarDisplayNameBorrowed::to_string,
            FnInStruct,
            hidden
        )]
        #[cfg(feature = "compiled_data")]
        pub fn for_calendar(
            locale: &Locale,
            calendar: &DiplomatUnvalidatedUtf8,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Option<()> {
            let value = Value::try_from_utf8(calendar).ok()?;
            let calendar = CalendarAlgorithm::try_from(&value).ok()?;
            let prefs = CalendarNamesPreferences::from(&locale.0);
            let name = CalendarDisplayName::try_new(prefs, calendar).ok()?;
            let _infallible = name.write_to(write);
            Some(())
        }

        /// Looks up the localized display name for a Unicode `-u-ca` calendar identifier using a
        /// particular data source.
        #[diplomat::rust_link(icu::calendar::CalendarDisplayName::try_new, FnInStruct)]
        #[diplomat::rust_link(
            icu::calendar::CalendarDisplayName::try_new_with_buffer_provider,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::calendar::CalendarDisplayName::try_new_unstable,
            FnInStruct,
            hidden
        )]
        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        pub fn for_calendar_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            calendar: &DiplomatUnvalidatedUtf8,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let value = Value::try_from_utf8(calendar).map_err(|_| DataError::InvalidRequest)?;
            let calendar =
                CalendarAlgorithm::try_from(&value).map_err(|_| DataError::InvalidRequest)?;
            let prefs = CalendarNamesPreferences::from(&locale.0);
            let name = CalendarDisplayName::try_new_with_buffer_provider(
                provider.get()?,
                prefs,
                calendar,
            )?;
            let _infallible = name.write_to(write);
            Ok(())
        }
    }
}
