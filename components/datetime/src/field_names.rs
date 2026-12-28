// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Display names for date and time fields.

use crate::provider::field_names::*;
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
    /// Graduation tracking issue: [issue #9102](https://github.com/unicode-org/icu4x/issues/9102).
    /// </div>
    [Copy]
    DateTimeFieldNamesPreferences,
    {}
);

/// A localized display name for a single date or time field, owned version.
///
/// There are fallible (`try_new_*`) and infallible (`new_*_with_fallback`) constructors for
/// `long`, `short`, and `narrow` lengths across all 12 ECMA-402 date/time fields.
///
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
/// Use with caution.
///
/// Graduation tracking issue: [issue #9102](https://github.com/unicode-org/icu4x/issues/9102).
/// </div>
///
/// # Examples
///
/// ```
/// use icu::datetime::DateTimeFieldDisplayName;
/// use icu::locale::locale;
/// use writeable::assert_writeable_eq;
///
/// let name = DateTimeFieldDisplayName::try_new_long_year(locale!("en").into()).unwrap();
/// assert_writeable_eq!(name, "year");
///
/// let short_name =
///     DateTimeFieldDisplayName::try_new_short_quarter(locale!("en").into()).unwrap();
/// assert_writeable_eq!(short_name, "qtr.");
/// ```
#[derive(Debug, Clone)]
pub struct DateTimeFieldDisplayName {
    payload: DataPayloadOr<ErasedMarker<VarZeroCow<'static, str>>, &'static str>,
}

macro_rules! field_name_constructors {
    (@load $provider:expr, $prefs:expr, $marker:ty) => {
        Self::load_single::<D, $marker>($provider, $prefs)
    };
    (@load $provider:expr, $prefs:expr, $marker:ty, $fallback_marker:ty) => {
        Self::load_with_fallback::<D, $marker, $fallback_marker>($provider, $prefs)
    };
    (
        field_doc = $field_doc:literal,
        fallback_code = $fallback_code:literal,
        length = $length:literal,
        marker = $marker:ty,
        with_fallback = $with_fallback:ident,
        try_new = $try_new:ident,
        try_new_with_buffer_provider = $try_new_buffer:ident,
        try_new_unstable = $try_new_unstable:ident,
        $(fallback_marker = $fallback_marker:ty,)?
    ) => {
        #[doc = concat!(
            "Loads a ",
            $length,
            " localized display name for the `",
            $field_doc,
            "` field using compiled data, falling back to `\"",
            $fallback_code,
            "\"` if missing."
        )]
        ///
        #[doc = concat!(
            "To detect missing data instead, use [`Self::",
            stringify!($try_new),
            "`]."
        )]
        ///
        /// ✨ *Enabled with the `compiled_data` Cargo feature.*
        #[cfg(feature = "compiled_data")]
        pub fn $with_fallback(prefs: DateTimeFieldNamesPreferences) -> Self {
            Self::$try_new(prefs).unwrap_or(Self {
                payload: DataPayloadOr::from_other($fallback_code),
            })
        }

        icu_provider::gen_buffer_data_constructors!(
            (prefs: DateTimeFieldNamesPreferences) -> error: DataError,
            functions: [
                $try_new,
                $try_new_buffer,
                $try_new_unstable,
                Self
            ]
        );

        #[doc = concat!(
            "Loads a ",
            $length,
            " localized display name for the `",
            $field_doc,
            "` field using an arbitrary data provider."
        )]
        #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::$try_new)]
        pub fn $try_new_unstable<D>(
            provider: &D,
            prefs: DateTimeFieldNamesPreferences,
        ) -> Result<Self, DataError>
        where
            D: DataProvider<$marker> $(+ DataProvider<$fallback_marker>)? + ?Sized,
        {
            field_name_constructors!(@load provider, prefs, $marker $(, $fallback_marker)?)
        }
    };
}

