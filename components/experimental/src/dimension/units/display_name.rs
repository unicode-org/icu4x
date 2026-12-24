// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! The display name of a unit on its own, such as "meters".

use crate::dimension::provider::units::displayname::UnitsDisplayname;
use crate::measure::category::{CategorizedMeasureUnit, MeasureUnitCategory};
use core::marker::PhantomData;
use icu_locale_core::preferences::define_preferences;
use icu_provider::marker::ErasedMarker;
use icu_provider::prelude::*;
use writeable::{LengthHint, Writeable};

define_preferences!(
    /// The preferences for unit display names.
    [Copy]
    UnitDisplayNamePreferences,
    {}
);

/// The localized display name of a single unit of the category `C`, such as "meters".
///
/// This is the name on its own, without a number, for example for a label or a menu.
/// To format a number together with a unit, use [`CategorizedFormatter`].
///
/// # Constructor Behavior
///
/// There is one constructor for each width, and each one links different data. The table
/// shows the names in English:
///
/// | Constructor | `meter` | `yard` | `day` |
/// | :--- | :--- | :--- | :--- |
/// | [`try_new_long`](Self::try_new_long) | "meters" | "yards" | "days" |
/// | [`try_new_short`](Self::try_new_short) | "m" | "yards" | "days" |
/// | [`try_new_narrow`](Self::try_new_narrow) | "m" | "yd" | "day" |
///
/// As in CLDR, a unit has a long or a narrow name only where it differs from the short
/// name, in the locale or in one of its parents. So the constructors of the long and the
/// narrow widths need the data of their width and of the short width.
///
/// # Examples
///
/// ```
/// use icu::experimental::dimension::units::display_name::UnitDisplayName;
/// use icu::experimental::measure::category::Length;
/// use icu::locale::locale;
/// use writeable::assert_writeable_eq;
///
/// let name =
///     UnitDisplayName::try_new_long(locale!("fr").into(), Length::meter())
///         .expect("Data should load successfully");
///
/// assert_writeable_eq!(name, "mètres");
/// ```
///
/// [`CategorizedFormatter`]: super::categorized_formatter::CategorizedFormatter
#[derive(Debug)]
pub struct UnitDisplayName<C: MeasureUnitCategory> {
    _category: PhantomData<C>,
    payload: DataPayload<ErasedMarker<UnitsDisplayname<'static>>>,
}

impl<C: MeasureUnitCategory> UnitDisplayName<C> {
    /// Loads the name of the unit from the marker `M`.
    ///
    /// A silent request does not log a name that the marker does not have.
    fn try_new_from_marker<M, D>(
        provider: &D,
        prefs: UnitDisplayNamePreferences,
        unit: &CategorizedMeasureUnit<C>,
        silent: bool,
    ) -> Result<Self, DataError>
    where
        M: DataMarker<DataStruct = UnitsDisplayname<'static>>,
        D: ?Sized + DataProvider<M>,
    {
        let attributes = DataMarkerAttributes::try_from_str(unit.cldr_id())
            .map_err(|_| DataError::custom("The unit ID is not a valid marker attribute"))?;
        let locale = M::make_locale(prefs.locale_preferences);
        let mut metadata = DataRequestMetadata::default();
        metadata.silent = silent;
        let response = provider.load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(attributes, &locale),
            metadata,
        })?;
        Ok(Self {
            _category: PhantomData,
            payload: response.payload.cast(),
        })
    }

    #[inline]
    fn as_str(&self) -> &str {
        self.payload.get()
    }
}

