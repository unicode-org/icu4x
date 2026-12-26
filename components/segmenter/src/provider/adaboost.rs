// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Data provider struct definitions for the `AdaBoost` segmenter.

use icu_provider::prelude::*;
use zerovec::ZeroMap;

/// The weak learners of an `AdaBoost` word segmentation model.
///
/// A model fills only the feature groups it was trained with; the others are `None`.
///
/// Features are positioned relative to a candidate boundary between the scalars at
/// offsets `-1` and `0`. The score of a boundary is `bias` plus the weights of every
/// matching feature, and the boundary is a break if the score is positive.
///
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. While the serde representation of data structs is guaranteed
/// to be stable, their Rust representation might not be. Use with caution.
/// </div>
#[derive(Default, Clone, PartialEq, Debug, yoke::Yokeable, zerofrom::ZeroFrom)]
#[cfg_attr(feature = "datagen", derive(serde::Serialize, databake::Bake))]
#[cfg_attr(feature = "datagen", databake(path = icu_segmenter::provider::adaboost))]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[yoke(prove_covariance_manually)]
pub struct AdaboostData<'data> {
    /// The model bias.
    pub bias: i32,
    /// Weights for the scalar at offset `-3`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub uw1: Option<ZeroMap<'data, char, i16>>,
    /// Weights for the scalar at offset `-2`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub uw2: Option<ZeroMap<'data, char, i16>>,
    /// Weights for the scalar at offset `-1`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub uw3: Option<ZeroMap<'data, char, i16>>,
    /// Weights for the scalar at offset `0`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub uw4: Option<ZeroMap<'data, char, i16>>,
    /// Weights for the scalar at offset `1`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub uw5: Option<ZeroMap<'data, char, i16>>,
    /// Weights for the scalar at offset `2`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub uw6: Option<ZeroMap<'data, char, i16>>,
    /// Weights for the scalars at offsets `-2..=-1`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub bw1: Option<ZeroMap<'data, (char, char), i16>>,
    /// Weights for the scalars at offsets `-1..=0`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub bw2: Option<ZeroMap<'data, (char, char), i16>>,
    /// Weights for the scalars at offsets `0..=1`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub bw3: Option<ZeroMap<'data, (char, char), i16>>,
    /// Weights for the scalars at offsets `-3..=-1`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub tw1: Option<ZeroMap<'data, (char, char, char), i16>>,
    /// Weights for the scalars at offsets `-2..=0`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub tw2: Option<ZeroMap<'data, (char, char, char), i16>>,
    /// Weights for the scalars at offsets `-1..=1`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub tw3: Option<ZeroMap<'data, (char, char, char), i16>>,
    /// Weights for the scalars at offsets `0..=2`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub tw4: Option<ZeroMap<'data, (char, char, char), i16>>,
    /// Weights for the radicals at offsets `-1` and `0`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub rad: Option<ZeroMap<'data, (u8, u8), i16>>,
    /// Weights for the radical at offset `-1` and the scalar at offset `0`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub lsrid: Option<ZeroMap<'data, (u8, char), i16>>,
    /// Weights for the scalar at offset `-1` and the radical at offset `0`, or `None` if not used.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub rsrid: Option<ZeroMap<'data, (char, u8), i16>>,
}

icu_provider::data_struct!(
    AdaboostData<'_>,
    #[cfg(feature = "datagen")]
);

icu_provider::data_marker!(
    /// `AdaBoost` segmentation model data, keyed by model name in the marker attributes.
    SegmenterAdaboostV1,
    "segmenter/adaboost/v1",
    AdaboostData<'static>,
    #[cfg(feature = "datagen")]
    attributes_domain = "segmenter"
);

#[cfg(all(test, feature = "compiled_data"))]
mod tests {
    use super::*;
    use crate::provider::Baked;

    fn load(attributes: &str) -> Result<DataResponse<SegmenterAdaboostV1>, DataError> {
        Baked.load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes(
                DataMarkerAttributes::try_from_str(attributes).unwrap(),
            ),
            ..Default::default()
        })
    }

    #[test]
    fn baked_models() {
        for (attributes, radical, expected_bias, expected_len) in [
            ("Chinese_adaboost", true, 4, 5291),
            ("Japanese_adaboost", false, -1665, 1710),
            ("Thai_adaboost", false, -1877, 3890),
        ] {
            let response = load(attributes).expect("the baked model should load");
            let data = response.payload.get();

            assert_eq!(data.bias, expected_bias, "{attributes}");
            macro_rules! total_len {
                ($($field:ident),+) => { 0 $(+ data.$field.as_ref().map_or(0, |m| m.len()))+ };
            }
            assert_eq!(
                total_len!(
                    uw1, uw2, uw3, uw4, uw5, uw6, bw1, bw2, bw3, tw1, tw2, tw3, tw4, rad, lsrid,
                    rsrid
                ),
                expected_len,
                "{attributes}"
            );
            assert_eq!(data.rad.is_some(), radical, "{attributes}");
            assert_eq!(data.tw1.is_some(), !radical, "{attributes}");
        }

        let japanese = load("Japanese_adaboost").unwrap();
        assert_eq!(
            japanese
                .payload
                .get()
                .tw3
                .as_ref()
                .and_then(|tw3| tw3.get_copied(&('と', 'い', 'う'))),
            Some(377)
        );
    }

    #[test]
    fn baked_model_rejects_unknown_attributes() {
        let error = load("unknown").expect_err("an unknown model attribute should not load");
        assert_eq!(error.kind, DataErrorKind::IdentifierNotFound);
    }
}