macro_rules! field_constructors {
    ($({
        field_doc = $field_doc:literal,
        fallback_code = $fallback_code:literal,
        long_marker = $long_marker:ty,
        new_long_with_fallback = $new_long_with_fallback:ident,
        try_new_long = $try_new_long:ident,
        try_new_long_with_buffer_provider = $try_new_long_buffer:ident,
        try_new_long_unstable = $try_new_long_unstable:ident,
        short_marker = $short_marker:ty,
        new_short_with_fallback = $new_short_with_fallback:ident,
        try_new_short = $try_new_short:ident,
        try_new_short_with_buffer_provider = $try_new_short_buffer:ident,
        try_new_short_unstable = $try_new_short_unstable:ident,
        narrow_marker = $narrow_marker:ty,
        new_narrow_with_fallback = $new_narrow_with_fallback:ident,
        try_new_narrow = $try_new_narrow:ident,
        try_new_narrow_with_buffer_provider = $try_new_narrow_buffer:ident,
        try_new_narrow_unstable = $try_new_narrow_unstable:ident $(,)?
    }),+ $(,)?) => {
        $(
            field_name_constructors!(
                field_doc = $field_doc,
                fallback_code = $fallback_code,
                length = "long",
                marker = $long_marker,
                with_fallback = $new_long_with_fallback,
                try_new = $try_new_long,
                try_new_with_buffer_provider = $try_new_long_buffer,
                try_new_unstable = $try_new_long_unstable,
                fallback_marker = $short_marker,
            );

            field_name_constructors!(
                field_doc = $field_doc,
                fallback_code = $fallback_code,
                length = "short",
                marker = $short_marker,
                with_fallback = $new_short_with_fallback,
                try_new = $try_new_short,
                try_new_with_buffer_provider = $try_new_short_buffer,
                try_new_unstable = $try_new_short_unstable,
            );

            field_name_constructors!(
                field_doc = $field_doc,
                fallback_code = $fallback_code,
                length = "narrow",
                marker = $narrow_marker,
                with_fallback = $new_narrow_with_fallback,
                try_new = $try_new_narrow,
                try_new_with_buffer_provider = $try_new_narrow_buffer,
                try_new_unstable = $try_new_narrow_unstable,
                fallback_marker = $short_marker,
            );
        )+
    };
}

