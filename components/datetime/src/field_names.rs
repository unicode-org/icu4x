// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Display names for date and time fields.

use crate::provider::field_names::{
    DatetimeFieldNamesLongV1, DatetimeFieldNamesNarrowV1, DatetimeFieldNamesShortV1,
};
use icu_locale_core::preferences::define_preferences;
use icu_provider::DataPayloadOr;
use icu_provider::marker::ErasedMarker;
use icu_provider::prelude::*;
use zerovec::VarZeroCow;

define_preferences!(
    /// The preferences for date and time field display names.
    ///
    /// <div class="stab unstable">
    /// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
    /// including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
    /// Use with caution.
    ///
    /// Graduation tracking issue: [issue #8958](https://github.com/unicode-org/icu4x/issues/8958).
    /// </div>
    [Copy]
    DateTimeFieldNamesPreferences,
    {}
);

/// A date or time field whose localized display name can be queried.
///
/// Corresponds to the 12 ECMA-402 `Intl.DisplayNames` `type: "dateTimeField"` field codes.
///
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
/// Use with caution.
///
/// Graduation tracking issue: [issue #8958](https://github.com/unicode-org/icu4x/issues/8958).
/// </div>
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
    /// The week of year field (`"weekOfYear"` in ECMA-402, `"week"` in CLDR).
    WeekOfYear,
    /// The day of the week field (`"weekday"`).
    Weekday,
    /// The day field (`"day"`).
    Day,
    /// The day period (am/pm) field (`"dayPeriod"` in ECMA-402, `"dayperiod"` in CLDR).
    DayPeriod,
    /// The hour field (`"hour"`).
    Hour,
    /// The minute field (`"minute"`).
    Minute,
    /// The second field (`"second"`).
    Second,
    /// The time zone name field (`"timeZoneName"` in ECMA-402, `"zone"` in CLDR).
    TimeZoneName,
}

impl DateTimeField {
    /// Returns the ECMA-402 canonical string identifier for this field.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Era => "era",
            Self::Year => "year",
            Self::Quarter => "quarter",
            Self::Month => "month",
            Self::WeekOfYear => "weekOfYear",
            Self::Weekday => "weekday",
            Self::Day => "day",
            Self::DayPeriod => "dayPeriod",
            Self::Hour => "hour",
            Self::Minute => "minute",
            Self::Second => "second",
            Self::TimeZoneName => "timeZoneName",
        }
    }

    /// Returns the CLDR `dateFields.json` key for this field.
    pub const fn as_cldr_str(self) -> &'static str {
        match self {
            Self::Era => "era",
            Self::Year => "year",
            Self::Quarter => "quarter",
            Self::Month => "month",
            Self::WeekOfYear => "week",
            Self::Weekday => "weekday",
            Self::Day => "day",
            Self::DayPeriod => "dayperiod",
            Self::Hour => "hour",
            Self::Minute => "minute",
            Self::Second => "second",
            Self::TimeZoneName => "zone",
        }
    }
}

/// A localized display name for a single date or time field, owned version.
///
/// There are fallible (`try_new_*`) and infallible (`new_*_with_fallback`) constructors for
/// `long`, `short`, and `narrow` lengths.
///
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
/// Use with caution.
///
/// Graduation tracking issue: [issue #8958](https://github.com/unicode-org/icu4x/issues/8958).
/// </div>
///
/// # Examples
///
/// ```
/// use icu::datetime::{DateTimeField, DateTimeFieldDisplayName};
/// use icu::locale::locale;
/// use writeable::assert_writeable_eq;
///
/// let name =
///     DateTimeFieldDisplayName::try_new_long(locale!("en").into(), DateTimeField::Year)
///         .unwrap();
/// assert_writeable_eq!(name, "year");
///
/// let short_name = DateTimeFieldDisplayName::try_new_short(
///     locale!("en").into(),
///     DateTimeField::Quarter,
/// )
/// .unwrap();
/// assert_writeable_eq!(short_name, "qtr.");
/// ```
#[derive(Debug, Clone)]
pub struct DateTimeFieldDisplayName {
    payload: DataPayloadOr<ErasedMarker<VarZeroCow<'static, str>>, DateTimeField>,
}

