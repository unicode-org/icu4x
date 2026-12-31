// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! [`serde`] structs representing CLDR JSON language display name files.
//!
//! Sample file:
//! <https://github.com/unicode-org/cldr-json/blob/main/cldr-json/cldr-localenames-full/main/en/languages.json>

use super::super::alt::WithAlt;
use icu::locale::LanguageIdentifier;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(PartialEq, Debug, Deserialize)]
pub(crate) struct Languages {
    pub(crate) languages: HashMap<WithAlt<LanguageIdentifier>, String>,
}

#[derive(PartialEq, Debug, Deserialize)]
pub(crate) struct LangDisplayNames {
    #[serde(rename = "localeDisplayNames")]
    pub(crate) localedisplaynames: Languages,
}

pub(crate) type Resource = super::super::LocaleResource<LangDisplayNames>;