impl DateTimeFieldDisplayName {
    field_constructors!(
        {
            field_doc = "era",
            fallback_code = "era",
            long_marker = DatetimeFieldNamesEraLongV1,
            new_long_with_fallback = new_long_era_with_fallback,
            try_new_long = try_new_long_era,
            try_new_long_with_buffer_provider = try_new_long_era_with_buffer_provider,
            try_new_long_unstable = try_new_long_era_unstable,
            short_marker = DatetimeFieldNamesEraShortV1,
            new_short_with_fallback = new_short_era_with_fallback,
            try_new_short = try_new_short_era,
            try_new_short_with_buffer_provider = try_new_short_era_with_buffer_provider,
            try_new_short_unstable = try_new_short_era_unstable,
            narrow_marker = DatetimeFieldNamesEraNarrowV1,
            new_narrow_with_fallback = new_narrow_era_with_fallback,
            try_new_narrow = try_new_narrow_era,
            try_new_narrow_with_buffer_provider = try_new_narrow_era_with_buffer_provider,
            try_new_narrow_unstable = try_new_narrow_era_unstable,
        },
        {
            field_doc = "year",
            fallback_code = "year",
            long_marker = DatetimeFieldNamesYearLongV1,
            new_long_with_fallback = new_long_year_with_fallback,
            try_new_long = try_new_long_year,
            try_new_long_with_buffer_provider = try_new_long_year_with_buffer_provider,
            try_new_long_unstable = try_new_long_year_unstable,
            short_marker = DatetimeFieldNamesYearShortV1,
            new_short_with_fallback = new_short_year_with_fallback,
            try_new_short = try_new_short_year,
            try_new_short_with_buffer_provider = try_new_short_year_with_buffer_provider,
            try_new_short_unstable = try_new_short_year_unstable,
            narrow_marker = DatetimeFieldNamesYearNarrowV1,
            new_narrow_with_fallback = new_narrow_year_with_fallback,
            try_new_narrow = try_new_narrow_year,
            try_new_narrow_with_buffer_provider = try_new_narrow_year_with_buffer_provider,
            try_new_narrow_unstable = try_new_narrow_year_unstable,
        },
        {
            field_doc = "quarter",
            fallback_code = "quarter",
            long_marker = DatetimeFieldNamesQuarterLongV1,
            new_long_with_fallback = new_long_quarter_with_fallback,
            try_new_long = try_new_long_quarter,
            try_new_long_with_buffer_provider = try_new_long_quarter_with_buffer_provider,
            try_new_long_unstable = try_new_long_quarter_unstable,
            short_marker = DatetimeFieldNamesQuarterShortV1,
            new_short_with_fallback = new_short_quarter_with_fallback,
            try_new_short = try_new_short_quarter,
            try_new_short_with_buffer_provider = try_new_short_quarter_with_buffer_provider,
            try_new_short_unstable = try_new_short_quarter_unstable,
            narrow_marker = DatetimeFieldNamesQuarterNarrowV1,
            new_narrow_with_fallback = new_narrow_quarter_with_fallback,
            try_new_narrow = try_new_narrow_quarter,
            try_new_narrow_with_buffer_provider = try_new_narrow_quarter_with_buffer_provider,
            try_new_narrow_unstable = try_new_narrow_quarter_unstable,
        },
        {
            field_doc = "month",
            fallback_code = "month",
            long_marker = DatetimeFieldNamesMonthLongV1,
            new_long_with_fallback = new_long_month_with_fallback,
            try_new_long = try_new_long_month,
            try_new_long_with_buffer_provider = try_new_long_month_with_buffer_provider,
            try_new_long_unstable = try_new_long_month_unstable,
            short_marker = DatetimeFieldNamesMonthShortV1,
            new_short_with_fallback = new_short_month_with_fallback,
            try_new_short = try_new_short_month,
            try_new_short_with_buffer_provider = try_new_short_month_with_buffer_provider,
            try_new_short_unstable = try_new_short_month_unstable,
            narrow_marker = DatetimeFieldNamesMonthNarrowV1,
            new_narrow_with_fallback = new_narrow_month_with_fallback,
            try_new_narrow = try_new_narrow_month,
            try_new_narrow_with_buffer_provider = try_new_narrow_month_with_buffer_provider,
            try_new_narrow_unstable = try_new_narrow_month_unstable,
        },
        {
            field_doc = "week of year",
            fallback_code = "weekOfYear",
            long_marker = DatetimeFieldNamesWeekLongV1,
            new_long_with_fallback = new_long_week_of_year_with_fallback,
            try_new_long = try_new_long_week_of_year,
            try_new_long_with_buffer_provider = try_new_long_week_of_year_with_buffer_provider,
            try_new_long_unstable = try_new_long_week_of_year_unstable,
            short_marker = DatetimeFieldNamesWeekShortV1,
            new_short_with_fallback = new_short_week_of_year_with_fallback,
            try_new_short = try_new_short_week_of_year,
            try_new_short_with_buffer_provider = try_new_short_week_of_year_with_buffer_provider,
            try_new_short_unstable = try_new_short_week_of_year_unstable,
            narrow_marker = DatetimeFieldNamesWeekNarrowV1,
            new_narrow_with_fallback = new_narrow_week_of_year_with_fallback,
            try_new_narrow = try_new_narrow_week_of_year,
            try_new_narrow_with_buffer_provider = try_new_narrow_week_of_year_with_buffer_provider,
            try_new_narrow_unstable = try_new_narrow_week_of_year_unstable,
        },
        {
            field_doc = "weekday",
            fallback_code = "weekday",
            long_marker = DatetimeFieldNamesWeekdayLongV1,
            new_long_with_fallback = new_long_weekday_with_fallback,
            try_new_long = try_new_long_weekday,
            try_new_long_with_buffer_provider = try_new_long_weekday_with_buffer_provider,
            try_new_long_unstable = try_new_long_weekday_unstable,
            short_marker = DatetimeFieldNamesWeekdayShortV1,
            new_short_with_fallback = new_short_weekday_with_fallback,
            try_new_short = try_new_short_weekday,
            try_new_short_with_buffer_provider = try_new_short_weekday_with_buffer_provider,
            try_new_short_unstable = try_new_short_weekday_unstable,
            narrow_marker = DatetimeFieldNamesWeekdayNarrowV1,
            new_narrow_with_fallback = new_narrow_weekday_with_fallback,
            try_new_narrow = try_new_narrow_weekday,
            try_new_narrow_with_buffer_provider = try_new_narrow_weekday_with_buffer_provider,
            try_new_narrow_unstable = try_new_narrow_weekday_unstable,
        },
        {
            field_doc = "day",
            fallback_code = "day",
            long_marker = DatetimeFieldNamesDayLongV1,
            new_long_with_fallback = new_long_day_with_fallback,
            try_new_long = try_new_long_day,
            try_new_long_with_buffer_provider = try_new_long_day_with_buffer_provider,
            try_new_long_unstable = try_new_long_day_unstable,
            short_marker = DatetimeFieldNamesDayShortV1,
            new_short_with_fallback = new_short_day_with_fallback,
            try_new_short = try_new_short_day,
            try_new_short_with_buffer_provider = try_new_short_day_with_buffer_provider,
            try_new_short_unstable = try_new_short_day_unstable,
            narrow_marker = DatetimeFieldNamesDayNarrowV1,
            new_narrow_with_fallback = new_narrow_day_with_fallback,
            try_new_narrow = try_new_narrow_day,
            try_new_narrow_with_buffer_provider = try_new_narrow_day_with_buffer_provider,
            try_new_narrow_unstable = try_new_narrow_day_unstable,
        },
        {
            field_doc = "day period",
            fallback_code = "dayPeriod",
            long_marker = DatetimeFieldNamesDayperiodLongV1,
            new_long_with_fallback = new_long_day_period_with_fallback,
            try_new_long = try_new_long_day_period,
            try_new_long_with_buffer_provider = try_new_long_day_period_with_buffer_provider,
            try_new_long_unstable = try_new_long_day_period_unstable,
            short_marker = DatetimeFieldNamesDayperiodShortV1,
            new_short_with_fallback = new_short_day_period_with_fallback,
            try_new_short = try_new_short_day_period,
            try_new_short_with_buffer_provider = try_new_short_day_period_with_buffer_provider,
            try_new_short_unstable = try_new_short_day_period_unstable,
            narrow_marker = DatetimeFieldNamesDayperiodNarrowV1,
            new_narrow_with_fallback = new_narrow_day_period_with_fallback,
            try_new_narrow = try_new_narrow_day_period,
            try_new_narrow_with_buffer_provider = try_new_narrow_day_period_with_buffer_provider,
            try_new_narrow_unstable = try_new_narrow_day_period_unstable,
        },
        {
            field_doc = "hour",
            fallback_code = "hour",
            long_marker = DatetimeFieldNamesHourLongV1,
            new_long_with_fallback = new_long_hour_with_fallback,
            try_new_long = try_new_long_hour,
            try_new_long_with_buffer_provider = try_new_long_hour_with_buffer_provider,
            try_new_long_unstable = try_new_long_hour_unstable,
            short_marker = DatetimeFieldNamesHourShortV1,
            new_short_with_fallback = new_short_hour_with_fallback,
            try_new_short = try_new_short_hour,
            try_new_short_with_buffer_provider = try_new_short_hour_with_buffer_provider,
            try_new_short_unstable = try_new_short_hour_unstable,
            narrow_marker = DatetimeFieldNamesHourNarrowV1,
            new_narrow_with_fallback = new_narrow_hour_with_fallback,
            try_new_narrow = try_new_narrow_hour,
            try_new_narrow_with_buffer_provider = try_new_narrow_hour_with_buffer_provider,
            try_new_narrow_unstable = try_new_narrow_hour_unstable,
        },
        {
            field_doc = "minute",
            fallback_code = "minute",
            long_marker = DatetimeFieldNamesMinuteLongV1,
            new_long_with_fallback = new_long_minute_with_fallback,
            try_new_long = try_new_long_minute,
            try_new_long_with_buffer_provider = try_new_long_minute_with_buffer_provider,
            try_new_long_unstable = try_new_long_minute_unstable,
            short_marker = DatetimeFieldNamesMinuteShortV1,
            new_short_with_fallback = new_short_minute_with_fallback,
            try_new_short = try_new_short_minute,
            try_new_short_with_buffer_provider = try_new_short_minute_with_buffer_provider,
            try_new_short_unstable = try_new_short_minute_unstable,
            narrow_marker = DatetimeFieldNamesMinuteNarrowV1,
            new_narrow_with_fallback = new_narrow_minute_with_fallback,
            try_new_narrow = try_new_narrow_minute,
            try_new_narrow_with_buffer_provider = try_new_narrow_minute_with_buffer_provider,
            try_new_narrow_unstable = try_new_narrow_minute_unstable,
        },
        {
            field_doc = "second",
            fallback_code = "second",
            long_marker = DatetimeFieldNamesSecondLongV1,
            new_long_with_fallback = new_long_second_with_fallback,
            try_new_long = try_new_long_second,
            try_new_long_with_buffer_provider = try_new_long_second_with_buffer_provider,
            try_new_long_unstable = try_new_long_second_unstable,
            short_marker = DatetimeFieldNamesSecondShortV1,
            new_short_with_fallback = new_short_second_with_fallback,
            try_new_short = try_new_short_second,
            try_new_short_with_buffer_provider = try_new_short_second_with_buffer_provider,
            try_new_short_unstable = try_new_short_second_unstable,
            narrow_marker = DatetimeFieldNamesSecondNarrowV1,
            new_narrow_with_fallback = new_narrow_second_with_fallback,
            try_new_narrow = try_new_narrow_second,
            try_new_narrow_with_buffer_provider = try_new_narrow_second_with_buffer_provider,
            try_new_narrow_unstable = try_new_narrow_second_unstable,
        },
        {
            field_doc = "time zone name",
            fallback_code = "timeZoneName",
            long_marker = DatetimeFieldNamesZoneLongV1,
            new_long_with_fallback = new_long_time_zone_name_with_fallback,
            try_new_long = try_new_long_time_zone_name,
            try_new_long_with_buffer_provider = try_new_long_time_zone_name_with_buffer_provider,
            try_new_long_unstable = try_new_long_time_zone_name_unstable,
            short_marker = DatetimeFieldNamesZoneShortV1,
            new_short_with_fallback = new_short_time_zone_name_with_fallback,
            try_new_short = try_new_short_time_zone_name,
            try_new_short_with_buffer_provider = try_new_short_time_zone_name_with_buffer_provider,
            try_new_short_unstable = try_new_short_time_zone_name_unstable,
            narrow_marker = DatetimeFieldNamesZoneNarrowV1,
            new_narrow_with_fallback = new_narrow_time_zone_name_with_fallback,
            try_new_narrow = try_new_narrow_time_zone_name,
            try_new_narrow_with_buffer_provider = try_new_narrow_time_zone_name_with_buffer_provider,
            try_new_narrow_unstable = try_new_narrow_time_zone_name_unstable,
        },
    );

