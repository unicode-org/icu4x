// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::dimension::provider::units::display_names::UnitsDisplayNames;
use crate::dimension::units::format::FormattedUnit;
use crate::measure::category::CategorizedMeasureUnit;
use crate::measure::category::MeasureUnitCategory;
use core::marker::PhantomData;
use fixed_decimal::Decimal;
use icu_decimal::DecimalFormatter;
use icu_decimal::DecimalFormatterPreferences;
use icu_decimal::options::DecimalFormatterOptions;
use icu_locale_core::preferences::{define_preferences, prefs_convert};
use icu_plurals::PluralRules;
use icu_plurals::PluralRulesPreferences;
use icu_provider::DataError;
use icu_provider::marker::DataMarkerExt;
use icu_provider::marker::ErasedMarker;
use icu_provider::{
    DataIdentifierBorrowed, DataMarker, DataMarkerAttributes, DataPayload, DataProvider,
    DataRequest, DataRequestMetadata, ResultDataError,
};

/// The display name of a unit, loaded from one of the unit names markers.
type DisplayName = DataPayload<ErasedMarker<UnitsDisplayNames<'static>>>;

define_preferences!(
    /// The preferences for units formatting.
    [Copy]
    CategorizedUnitsFormatterPreferences,
    {
        /// The user's preferred numbering system.
        ///
        /// Corresponds to the `-u-nu` in Unicode Locale Identifier.
        numbering_system: crate::dimension::preferences::NumberingSystem
    }
);
prefs_convert!(
    CategorizedUnitsFormatterPreferences,
    DecimalFormatterPreferences,
    { numbering_system }
);
prefs_convert!(CategorizedUnitsFormatterPreferences, PluralRulesPreferences);

/// The rows of the table in the docs of [`CategorizedFormatter`]: what each constructor
/// returns for 2 of `meter`, `yard`, and `gram` in English.
///
/// A test checks the rows against the constructors.
macro_rules! table_row {
    (try_new_long_essential) => {
        "| [`try_new_long_essential`](Self::try_new_long_essential) | \"2 meters\" | ❌ | ❌ |"
    };
    (try_new_long_imperial) => {
        "| [`try_new_long_imperial`](Self::try_new_long_imperial) | \"2 meters\" | \"2 yards\" | ❌ |"
    };
    (try_new_long_metric) => {
        "| [`try_new_long_metric`](Self::try_new_long_metric) | \"2 meters\" | ❌ | \"2 grams\" |"
    };
    (try_new_long_outlier) => {
        "| [`try_new_long_outlier`](Self::try_new_long_outlier) | \"2 meters\" | \"2 yards\" | \"2 grams\" |"
    };
    (try_new_short_essential) => {
        "| [`try_new_short_essential`](Self::try_new_short_essential) | \"2 m\" | ❌ | ❌ |"
    };
    (try_new_short_imperial) => {
        "| [`try_new_short_imperial`](Self::try_new_short_imperial) | \"2 m\" | \"2 yd\" | ❌ |"
    };
    (try_new_short_metric) => {
        "| [`try_new_short_metric`](Self::try_new_short_metric) | \"2 m\" | ❌ | \"2 g\" |"
    };
    (try_new_short_outlier) => {
        "| [`try_new_short_outlier`](Self::try_new_short_outlier) | \"2 m\" | \"2 yd\" | \"2 g\" |"
    };
    (try_new_narrow_essential) => {
        "| [`try_new_narrow_essential`](Self::try_new_narrow_essential) | \"2m\" | ❌ | ❌ |"
    };
    (try_new_narrow_imperial) => {
        "| [`try_new_narrow_imperial`](Self::try_new_narrow_imperial) | \"2m\" | \"2yd\" | ❌ |"
    };
    (try_new_narrow_metric) => {
        "| [`try_new_narrow_metric`](Self::try_new_narrow_metric) | \"2m\" | ❌ | \"2g\" |"
    };
    (try_new_narrow_outlier) => {
        "| [`try_new_narrow_outlier`](Self::try_new_narrow_outlier) | \"2m\" | \"2yd\" | \"2g\" |"
    };
}

/// A [`CategorizedFormatter`] is used to format specific units.
///
/// This is useful for type inference and for ensuring that the correct units are used.
///
/// # Constructor Behavior
///
/// The names of the units are in four tiers, and a unit is in the same tier in every locale:
///
/// - essential: the units of the duration formatter, and `meter`
/// - imperial: the units of the US and the UK systems that the unit preferences of some
///   region use, such as `foot`
/// - metric: the other units that the unit preferences of some region use, such as
///   `kilometer`
/// - outlier: the units that the unit preferences of no region use, such as `furlong`
///
/// There is one constructor for each width (long, short, narrow) and each of these sets of
/// tiers: the essential tier, the essential and the imperial tiers, the essential and the
/// metric tiers, and all the tiers. For example, [`Self::try_new_long_imperial`] loads the
/// long names of the essential and the imperial units. A constructor returns an error for
/// a unit of a tier that it does not load.
///
/// The table shows what each constructor returns for 2 of a unit in English, where
/// `meter` is an essential unit, `yard` is an imperial unit, and `gram` is a metric unit.
///
/// | Constructor | `meter` | `yard` | `gram` |
/// | :--- | :--- | :--- | :--- |
#[doc = concat!(table_row!(try_new_long_essential), "\n")]
#[doc = concat!(table_row!(try_new_long_imperial), "\n")]
#[doc = concat!(table_row!(try_new_long_metric), "\n")]
#[doc = concat!(table_row!(try_new_long_outlier), "\n")]
#[doc = concat!(table_row!(try_new_short_essential), "\n")]
#[doc = concat!(table_row!(try_new_short_imperial), "\n")]
#[doc = concat!(table_row!(try_new_short_metric), "\n")]
#[doc = concat!(table_row!(try_new_short_outlier), "\n")]
#[doc = concat!(table_row!(try_new_narrow_essential), "\n")]
#[doc = concat!(table_row!(try_new_narrow_imperial), "\n")]
#[doc = concat!(table_row!(try_new_narrow_metric), "\n")]
#[doc = concat!(table_row!(try_new_narrow_outlier), "\n")]
///
/// > Note: ❌ means that the constructor returns an error.
///
/// As in CLDR, a unit has a long or a narrow name only where it differs from the short
/// name, in the locale or in one of its parents. So the constructors of the long and the
/// narrow widths need the data of their width and of the short width.
///
/// # Examples
///
/// ```
/// use icu::experimental::dimension::units::categorized_formatter::CategorizedFormatter;
/// use icu::experimental::measure::category::Length;
/// use icu::locale::locale;
/// use writeable::assert_writeable_eq;
///
/// let formatter = CategorizedFormatter::<Length>::try_new_long_essential(
///     locale!("en").into(),
///     Length::meter(),
/// )
/// .unwrap();
///
/// let value = "2".parse().unwrap();
/// assert_writeable_eq!(formatter.format_fixed_decimal(&value), "2 meters");
/// ```
#[derive(Debug)]
pub struct CategorizedFormatter<C: MeasureUnitCategory> {
    _category: PhantomData<C>,
    display_name: DisplayName,
    decimal_formatter: DecimalFormatter,
    plural_rules: PluralRules,
}