macro_rules! field_name_constructors {
    (@load $provider:expr, $prefs:expr, $field:expr, $marker:ty) => {
        Self::load_single::<D, $marker>($provider, $prefs, $field)
    };
    (@load $provider:expr, $prefs:expr, $field:expr, $marker:ty, $fallback_marker:ty) => {
        Self::load_with_fallback::<D, $marker, $fallback_marker>($provider, $prefs, $field)
    };
    (
        length = $length:literal,
        marker = $marker:ty,
        with_fallback = $with_fallback:ident,
        try_new = $try_new:ident,
        try_new_with_buffer_provider = $try_new_buffer:ident,
        try_new_unstable = $try_new_unstable:ident,
        $(fallback_marker = $fallback_marker:ty,)?
    ) => {
        #[doc = concat!("Loads a ", $length, " date/time field display name using compiled data.")]
        ///
        /// If no localized display name is found in data, falls back to the field's ECMA-402
        /// code string (e.g., `"year"`, `"weekOfYear"`, `"dayPeriod"`, `"timeZoneName"`). To detect
        /// missing data instead, use [`Self::
        #[doc = stringify!($try_new)]
        /// `].
        ///
        /// ✨ *Enabled with the `compiled_data` Cargo feature.*
        #[cfg(feature = "compiled_data")]
        pub fn $with_fallback(
            prefs: DateTimeFieldNamesPreferences,
            field: DateTimeField,
        ) -> Self {
            Self::$try_new(prefs, field).unwrap_or(Self {
                payload: DataPayloadOr::from_other(field),
            })
        }

        icu_provider::gen_buffer_data_constructors!(
            (prefs: DateTimeFieldNamesPreferences, field: DateTimeField) -> error: DataError,
            functions: [
                $try_new,
                $try_new_buffer,
                $try_new_unstable,
                Self
            ]
        );

        #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::$try_new)]
        pub fn $try_new_unstable<D>(
            provider: &D,
            prefs: DateTimeFieldNamesPreferences,
            field: DateTimeField,
        ) -> Result<Self, DataError>
        where
            D: DataProvider<$marker> $(+ DataProvider<$fallback_marker>)? + ?Sized,
        {
            field_name_constructors!(@load provider, prefs, field, $marker $(, $fallback_marker)?)
        }
    };
}

impl DateTimeFieldDisplayName {
    field_name_constructors!(
        length = "long",
        marker = DatetimeFieldNamesLongV1,
        with_fallback = new_long_with_fallback,
        try_new = try_new_long,
        try_new_with_buffer_provider = try_new_long_with_buffer_provider,
        try_new_unstable = try_new_long_unstable,
        fallback_marker = DatetimeFieldNamesShortV1,
    );

    field_name_constructors!(
        length = "short",
        marker = DatetimeFieldNamesShortV1,
        with_fallback = new_short_with_fallback,
        try_new = try_new_short,
        try_new_with_buffer_provider = try_new_short_with_buffer_provider,
        try_new_unstable = try_new_short_unstable,
    );

    field_name_constructors!(
        length = "narrow",
        marker = DatetimeFieldNamesNarrowV1,
        with_fallback = new_narrow_with_fallback,
        try_new = try_new_narrow,
        try_new_with_buffer_provider = try_new_narrow_with_buffer_provider,
        try_new_unstable = try_new_narrow_unstable,
        fallback_marker = DatetimeFieldNamesShortV1,
    );