    fn load_single<D, M>(
        provider: &D,
        prefs: DateTimeFieldNamesPreferences,
    ) -> Result<Self, DataError>
    where
        D: DataProvider<M> + ?Sized,
        M: DataMarker<DataStruct = VarZeroCow<'static, str>>,
    {
        let locale = M::make_locale(prefs.locale_preferences);
        let mut metadata = DataRequestMetadata::default();
        metadata.silent = true;
        let res: DataResponse<M> = provider.load(DataRequest {
            id: DataIdentifierBorrowed::for_locale(&locale),
            metadata,
        })?;
        Ok(Self {
            payload: DataPayloadOr::from_payload(res.payload.cast()),
        })
    }

    /// Loads a `Long` or `Narrow` marker, falling back horizontally to the `Short` marker
    /// when the primary marker does not contain an entry for the locale.
    ///
    /// Horizontal marker fallback is tracked in <https://github.com/unicode-org/icu4x/issues/9063>.
    fn load_with_fallback<D, M, F>(
        provider: &D,
        prefs: DateTimeFieldNamesPreferences,
    ) -> Result<Self, DataError>
    where
        D: DataProvider<M> + DataProvider<F> + ?Sized,
        M: DataMarker<DataStruct = VarZeroCow<'static, str>>,
        F: DataMarker<DataStruct = VarZeroCow<'static, str>>,
    {
        let locale = M::make_locale(prefs.locale_preferences);
        let mut metadata = DataRequestMetadata::default();
        metadata.silent = true;
        let req = DataRequest {
            id: DataIdentifierBorrowed::for_locale(&locale),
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
            Err(code) => code,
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
/// Graduation tracking issue: [issue #9102](https://github.com/unicode-org/icu4x/issues/9102).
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
            DateTimeFieldDisplayName::try_new_long_time_zone_name_unstable(&provider, prefs)
                .is_err()
        );
        // Built fallback value matches ECMA-402 field strings.
        let fallback = DateTimeFieldDisplayName {
            payload: DataPayloadOr::from_other("timeZoneName"),
        };
        assert_writeable_eq!(fallback.as_borrowed(), "timeZoneName");
    }

