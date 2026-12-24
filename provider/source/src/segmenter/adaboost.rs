// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Provider implementations backed by built-in `AdaBoost` segmentation models.

use crate::{IterableDataProviderCached, SourceDataProvider};
use icu::segmenter::provider::adaboost::{AdaboostData, SegmenterAdaboostV1};
use icu_provider::prelude::*;
use std::collections::{HashMap, HashSet};
use zerovec::{ZeroMap, maps::ZeroMapKV};

const CHINESE_ADABOOST_ID: &str = "Chinese_adaboost";
const JAPANESE_ADABOOST_ID: &str = "Japanese_adaboost";
const THAI_ADABOOST_ID: &str = "Thai_adaboost";
const CHINESE_MODEL_JSON: &str = include_str!("../../data/segmenter/adaboost/model_chinese.json");
const JAPANESE_MODEL_JSON: &str = include_str!("../../data/segmenter/adaboost/model_japanese.json");
const THAI_MODEL_JSON: &str = include_str!("../../data/segmenter/adaboost/model_thai.json");
const INVALID_FEATURE_KEY: DataError = DataError::custom("Invalid AdaBoost feature key");

type RawWeights = Option<HashMap<String, i16>>;
type Weights<K> = Option<ZeroMap<'static, K, i16>>;

/// An `AdaBoost` model as exported by the trainer: a map of weights per feature group.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RawAdaboostData {
    #[serde(default, rename = "UW1")]
    uw1: RawWeights,
    #[serde(default, rename = "UW2")]
    uw2: RawWeights,
    #[serde(default, rename = "UW3")]
    uw3: RawWeights,
    #[serde(default, rename = "UW4")]
    uw4: RawWeights,
    #[serde(default, rename = "UW5")]
    uw5: RawWeights,
    #[serde(default, rename = "UW6")]
    uw6: RawWeights,
    #[serde(default, rename = "BW1")]
    bw1: RawWeights,
    #[serde(default, rename = "BW2")]
    bw2: RawWeights,
    #[serde(default, rename = "BW3")]
    bw3: RawWeights,
    #[serde(default, rename = "TW1")]
    tw1: RawWeights,
    #[serde(default, rename = "TW2")]
    tw2: RawWeights,
    #[serde(default, rename = "TW3")]
    tw3: RawWeights,
    #[serde(default, rename = "TW4")]
    tw4: RawWeights,
    #[serde(default, rename = "RAD")]
    rad: RawWeights,
    #[serde(default, rename = "LSRID")]
    lsrid: RawWeights,
    #[serde(default, rename = "RSRID")]
    rsrid: RawWeights,
}

impl RawAdaboostData {
    fn try_convert(&self) -> Result<AdaboostData<'static>, DataError> {
        // The trainer's decision function is `Σ matched - Σ all / 2 > 0`, whose bias is a
        // half-integer when `Σ all` is odd. Since `Σ matched` is an integer, rounding the bias up
        // gives the same decisions while keeping every weight as-is.
        let weight_sum: i32 = [
            &self.uw1,
            &self.uw2,
            &self.uw3,
            &self.uw4,
            &self.uw5,
            &self.uw6,
            &self.bw1,
            &self.bw2,
            &self.bw3,
            &self.tw1,
            &self.tw2,
            &self.tw3,
            &self.tw4,
            &self.rad,
            &self.lsrid,
            &self.rsrid,
        ]
        .into_iter()
        .flatten()
        .flat_map(HashMap::values)
        .map(|&weight| i32::from(weight))
        .sum();

        Ok(AdaboostData {
            bias: -weight_sum.div_euclid(2),
            uw1: convert_map(&self.uw1, parse_char)?,
            uw2: convert_map(&self.uw2, parse_char)?,
            uw3: convert_map(&self.uw3, parse_char)?,
            uw4: convert_map(&self.uw4, parse_char)?,
            uw5: convert_map(&self.uw5, parse_char)?,
            uw6: convert_map(&self.uw6, parse_char)?,
            bw1: convert_map(&self.bw1, parse_char_pair)?,
            bw2: convert_map(&self.bw2, parse_char_pair)?,
            bw3: convert_map(&self.bw3, parse_char_pair)?,
            tw1: convert_trigram_map(&self.tw1)?,
            tw2: convert_trigram_map(&self.tw2)?,
            tw3: convert_trigram_map(&self.tw3)?,
            tw4: convert_trigram_map(&self.tw4)?,
            rad: convert_map(&self.rad, parse_radical_pair)?,
            lsrid: convert_map(&self.lsrid, parse_left_radical)?,
            rsrid: convert_map(&self.rsrid, parse_right_radical)?,
        })
    }
}

fn convert_map<K>(
    raw: &RawWeights,
    parse_key: fn(&str) -> Result<K, DataError>,
) -> Result<Weights<K>, DataError>
where
    K: ZeroMapKV<'static> + Ord,
{
    raw.as_ref()
        .map(|raw| {
            raw.iter()
                .map(|(key, &weight)| Ok((parse_key(key)?, weight)))
                .collect()
        })
        .transpose()
}

fn convert_trigram_map(raw: &RawWeights) -> Result<Weights<(char, char, char)>, DataError> {
    raw.as_ref()
        .map(|raw| {
            raw.iter()
                // The trainer slices trigrams without bounds checks, so windows that run off the
                // end of the text produce shorter keys. A segmenter only looks up full windows,
                // so these can never match; their weights still count towards the bias.
                .filter(|(key, _)| key.chars().count() >= 3)
                .map(|(key, &weight)| Ok((parse_char_triple(key)?, weight)))
                .collect()
        })
        .transpose()
}