    fn load_single<D, M>(
        provider: &D,
        prefs: DateTimeFieldNamesPreferences,
        field: DateTimeField,
    ) -> Result<Self, DataError>
    where
        D: DataProvider<M> + ?Sized,
        M: DataMarker<DataStruct = VarZeroCow<'static, str>>,
    {
        let locale = M::make_locale(prefs.locale_preferences);
        let attributes = DataMarkerAttributes::from_str_or_panic(field.as_cldr_str());
        let mut metadata = DataRequestMetadata::default();
        metadata.silent = true;
        let res: DataResponse<M> = provider.load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(attributes, &locale),
            metadata,
        })?;
        Ok(Self {
            payload: DataPayloadOr::from_payload(res.payload.cast()),
        })
    }

    fn load_with_fallback<D, M, F>(
        provider: &D,
        prefs: DateTimeFieldNamesPreferences,
        field: DateTimeField,
    ) -> Result<Self, DataError>
    where
        D: DataProvider<M> + DataProvider<F> + ?Sized,
        M: DataMarker<DataStruct = VarZeroCow<'static, str>>,
        F: DataMarker<DataStruct = VarZeroCow<'static, str>>,
    {
        let locale = M::make_locale(prefs.locale_preferences);
        let attributes = DataMarkerAttributes::from_str_or_panic(field.as_cldr_str());
        let mut metadata = DataRequestMetadata::default();
        metadata.silent = true;
        let req = DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(attributes, &locale),
            metadata,
        };
        if let Some(res) = DataProvider::<M>::load(provider, req).allow_identifier_not_found()? {
            return Ok(Self {
                payload: DataPayloadOr::from_payload(res.payload.cast()),
            });
        }
        let res: DataResponse<F> = provider.load(req)?;
        Ok(Self {
            payload: DataPayloadOr::from_payload(res.payload.cast()),
        })
    }

    #[inline]
    fn borrow_str(&self) -> &str {
        match self.payload.get() {
            Ok(name) => name,
            Err(field) => field.as_str(),
        }
    }

    /// Returns a borrowed version of this display name.
    pub fn as_borrowed(&self) -> DateTimeFieldDisplayNameBorrowed<'_> {
        DateTimeFieldDisplayNameBorrowed {
            value: self.borrow_str(),
        }
    }
}

impl writeable::Writeable for DateTimeFieldDisplayName {
    #[inline]
    fn write_to<W: core::fmt::Write + ?Sized>(&self, sink: &mut W) -> core::fmt::Result {
        self.as_borrowed().write_to(sink)
    }

    #[inline]
    fn writeable_length_hint(&self) -> writeable::LengthHint {
        self.as_borrowed().writeable_length_hint()
    }

    #[inline]
    fn writeable_borrow(&self) -> Option<&str> {
        Some(self.borrow_str())
    }
}

writeable::impl_display_with_writeable!(DateTimeFieldDisplayName);

/// A localized display name for a single date or time field, borrowed version.
///
/// See [`DateTimeFieldDisplayName`].
///
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
/// Use with caution.
///
/// Graduation tracking issue: [issue #8958](https://github.com/unicode-org/icu4x/issues/8958).
/// </div>
#[derive(Debug, Clone, Copy)]
pub struct DateTimeFieldDisplayNameBorrowed<'a> {
    value: &'a str,
}

impl writeable::Writeable for DateTimeFieldDisplayNameBorrowed<'_> {
    #[inline]
    fn write_to<W: core::fmt::Write + ?Sized>(&self, sink: &mut W) -> core::fmt::Result {
        sink.write_str(self.value)
    }

    #[inline]
    fn writeable_length_hint(&self) -> writeable::LengthHint {
        writeable::LengthHint::exact(self.value.len())
    }

    #[inline]
    fn writeable_borrow(&self) -> Option<&str> {
        Some(self.value)
    }
}

