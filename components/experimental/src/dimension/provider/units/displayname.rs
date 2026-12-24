// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Data provider struct definitions for this ICU4X component.
//!
//! Read more about data providers: [`icu_provider`]

use zerovec::VarZeroCow;

/// Unit display name data struct.
pub type UnitsDisplayname<'data> = VarZeroCow<'data, str>;

/// Defines the display name markers of one category: one marker for each width.
macro_rules! define_units_displayname_markers {
    ($category:literal, long: $long:ident, short: $short:ident, narrow: $narrow:ident $(,)?) => {
        define_units_displayname_markers!(
            @marker $long, $category, "Long",
            "\n\nNOTE\nThe data has a long name only where it differs from the short name, in the locale or in one of its parents. Where it has none, the short name is also the long name."
        );
        define_units_displayname_markers!(@marker $short, $category, "Short", "");
        define_units_displayname_markers!(
            @marker $narrow, $category, "Narrow",
            "\n\nNOTE\nThe data has a narrow name only where it differs from the short name, in the locale or in one of its parents. Where it has none, the short name is also the narrow name."
        );
    };
    (@marker $marker:ident, $category:literal, $width:literal, $fallback:literal) => {
        icu_provider::data_marker!(
            #[doc = concat!(
                $width, " display names of the ", $category, " units on their own, without a number. ",
                "Access requires specifying the unit in DataMarkerAttributes (e.g., meter).",
                $fallback
            )]
            $marker,
            UnitsDisplayname<'static>,
            #[cfg(feature = "datagen")]
            attributes_domain = "units"
        );
    };
}

define_units_displayname_markers!(
    "area",
    long: UnitsDisplaynameAreaLongV1,
    short: UnitsDisplaynameAreaShortV1,
    narrow: UnitsDisplaynameAreaNarrowV1,
);

define_units_displayname_markers!(
    "duration",
    long: UnitsDisplaynameDurationLongV1,
    short: UnitsDisplaynameDurationShortV1,
    narrow: UnitsDisplaynameDurationNarrowV1,
);

define_units_displayname_markers!(
    "length",
    long: UnitsDisplaynameLengthLongV1,
    short: UnitsDisplaynameLengthShortV1,
    narrow: UnitsDisplaynameLengthNarrowV1,
);

define_units_displayname_markers!(
    "mass",
    long: UnitsDisplaynameMassLongV1,
    short: UnitsDisplaynameMassShortV1,
    narrow: UnitsDisplaynameMassNarrowV1,
);

define_units_displayname_markers!(
    "volume",
    long: UnitsDisplaynameVolumeLongV1,
    short: UnitsDisplaynameVolumeShortV1,
    narrow: UnitsDisplaynameVolumeNarrowV1,
);
