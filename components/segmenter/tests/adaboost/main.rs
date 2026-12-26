// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#![allow(dead_code)]

use icu_provider::prelude::*;
#[cfg(test)]
use icu_segmenter::provider::adaboost::AdaboostData;
use icu_segmenter::provider::{Baked, UnihanRadicalsData, adaboost::SegmenterAdaboostV1};
use std::str::CharIndices;
#[cfg(test)]
use zerovec::ZeroMap;

const CHINESE_ADABOOST: &DataMarkerAttributes =
    DataMarkerAttributes::from_str_or_panic("Chinese_adaboost");
const THAI_ADABOOST: &DataMarkerAttributes =
    DataMarkerAttributes::from_str_or_panic("Thai_adaboost");
const JAPANESE_ADABOOST: &DataMarkerAttributes =
    DataMarkerAttributes::from_str_or_panic("Japanese_adaboost");

fn load_model(attributes: &DataMarkerAttributes) -> DataPayload<SegmenterAdaboostV1> {
    let response: DataResponse<SegmenterAdaboostV1> = Baked
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes(attributes),
            ..Default::default()
        })
        .expect("the baked AdaBoost model should load");
    response.payload
}

pub(crate) fn get_radical(radicals: &UnihanRadicalsData<'_>, ch: char) -> u8 {
    radicals.trie.get(ch)
}

/// How many scalars left of a candidate boundary the features of [`AdaboostData`] can reach
/// (`uw1` and `tw1` start at offset `-3`).
///
/// [`AdaboostData`]: icu_segmenter::provider::adaboost::AdaboostData
const LEFT: usize = 3;
/// How many scalars right of the scalar at offset `0` the features of [`AdaboostData`] can reach
/// (`uw6` and `tw4` end at offset `2`).
///
/// [`AdaboostData`]: icu_segmenter::provider::adaboost::AdaboostData
const RIGHT: usize = 2;
/// The scalars at offsets `-LEFT..=RIGHT` from a candidate boundary.
const WINDOW: usize = LEFT + 1 + RIGHT;

pub(crate) struct Predictor {
    model: DataPayload<SegmenterAdaboostV1>,
    radicals: &'static UnihanRadicalsData<'static>,
}

pub(crate) struct AdaboostSegmenterIterator<'predictor, 's> {
    predictor: &'predictor Predictor,
    chars: CharIndices<'s>,
    /// The length of the input, which is always the last break.
    len: usize,
    /// The scalars at offsets `-LEFT..=RIGHT` from the next candidate boundary, before shifting.
    window: [Option<(usize, char)>; WINDOW],
}

impl Iterator for AdaboostSegmenterIterator<'_, '_> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            self.window.rotate_left(1);
            self.window[WINDOW - 1] = self.chars.next();
            // `None` for empty input, and on every call after the end of the text
            self.window[LEFT - 1]?;
            let Some((pos, _)) = self.window[LEFT] else {
                // The end of the text is always a break. The next shift empties offset `-1`.
                return Some(self.len);
            };
            if self
                .predictor
                .score(&self.window.map(|c| c.map(|(_, ch)| ch)))
                > 0
            {
                return Some(pos);
            }
        }
    }
}

impl Predictor {
    fn new(attributes: &DataMarkerAttributes) -> Self {
        Self {
            model: load_model(attributes),
            radicals: Baked::SINGLETON_SEGMENTER_UNIHAN_RADICAL_V1,
        }
    }

    pub(crate) fn for_chinese() -> Self {
        Self::new(CHINESE_ADABOOST)
    }

    pub(crate) fn for_japanese() -> Self {
        Self::new(JAPANESE_ADABOOST)
    }

    pub(crate) fn for_thai() -> Self {
        Self::new(THAI_ADABOOST)
    }