writeable::impl_display_with_writeable!(DateTimeFieldDisplayNameBorrowed<'_>);

#[cfg(test)]
mod tests {
    use super::*;
    use icu_provider_adapters::empty::EmptyDataProvider;
    use writeable::assert_writeable_eq;

    #[test]
    fn fallback_to_code_when_missing() {
        let provider = EmptyDataProvider::new();
        let prefs: DateTimeFieldNamesPreferences = Default::default();
        assert!(
            DateTimeFieldDisplayName::try_new_long_unstable(
                &provider,
                prefs,
                DateTimeField::TimeZoneName
            )
            .is_err()
        );
        // Built fallback value matches ECMA-402 field strings.
        let fallback = DateTimeFieldDisplayName {
            payload: DataPayloadOr::from_other(DateTimeField::TimeZoneName),
        };
        assert_writeable_eq!(fallback.as_borrowed(), "timeZoneName");
    }

    #[cfg(feature = "compiled_data")]
    #[test]
    fn compiled_all_fields_and_styles() {
        use icu_locale_core::locale;

        let en = || locale!("en").into();
        let expected = [
            (DateTimeField::Era, "era", "era", "era"),
            (DateTimeField::Year, "year", "yr.", "yr"),
            (DateTimeField::Quarter, "quarter", "qtr.", "qtr"),
            (DateTimeField::Month, "month", "mo.", "mo"),
            (DateTimeField::WeekOfYear, "week", "wk.", "wk"),
            (
                DateTimeField::Weekday,
                "day of the week",
                "day of wk.",
                "day of wk.",
            ),
            (DateTimeField::Day, "day", "day", "day"),
            (DateTimeField::DayPeriod, "AM/PM", "AM/PM", "AM/PM"),
            (DateTimeField::Hour, "hour", "hr.", "hr"),
            (DateTimeField::Minute, "minute", "min.", "min"),
            (DateTimeField::Second, "second", "sec.", "sec"),
            (DateTimeField::TimeZoneName, "time zone", "zone", "zone"),
        ];
        for (field, long, short, narrow) in expected {
            assert_writeable_eq!(
                DateTimeFieldDisplayName::try_new_long(en(), field).unwrap(),
                long
            );
            assert_writeable_eq!(
                DateTimeFieldDisplayName::new_long_with_fallback(en(), field),
                long
            );
            assert_writeable_eq!(
                DateTimeFieldDisplayName::try_new_short(en(), field).unwrap(),
                short
            );
            assert_writeable_eq!(
                DateTimeFieldDisplayName::new_short_with_fallback(en(), field),
                short
            );
            assert_writeable_eq!(
                DateTimeFieldDisplayName::try_new_narrow(en(), field).unwrap(),
                narrow
            );
            assert_writeable_eq!(
                DateTimeFieldDisplayName::new_narrow_with_fallback(en(), field),
                narrow
            );
        }

        // French long vs short fallback
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_long(locale!("fr").into(), DateTimeField::Year)
                .unwrap(),
            "année"
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_short(locale!("fr").into(), DateTimeField::Year)
                .unwrap(),
            "an"
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_narrow(locale!("fr").into(), DateTimeField::Year)
                .unwrap(),
            "a"
        );

        // Root (und) and unknown locales (zz) must fail try_new_* cleanly
        // instead of returning English root placeholders.
        for bad_locale in [locale!("und"), locale!("zz")] {
            for field in [DateTimeField::DayPeriod, DateTimeField::TimeZoneName] {
                let expected_code = field.as_str();
                assert!(
                    DateTimeFieldDisplayName::try_new_long((&bad_locale).into(), field).is_err()
                );
                assert!(
                    DateTimeFieldDisplayName::try_new_short((&bad_locale).into(), field).is_err()
                );
                assert!(
                    DateTimeFieldDisplayName::try_new_narrow((&bad_locale).into(), field).is_err()
                );
                assert_writeable_eq!(
                    DateTimeFieldDisplayName::new_long_with_fallback((&bad_locale).into(), field),
                    expected_code
                );
                assert_writeable_eq!(
                    DateTimeFieldDisplayName::new_short_with_fallback((&bad_locale).into(), field),
                    expected_code
                );
                assert_writeable_eq!(
                    DateTimeFieldDisplayName::new_narrow_with_fallback((&bad_locale).into(), field),
                    expected_code
                );
            }
        }

        // cldr-dates-full materializes CLDR root values into locale dateFields.json files;
        // ICU4X retains them to match V8/ICU4C and preserve real translations colliding with und.
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_long(locale!("be").into(), DateTimeField::DayPeriod)
                .unwrap(),
            "Dayperiod"
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_short(locale!("be").into(), DateTimeField::DayPeriod)
                .unwrap(),
            "Dayperiod"
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_narrow(
                locale!("be").into(),
                DateTimeField::DayPeriod
            )
            .unwrap(),
            "Dayperiod"
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_long(locale!("de").into(), DateTimeField::Minute)
                .unwrap(),
            "Minute"
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_short(locale!("de").into(), DateTimeField::Minute)
                .unwrap(),
            "Min."
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_long(locale!("es-DO").into(), DateTimeField::Era)
                .unwrap(),
            "Era"
        );
    }
}
