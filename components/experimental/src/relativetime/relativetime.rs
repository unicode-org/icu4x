// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use alloc::string::String;
use fixed_decimal::{Decimal, Sign};
use icu_decimal::{
    DecimalFormatter, DecimalFormatterPreferences, provider::DecimalDigitsV1,
    provider::DecimalSymbolsV1,
};
use icu_locale_core::preferences::{define_preferences, prefs_convert};
use icu_plurals::PluralRulesPreferences;
use icu_plurals::{PluralRules, provider::PluralsCardinalV1};
use icu_provider::marker::ErasedMarker;
use icu_provider::prelude::*;

use crate::relativetime::format::FormattedRelativeTime;
use crate::relativetime::options::RelativeTimeFormatterOptions;
use crate::relativetime::provider::*;

define_preferences!(
    /// The preferences for relative time formatting.
    [Copy]
    RelativeTimeFormatterPreferences,
    {
        /// The user's preferred numbering system.
        ///
        /// Corresponds to the `-u-nu` in Unicode Locale Identifier.
        ///
        /// To get the resolved numbering system, you can inspect the data provider.
        /// See the [`provider`] module for an example.
        ///
        /// # Examples
        ///
        /// ```
        /// use icu::experimental::relativetime::RelativeTimeFormatter;
        /// use icu::experimental::relativetime::input::Decimal;
        /// use icu::experimental::relativetime::options::RelativeTimeFormatterOptions;
        /// use icu::locale::locale;
        /// use writeable::assert_writeable_eq;
        ///
        /// let bn_default = RelativeTimeFormatter::try_new_long_day(
        ///     locale!("bn").into(),
        ///     RelativeTimeFormatterOptions::default(),
        /// )
        /// .expect("locale should be present");
        ///
        /// let bn_latn = RelativeTimeFormatter::try_new_long_day(
        ///     locale!("bn-u-nu-latn").into(),
        ///     RelativeTimeFormatterOptions::default(),
        /// )
        /// .expect("locale should be present");
        ///
        /// let fifty_five = Decimal::from(55);
        /// assert_writeable_eq!(bn_default.format(&fifty_five), "৫৫ দিনের মধ্যে");
        /// assert_writeable_eq!(bn_latn.format(&fifty_five), "55 দিনের মধ্যে");
        /// ```
        numbering_system: preferences::NumberingSystem
    }
);
prefs_convert!(
    RelativeTimeFormatterPreferences,
    DecimalFormatterPreferences,
    { numbering_system }
);
prefs_convert!(RelativeTimeFormatterPreferences, PluralRulesPreferences);

/// Locale preferences used by this crate
pub mod preferences {
    /// **This is a reexport of a type in [`icu::locale`](icu_locale_core::preferences::extensions::unicode::keywords)**.
    #[doc = "\n"] // prevent autoformatting
    pub use icu_locale_core::preferences::extensions::unicode::keywords::NumberingSystem;
}

