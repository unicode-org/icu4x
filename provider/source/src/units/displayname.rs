// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use super::categorized_display_name::Width;
use crate::SourceDataProvider;
use crate::cldr_serde;
use icu::experimental::dimension::provider::units::displayname::*;
use icu::locale::LocaleFallbacker;
use icu_provider::prelude::*;
use std::collections::HashSet;
use zerovec::VarZeroCow;

/// Returns the display name of a unit for a width from the units data of a locale.
fn display_name<'a>(
    units: &'a cldr_serde::units::data::Resource,
    width: Width,
    category: &str,
    unit: &str,
) -> Option<&'a str> {
    width
        .select(&units.main.value.units)
        .categories
        .get(category)?
        .get(unit)?
        .display_name
        .as_deref()
}

impl SourceDataProvider {
    fn load_unit_displayname<M>(
        &self,
        req: DataRequest,
        category: &str,
        width: Width,
    ) -> Result<DataResponse<M>, DataError>
    where
        M: DataMarker<DataStruct = UnitsDisplayname<'static>>,
    {
        let units = self
            .cldr()?
            .units()
            .read_and_parse(req.id.locale, "units.json")?;
        let name = display_name(units, width, category, req.id.marker_attributes.as_str())
            .ok_or_else(|| DataErrorKind::IdentifierNotFound.with_req(M::INFO, req))?;

        Ok(DataResponse {
            metadata: Default::default(),
            payload: DataPayload::from_owned(VarZeroCow::new_owned(name.into())),
        })
    }

    fn iter_unit_displayname_ids<M: DataMarker>(
        &self,
        category: &str,
        width: Width,
    ) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        let fallbacker = LocaleFallbacker::try_new_unstable(self)?;
        let fallbacker = fallbacker.for_config(M::INFO.fallback_config);
        let cldr_units = self.cldr()?.units();

        let mut ids = HashSet::new();
        for locale in cldr_units.list_locales()? {
            let units: &cldr_serde::units::data::Resource =
                cldr_units.read_and_parse(&locale, "units.json")?;
            let Some(units) = width
                .select(&units.main.value.units)
                .categories
                .get(category)
            else {
                continue;
            };
            for (unit, patterns) in units {
                if patterns.display_name.is_none() {
                    continue;
                }

                // As in CLDR, the runtime takes the short name when the data has no name for
                // the width in the locale and its parents. So a name that is equal to the
                // short one is only needed if the name of a parent would be found first.
                if width != Width::Short
                    && !Self::differs_in_fallback_chain(&fallbacker, locale, |locale| {
                        if !cldr_units.file_exists(locale, "units.json")? {
                            return Ok((None, None));
                        }
                        let units = cldr_units.read_and_parse(locale, "units.json")?;
                        Ok((
                            display_name(units, width, category, unit),
                            display_name(units, Width::Short, category, unit),
                        ))
                    })?
                {
                    continue;
                }

                ids.insert(DataIdentifierCow::from_owned(
                    DataMarkerAttributes::try_from_string(unit.clone()).map_err(|_| {
                        DataError::custom("Failed to parse the attribute").with_debug_context(unit)
                    })?,
                    locale,
                ));
            }
        }

        Ok(ids)
    }
}

/// Implements the providers of the display name markers of one category.
macro_rules! impl_units_displayname_providers {
    ($category:expr, long: $long:ty, short: $short:ty, narrow: $narrow:ty $(,)?) => {
        impl_units_displayname_providers!(@marker $long, $category, Width::Long);
        impl_units_displayname_providers!(@marker $short, $category, Width::Short);
        impl_units_displayname_providers!(@marker $narrow, $category, Width::Narrow);
    };
    (@marker $marker:ty, $category:expr, $width:expr) => {
        impl DataProvider<$marker> for SourceDataProvider {
            fn load(&self, req: DataRequest) -> Result<DataResponse<$marker>, DataError> {
                self.check_req::<$marker>(req)?;
                self.load_unit_displayname::<$marker>(req, $category, $width)
            }
        }

        impl crate::IterableDataProviderCached<$marker> for SourceDataProvider {
            fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
                self.iter_unit_displayname_ids::<$marker>($category, $width)
            }
        }
    };
}

impl_units_displayname_providers!(
    "area",
    long: UnitsDisplaynameAreaLongV1,
    short: UnitsDisplaynameAreaShortV1,
    narrow: UnitsDisplaynameAreaNarrowV1,
);

impl_units_displayname_providers!(
    "duration",
    long: UnitsDisplaynameDurationLongV1,
    short: UnitsDisplaynameDurationShortV1,
    narrow: UnitsDisplaynameDurationNarrowV1,
);

impl_units_displayname_providers!(
    "length",
    long: UnitsDisplaynameLengthLongV1,
    short: UnitsDisplaynameLengthShortV1,
    narrow: UnitsDisplaynameLengthNarrowV1,
);

impl_units_displayname_providers!(
    "mass",
    long: UnitsDisplaynameMassLongV1,
    short: UnitsDisplaynameMassShortV1,
    narrow: UnitsDisplaynameMassNarrowV1,
);

impl_units_displayname_providers!(
    "volume",
    long: UnitsDisplaynameVolumeLongV1,
    short: UnitsDisplaynameVolumeShortV1,
    narrow: UnitsDisplaynameVolumeNarrowV1,
);

/// The data has the long and the narrow names of a unit only where the runtime can't take
/// the short one.
#[test]
fn test_long_and_narrow_differ_from_short() {
    /// Loads the name of a unit from the marker `M`, or `None` if the data has no such name.
    fn load<M>(locale: &str, unit: &str) -> Option<String>
    where
        M: DataMarker<DataStruct = UnitsDisplayname<'static>>,
        SourceDataProvider: DataProvider<M>,
    {
        SourceDataProvider::new_testing()
            .load(DataRequest {
                id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                    DataMarkerAttributes::from_str_or_panic(unit),
                    &locale.parse().unwrap(),
                ),
                ..Default::default()
            })
            .allow_identifier_not_found()
            .unwrap()
            .map(|response: DataResponse<M>| response.payload.get().to_string())
    }

    let long = load::<UnitsDisplaynameLengthLongV1>;
    let short = load::<UnitsDisplaynameLengthShortV1>;
    let narrow = load::<UnitsDisplaynameLengthNarrowV1>;

    // In English, the long name of `foot` is the short one, and the narrow name is not.
    assert_eq!(short("en", "foot").as_deref(), Some("feet"));
    assert_eq!(long("en", "foot"), None);
    assert_eq!(narrow("en", "foot").as_deref(), Some("ft"));

    // The long name of `meter` is not the short one, and the narrow name is.
    assert_eq!(short("en", "meter").as_deref(), Some("m"));
    assert_eq!(long("en", "meter").as_deref(), Some("meters"));
    assert_eq!(narrow("en", "meter"), None);

    // In root, the long and the narrow names are aliases of the short ones.
    assert_eq!(short("und", "meter").as_deref(), Some("meter"));
    assert_eq!(long("und", "meter"), None);
    assert_eq!(narrow("und", "meter"), None);
}