/// Implements the constructors of one width: one with compiled data, one with a buffer
/// provider, and one with an unstable provider.
///
/// `width_marker` is the marker of the long or the narrow width. Where it has no name,
/// the short name is the name for that width. The short width has no `width_marker`.
macro_rules! impl_constructors {
    (
        $(#[$doc:meta])*
        functions: [$new:ident, $new_buffer:ident, $new_unstable:ident],
        $(width_marker: $width_marker:ident,)?
    ) => {
        impl<C: MeasureUnitCategory> UnitDisplayName<C> {
            $(#[$doc])*
            #[cfg(feature = "compiled_data")]
            pub fn $new(
                prefs: UnitDisplayNamePreferences,
                unit: CategorizedMeasureUnit<C>,
            ) -> Result<Self, DataError>
            where
                crate::provider::Baked: DataProvider<C::DataMarkerDisplayNameShort>
                    $(+ DataProvider<C::$width_marker>)?,
            {
                Self::$new_unstable(&crate::provider::Baked, prefs, unit)
            }

            icu_provider::gen_buffer_data_constructors!(
                (
                    prefs: UnitDisplayNamePreferences,
                    unit: CategorizedMeasureUnit<C>
                ) -> error: DataError,
                functions: [
                    $new: skip,
                    $new_buffer,
                    $new_unstable,
                    Self
                ]
            );

            #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::$new)]
            pub fn $new_unstable<D>(
                provider: &D,
                prefs: UnitDisplayNamePreferences,
                unit: CategorizedMeasureUnit<C>,
            ) -> Result<Self, DataError>
            where
                D: ?Sized
                    + DataProvider<C::DataMarkerDisplayNameShort>
                    $(+ DataProvider<C::$width_marker>)?,
            {
                $(
                    if let Some(name) = Self::try_new_from_marker::<C::$width_marker, _>(
                        provider, prefs, &unit, true,
                    )
                    .allow_identifier_not_found()?
                    {
                        return Ok(name);
                    }
                )?
                Self::try_new_from_marker::<C::DataMarkerDisplayNameShort, _>(
                    provider, prefs, &unit, false,
                )
            }
        }
    };
}

impl_constructors!(
    /// Loads the long display name of a unit, from compiled data.
    ///
    /// Where the data has no long name for a unit, its short name is the long name.
    /// See the [type docs](Self) for what each constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::display_name::UnitDisplayName;
    /// use icu::experimental::measure::category::Length;
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// let name =
    ///     UnitDisplayName::try_new_long(locale!("en").into(), Length::meter())
    ///         .unwrap();
    /// assert_writeable_eq!(name, "meters");
    /// ```
    functions: [
        try_new_long,
        try_new_long_with_buffer_provider,
        try_new_long_unstable
    ],
    width_marker: DataMarkerDisplayNameLong,
);

impl_constructors!(
    /// Loads the short display name of a unit, from compiled data.
    ///
    /// See the [type docs](Self) for what each constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::display_name::UnitDisplayName;
    /// use icu::experimental::measure::category::Length;
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// let name =
    ///     UnitDisplayName::try_new_short(locale!("en").into(), Length::meter())
    ///         .unwrap();
    /// assert_writeable_eq!(name, "m");
    /// ```
    functions: [
        try_new_short,
        try_new_short_with_buffer_provider,
        try_new_short_unstable
    ],
);

impl_constructors!(
    /// Loads the narrow display name of a unit, from compiled data.
    ///
    /// Where the data has no narrow name for a unit, its short name is the narrow name.
    /// See the [type docs](Self) for what each constructor returns.
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// [📚 Help choosing a constructor](icu_provider::constructors)
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::units::display_name::UnitDisplayName;
    /// use icu::experimental::measure::category::Length;
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// let name =
    ///     UnitDisplayName::try_new_narrow(locale!("en").into(), Length::yard())
    ///         .unwrap();
    /// assert_writeable_eq!(name, "yd");
    /// ```
    functions: [
        try_new_narrow,
        try_new_narrow_with_buffer_provider,
        try_new_narrow_unstable
    ],
    width_marker: DataMarkerDisplayNameNarrow,
);

impl<C: MeasureUnitCategory> Writeable for UnitDisplayName<C> {
    #[inline]
    fn write_to<W: core::fmt::Write + ?Sized>(&self, sink: &mut W) -> core::fmt::Result {
        sink.write_str(self.as_str())
    }

    #[inline]
    fn writeable_length_hint(&self) -> LengthHint {
        LengthHint::exact(self.as_str().len())
    }

    #[inline]
    fn writeable_borrow(&self) -> Option<&str> {
        Some(self.as_str())
    }
}

writeable::impl_display_with_writeable!(UnitDisplayName<C>, where C: MeasureUnitCategory);

#[cfg(feature = "compiled_data")]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::measure::category::{Area, Duration, Length, Mass, Volume};
    use icu::locale::{Locale, locale};
    use writeable::assert_writeable_eq;

    /// Checks the long, the short, and the narrow name of a unit.
    #[track_caller]
    fn check<C: MeasureUnitCategory>(
        locale: Locale,
        unit: fn() -> CategorizedMeasureUnit<C>,
        [long, short, narrow]: [&str; 3],
    ) where
        crate::provider::Baked: DataProvider<C::DataMarkerDisplayNameLong>
            + DataProvider<C::DataMarkerDisplayNameShort>
            + DataProvider<C::DataMarkerDisplayNameNarrow>,
    {
        let prefs = UnitDisplayNamePreferences::from(&locale);
        assert_writeable_eq!(UnitDisplayName::try_new_long(prefs, unit()).unwrap(), long);
        assert_writeable_eq!(
            UnitDisplayName::try_new_short(prefs, unit()).unwrap(),
            short
        );
        assert_writeable_eq!(
            UnitDisplayName::try_new_narrow(prefs, unit()).unwrap(),
            narrow
        );
    }

    /// The table in the docs of [`UnitDisplayName`].
    #[test]
    fn test_constructor_behavior_table() {
        check(locale!("en"), Length::meter, ["meters", "m", "m"]);
        check(locale!("en"), Length::yard, ["yards", "yards", "yd"]);
        check(locale!("en"), Duration::day, ["days", "days", "day"]);
    }

    #[test]
    fn test_every_category() {
        check(
            locale!("en"),
            Area::square_meter,
            ["square meters", "meters²", "meters²"],
        );
        check(locale!("en"), Mass::kilogram, ["kilograms", "kg", "kg"]);
        check(locale!("en"), Volume::liter, ["liters", "liters", "liter"]);
    }

    #[test]
    fn test_name_from_parent_locale() {
        // `fr-CH` has no names of its own for `meter`, so they come from `fr`.
        check(locale!("fr-CH"), Length::meter, ["mètres", "m", "m"]);
    }
}