    #[cfg(feature = "compiled_data")]
    #[test]
    fn compiled_all_fields_and_styles() {
        use icu_locale_core::locale;

        let en = || locale!("en").into();
        macro_rules! check_en {
            (
                $try_long:ident, $fb_long:ident,
                $try_short:ident, $fb_short:ident,
                $try_narrow:ident, $fb_narrow:ident,
                $long:literal, $short:literal, $narrow:literal
            ) => {
                assert_writeable_eq!(DateTimeFieldDisplayName::$try_long(en()).unwrap(), $long);
                assert_writeable_eq!(DateTimeFieldDisplayName::$fb_long(en()), $long);
                assert_writeable_eq!(DateTimeFieldDisplayName::$try_short(en()).unwrap(), $short);
                assert_writeable_eq!(DateTimeFieldDisplayName::$fb_short(en()), $short);
                assert_writeable_eq!(
                    DateTimeFieldDisplayName::$try_narrow(en()).unwrap(),
                    $narrow
                );
                assert_writeable_eq!(DateTimeFieldDisplayName::$fb_narrow(en()), $narrow);
            };
        }

        check_en!(
            try_new_long_era,
            new_long_era_with_fallback,
            try_new_short_era,
            new_short_era_with_fallback,
            try_new_narrow_era,
            new_narrow_era_with_fallback,
            "era",
            "era",
            "era"
        );
        check_en!(
            try_new_long_year,
            new_long_year_with_fallback,
            try_new_short_year,
            new_short_year_with_fallback,
            try_new_narrow_year,
            new_narrow_year_with_fallback,
            "year",
            "yr.",
            "yr"
        );
        check_en!(
            try_new_long_quarter,
            new_long_quarter_with_fallback,
            try_new_short_quarter,
            new_short_quarter_with_fallback,
            try_new_narrow_quarter,
            new_narrow_quarter_with_fallback,
            "quarter",
            "qtr.",
            "qtr"
        );
        check_en!(
            try_new_long_month,
            new_long_month_with_fallback,
            try_new_short_month,
            new_short_month_with_fallback,
            try_new_narrow_month,
            new_narrow_month_with_fallback,
            "month",
            "mo.",
            "mo"
        );
        check_en!(
            try_new_long_week_of_year,
            new_long_week_of_year_with_fallback,
            try_new_short_week_of_year,
            new_short_week_of_year_with_fallback,
            try_new_narrow_week_of_year,
            new_narrow_week_of_year_with_fallback,
            "week",
            "wk.",
            "wk"
        );
        check_en!(
            try_new_long_weekday,
            new_long_weekday_with_fallback,
            try_new_short_weekday,
            new_short_weekday_with_fallback,
            try_new_narrow_weekday,
            new_narrow_weekday_with_fallback,
            "day of the week",
            "day of wk.",
            "day of wk."
        );
        check_en!(
            try_new_long_day,
            new_long_day_with_fallback,
            try_new_short_day,
            new_short_day_with_fallback,
            try_new_narrow_day,
            new_narrow_day_with_fallback,
            "day",
            "day",
            "day"
        );
        check_en!(
            try_new_long_day_period,
            new_long_day_period_with_fallback,
            try_new_short_day_period,
            new_short_day_period_with_fallback,
            try_new_narrow_day_period,
            new_narrow_day_period_with_fallback,
            "AM/PM",
            "AM/PM",
            "AM/PM"
        );
        check_en!(
            try_new_long_hour,
            new_long_hour_with_fallback,
            try_new_short_hour,
            new_short_hour_with_fallback,
            try_new_narrow_hour,
            new_narrow_hour_with_fallback,
            "hour",
            "hr.",
            "hr"
        );
        check_en!(
            try_new_long_minute,
            new_long_minute_with_fallback,
            try_new_short_minute,
            new_short_minute_with_fallback,
            try_new_narrow_minute,
            new_narrow_minute_with_fallback,
            "minute",
            "min.",
            "min"
        );
        check_en!(
            try_new_long_second,
            new_long_second_with_fallback,
            try_new_short_second,
            new_short_second_with_fallback,
            try_new_narrow_second,
            new_narrow_second_with_fallback,
            "second",
            "sec.",
            "sec"
        );
        check_en!(
            try_new_long_time_zone_name,
            new_long_time_zone_name_with_fallback,
            try_new_short_time_zone_name,
            new_short_time_zone_name_with_fallback,
            try_new_narrow_time_zone_name,
            new_narrow_time_zone_name_with_fallback,
            "time zone",
            "zone",
            "zone"
        );

        // French long vs short vs narrow
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_long_year(locale!("fr").into()).unwrap(),
            "année"
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_short_year(locale!("fr").into()).unwrap(),
            "an"
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_narrow_year(locale!("fr").into()).unwrap(),
            "a"
        );

