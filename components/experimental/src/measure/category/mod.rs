// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use core::marker::PhantomData;

use icu_provider::{DataMarker, DynamicDataMarker};

use crate::{
    dimension::provider::units::display_names::UnitsDisplayNames, measure::measureunit::MeasureUnit,
};

// The categories and their units are generated from the units file,
// `components/experimental/data/dimension/unit_ids.toml`.
#[rustfmt::skip]
mod generated;
pub use generated::*;

/// A category of measure units, such as length or mass.
///
/// It has one data marker for each width (long, short, narrow)
/// and each tier (tiny, light, heavy) of the unit names.
pub trait MeasureUnitCategory {
    type DataMarkerLongTiny: DynamicDataMarker<DataStruct = UnitsDisplayNames<'static>> + DataMarker;
    type DataMarkerLongLight: DynamicDataMarker<DataStruct = UnitsDisplayNames<'static>>
        + DataMarker;
    type DataMarkerLongHeavy: DynamicDataMarker<DataStruct = UnitsDisplayNames<'static>>
        + DataMarker;
    type DataMarkerShortTiny: DynamicDataMarker<DataStruct = UnitsDisplayNames<'static>>
        + DataMarker;
    type DataMarkerShortLight: DynamicDataMarker<DataStruct = UnitsDisplayNames<'static>>
        + DataMarker;
    type DataMarkerShortHeavy: DynamicDataMarker<DataStruct = UnitsDisplayNames<'static>>
        + DataMarker;
    type DataMarkerNarrowTiny: DynamicDataMarker<DataStruct = UnitsDisplayNames<'static>>
        + DataMarker;
    type DataMarkerNarrowLight: DynamicDataMarker<DataStruct = UnitsDisplayNames<'static>>
        + DataMarker;
    type DataMarkerNarrowHeavy: DynamicDataMarker<DataStruct = UnitsDisplayNames<'static>>
        + DataMarker;
}

/// A [`MeasureUnit`] that is related to a specific category.
///
/// This is useful for type inference and for ensuring that the correct units are used.
#[derive(Debug)]
pub struct CategorizedMeasureUnit<T: MeasureUnitCategory> {
    pub(crate) _category: PhantomData<T>,
    pub unit: MeasureUnit,
}

impl<T: MeasureUnitCategory> CategorizedMeasureUnit<T> {
    // TODO: remove this once we are using the short units name in the datagen to locate the units.
    /// Returns the CLDR ID of the unit.
    pub fn cldr_id(&self) -> &str {
        match self.unit.id {
            Some(id) => id,
            None => unimplemented!(),
        }
    }
}
