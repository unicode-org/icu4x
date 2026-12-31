// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! `serde` structs representing CLDR JSON `territoryContainment.json` files.
//!
//! Sample file:
//! <https://github.com/unicode-org/cldr-json/blob/main/cldr-json/cldr-core/supplemental/territoryContainment.json>

use icu::locale::subtags::Region;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(PartialEq, Debug, Deserialize)]
pub(crate) struct Containment {
    #[serde(rename = "_contains")]
    pub(crate) contains: Vec<Region>,
}

#[derive(PartialEq, Debug, Deserialize)]
pub(crate) struct Supplemental {
    /// Keys are regions, or regions with a status suffix such as `001-status-deprecated`.
    #[serde(rename = "territoryContainment")]
    pub(crate) territory_containment: HashMap<String, Containment>,
}

#[derive(PartialEq, Debug, Deserialize)]
pub(crate) struct Resource {
    pub(crate) supplemental: Supplemental,
}