        // Root (und) and unknown locales (zz) must fail try_new_* cleanly
        // instead of returning English root placeholders.
        for bad_locale in [locale!("und"), locale!("zz")] {
            assert!(
                DateTimeFieldDisplayName::try_new_long_day_period((&bad_locale).into()).is_err()
            );
            assert!(
                DateTimeFieldDisplayName::try_new_short_day_period((&bad_locale).into()).is_err()
            );
            assert!(
                DateTimeFieldDisplayName::try_new_narrow_day_period((&bad_locale).into()).is_err()
            );
            assert_writeable_eq!(
                DateTimeFieldDisplayName::new_long_day_period_with_fallback((&bad_locale).into()),
                "dayPeriod"
            );
            assert_writeable_eq!(
                DateTimeFieldDisplayName::new_short_day_period_with_fallback((&bad_locale).into()),
                "dayPeriod"
            );
            assert_writeable_eq!(
                DateTimeFieldDisplayName::new_narrow_day_period_with_fallback((&bad_locale).into()),
                "dayPeriod"
            );

            assert!(
                DateTimeFieldDisplayName::try_new_long_time_zone_name((&bad_locale).into())
                    .is_err()
            );
            assert!(
                DateTimeFieldDisplayName::try_new_short_time_zone_name((&bad_locale).into())
                    .is_err()
            );
            assert!(
                DateTimeFieldDisplayName::try_new_narrow_time_zone_name((&bad_locale).into())
                    .is_err()
            );
            assert_writeable_eq!(
                DateTimeFieldDisplayName::new_long_time_zone_name_with_fallback(
                    (&bad_locale).into()
                ),
                "timeZoneName"
            );
            assert_writeable_eq!(
                DateTimeFieldDisplayName::new_short_time_zone_name_with_fallback(
                    (&bad_locale).into()
                ),
                "timeZoneName"
            );
            assert_writeable_eq!(
                DateTimeFieldDisplayName::new_narrow_time_zone_name_with_fallback(
                    (&bad_locale).into()
                ),
                "timeZoneName"
            );
        }

        // cldr-dates-full materializes CLDR root values into locale dateFields.json files;
        // ICU4X retains them to match V8/ICU4C and preserve real translations colliding with und.
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_long_day_period(locale!("be").into()).unwrap(),
            "Dayperiod"
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_short_day_period(locale!("be").into()).unwrap(),
            "Dayperiod"
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_narrow_day_period(locale!("be").into()).unwrap(),
            "Dayperiod"
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_long_minute(locale!("de").into()).unwrap(),
            "Minute"
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_short_minute(locale!("de").into()).unwrap(),
            "Min."
        );
        assert_writeable_eq!(
            DateTimeFieldDisplayName::try_new_long_era(locale!("es-DO").into()).unwrap(),
            "Era"
        );
    }
}