impl<C: MeasureUnitCategory> CategorizedFormatter<C> {
    /// The unit as the attributes of the requests for its display name.
    fn unit_attributes(
        categorized_unit: &CategorizedMeasureUnit<C>,
    ) -> Result<&DataMarkerAttributes, DataError> {
        DataMarkerAttributes::try_from_str(categorized_unit.cldr_id())
            .map_err(|_| DataError::custom("Failed to create a data marker"))
    }

    /// Loads the display name of the unit from the marker `M`.
    ///
    /// A silent request does not log a name that the marker does not have.
    fn load_display_name<M, D>(
        provider: &D,
        prefs: CategorizedUnitsFormatterPreferences,
        unit: &DataMarkerAttributes,
        silent: bool,
    ) -> Result<DisplayName, DataError>
    where
        M: DataMarker<DataStruct = UnitsDisplayNames<'static>>,
        D: ?Sized + DataProvider<M>,
    {
        let locale = M::make_locale(prefs.locale_preferences);
        let mut metadata = DataRequestMetadata::default();
        metadata.silent = silent;

        let response = DataProvider::<M>::load(
            provider,
            DataRequest {
                id: DataIdentifierBorrowed::for_marker_attributes_and_locale(unit, &locale),
                metadata,
            },
        )?;

        Ok(response.payload.cast())
    }

    /// Creates the formatter from the display name of the unit, with compiled data for the rest.
    #[cfg(feature = "compiled_data")]
    fn try_new_with_display_name(
        prefs: CategorizedUnitsFormatterPreferences,
        display_name: DisplayName,
    ) -> Result<Self, DataError> {
        Ok(Self {
            _category: PhantomData,
            display_name,
            decimal_formatter: DecimalFormatter::try_new(
                (&prefs).into(),
                DecimalFormatterOptions::default(),
            )?,
            plural_rules: PluralRules::try_new_cardinal((&prefs).into())?,
        })
    }

    /// Creates the formatter from the display name of the unit, and loads the rest from
    /// the provider.
    fn try_new_with_display_name_unstable<D>(
        provider: &D,
        prefs: CategorizedUnitsFormatterPreferences,
        display_name: DisplayName,
    ) -> Result<Self, DataError>
    where
        D: ?Sized
            + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
            + DataProvider<icu_decimal::provider::DecimalDigitsV1>
            + DataProvider<icu_plurals::provider::PluralsCardinalV1>,
    {
        Ok(Self {
            _category: PhantomData,
            display_name,
            decimal_formatter: DecimalFormatter::try_new_unstable(
                provider,
                (&prefs).into(),
                DecimalFormatterOptions::default(),
            )?,
            plural_rules: PluralRules::try_new_cardinal_unstable(provider, (&prefs).into())?,
        })
    }

    /// Formats a [`Decimal`] value for the given unit.
    pub fn format_fixed_decimal<'l>(&'l self, value: &'l Decimal) -> FormattedUnit<'l> {
        FormattedUnit {
            value,
            display_name: self.display_name.get(),
            decimal_formatter: &self.decimal_formatter,
            plural_rules: &self.plural_rules,
        }
    }
}