fn parse_chars<const N: usize>(key: &str) -> Result<[char; N], DataError> {
    let mut chars = key.chars();
    let mut parsed = ['\0'; N];
    for slot in &mut parsed {
        *slot = chars.next().ok_or(INVALID_FEATURE_KEY)?;
    }
    if chars.next().is_some() {
        return Err(INVALID_FEATURE_KEY);
    }
    Ok(parsed)
}

fn parse_char(key: &str) -> Result<char, DataError> {
    let [ch] = parse_chars(key)?;
    Ok(ch)
}

fn parse_char_pair(key: &str) -> Result<(char, char), DataError> {
    let [left, right] = parse_chars(key)?;
    Ok((left, right))
}

fn parse_char_triple(key: &str) -> Result<(char, char, char), DataError> {
    let [first, second, third] = parse_chars(key)?;
    Ok((first, second, third))
}

fn parse_radical(key: &str) -> Result<u8, DataError> {
    key.parse().map_err(|_| INVALID_FEATURE_KEY)
}

fn parse_radical_pair(key: &str) -> Result<(u8, u8), DataError> {
    let (left, right) = key.split_once(':').ok_or(INVALID_FEATURE_KEY)?;
    Ok((parse_radical(left)?, parse_radical(right)?))
}

fn parse_left_radical(key: &str) -> Result<(u8, char), DataError> {
    let (left, right) = key.split_once(':').ok_or(INVALID_FEATURE_KEY)?;
    Ok((parse_radical(left)?, parse_char(right)?))
}

fn parse_right_radical(key: &str) -> Result<(char, u8), DataError> {
    let (left, right) = key.rsplit_once(':').ok_or(INVALID_FEATURE_KEY)?;
    Ok((parse_char(left)?, parse_radical(right)?))
}

impl DataProvider<SegmenterAdaboostV1> for SourceDataProvider {
    fn load(&self, req: DataRequest) -> Result<DataResponse<SegmenterAdaboostV1>, DataError> {
        self.check_req::<SegmenterAdaboostV1>(req)?;

        let json = match req.id.marker_attributes.as_str() {
            CHINESE_ADABOOST_ID => CHINESE_MODEL_JSON,
            JAPANESE_ADABOOST_ID => JAPANESE_MODEL_JSON,
            THAI_ADABOOST_ID => THAI_MODEL_JSON,
            _ => {
                return Err(
                    DataErrorKind::IdentifierNotFound.with_req(SegmenterAdaboostV1::INFO, req)
                );
            }
        };
        let data = serde_json::from_str::<RawAdaboostData>(json)
            .map_err(|e| {
                DataError::custom("Failed to parse built-in AdaBoost model")
                    .with_display_context(&e)
            })?
            .try_convert()?;

        Ok(DataResponse {
            metadata: Default::default(),
            payload: DataPayload::from_owned(data),
        })
    }
}

impl IterableDataProviderCached<SegmenterAdaboostV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        Ok(
            [CHINESE_ADABOOST_ID, JAPANESE_ADABOOST_ID, THAI_ADABOOST_ID]
                .into_iter()
                .map(|id| {
                    DataIdentifierCow::from_marker_attributes(
                        DataMarkerAttributes::from_str_or_panic(id),
                    )
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_every_built_in_model() {
        let provider = SourceDataProvider::new_custom();
        let ids = <SourceDataProvider as IterableDataProviderCached<SegmenterAdaboostV1>>::iter_ids_cached(&provider)
            .expect("the built-in model identifiers should be available");
        assert_eq!(ids.len(), 3);

        for id in ids {
            let response: DataResponse<SegmenterAdaboostV1> = provider
                .load(DataRequest {
                    id: id.as_borrowed(),
                    ..Default::default()
                })
                .expect("the built-in AdaBoost model should load");
            let is_chinese = id.marker_attributes.as_str() == CHINESE_ADABOOST_ID;
            let data = response.payload.get();
            assert_eq!(data.rad.is_some(), is_chinese);
            assert_eq!(data.tw1.is_some(), !is_chinese);
        }
    }

    #[test]
    fn rounds_odd_bias_up() {
        let raw: RawAdaboostData = serde_json::from_str(r#"{"UW3": {"a": 3}, "UW4": {"b": -6}}"#)
            .expect("valid raw model");
        // Σ = -3, so the exact bias is 1.5.
        assert_eq!(raw.try_convert().unwrap().bias, 2);

        let raw: RawAdaboostData =
            serde_json::from_str(r#"{"UW3": {"a": 5}}"#).expect("valid raw model");
        // Σ = 5, so the exact bias is -2.5.
        assert_eq!(raw.try_convert().unwrap().bias, -2);
    }

    #[test]
    fn rejects_unknown_model_attributes() {
        let provider = SourceDataProvider::new_custom();
        let unknown = DataMarkerAttributes::from_str_or_panic("unknown");

        let error = <SourceDataProvider as DataProvider<SegmenterAdaboostV1>>::load(
            &provider,
            DataRequest {
                id: DataIdentifierBorrowed::for_marker_attributes(unknown),
                ..Default::default()
            },
        )
        .expect_err("unknown model attributes should fail");
        assert_eq!(error.kind, DataErrorKind::IdentifierNotFound);
    }
}