/// A formatter to render locale-sensitive relative time.
///
/// # Example
///
/// ```
/// use icu::experimental::relativetime::RelativeTimeFormatter;
/// use icu::experimental::relativetime::input::Decimal;
/// use icu::experimental::relativetime::options::RelativeTimeFormatterOptions;
/// use icu::locale::locale;
/// use writeable::assert_writeable_eq;
///
/// let relative_time_formatter = RelativeTimeFormatter::try_new_long_second(
///     locale!("en").into(),
///     RelativeTimeFormatterOptions::default(),
/// )
/// .expect("locale should be present");
///
/// let five = Decimal::from(5i8);
/// assert_writeable_eq!(relative_time_formatter.format(&five), "in 5 seconds");
/// let minus_ten = Decimal::from(-10i8);
/// assert_writeable_eq!(
///     relative_time_formatter.format(&minus_ten),
///     "10 seconds ago"
/// );
/// ```
///
/// # Example
///
/// ```
/// use icu::experimental::relativetime::RelativeTimeFormatter;
/// use icu::experimental::relativetime::input::Decimal;
/// use icu::experimental::relativetime::options::{
///     Numeric, RelativeTimeFormatterOptions,
/// };
/// use icu::locale::locale;
/// use writeable::assert_writeable_eq;
///
/// let mut options = RelativeTimeFormatterOptions::default();
/// options.numeric = Some(Numeric::Auto);
/// let relative_time_formatter = RelativeTimeFormatter::try_new_short_day(
///     locale!("es").into(),
///     options,
/// )
/// .expect("locale should be present");
///
/// let zero = Decimal::from(0u8);
/// assert_writeable_eq!(relative_time_formatter.format(&zero), "hoy");
/// let minus_two = Decimal::from(-2i8);
/// assert_writeable_eq!(relative_time_formatter.format(&minus_two), "anteayer");
/// let two = Decimal::from(2u8);
/// assert_writeable_eq!(
///     relative_time_formatter.format(&two),
///     "pasado mañana"
/// );
/// let fifteen = Decimal::from(15i8);
/// assert_writeable_eq!(
///     relative_time_formatter.format(&fifteen),
///     "dentro de 15 d"
/// );
/// ```
///
/// # Example
/// ```
/// use icu::experimental::relativetime::RelativeTimeFormatter;
/// use icu::experimental::relativetime::input::Decimal;
/// use icu::experimental::relativetime::options::RelativeTimeFormatterOptions;
/// use icu::locale::locale;
/// use writeable::assert_writeable_eq;
///
/// let relative_time_formatter = RelativeTimeFormatter::try_new_narrow_year(
///     locale!("bn").into(),
///     RelativeTimeFormatterOptions::default(),
/// )
/// .expect("locale should be present");
///
/// let three = Decimal::from(3u8);
/// assert_writeable_eq!(relative_time_formatter.format(&three), "৩ বছরে");
/// let minus_fifteen = Decimal::from(-15i8);
/// assert_writeable_eq!(
///     relative_time_formatter.format(&minus_fifteen),
///     "১৫ বছর আগে"
/// );
/// ```
#[derive(Debug)]
pub struct RelativeTimeFormatter {
    pub(crate) plural_rules: PluralRules,
    pub(crate) rt: DataPayload<ErasedMarker<RelativeTimePatternData<'static>>>,
    pub(crate) options: RelativeTimeFormatterOptions,
    pub(crate) decimal_formatter: DecimalFormatter,
}

macro_rules! constructor {
    (@load $provider:expr, $locale:expr, $marker:ty) => {
        $provider
            .load(DataRequest {
                id: DataIdentifierBorrowed::for_locale($locale),
                ..Default::default()
            })
            .map(|res: DataResponse<$marker>| res.payload.cast())
    };
    (@load $provider:expr, $locale:expr, $marker:ty, $fallback_marker:ty) => {
        RelativeTimeFormatter::load_with_fallback::<_, $marker, $fallback_marker>($provider, $locale)
    };
    ($unstable: ident, $baked: ident, $buffer: ident, $marker: ty $(, $fallback_marker: ty)?) => {

        /// Create a new [`RelativeTimeFormatter`] from compiled data.
        ///
        /// ✨ *Enabled with the `compiled_data` Cargo feature.*
        ///
        /// [📚 Help choosing a constructor](icu_provider::constructors)
        #[cfg(feature = "compiled_data")]
        pub fn $baked(
            prefs: RelativeTimeFormatterPreferences,
            options: RelativeTimeFormatterOptions,
        ) -> Result<Self, DataError> {
            let locale = <$marker>::make_locale(prefs.locale_preferences);
            let plural_rules = PluralRules::try_new_cardinal((&prefs).into())?;
            let decimal_formatter = DecimalFormatter::try_new(
                (&prefs).into(),
                options.into(),
            )?;
            let rt = constructor!(@load &crate::provider::Baked, &locale, $marker $(, $fallback_marker)?)?;
            Ok(RelativeTimeFormatter {
                plural_rules,
                options,
                rt,
                decimal_formatter,
            })
        }

        icu_provider::gen_buffer_data_constructors!(
            (prefs: RelativeTimeFormatterPreferences, options: RelativeTimeFormatterOptions) -> error: DataError,
            functions: [
                $baked: skip,
                $buffer,
                $unstable,
                Self,
            ]
        );


        #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::$baked)]
        pub fn $unstable<D>(
            provider: &D,
            prefs: RelativeTimeFormatterPreferences,
            options: RelativeTimeFormatterOptions,
        ) -> Result<Self, DataError>
        where
            D: DataProvider<PluralsCardinalV1>
                + DataProvider<$marker>
                $(+ DataProvider<$fallback_marker>)?
                + DataProvider<DecimalSymbolsV1> + DataProvider<DecimalDigitsV1>
                + ?Sized,
        {
            let locale = <$marker>::make_locale(prefs.locale_preferences);
            let plural_rules = PluralRules::try_new_cardinal_unstable(provider, (&prefs).into())?;
            let decimal_formatter = DecimalFormatter::try_new_unstable(
                provider,
                (&prefs).into(),
                options.into(),
            )?;
            let rt = constructor!(@load provider, &locale, $marker $(, $fallback_marker)?)?;
            Ok(RelativeTimeFormatter {
                plural_rules,
                options,
                rt,
                decimal_formatter,
            })
        }
    };
}