    /// Scores the candidate boundary in the middle of `window`, which holds the scalars at
    /// offsets `-LEFT..=RIGHT` from it, or `None` past either end of the text.
    fn score(&self, window: &[Option<char>; WINDOW]) -> i32 {
        // Panics if a feature reaches past `LEFT` or `RIGHT`
        let at = |offset: isize| {
            window[LEFT
                .checked_add_signed(offset)
                .expect("feature reaches past LEFT")]
        };
        let (Some(previous), Some(current)) = (at(-1), at(0)) else {
            unreachable!("a candidate boundary has a scalar on each side");
        };

        let data = self.model.get();
        let mut score = data.bias;
        macro_rules! add {
            ($field:ident, $key:expr) => {
                if let Some(weight) = data.$field.as_ref().and_then(|m| m.get_copied(&$key)) {
                    score += i32::from(weight);
                }
            };
        }

        add!(uw3, previous);
        add!(uw4, current);
        add!(bw2, (previous, current));

        if let Some(left) = at(-2) {
            add!(uw2, left);
            add!(bw1, (left, previous));
            add!(tw2, (left, previous, current));
            if let Some(left_left) = at(-3) {
                add!(uw1, left_left);
                add!(tw1, (left_left, left, previous));
            }
        }

        if let Some(right) = at(1) {
            add!(uw5, right);
            add!(bw3, (current, right));
            add!(tw3, (previous, current, right));
            if let Some(right_right) = at(2) {
                add!(uw6, right_right);
                add!(tw4, (current, right, right_right));
            }
        }

        if data.rad.is_some() || data.lsrid.is_some() || data.rsrid.is_some() {
            let previous_radical = get_radical(self.radicals, previous);
            let current_radical = get_radical(self.radicals, current);
            if previous_radical != 0 {
                add!(lsrid, (previous_radical, current));
            }
            if current_radical != 0 {
                add!(rsrid, (previous, current_radical));
            }
            if previous_radical != 0 && current_radical != 0 {
                add!(rad, (previous_radical, current_radical));
            }
        }

        score
    }

    pub(crate) fn segment_str<'s>(&self, input: &'s str) -> AdaboostSegmenterIterator<'_, 's> {
        let mut chars = input.char_indices();
        let mut window = [None; WINDOW];
        // The first shift moves the first scalar to offset `-1`
        for slot in &mut window[LEFT..] {
            *slot = chars.next();
        }
        AdaboostSegmenterIterator {
            predictor: self,
            chars,
            len: input.len(),
            window,
        }
    }

    pub(crate) fn predict(&self, input: &str) -> Vec<i32> {
        let chars = input.chars().collect::<Vec<_>>();
        (1..chars.len())
            .map(|i| {
                self.score(&core::array::from_fn(|j| {
                    (i + j)
                        .checked_sub(LEFT)
                        .and_then(|k| chars.get(k))
                        .copied()
                }))
            })
            .collect()
    }

    pub(crate) fn predict_breakpoints(&self, sentence: &str) -> Vec<usize> {
        let mut breakpoints = vec![0];
        let mut offset = 0;
        for (&score, ch) in self.predict(sentence).iter().zip(sentence.chars()) {
            offset += ch.len_utf8();
            if score > 0 {
                breakpoints.push(offset);
            }
        }
        breakpoints
    }
}

#[cfg(test)]
fn parse_reference_scores(reference: &str) -> Vec<i32> {
    reference
        .split_whitespace()
        .map(|s| s.parse::<i32>().expect("failed to parse reference score"))
        .collect()
}

#[cfg(test)]
fn python_test_output() -> Vec<i32> {
    parse_reference_scores(include_str!("python_test_output.txt"))
}

#[cfg(test)]
fn python_test_output_thai() -> Vec<i32> {
    parse_reference_scores(include_str!("python_test_output_thai.txt"))
}

#[cfg(test)]
fn empty_predictor(bias: i32) -> Predictor {
    Predictor {
        model: DataPayload::from_owned(AdaboostData {
            bias,
            // Present but empty, so that the radical lookups still run
            rad: Some(ZeroMap::new()),
            lsrid: Some(ZeroMap::new()),
            rsrid: Some(ZeroMap::new()),
            ..Default::default()
        }),
        radicals: Baked::SINGLETON_SEGMENTER_UNIHAN_RADICAL_V1,
    }
}

#[test]
fn exact_scores_match_python() {
    let predictor = Predictor::for_chinese();
    assert_eq!(
        predictor.predict("根据最新的财报数据显示"),
        [-1346, 3484, -565, 3642, 3702, -1509, -9, -285, 2373, -1364]
    );
}

#[test]
fn new_model_scores_match_reference() {
    let sentence = "これはひらがなです";
    let japanese = Predictor::for_japanese();

    assert_eq!(
        japanese.predict(sentence),
        [-7391, -5818, 4449, -8527, -7223, -249, -5514, -3336]
    );
    assert_eq!(japanese.predict_breakpoints(sentence), [0, 9]);
}

