// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Serde structs representing CLDR JSON dateFields.json files.
//!
//! Sample file:
//! <https://github.com/unicode-org/cldr-json/blob/main/cldr-json/cldr-dates-full/main/en/dateFields.json>

use std::collections::{BTreeMap, HashMap};

use icu_pattern::{PatternString, SinglePlaceholder};
use serde::{
    Deserialize,
    de::{Error, IgnoredAny, Visitor},
};

#[derive(Debug, Deserialize, Default, PartialEq)]
pub(crate) struct PluralRulesPattern {
    #[serde(rename = "relativeTimePattern-count-0")]
    pub(crate) explicit_zero: Option<PatternString<SinglePlaceholder>>,
    #[serde(rename = "relativeTimePattern-count-1")]
    pub(crate) explicit_one: Option<PatternString<SinglePlaceholder>>,
    #[serde(rename = "relativeTimePattern-count-zero")]
    pub(crate) zero: Option<PatternString<SinglePlaceholder>>,
    #[serde(rename = "relativeTimePattern-count-one")]
    pub(crate) one: Option<PatternString<SinglePlaceholder>>,
    #[serde(rename = "relativeTimePattern-count-two")]
    pub(crate) two: Option<PatternString<SinglePlaceholder>>,
    #[serde(rename = "relativeTimePattern-count-few")]
    pub(crate) few: Option<PatternString<SinglePlaceholder>>,
    #[serde(rename = "relativeTimePattern-count-many")]
    pub(crate) many: Option<PatternString<SinglePlaceholder>>,
    #[serde(rename = "relativeTimePattern-count-other")]
    pub(crate) other: PatternString<SinglePlaceholder>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Field {
    pub(crate) display_name: Option<String>,
    pub(crate) relatives: BTreeMap<i8, String>,
    pub(crate) past: PluralRulesPattern,
    pub(crate) future: PluralRulesPattern,
}

pub(crate) struct FieldVisitor;

impl<'de> Visitor<'de> for FieldVisitor {
    type Value = Field;
    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(formatter, "field data")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: serde::de::MapAccess<'de>,
    {
        let mut display_name = None;
        let mut relatives = BTreeMap::new();
        let mut past = None;
        let mut future = None;
        while let Some(key) = map.next_key::<String>()? {
            // Keys must be either "displayName", "relativePeriod", "relativeTime-type-past", "relativeTime-type-future", "relative-type-{type}"
            if key == "displayName" {
                if display_name.is_some() {
                    return Err(A::Error::duplicate_field(
                        r#"encountered duplicate key "displayName""#,
                    ));
                }
                display_name = Some(map.next_value::<String>()?);
            } else if key == "relativeTime-type-past" {
                if past.is_some() {
                    return Err(A::Error::duplicate_field(
                        r#"encountered duplicate key "relativeTime-type-past""#,
                    ));
                }
                let pattern: PluralRulesPattern = map.next_value()?;
                past = Some(pattern);
            } else if key == "relativeTime-type-future" {
                if future.is_some() {
                    return Err(A::Error::duplicate_field(
                        r#"encountered duplicate key "relativeTime-type-future""#,
                    ));
                }
                let pattern: PluralRulesPattern = map.next_value()?;
                future = Some(pattern);
            } else if let Some(count) = key.strip_prefix("relative-type-") {
                let count = count
                    .parse::<i8>()
                    .map_err(|_| A::Error::unknown_field(&key, &["not able to parse as i8"]))?;
                relatives.insert(count, map.next_value::<String>()?);
            } else {
                // Ignore other keys ("displayName", "relativePeriod", etc.)
                let _ = map.next_value::<IgnoredAny>()?;
            }
        }
        Ok(Field {
            display_name,
            relatives,
            past: past.unwrap_or_default(),
            future: future.unwrap_or_default(),
        })
    }
}

impl<'de> Deserialize<'de> for Field {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_map(FieldVisitor)
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct Fields(pub(crate) HashMap<String, Field>);

#[derive(Debug, Deserialize)]
pub(crate) struct Dates {
    pub(crate) fields: Fields,
}

#[derive(Debug, Deserialize)]
pub(crate) struct RelativeTimeDates {
    pub(crate) dates: Dates,
}

pub(crate) type Resource = super::LocaleResource<RelativeTimeDates>;
