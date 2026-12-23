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
    use icu_datetime::{
        DateTimeFieldDisplayName as RustDateTimeFieldDisplayName, DateTimeFieldNamesPreferences,
    };

    /// Date or time fields whose display names can be localized via [`DateTimeFieldDisplayName`].
    ///
    /// Matches the 12 ECMA-402 `Intl.DisplayNames` `type: "dateTimeField"` field codes.
    #[diplomat::rust_link(icu::datetime::DateTimeField, Enum)]
    #[diplomat::enum_convert(icu_datetime::DateTimeField, needs_wildcard)]
    #[non_exhaustive]
    pub enum DateTimeField {
        /// The era field (`"era"`).
        Era,
        /// The year field (`"year"`).
        Year,
        /// The quarter field (`"quarter"`).
        Quarter,
        /// The month field (`"month"`).
        Month,
        /// The week of year field (`"weekOfYear"`).
        WeekOfYear,
        /// The day of the week field (`"weekday"`).
        Weekday,
        /// The day field (`"day"`).
        Day,
        /// The day period field (`"dayPeriod"`).
        DayPeriod,
        /// The hour field (`"hour"`).
        Hour,
        /// The minute field (`"minute"`).
        Minute,
        /// The second field (`"second"`).
        Second,
        /// The time zone name field (`"timeZoneName"`).
        TimeZoneName,
    }

    /// Strategy for handling missing display names in [`DateTimeFieldDisplayName`].
    #[non_exhaustive]
    #[derive(PartialEq, Eq)]
    pub enum DateTimeFieldDisplayNameFallback {
        /// Fall back to the ECMA-402 field identifier string (e.g., `"year"`, `"weekOfYear"`).
        #[diplomat::attr(auto, default)]
        Code,
        /// Do not fall back; return [`DataError::IdentifierNotFound`] when no localized
        /// display name exists.
        None,
    }

    /// An ICU4X object for looking up localized date and time field display names.
    #[diplomat::opaque]
    #[diplomat::rust_link(icu::datetime::DateTimeFieldDisplayName, Struct)]
    #[diplomat::rust_link(icu::datetime::DateTimeFieldDisplayNameBorrowed, Struct, hidden)]
    #[diplomat::rust_link(
        icu::datetime::DateTimeFieldDisplayName::as_borrowed,
        FnInStruct,
        hidden
    )]
    #[diplomat::rust_link(icu::datetime::DateTimeFieldNamesPreferences, Struct, hidden)]
    #[diplomat::rust_link(icu::datetime::DateTimeField::as_str, FnInEnum, hidden)]
    #[diplomat::rust_link(icu::datetime::DateTimeField::as_cldr_str, FnInEnum, hidden)]
    pub struct DateTimeFieldDisplayName;

    impl DateTimeFieldDisplayName {
        /// Looks up the long localized display name for a date/time field using compiled data.
        #[diplomat::rust_link(
            icu::datetime::DateTimeFieldDisplayName::new_long_with_fallback,
            FnInStruct
        )]
        #[diplomat::rust_link(icu::datetime::DateTimeFieldDisplayName::try_new_long, FnInStruct)]
        #[diplomat::rust_link(
            icu::datetime::DateTimeFieldDisplayName::write_to,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::datetime::DateTimeFieldDisplayName::to_string,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::datetime::DateTimeFieldDisplayNameBorrowed::write_to,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::datetime::DateTimeFieldDisplayNameBorrowed::to_string,
            FnInStruct,
            hidden
        )]
        #[cfg(feature = "compiled_data")]
        pub fn for_field_long(
            locale: &Locale,
            field: DateTimeField,
            fallback: DateTimeFieldDisplayNameFallback,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let prefs = DateTimeFieldNamesPreferences::from(&locale.0);
            super::write_compiled(
                fallback,
                || RustDateTimeFieldDisplayName::try_new_long(prefs, field.into()),
                || RustDateTimeFieldDisplayName::new_long_with_fallback(prefs, field.into()),
                write,
            )
        }

        /// Looks up the long localized display name for a date/time field using a data provider.
        #[diplomat::rust_link(icu::datetime::DateTimeFieldDisplayName::try_new_long, FnInStruct)]
        #[diplomat::rust_link(
            icu::datetime::DateTimeFieldDisplayName::try_new_long_with_buffer_provider,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::datetime::DateTimeFieldDisplayName::try_new_long_unstable,
            FnInStruct,
            hidden
        )]
        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        pub fn for_field_long_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            field: DateTimeField,
            fallback: DateTimeFieldDisplayNameFallback,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let prefs = DateTimeFieldNamesPreferences::from(&locale.0);
            super::write_with_provider(
                fallback,
                field.into(),
                || {
                    RustDateTimeFieldDisplayName::try_new_long_with_buffer_provider(
                        provider.get()?,
                        prefs,
                        field.into(),
                    )
                },
                write,
            )
        }

        /// Looks up the short localized display name for a date/time field using compiled data.
        #[diplomat::rust_link(
            icu::datetime::DateTimeFieldDisplayName::new_short_with_fallback,
            FnInStruct
        )]
        #[diplomat::rust_link(icu::datetime::DateTimeFieldDisplayName::try_new_short, FnInStruct)]
        #[cfg(feature = "compiled_data")]
        pub fn for_field_short(
            locale: &Locale,
            field: DateTimeField,
            fallback: DateTimeFieldDisplayNameFallback,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let prefs = DateTimeFieldNamesPreferences::from(&locale.0);
            super::write_compiled(
                fallback,
                || RustDateTimeFieldDisplayName::try_new_short(prefs, field.into()),
                || RustDateTimeFieldDisplayName::new_short_with_fallback(prefs, field.into()),
                write,
            )
        }

        /// Looks up the short localized display name for a date/time field using a data provider.
        #[diplomat::rust_link(icu::datetime::DateTimeFieldDisplayName::try_new_short, FnInStruct)]
        #[diplomat::rust_link(
            icu::datetime::DateTimeFieldDisplayName::try_new_short_with_buffer_provider,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::datetime::DateTimeFieldDisplayName::try_new_short_unstable,
            FnInStruct,
            hidden
        )]
        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        pub fn for_field_short_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            field: DateTimeField,
            fallback: DateTimeFieldDisplayNameFallback,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let prefs = DateTimeFieldNamesPreferences::from(&locale.0);
            super::write_with_provider(
                fallback,
                field.into(),
                || {
                    RustDateTimeFieldDisplayName::try_new_short_with_buffer_provider(
                        provider.get()?,
                        prefs,
                        field.into(),
                    )
                },
                write,
            )
        }

        /// Looks up the narrow localized display name for a date/time field using compiled data.
        #[diplomat::rust_link(
            icu::datetime::DateTimeFieldDisplayName::new_narrow_with_fallback,
            FnInStruct
        )]
        #[diplomat::rust_link(icu::datetime::DateTimeFieldDisplayName::try_new_narrow, FnInStruct)]
        #[cfg(feature = "compiled_data")]
        pub fn for_field_narrow(
            locale: &Locale,
            field: DateTimeField,
            fallback: DateTimeFieldDisplayNameFallback,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let prefs = DateTimeFieldNamesPreferences::from(&locale.0);
            super::write_compiled(
                fallback,
                || RustDateTimeFieldDisplayName::try_new_narrow(prefs, field.into()),
                || RustDateTimeFieldDisplayName::new_narrow_with_fallback(prefs, field.into()),
                write,
            )
        }

        /// Looks up the narrow localized display name for a date/time field using a data provider.
        #[diplomat::rust_link(icu::datetime::DateTimeFieldDisplayName::try_new_narrow, FnInStruct)]
        #[diplomat::rust_link(
            icu::datetime::DateTimeFieldDisplayName::try_new_narrow_with_buffer_provider,
            FnInStruct,
            hidden
        )]
        #[diplomat::rust_link(
            icu::datetime::DateTimeFieldDisplayName::try_new_narrow_unstable,
            FnInStruct,
            hidden
        )]
        #[cfg(feature = "buffer_provider")]
        #[diplomat::attr(demo_gen, disable)]
        pub fn for_field_narrow_with_provider(
            provider: &DataProvider,
            locale: &Locale,
            field: DateTimeField,
            fallback: DateTimeFieldDisplayNameFallback,
            write: &mut diplomat_runtime::DiplomatWrite,
        ) -> Result<(), DataError> {
            let prefs = DateTimeFieldNamesPreferences::from(&locale.0);
            super::write_with_provider(
                fallback,
                field.into(),
                || {
                    RustDateTimeFieldDisplayName::try_new_narrow_with_buffer_provider(
                        provider.get()?,
                        prefs,
                        field.into(),
                    )
                },
                write,
            )
        }
    }
}