#[test]
fn streaming_matches_predict() {
    for (predictor, sentence) in [
        (
            Predictor::for_chinese(),
            "根据最新的财报数据显示，该公司的市盈率已经达到了历史最低点。",
        ),
        (
            Predictor::for_japanese(),
            "これはひらがなです。東京へ行きました",
        ),
        (
            Predictor::for_thai(),
            "ประเทศไทย หรือชื่อทางการว่า ราชอาณาจักรไทย เดิมเรียกว่า สยาม",
        ),
    ] {
        let mut expected = predictor.predict_breakpoints(sentence);
        expected.remove(0);
        if expected.last() != Some(&sentence.len()) {
            expected.push(sentence.len());
        }
        assert_eq!(
            predictor.segment_str(sentence).collect::<Vec<_>>(),
            expected,
            "{sentence}"
        );
    }
}

#[test]
fn streaming_boundaries_and_terminal() {
    let predictor = empty_predictor(-1);
    assert!(predictor.segment_str("").collect::<Vec<_>>().is_empty());
    assert_eq!(predictor.segment_str("甲").collect::<Vec<_>>(), [3]);
    assert_eq!(predictor.segment_str("甲乙丙").collect::<Vec<_>>(), [9]);

    let positive_score = empty_predictor(1);
    assert_eq!(
        positive_score.segment_str("甲乙丙").collect::<Vec<_>>(),
        [3, 6, 9]
    );

    let zero_score = empty_predictor(0);
    assert_eq!(zero_score.segment_str("AB").collect::<Vec<_>>(), [2]);
}

#[test]
fn unicode_byte_offsets_and_missing_radicals() {
    let predictor = empty_predictor(1);
    assert_eq!(predictor.segment_str("中国").collect::<Vec<_>>(), [3, 6]);
    assert_eq!(predictor.segment_str("中國").collect::<Vec<_>>(), [3, 6]);
    assert_eq!(predictor.segment_str("𠀀甲").collect::<Vec<_>>(), [4, 7]);
    assert_eq!(predictor.segment_str("AB").collect::<Vec<_>>(), [1, 2]);
    assert_eq!(
        Baked::SINGLETON_SEGMENTER_UNIHAN_RADICAL_V1.trie.get('A'),
        0
    );
}

#[test]
fn rust_matches_python_probs() {
    let python = python_test_output();
    let python_thai = python_test_output_thai();
    let predictor = Predictor::for_chinese();
    let predictor_thai = Predictor::for_thai();

    let sentence =
        "根据最新的财报数据显示，该公司的市盈率已经达到了历史最低点，但是其核心竞争力依然保持稳定增长的态势。"
            .to_string();
    let mask = predictor.predict(&sentence);

    let sentence = "ประเทศไทย หรือชื่อทางการว่า ราชอาณาจักรไทย เดิมเรียกว่า สยาม".to_string();
    let mask_thai = predictor_thai.predict(&sentence);

    assert_eq!(mask.len(), python.len());
    assert_eq!(mask_thai.len(), python_thai.len());

    let tol = 0;
    for (i, (&got, &expected)) in mask.iter().zip(python.iter()).enumerate() {
        let diff = (got - expected).abs();
        assert!(
            diff <= tol,
            "mismatch at index {i}: got={got:}, expected={expected:}, diff={diff:}"
        );
    }

    let tol = 0;
    for (i, (&got, &expected)) in mask_thai.iter().zip(python_thai.iter()).enumerate() {
        let diff = (got - expected).abs();
        assert!(
            diff <= tol,
            "mismatch at index {i}: got={got:}, expected={expected:}, diff={diff:}"
        );
    }
}

#[test]
fn short_chinese_input() {
    // Shorter than the window: the missing slots are `None`, and the features that would read
    // them are skipped, exactly as at the edges of longer text.
    let predictor = Predictor::for_chinese();
    for sentence in ["", "中", "中国", "中国人"] {
        let mut expected = predictor.predict_breakpoints(sentence);
        expected.remove(0);
        if !sentence.is_empty() {
            expected.push(sentence.len());
        }
        assert_eq!(
            predictor.segment_str(sentence).collect::<Vec<_>>(),
            expected,
            "{sentence}"
        );
    }
}
