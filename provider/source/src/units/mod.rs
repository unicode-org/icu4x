// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

pub(crate) mod categorized_display_name;
pub(crate) mod essentials;
pub(crate) mod helpers;
pub(crate) mod id;
pub(crate) mod info;

/// The units that have their own conversion data in CLDR, but that ICU4X makes of an SI prefix
/// and a simple unit, such as `kilogram` (kilo and `gram`).
///
/// They are pre-built units, not simple units, so they have no simple unit ID and no conversion
/// data of their own. The parser reads them as the prefix and the simple unit.
pub(crate) const PREFIXED_UNITS: &[&str] = &["kilogram"];