impl RelativeTimeFormatter {
    /// Loads a `Long` or `Narrow` marker, falling back to the `Short` marker
    /// when the primary marker does not contain an entry for the locale.
    fn load_with_fallback<D, M, F>(
        provider: &D,
        locale: &DataLocale,
    ) -> Result<DataPayload<ErasedMarker<RelativeTimePatternData<'static>>>, DataError>
    where
        D: DataProvider<M> + DataProvider<F> + ?Sized,
        M: DataMarker<DataStruct = RelativeTimePatternData<'static>>,
        F: DataMarker<DataStruct = RelativeTimePatternData<'static>>,
    {
        let mut metadata = DataRequestMetadata::default();
        metadata.silent = true;
        let req = DataRequest {
            id: DataIdentifierBorrowed::for_locale(locale),
            metadata,
        };
        let res: Result<DataResponse<M>, DataError> = provider.load(req);
        if let Some(res) = res.allow_identifier_not_found()? {
            return Ok(res.payload.cast());
        }
        let res: DataResponse<F> = provider.load(DataRequest {
            id: DataIdentifierBorrowed::for_locale(locale),
            ..Default::default()
        })?;
        Ok(res.payload.cast())
    }

    constructor!(
        try_new_long_second_unstable,
        try_new_long_second,
        try_new_long_second_with_buffer_provider,
        RelativetimeSecondLongV1,
        RelativetimeSecondShortV1
    );
    constructor!(
        try_new_long_minute_unstable,
        try_new_long_minute,
        try_new_long_minute_with_buffer_provider,
        RelativetimeMinuteLongV1,
        RelativetimeMinuteShortV1
    );
    constructor!(
        try_new_long_hour_unstable,
        try_new_long_hour,
        try_new_long_hour_with_buffer_provider,
        RelativetimeHourLongV1,
        RelativetimeHourShortV1
    );
    constructor!(
        try_new_long_day_unstable,
        try_new_long_day,
        try_new_long_day_with_buffer_provider,
        RelativetimeDayLongV1,
        RelativetimeDayShortV1
    );
    constructor!(
        try_new_long_week_unstable,
        try_new_long_week,
        try_new_long_week_with_buffer_provider,
        RelativetimeWeekLongV1,
        RelativetimeWeekShortV1
    );
    constructor!(
        try_new_long_month_unstable,
        try_new_long_month,
        try_new_long_month_with_buffer_provider,
        RelativetimeMonthLongV1,
        RelativetimeMonthShortV1
    );
    constructor!(
        try_new_long_quarter_unstable,
        try_new_long_quarter,
        try_new_long_quarter_with_buffer_provider,
        RelativetimeQuarterLongV1,
        RelativetimeQuarterShortV1
    );
    constructor!(
        try_new_long_year_unstable,
        try_new_long_year,
        try_new_long_year_with_buffer_provider,
        RelativetimeYearLongV1,
        RelativetimeYearShortV1
    );
    constructor!(
        try_new_short_second_unstable,
        try_new_short_second,
        try_new_short_second_with_buffer_provider,
        RelativetimeSecondShortV1
    );
    constructor!(
        try_new_short_minute_unstable,
        try_new_short_minute,
        try_new_short_minute_with_buffer_provider,
        RelativetimeMinuteShortV1
    );
    constructor!(
        try_new_short_hour_unstable,
        try_new_short_hour,
        try_new_short_hour_with_buffer_provider,
        RelativetimeHourShortV1
    );
    constructor!(
        try_new_short_day_unstable,
        try_new_short_day,
        try_new_short_day_with_buffer_provider,
        RelativetimeDayShortV1
    );
    constructor!(
        try_new_short_week_unstable,
        try_new_short_week,
        try_new_short_week_with_buffer_provider,
        RelativetimeWeekShortV1
    );
    constructor!(
        try_new_short_month_unstable,
        try_new_short_month,
        try_new_short_month_with_buffer_provider,
        RelativetimeMonthShortV1
    );
    constructor!(
        try_new_short_quarter_unstable,
        try_new_short_quarter,
        try_new_short_quarter_with_buffer_provider,
        RelativetimeQuarterShortV1
    );
    constructor!(
        try_new_short_year_unstable,
        try_new_short_year,
        try_new_short_year_with_buffer_provider,
        RelativetimeYearShortV1
    );
    constructor!(
        try_new_narrow_second_unstable,
        try_new_narrow_second,
        try_new_narrow_second_with_buffer_provider,
        RelativetimeSecondNarrowV1,
        RelativetimeSecondShortV1
    );
    constructor!(
        try_new_narrow_minute_unstable,
        try_new_narrow_minute,
        try_new_narrow_minute_with_buffer_provider,
        RelativetimeMinuteNarrowV1,
        RelativetimeMinuteShortV1
    );
    constructor!(
        try_new_narrow_hour_unstable,
        try_new_narrow_hour,
        try_new_narrow_hour_with_buffer_provider,
        RelativetimeHourNarrowV1,
        RelativetimeHourShortV1
    );
    constructor!(
        try_new_narrow_day_unstable,
        try_new_narrow_day,
        try_new_narrow_day_with_buffer_provider,
        RelativetimeDayNarrowV1,
        RelativetimeDayShortV1
    );
    constructor!(
        try_new_narrow_week_unstable,
        try_new_narrow_week,
        try_new_narrow_week_with_buffer_provider,
        RelativetimeWeekNarrowV1,
        RelativetimeWeekShortV1
    );
    constructor!(
        try_new_narrow_month_unstable,
        try_new_narrow_month,
        try_new_narrow_month_with_buffer_provider,
        RelativetimeMonthNarrowV1,
        RelativetimeMonthShortV1
    );
    constructor!(
        try_new_narrow_quarter_unstable,
        try_new_narrow_quarter,
        try_new_narrow_quarter_with_buffer_provider,
        RelativetimeQuarterNarrowV1,
        RelativetimeQuarterShortV1
    );
    constructor!(
        try_new_narrow_year_unstable,
        try_new_narrow_year,
        try_new_narrow_year_with_buffer_provider,
        RelativetimeYearNarrowV1,
        RelativetimeYearShortV1
    );

    /// Format a `value` according to the locale and formatting options of
    /// [`RelativeTimeFormatter`].
    pub fn format<'a>(&'a self, value: &'a Decimal) -> FormattedRelativeTime<'a> {
        let is_negative = value.sign() == Sign::Negative;
        FormattedRelativeTime {
            options: &self.options,
            formatter: self,
            value,
            is_negative,
        }
    }

    /// Format a `value` according to the locale and formatting options of
    /// [`RelativeTimeFormatter`], returning a [`String`].
    pub fn format_to_string(&self, value: &Decimal) -> String {
        use writeable::Writeable;
        self.format(value).write_to_string().into_owned()
    }
}
