// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use core::marker::PhantomData;

use icu_provider::{DataMarker, DynamicDataMarker};

use crate::{
    dimension::provider::units::display_names::UnitsDisplayNames, measure::measureunit::MeasureUnit,
};

// The categories and their units are generated from the units tracker,
// `provider/source/data/units/units_tracker.toml`.
#[rustfmt::skip]
mod generated;
pub use generated::*;

pub trait MeasureUnitCategory {
    type DataMarkerTiny: DynamicDataMarker<DataStruct = UnitsDisplayNames<'static>> + DataMarker;
    type DataMarkerLight: DynamicDataMarker<DataStruct = UnitsDisplayNames<'static>> + DataMarker;
    type DataMarkerHeavy: DynamicDataMarker<DataStruct = UnitsDisplayNames<'static>> + DataMarker;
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

/// A pre-built unit of the category `C`.
///
/// A pre-built unit is a unit that has its own names in CLDR, such as `meter` or `kilogram`.
/// Every pre-built unit is a constant of its category, such as [`Mass::KILOGRAM`],
/// so the category of a unit is part of its type.
///
/// # Examples
///
/// ```
/// use icu::experimental::measure::category::{Length, Mass, PrebuiltUnit};
///
/// let unit: PrebuiltUnit<Mass> = Mass::KILOGRAM;
/// assert_eq!(unit, Mass::KILOGRAM);
/// assert_ne!(unit, Mass::GRAM);
///
/// let _meter: PrebuiltUnit<Length> = Length::METER;
/// ```
pub struct PrebuiltUnit<C: MeasureUnitCategory>(pub(crate) u16, pub(crate) PhantomData<C>);

impl<C: MeasureUnitCategory> PrebuiltUnit<C> {
    /// Creates the pre-built unit with the given ID.
    pub(crate) const fn new(id: u16) -> Self {
        Self(id, PhantomData)
    }
}

// The traits below are implemented by hand: a derive would also require them of `C`.

impl<C: MeasureUnitCategory> Clone for PrebuiltUnit<C> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<C: MeasureUnitCategory> Copy for PrebuiltUnit<C> {}

impl<C: MeasureUnitCategory> PartialEq for PrebuiltUnit<C> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<C: MeasureUnitCategory> Eq for PrebuiltUnit<C> {}

impl<C: MeasureUnitCategory> core::hash::Hash for PrebuiltUnit<C> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<C: MeasureUnitCategory> core::fmt::Debug for PrebuiltUnit<C> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("PrebuiltUnit").field(&self.0).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unit can be copied, compared, hashed, and printed with only `C: MeasureUnitCategory`.
    fn check_traits<C: MeasureUnitCategory>(unit: PrebuiltUnit<C>, other: PrebuiltUnit<C>) {
        let copy = unit;
        assert_eq!(unit, copy);
        assert_ne!(unit, other);

        let mut set = std::collections::HashSet::new();
        assert!(set.insert(unit));
        assert!(!set.insert(copy));
        assert!(set.insert(other));
    }

    #[test]
    fn test_prebuilt_unit_traits() {
        check_traits(Mass::KILOGRAM, Mass::GRAM);
        check_traits(Duration::SECOND, Duration::MINUTE);
        assert_eq!(std::format!("{:?}", Mass::KILOGRAM), "PrebuiltUnit(4101)");
    }
}