/// Implements the constructors of one width and one set of tiers: one with compiled data,
/// one with an unstable provider, and one with a buffer provider if it is named.
///
/// The constructors load the display name of the unit from the first of the `markers` that
/// has it. For the long and the narrow widths, the markers of the short width come after
/// the markers of the width: where the data has no name for the width, the short name is
/// the name for that width. The markers of the width come first for all the tiers, the way
/// CLDR goes through all the parents of the locale before it takes the short name.
///
/// A name that a marker does not have is expected. Only that error leads to the next
/// marker, and the requests are silent except for the last marker.
///
/// A unit is in the same tier in every locale, so only the markers of that tier have it.
///
/// The doc comment of a call is the doc comment of its constructor with compiled data.
macro_rules! impl_constructors {
    // Loads the display name of the unit from the last marker, with a request that is not silent.
    (@load ($provider:expr, $prefs:expr, $unit:expr) [$last:ident]) => {
        Self::load_display_name::<C::$last, _>($provider, $prefs, $unit, false)
    };
    // Loads the display name of the unit from the first marker that has it.
    (@load ($provider:expr, $prefs:expr, $unit:expr) [$first:ident, $($rest:ident),+]) => {
        match Self::load_display_name::<C::$first, _>($provider, $prefs, $unit, true)
            .allow_identifier_not_found()?
        {
            Some(display_name) => Ok(display_name),
            None => impl_constructors!(@load ($provider, $prefs, $unit) [$($rest),+]),
        }
    };
    (
        $(#[$doc:meta])*
        functions: [$new:ident, $new_unstable:ident $(, $new_buffer:ident)?],
        markers: [$first:ident $(, $rest:ident)* $(,)?] $(,)?
    ) => {
        impl<C: MeasureUnitCategory> CategorizedFormatter<C> {
            $(
                icu_provider::gen_buffer_data_constructors!(
                    (
                        prefs: CategorizedUnitsFormatterPreferences,
                        categorized_unit: CategorizedMeasureUnit<C>
                    ) -> error: DataError,
                    functions: [
                        $new: skip,
                        $new_buffer,
                        $new_unstable,
                        Self
                    ]
                );
            )?

            $(#[$doc])*
            #[cfg(feature = "compiled_data")]
            pub fn $new(
                prefs: CategorizedUnitsFormatterPreferences,
                categorized_unit: CategorizedMeasureUnit<C>,
            ) -> Result<Self, DataError>
            where
                crate::provider::Baked: DataProvider<C::$first>,
                $(crate::provider::Baked: DataProvider<C::$rest>,)*
            {
                let provider = &crate::provider::Baked;
                let unit = Self::unit_attributes(&categorized_unit)?;

                let display_name = impl_constructors!(
                    @load (provider, prefs, unit) [$first $(, $rest)*]
                )?;

                Self::try_new_with_display_name(prefs, display_name)
            }

            #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::$new)]
            pub fn $new_unstable<D>(
                provider: &D,
                prefs: CategorizedUnitsFormatterPreferences,
                categorized_unit: CategorizedMeasureUnit<C>,
            ) -> Result<Self, DataError>
            where
                D: ?Sized
                    + DataProvider<C::$first>
                    $(+ DataProvider<C::$rest>)*
                    + DataProvider<icu_decimal::provider::DecimalSymbolsV1>
                    + DataProvider<icu_decimal::provider::DecimalDigitsV1>
                    + DataProvider<icu_plurals::provider::PluralsCardinalV1>,
            {
                let unit = Self::unit_attributes(&categorized_unit)?;

                let display_name = impl_constructors!(
                    @load (provider, prefs, unit) [$first $(, $rest)*]
                )?;

                Self::try_new_with_display_name_unstable(provider, prefs, display_name)
            }
        }
    };
}

impl_constructors!(
    /// Creates a new [`CategorizedFormatter`] with the long names of the essential units,
    /// from compiled data.
    ///
    /// The essential units are the units of the duration formatter, and `meter`. It returns
    /// an error for a unit of another tier. Where the data has no long name for a unit, its
    /// short name is the long name. See the [type docs](Self) for what each constructor
    /// returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::categorized_formatter::CategorizedFormatter;
    /// use icu::experimental::measure::category::{Length, Mass};
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// // `meter` is an essential unit.
    /// let formatter = CategorizedFormatter::<Length>::try_new_long_essential(
    ///     locale!("en").into(),
    ///     Length::meter(),
    /// )
    /// .unwrap();
    ///
    /// let value = "2".parse().unwrap();
    /// assert_writeable_eq!(formatter.format_fixed_decimal(&value), "2 meters");
    ///
    /// // `gram` is a metric unit.
    /// CategorizedFormatter::<Mass>::try_new_long_essential(locale!("en").into(), Mass::gram())
    ///     .unwrap_err();
    /// ```
    functions: [
        try_new_long_essential,
        try_new_long_essential_unstable,
        try_new_long_essential_with_buffer_provider
    ],
    markers: [
        DataMarkerLongEssential,
        DataMarkerShortEssential,
    ],
);
impl_constructors!(
    /// Creates a new [`CategorizedFormatter`] with the long names of the essential and the
    /// imperial units, from compiled data.
    ///
    /// The imperial units are the units of the US and the UK systems that the unit
    /// preferences of some region use. It returns an error for a unit of another tier.
    /// Where the data has no long name for a unit, its short name is the long name. See the
    /// [type docs](Self) for what each constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::categorized_formatter::CategorizedFormatter;
    /// use icu::experimental::measure::category::{Length, Mass};
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// // `meter` is an essential unit.
    /// let formatter = CategorizedFormatter::<Length>::try_new_long_imperial(
    ///     locale!("en").into(),
    ///     Length::meter(),
    /// )
    /// .unwrap();
    ///
    /// let value = "2".parse().unwrap();
    /// assert_writeable_eq!(formatter.format_fixed_decimal(&value), "2 meters");
    ///
    /// // `gram` is a metric unit.
    /// CategorizedFormatter::<Mass>::try_new_long_imperial(locale!("en").into(), Mass::gram())
    ///     .unwrap_err();
    /// ```
    functions: [
        try_new_long_imperial,
        try_new_long_imperial_unstable,
        try_new_long_imperial_with_buffer_provider
    ],
    markers: [
        DataMarkerLongEssential,
        DataMarkerLongImperial,
        DataMarkerShortEssential,
        DataMarkerShortImperial,
    ],
);
impl_constructors!(
    /// Creates a new [`CategorizedFormatter`] with the long names of the essential and the
    /// metric units, from compiled data.
    ///
    /// The metric units are the other units that the unit preferences of some region use.
    /// It returns an error for a unit of another tier. Where the data has no long name for
    /// a unit, its short name is the long name. See the [type docs](Self) for what each
    /// constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::categorized_formatter::CategorizedFormatter;
    /// use icu::experimental::measure::category::Mass;
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// // `gram` is a metric unit.
    /// let formatter = CategorizedFormatter::<Mass>::try_new_long_metric(
    ///     locale!("en").into(),
    ///     Mass::gram(),
    /// )
    /// .unwrap();
    ///
    /// let value = "2".parse().unwrap();
    /// assert_writeable_eq!(formatter.format_fixed_decimal(&value), "2 grams");
    /// ```
    functions: [
        try_new_long_metric,
        try_new_long_metric_unstable,
        try_new_long_metric_with_buffer_provider
    ],
    markers: [
        DataMarkerLongEssential,
        DataMarkerLongMetric,
        DataMarkerShortEssential,
        DataMarkerShortMetric,
    ],
);
impl_constructors!(
    /// Creates a new [`CategorizedFormatter`] with the long names of all the units, from
    /// compiled data.
    ///
    /// The outlier units are the units that the unit preferences of no region use. Where
    /// the data has no long name for a unit, its short name is the long name. See the [type
    /// docs](Self) for what each constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::categorized_formatter::CategorizedFormatter;
    /// use icu::experimental::measure::category::Mass;
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// // `gram` is a metric unit.
    /// let formatter = CategorizedFormatter::<Mass>::try_new_long_outlier(
    ///     locale!("en").into(),
    ///     Mass::gram(),
    /// )
    /// .unwrap();
    ///
    /// let value = "2".parse().unwrap();
    /// assert_writeable_eq!(formatter.format_fixed_decimal(&value), "2 grams");
    /// ```
    functions: [try_new_long_outlier, try_new_long_outlier_unstable],
    markers: [
        DataMarkerLongEssential,
        DataMarkerLongImperial,
        DataMarkerLongMetric,
        DataMarkerLongOutlier,
        DataMarkerShortEssential,
        DataMarkerShortImperial,
        DataMarkerShortMetric,
        DataMarkerShortOutlier,
    ],
);

impl_constructors!(
    /// Creates a new [`CategorizedFormatter`] with the short names of the essential units,
    /// from compiled data.
    ///
    /// The essential units are the units of the duration formatter, and `meter`. It returns
    /// an error for a unit of another tier. See the [type docs](Self) for what each
    /// constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::categorized_formatter::CategorizedFormatter;
    /// use icu::experimental::measure::category::{Length, Mass};
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// // `meter` is an essential unit.
    /// let formatter = CategorizedFormatter::<Length>::try_new_short_essential(
    ///     locale!("en").into(),
    ///     Length::meter(),
    /// )
    /// .unwrap();
    ///
    /// let value = "2".parse().unwrap();
    /// assert_writeable_eq!(formatter.format_fixed_decimal(&value), "2 m");
    ///
    /// // `gram` is a metric unit.
    /// CategorizedFormatter::<Mass>::try_new_short_essential(locale!("en").into(), Mass::gram())
    ///     .unwrap_err();
    /// ```
    functions: [
        try_new_short_essential,
        try_new_short_essential_unstable,
        try_new_short_essential_with_buffer_provider
    ],
    markers: [
        DataMarkerShortEssential,
    ],
);
impl_constructors!(
    /// Creates a new [`CategorizedFormatter`] with the short names of the essential and the
    /// imperial units, from compiled data.
    ///
    /// The imperial units are the units of the US and the UK systems that the unit
    /// preferences of some region use. It returns an error for a unit of another tier. See
    /// the [type docs](Self) for what each constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::categorized_formatter::CategorizedFormatter;
    /// use icu::experimental::measure::category::{Length, Mass};
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// // `meter` is an essential unit.
    /// let formatter = CategorizedFormatter::<Length>::try_new_short_imperial(
    ///     locale!("en").into(),
    ///     Length::meter(),
    /// )
    /// .unwrap();
    ///
    /// let value = "2".parse().unwrap();
    /// assert_writeable_eq!(formatter.format_fixed_decimal(&value), "2 m");
    ///
    /// // `gram` is a metric unit.
    /// CategorizedFormatter::<Mass>::try_new_short_imperial(locale!("en").into(), Mass::gram())
    ///     .unwrap_err();
    /// ```
    functions: [
        try_new_short_imperial,
        try_new_short_imperial_unstable,
        try_new_short_imperial_with_buffer_provider
    ],
    markers: [
        DataMarkerShortEssential,
        DataMarkerShortImperial,
    ],
);
impl_constructors!(
    /// Creates a new [`CategorizedFormatter`] with the short names of the essential and the
    /// metric units, from compiled data.
    ///
    /// The metric units are the other units that the unit preferences of some region use.
    /// It returns an error for a unit of another tier. See the [type docs](Self) for what
    /// each constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::categorized_formatter::CategorizedFormatter;
    /// use icu::experimental::measure::category::Mass;
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// // `gram` is a metric unit.
    /// let formatter = CategorizedFormatter::<Mass>::try_new_short_metric(
    ///     locale!("en").into(),
    ///     Mass::gram(),
    /// )
    /// .unwrap();
    ///
    /// let value = "2".parse().unwrap();
    /// assert_writeable_eq!(formatter.format_fixed_decimal(&value), "2 g");
    /// ```
    functions: [
        try_new_short_metric,
        try_new_short_metric_unstable,
        try_new_short_metric_with_buffer_provider
    ],
    markers: [
        DataMarkerShortEssential,
        DataMarkerShortMetric,
    ],
);
impl_constructors!(
    /// Creates a new [`CategorizedFormatter`] with the short names of all the units, from
    /// compiled data.
    ///
    /// The outlier units are the units that the unit preferences of no region use. See the
    /// [type docs](Self) for what each constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::categorized_formatter::CategorizedFormatter;
    /// use icu::experimental::measure::category::Mass;
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// // `gram` is a metric unit.
    /// let formatter = CategorizedFormatter::<Mass>::try_new_short_outlier(
    ///     locale!("en").into(),
    ///     Mass::gram(),
    /// )
    /// .unwrap();
    ///
    /// let value = "2".parse().unwrap();
    /// assert_writeable_eq!(formatter.format_fixed_decimal(&value), "2 g");
    /// ```
    functions: [try_new_short_outlier, try_new_short_outlier_unstable],
    markers: [
        DataMarkerShortEssential,
        DataMarkerShortImperial,
        DataMarkerShortMetric,
        DataMarkerShortOutlier,
    ],
);

impl_constructors!(
    /// Creates a new [`CategorizedFormatter`] with the narrow names of the essential units,
    /// from compiled data.
    ///
    /// The essential units are the units of the duration formatter, and `meter`. It returns
    /// an error for a unit of another tier. Where the data has no narrow name for a unit,
    /// its short name is the narrow name. See the [type docs](Self) for what each
    /// constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::categorized_formatter::CategorizedFormatter;
    /// use icu::experimental::measure::category::{Length, Mass};
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// // `meter` is an essential unit.
    /// let formatter = CategorizedFormatter::<Length>::try_new_narrow_essential(
    ///     locale!("en").into(),
    ///     Length::meter(),
    /// )
    /// .unwrap();
    ///
    /// let value = "2".parse().unwrap();
    /// assert_writeable_eq!(formatter.format_fixed_decimal(&value), "2m");
    ///
    /// // `gram` is a metric unit.
    /// CategorizedFormatter::<Mass>::try_new_narrow_essential(locale!("en").into(), Mass::gram())
    ///     .unwrap_err();
    /// ```
    functions: [
        try_new_narrow_essential,
        try_new_narrow_essential_unstable,
        try_new_narrow_essential_with_buffer_provider
    ],
    markers: [
        DataMarkerNarrowEssential,
        DataMarkerShortEssential,
    ],
);
impl_constructors!(
    /// Creates a new [`CategorizedFormatter`] with the narrow names of the essential and
    /// the imperial units, from compiled data.
    ///
    /// The imperial units are the units of the US and the UK systems that the unit
    /// preferences of some region use. It returns an error for a unit of another tier.
    /// Where the data has no narrow name for a unit, its short name is the narrow name. See
    /// the [type docs](Self) for what each constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::categorized_formatter::CategorizedFormatter;
    /// use icu::experimental::measure::category::{Length, Mass};
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// // `meter` is an essential unit.
    /// let formatter = CategorizedFormatter::<Length>::try_new_narrow_imperial(
    ///     locale!("en").into(),
    ///     Length::meter(),
    /// )
    /// .unwrap();
    ///
    /// let value = "2".parse().unwrap();
    /// assert_writeable_eq!(formatter.format_fixed_decimal(&value), "2m");
    ///
    /// // `gram` is a metric unit.
    /// CategorizedFormatter::<Mass>::try_new_narrow_imperial(locale!("en").into(), Mass::gram())
    ///     .unwrap_err();
    /// ```
    functions: [
        try_new_narrow_imperial,
        try_new_narrow_imperial_unstable,
        try_new_narrow_imperial_with_buffer_provider
    ],
    markers: [
        DataMarkerNarrowEssential,
        DataMarkerNarrowImperial,
        DataMarkerShortEssential,
        DataMarkerShortImperial,
    ],
);
impl_constructors!(
    /// Creates a new [`CategorizedFormatter`] with the narrow names of the essential and
    /// the metric units, from compiled data.
    ///
    /// The metric units are the other units that the unit preferences of some region use.
    /// It returns an error for a unit of another tier. Where the data has no narrow name
    /// for a unit, its short name is the narrow name. See the [type docs](Self) for what
    /// each constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::categorized_formatter::CategorizedFormatter;
    /// use icu::experimental::measure::category::Mass;
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// // `gram` is a metric unit.
    /// let formatter = CategorizedFormatter::<Mass>::try_new_narrow_metric(
    ///     locale!("en").into(),
    ///     Mass::gram(),
    /// )
    /// .unwrap();
    ///
    /// let value = "2".parse().unwrap();
    /// assert_writeable_eq!(formatter.format_fixed_decimal(&value), "2g");
    /// ```
    functions: [
        try_new_narrow_metric,
        try_new_narrow_metric_unstable,
        try_new_narrow_metric_with_buffer_provider
    ],
    markers: [
        DataMarkerNarrowEssential,
        DataMarkerNarrowMetric,
        DataMarkerShortEssential,
        DataMarkerShortMetric,
    ],
);
impl_constructors!(
    /// Creates a new [`CategorizedFormatter`] with the narrow names of all the units, from
    /// compiled data.
    ///
    /// The outlier units are the units that the unit preferences of no region use. Where
    /// the data has no narrow name for a unit, its short name is the narrow name. See the
    /// [type docs](Self) for what each constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::categorized_formatter::CategorizedFormatter;
    /// use icu::experimental::measure::category::Mass;
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// // `gram` is a metric unit.
    /// let formatter = CategorizedFormatter::<Mass>::try_new_narrow_outlier(
    ///     locale!("en").into(),
    ///     Mass::gram(),
    /// )
    /// .unwrap();
    ///
    /// let value = "2".parse().unwrap();
    /// assert_writeable_eq!(formatter.format_fixed_decimal(&value), "2g");
    /// ```
    functions: [try_new_narrow_outlier, try_new_narrow_outlier_unstable],
    markers: [
        DataMarkerNarrowEssential,
        DataMarkerNarrowImperial,
        DataMarkerNarrowMetric,
        DataMarkerNarrowOutlier,
        DataMarkerShortEssential,
        DataMarkerShortImperial,
        DataMarkerShortMetric,
        DataMarkerShortOutlier,
    ],
);

#[cfg(feature = "compiled_data")]
#[cfg(test)]
mod tests {
    use core::marker::PhantomData;
    use core::str::FromStr;
    use fixed_decimal::Decimal;
    use icu_locale_core::locale;
    use icu_provider::{DataError, DataErrorKind};
    use writeable::assert_writeable_eq;

    use crate::dimension::units::categorized_formatter::{
        CategorizedFormatter, CategorizedUnitsFormatterPreferences,
    };
    use crate::measure::category::{
        Area, CategorizedMeasureUnit, Duration, Length, Mass, MeasureUnitCategory, Volume,
    };
    use crate::measure::measureunit::MeasureUnit;

    /// A constructor of [`CategorizedFormatter`] with compiled data.
    type Constructor<C> = fn(
        CategorizedUnitsFormatterPreferences,
        CategorizedMeasureUnit<C>,
    ) -> Result<CategorizedFormatter<C>, DataError>;

    const AREA_SHORT_METRIC: Constructor<Area> = CategorizedFormatter::<Area>::try_new_short_metric;
    const AREA_LONG_METRIC: Constructor<Area> = CategorizedFormatter::<Area>::try_new_long_metric;
    const AREA_SHORT_OUTLIER: Constructor<Area> =
        CategorizedFormatter::<Area>::try_new_short_outlier;
    const AREA_LONG_OUTLIER: Constructor<Area> = CategorizedFormatter::<Area>::try_new_long_outlier;

    /// A unit by its CLDR ID, for the units that have no constructor yet.
    fn unit<C: MeasureUnitCategory>(id: &'static str) -> CategorizedMeasureUnit<C> {
        let mut unit = MeasureUnit::try_from_str(id).unwrap();
        unit.id = Some(id);
        CategorizedMeasureUnit {
            _category: PhantomData,
            unit,
        }
    }

    #[test]
    fn test_area_categorized_metric_formatter() {
        let test_cases = vec![
            (
                locale!("en-US"),
                Area::square_meter(),
                "1000",
                AREA_SHORT_METRIC,
                "1,000 m²",
            ),
            (
                locale!("en-US"),
                Area::square_meter(),
                "1000",
                AREA_LONG_METRIC,
                "1,000 square meters",
            ),
            (
                locale!("fr-FR"),
                Area::square_meter(),
                "1000",
                AREA_LONG_METRIC,
                "1\u{202f}000\u{a0}mètres carrés",
            ),
            (
                locale!("ar-EG"),
                Area::square_meter(),
                "1000",
                AREA_LONG_METRIC,
                "١٬٠٠٠ متر مربع",
            ),
        ];

        for (locale, categorized_unit, value_str, constructor, expected) in test_cases {
            let formatter = constructor(locale.clone().into(), categorized_unit);
            let formatter = formatter.unwrap();
            let signed_decimal = Decimal::from_str(value_str).unwrap();
            let formatted = formatter.format_fixed_decimal(&signed_decimal);

            assert_writeable_eq!(formatted, expected);
        }
    }

    #[test]
    fn test_area_categorized_outlier_formatter() {
        let test_cases = vec![
            // TODO: Uncomment this test case once we have danum units in the Area category.
            //    (
            //     locale!("en-US"),
            //     Area::danum(),
            //     "1000",
            //     AREA_SHORT_OUTLIER,
            //     "TBD",
            //    ),
            (
                locale!("en-US"),
                Area::square_meter(),
                "1000",
                AREA_SHORT_OUTLIER,
                "1,000 m²",
            ),
            (
                locale!("en-US"),
                Area::square_meter(),
                "1000",
                AREA_LONG_OUTLIER,
                "1,000 square meters",
            ),
            (
                locale!("fr-FR"),
                Area::square_meter(),
                "1000",
                AREA_LONG_OUTLIER,
                "1\u{202f}000\u{a0}mètres carrés",
            ),
            (
                locale!("ar-EG"),
                Area::square_meter(),
                "1000",
                AREA_LONG_OUTLIER,
                "١٬٠٠٠ متر مربع",
            ),
        ];

        for (locale, categorized_unit, value_str, constructor, expected) in test_cases {
            let formatter = constructor(locale.clone().into(), categorized_unit);
            let formatter = formatter.unwrap();
            let signed_decimal = Decimal::from_str(value_str).unwrap();
            let formatted = formatter.format_fixed_decimal(&signed_decimal);

            assert_writeable_eq!(formatted, expected);
        }
    }

    /// A constructor returns an error for a unit of a tier that it does not load,
    /// in every locale.
    #[test]
    fn test_unit_of_another_tier_is_an_error() {
        // `square-meter` is a metric unit.
        let constructors: [(Constructor<Area>, &str); 6] = [
            (
                CategorizedFormatter::<Area>::try_new_long_essential,
                "long essential",
            ),
            (
                CategorizedFormatter::<Area>::try_new_short_essential,
                "short essential",
            ),
            (
                CategorizedFormatter::<Area>::try_new_narrow_essential,
                "narrow essential",
            ),
            (
                CategorizedFormatter::<Area>::try_new_long_imperial,
                "long imperial",
            ),
            (
                CategorizedFormatter::<Area>::try_new_short_imperial,
                "short imperial",
            ),
            (
                CategorizedFormatter::<Area>::try_new_narrow_imperial,
                "narrow imperial",
            ),
        ];

        for locale in [locale!("en-US"), locale!("fr-FR"), locale!("und")] {
            for (constructor, name) in constructors {
                let error = constructor(locale.clone().into(), Area::square_meter()).unwrap_err();
                assert_eq!(
                    error.kind,
                    DataErrorKind::IdentifierNotFound,
                    "{locale} {name}"
                );
            }
        }
    }

    /// A locale and its parents have the names of a unit in the same tier,
    /// so the formatter takes the name of the nearest locale that has one.
    #[test]
    fn test_name_of_the_locale_comes_before_the_name_of_a_parent() {
        let value = Decimal::from_str("1000").unwrap();

        // The unit preferences of the United States list `cup`, an imperial unit.
        // `en-001` has its own long name for it.
        let test_cases = [
            (locale!("en"), "1,000 cups"),
            (locale!("en-001"), "1,000 US cups"),
            (locale!("en-GB"), "1,000 US cups"),
        ];
        for (locale, expected) in test_cases {
            let formatter =
                CategorizedFormatter::<Volume>::try_new_long_imperial(locale.into(), unit("cup"))
                    .unwrap();
            assert_writeable_eq!(formatter.format_fixed_decimal(&value), expected);
        }

        // Root has the short name "km" for `kilometer`, a metric unit,
        // and Arabic has its own short name.
        let test_cases = [(locale!("und"), "1,000 km"), (locale!("ar-EG"), "١٬٠٠٠ كم")];
        for (locale, expected) in test_cases {
            let formatter = CategorizedFormatter::<Length>::try_new_short_metric(
                locale.into(),
                unit("kilometer"),
            )
            .unwrap();
            assert_writeable_eq!(formatter.format_fixed_decimal(&value), expected);
        }
    }

    #[test]
    fn test_duration_categorized_essential_formatter() {
        let short: Constructor<Duration> =
            CategorizedFormatter::<Duration>::try_new_short_essential;
        let long: Constructor<Duration> = CategorizedFormatter::<Duration>::try_new_long_essential;

        let test_cases = vec![
            (
                locale!("en-US"),
                Duration::second(),
                "1000",
                short,
                "1,000 sec",
            ),
            (
                locale!("en-US"),
                Duration::second(),
                "1000",
                long,
                "1,000 seconds",
            ),
            (
                locale!("fr-FR"),
                Duration::second(),
                "1000",
                long,
                "1\u{202f}000\u{a0}secondes",
            ),
            (
                locale!("ar-EG"),
                Duration::second(),
                "1000",
                long,
                "١٬٠٠٠ ثانية",
            ),
        ];

        for (locale, categorized_unit, value_str, constructor, expected) in test_cases {
            let formatter = constructor(locale.into(), categorized_unit).unwrap();
            let signed_decimal = Decimal::from_str(value_str).unwrap();
            let formatted = formatter.format_fixed_decimal(&signed_decimal);
            assert_writeable_eq!(formatted, expected);
        }
    }

    /// Each width has its own data: the same unit and locale format differently
    /// with the constructor of each width.
    #[test]
    fn test_widths_essential_formatter() {
        let value = Decimal::from_str("1").unwrap();

        let test_cases: [(Constructor<Duration>, &str); 3] = [
            (
                CategorizedFormatter::<Duration>::try_new_long_essential,
                "1 hour",
            ),
            (
                CategorizedFormatter::<Duration>::try_new_short_essential,
                "1 hr",
            ),
            (
                CategorizedFormatter::<Duration>::try_new_narrow_essential,
                "1h",
            ),
        ];

        for (constructor, expected) in test_cases {
            let formatter = constructor(locale!("en-US").into(), Duration::hour()).unwrap();
            assert_writeable_eq!(formatter.format_fixed_decimal(&value), expected);
        }
    }

    /// The essential units are in the essential data of every locale,
    /// also when the unit preferences don't use them.
    #[test]
    fn test_essential_units_formatter() {
        let value = Decimal::from_str("1000").unwrap();

        let formatter = CategorizedFormatter::<Length>::try_new_long_essential(
            locale!("en-US").into(),
            Length::meter(),
        )
        .unwrap();
        assert_writeable_eq!(formatter.format_fixed_decimal(&value), "1,000 meters");

        // The unit preferences don't list `week`,
        // and they list `year` and `month` in the `year-duration` category.
        let test_cases = [
            (Duration::week(), "1,000 weeks"),
            (Duration::month(), "1,000 months"),
            (Duration::year(), "1,000 years"),
        ];
        for (unit, expected) in test_cases {
            let formatter = CategorizedFormatter::<Duration>::try_new_long_essential(
                locale!("en-US").into(),
                unit,
            )
            .unwrap();
            assert_writeable_eq!(formatter.format_fixed_decimal(&value), expected);
        }

        // Every unit of the duration formatter loads from the essential data alone.
        let duration_units: [fn() -> CategorizedMeasureUnit<Duration>; 10] = [
            Duration::year,
            Duration::month,
            Duration::week,
            Duration::day,
            Duration::hour,
            Duration::minute,
            Duration::second,
            Duration::millisecond,
            Duration::microsecond,
            Duration::nanosecond,
        ];
        let constructors: [(Constructor<Duration>, &str); 3] = [
            (
                CategorizedFormatter::<Duration>::try_new_long_essential,
                "long",
            ),
            (
                CategorizedFormatter::<Duration>::try_new_short_essential,
                "short",
            ),
            (
                CategorizedFormatter::<Duration>::try_new_narrow_essential,
                "narrow",
            ),
        ];
        for locale in [
            locale!("en-US"),
            locale!("fr-FR"),
            locale!("ar-EG"),
            locale!("ja"),
        ] {
            for (constructor, width) in constructors {
                for unit in duration_units {
                    let unit = unit();
                    let cldr_id = unit.cldr_id().to_string();
                    let formatter = constructor(locale.clone().into(), unit);
                    assert!(formatter.is_ok(), "{locale} {width} {cldr_id}");
                }
            }
        }
    }

    /// The long and the narrow names of a unit fall back to its short name, as in CLDR.
    #[test]
    fn test_long_and_narrow_fall_back_to_short() {
        let value = Decimal::from_str("1000").unwrap();

        let long: Constructor<Duration> = CategorizedFormatter::<Duration>::try_new_long_essential;
        let short: Constructor<Duration> =
            CategorizedFormatter::<Duration>::try_new_short_essential;
        let narrow: Constructor<Duration> =
            CategorizedFormatter::<Duration>::try_new_narrow_essential;

        let test_cases = [
            // In English, the long name of `day` is also its short name.
            (locale!("en-US"), long, "1,000 days"),
            (locale!("en-US"), short, "1,000 days"),
            (locale!("en-US"), narrow, "1,000d"),
            // Root has only short names.
            (locale!("und"), long, "1,000 d"),
            (locale!("und"), narrow, "1,000 d"),
            // The narrow name of `day` in `es-CO` is also its short name.
            // Its parent `es-419` has another narrow name, which `es-CO` must not take.
            (locale!("es-419"), narrow, "1,000dd."),
            (locale!("es-CO"), short, "1.000 días"),
            (locale!("es-CO"), narrow, "1.000 días"),
        ];

        for (locale, constructor, expected) in test_cases {
            let formatter = constructor(locale.into(), Duration::day()).unwrap();
            assert_writeable_eq!(formatter.format_fixed_decimal(&value), expected);
        }
    }

    /// The table in the docs of [`CategorizedFormatter`] has what the constructors return.
    #[test]
    fn test_constructor_behavior_table() {
        /// Formats a row of the table: the constructor, then what it returns for each unit.
        fn format_table_row(constructor: &str, cells: [Result<String, DataError>; 3]) -> String {
            let cells = cells
                .map(|cell| match cell {
                    Ok(formatted) => format!("\"{formatted}\""),
                    Err(_) => "❌".to_string(),
                })
                .join(" | ");
            format!("| [`{constructor}`](Self::{constructor}) | {cells} |")
        }

        let value = Decimal::from(2);

        macro_rules! check_row {
            ($constructor:ident) => {
                let meter = CategorizedFormatter::<Length>::$constructor(
                    locale!("en").into(),
                    Length::meter(),
                )
                .map(|formatter| formatter.format_fixed_decimal(&value).to_string());
                let yard = CategorizedFormatter::<Length>::$constructor(
                    locale!("en").into(),
                    Length::yard(),
                )
                .map(|formatter| formatter.format_fixed_decimal(&value).to_string());
                let gram =
                    CategorizedFormatter::<Mass>::$constructor(locale!("en").into(), Mass::gram())
                        .map(|formatter| formatter.format_fixed_decimal(&value).to_string());
                assert_eq!(
                    format_table_row(stringify!($constructor), [meter, yard, gram]),
                    table_row!($constructor)
                );
            };
        }

        check_row!(try_new_long_essential);
        check_row!(try_new_long_imperial);
        check_row!(try_new_long_metric);
        check_row!(try_new_long_outlier);
        check_row!(try_new_short_essential);
        check_row!(try_new_short_imperial);
        check_row!(try_new_short_metric);
        check_row!(try_new_short_outlier);
        check_row!(try_new_narrow_essential);
        check_row!(try_new_narrow_imperial);
        check_row!(try_new_narrow_metric);
        check_row!(try_new_narrow_outlier);
    }

    /// Only a name that a marker does not have leads to the next marker. The requests are
    /// silent except for the last one, so a name that is missing as expected is not logged.
    #[test]
    fn test_only_a_missing_name_leads_to_the_next_marker() {
        use crate::dimension::provider::units::categorized_display_names::{
            UnitsNamesDurationLongEssentialV1, UnitsNamesDurationLongImperialV1,
            UnitsNamesDurationLongMetricV1, UnitsNamesDurationLongOutlierV1,
            UnitsNamesDurationShortEssentialV1, UnitsNamesDurationShortImperialV1,
            UnitsNamesDurationShortMetricV1, UnitsNamesDurationShortOutlierV1,
        };
        use core::cell::RefCell;
        use icu_provider::marker::DataMarkerId;
        use icu_provider::prelude::*;

        /// A provider that fails every request with one kind of error, and that records
        /// the marker of each request and whether the request is silent.
        struct Failing {
            kind: DataErrorKind,
            requests: RefCell<Vec<(DataMarkerId, bool)>>,
        }

        impl<M: DataMarker> DataProvider<M> for Failing {
            fn load(&self, req: DataRequest) -> Result<DataResponse<M>, DataError> {
                self.requests
                    .borrow_mut()
                    .push((M::INFO.id, req.metadata.silent));
                Err(self.kind.into_error())
            }
        }

        // No marker has the name.
        let provider = Failing {
            kind: DataErrorKind::IdentifierNotFound,
            requests: RefCell::default(),
        };
        let result = CategorizedFormatter::<Duration>::try_new_long_outlier_unstable(
            &provider,
            locale!("en-US").into(),
            Duration::day(),
        );
        assert_eq!(result.unwrap_err().kind, DataErrorKind::IdentifierNotFound);
        assert_eq!(
            provider.requests.into_inner(),
            [
                (UnitsNamesDurationLongEssentialV1::INFO.id, true),
                (UnitsNamesDurationLongImperialV1::INFO.id, true),
                (UnitsNamesDurationLongMetricV1::INFO.id, true),
                (UnitsNamesDurationLongOutlierV1::INFO.id, true),
                (UnitsNamesDurationShortEssentialV1::INFO.id, true),
                (UnitsNamesDurationShortImperialV1::INFO.id, true),
                (UnitsNamesDurationShortMetricV1::INFO.id, true),
                (UnitsNamesDurationShortOutlierV1::INFO.id, false),
            ]
        );

        // Another error is returned, and the next marker is not asked.
        let provider = Failing {
            kind: DataErrorKind::Custom,
            requests: RefCell::default(),
        };
        let result = CategorizedFormatter::<Duration>::try_new_long_outlier_unstable(
            &provider,
            locale!("en-US").into(),
            Duration::day(),
        );
        assert_eq!(result.unwrap_err().kind, DataErrorKind::Custom);
        assert_eq!(
            provider.requests.into_inner(),
            [(UnitsNamesDurationLongEssentialV1::INFO.id, true)]
        );
    }
}