#[cfg(feature = "compiled_data")]
fn write_compiled(
    fallback: ffi::DateTimeFieldDisplayNameFallback,
    try_new: impl FnOnce() -> Result<icu_datetime::DateTimeFieldDisplayName, icu_provider::DataError>,
    new_with_fallback: impl FnOnce() -> icu_datetime::DateTimeFieldDisplayName,
    write: &mut diplomat_runtime::DiplomatWrite,
) -> Result<(), crate::unstable::errors::ffi::DataError> {
    use writeable::Writeable;
    match fallback {
        ffi::DateTimeFieldDisplayNameFallback::Code => {
            let _infallible = new_with_fallback().write_to(write);
            Ok(())
        }
        ffi::DateTimeFieldDisplayNameFallback::None => {
            let name = try_new()?;
            let _infallible = name.write_to(write);
            Ok(())
        }
    }
}

#[cfg(feature = "buffer_provider")]
fn write_with_provider(
    fallback: ffi::DateTimeFieldDisplayNameFallback,
    field: icu_datetime::DateTimeField,
    try_new: impl FnOnce() -> Result<icu_datetime::DateTimeFieldDisplayName, icu_provider::DataError>,
    write: &mut diplomat_runtime::DiplomatWrite,
) -> Result<(), crate::unstable::errors::ffi::DataError> {
    use core::fmt::Write as _;
    use writeable::Writeable;
    match try_new() {
        Ok(name) => {
            let _infallible = name.write_to(write);
            Ok(())
        }
        Err(e)
            if e.kind == icu_provider::DataErrorKind::IdentifierNotFound
                && fallback == ffi::DateTimeFieldDisplayNameFallback::Code =>
        {
            let _infallible = write.write_str(field.as_str());
            Ok(())
        }
        Err(e) => Err(e.into()),
    }
}
