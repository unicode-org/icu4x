// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Segmentation with an `AdaBoost` model, ported from `BudouX`.
//!
//! A boundary scores the bias plus the weights of the features around it. Above 0 is a break.

use crate::indices::Utf16Indices;
use crate::provider::UnihanRadicalsData;
use crate::provider::adaboost::AdaboostData;
use crate::scaffold::{PotentiallyIllFormedUtf8, RuleBreakType, Utf8, Utf16};
use utf8_iter::Utf8CharIndices;

/// `uw1` and `tw1` start at offset `-3`.
const LEFT: usize = 3;
/// `uw6` and `tw4` end at offset `2`.
const RIGHT: usize = 2;
/// The scalars at offsets `-LEFT..=RIGHT` from a boundary.
const WINDOW: usize = LEFT + 1 + RIGHT;

#[derive(Debug, Clone, Copy)]
pub(super) struct AdaboostSegmenter<'data> {
    model: &'data AdaboostData<'data>,
    /// Only `Some` for a model with radical features
    radicals: Option<&'data UnihanRadicalsData<'data>>,
}

/// UTF-16 yields `u32`, so lone surrogates become U+FFFD.
fn next_char<R: RuleBreakType>(chars: &mut R::IterAttr<'_>) -> Option<(usize, char)> {
    chars.next().map(|(i, c)| {
        (
            i,
            char::from_u32(c.into()).unwrap_or(char::REPLACEMENT_CHARACTER),
        )
    })
}

impl<'data> AdaboostSegmenter<'data> {
    pub(super) fn new(
        model: &'data AdaboostData<'data>,
        radicals: Option<&'data UnihanRadicalsData<'data>>,
    ) -> Self {
        Self { model, radicals }
    }

    pub(super) fn segment_str<'s>(
        self,
        input: &'s str,
    ) -> AdaboostSegmenterIterator<'data, 's, Utf8> {
        self.iterate(input.char_indices(), input.len())
    }

    pub(super) fn segment_utf8<'s>(
        self,
        input: &'s [u8],
    ) -> AdaboostSegmenterIterator<'data, 's, PotentiallyIllFormedUtf8> {
        self.iterate(Utf8CharIndices::new(input), input.len())
    }

    pub(super) fn segment_utf16<'s>(
        self,
        input: &'s [u16],
    ) -> AdaboostSegmenterIterator<'data, 's, Utf16> {
        self.iterate(Utf16Indices::new(input), input.len())
    }

    fn iterate<'s, R: RuleBreakType>(
        self,
        mut chars: R::IterAttr<'s>,
        len: usize,
    ) -> AdaboostSegmenterIterator<'data, 's, R> {
        let mut window = [None; WINDOW];
        // The first shift in `next` moves the first scalar to offset `-1`
        for slot in window.iter_mut().skip(LEFT) {
            *slot = next_char::<R>(&mut chars);
        }
        AdaboostSegmenterIterator {
            segmenter: self,
            chars,
            len,
            window,
        }
    }

    /// Scores the boundary in the middle of `window`. `None` is past an end of the run.
    fn score(&self, window: &[Option<char>; WINDOW]) -> i32 {
        let [
            left_left,
            left,
            Some(previous),
            Some(current),
            right,
            right_right,
        ] = *window
        else {
            debug_assert!(false, "a candidate boundary has a scalar on each side");
            return 0;
        };

        let data = self.model;
        let mut weight_sum = 0;
        // Adds the feature's weight, if the model has it
        macro_rules! add {
            ($field:ident, $key:expr) => {
                if let Some(weight) = data.$field.as_ref().and_then(|m| m.get_copied(&$key)) {
                    weight_sum += i32::from(weight);
                }
            };
        }

        add!(uw3, previous);
        add!(uw4, current);
        add!(bw2, (previous, current));

        if let Some(left) = left {
            add!(uw2, left);
            add!(bw1, (left, previous));
            add!(tw2, (left, previous, current));
            if let Some(left_left) = left_left {
                add!(uw1, left_left);
                add!(tw1, (left_left, left, previous));
            }
        }

        if let Some(right) = right {
            add!(uw5, right);
            add!(bw3, (current, right));
            add!(tw3, (previous, current, right));
            if let Some(right_right) = right_right {
                add!(uw6, right_right);
                add!(tw4, (current, right, right_right));
            }
        }

        // The trie returns 0 for a scalar with no radical.
        if let Some(radicals) = self.radicals {
            let previous_radical = radicals.trie.get(previous);
            let current_radical = radicals.trie.get(current);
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

        data.bias.saturating_add(weight_sum)
    }
}

/// Yields the breaks inside one run, then the end of the run. Never yields `0`.
#[derive(Debug)]
pub(super) struct AdaboostSegmenterIterator<'data, 's, R: RuleBreakType> {
    segmenter: AdaboostSegmenter<'data>,
    chars: R::IterAttr<'s>,
    len: usize,
    /// The scalars around the next boundary, one step before the shift in `next`
    window: [Option<(usize, char)>; WINDOW],
}

impl<R: RuleBreakType> Iterator for AdaboostSegmenterIterator<'_, '_, R> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        loop {
            // Move to the next boundary
            self.window.rotate_left(1);
            self.window[WINDOW - 1] = next_char::<R>(&mut self.chars);

            // `None` for an empty run, and on every call after the end
            self.window[LEFT - 1]?;
            let Some((pos, _)) = self.window[LEFT] else {
                // The end of the run is always a break
                return Some(self.len);
            };

            let chars = self.window.map(|slot| slot.map(|(_, ch)| ch));
            if self.segmenter.score(&chars) > 0 {
                return Some(pos);
            }
        }
    }
}

#[cfg(test)]
#[cfg(feature = "compiled_data")]
mod tests {
    use super::*;
    use crate::complex::{ComplexPayloadBorrowed, check_complex, try_load_static};
    use crate::provider::Baked;
    use crate::provider::adaboost::SegmenterAdaboostV1;
    use icu_provider::prelude::*;

    const RADICALS: &UnihanRadicalsData<'static> = Baked::SINGLETON_SEGMENTER_UNIHAN_RADICAL_V1;

    fn model(name: &'static str) -> &'static AdaboostData<'static> {
        try_load_static::<SegmenterAdaboostV1, _>(
            &Baked,
            DataMarkerAttributes::from_str_or_panic(name),
        )
        .unwrap()
        .unwrap()
    }

    fn segmenter(name: &'static str) -> AdaboostSegmenter<'static> {
        let model = model(name);
        let has_radical_features =
            model.rad.is_some() || model.lsrid.is_some() || model.rsrid.is_some();
        AdaboostSegmenter::new(model, has_radical_features.then_some(RADICALS))
    }

    fn bias_only(bias: i32) -> DataPayload<SegmenterAdaboostV1> {
        DataPayload::from_owned(AdaboostData {
            bias,
            ..Default::default()
        })
    }

    /// Every boundary's score, computed without the iterator, like `BudouX`'s Python code.
    fn predict(segmenter: AdaboostSegmenter<'_>, input: &str) -> Vec<i32> {
        let chars: Vec<char> = input.chars().collect();
        (1..chars.len())
            .map(|i| {
                segmenter.score(&core::array::from_fn(|j| {
                    (i + j)
                        .checked_sub(LEFT)
                        .and_then(|k| chars.get(k))
                        .copied()
                }))
            })
            .collect()
    }

    /// The breaks that `predict` implies, plus the end.
    fn batch_breaks(segmenter: AdaboostSegmenter<'_>, input: &str) -> Vec<usize> {
        let mut breaks: Vec<usize> = input
            .char_indices()
            .skip(1)
            .zip(predict(segmenter, input))
            .filter(|&(_, score)| score > 0)
            .map(|((i, _), _)| i)
            .collect();
        if !input.is_empty() {
            breaks.push(input.len());
        }
        breaks
    }

    fn breaks(segmenter: AdaboostSegmenter<'_>, input: &str) -> Vec<usize> {
        segmenter.segment_str(input).collect()
    }

    fn reference_scores(file: &str) -> Vec<i32> {
        file.split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect()
    }

    #[test]
    fn chinese_scores_match_python() {
        assert_eq!(
            predict(segmenter("Chinese_adaboost"), "根据最新的财报数据显示"),
            [-1346, 3484, -565, 3642, 3702, -1509, -9, -285, 2373, -1364]
        );
        assert_eq!(
            predict(
                segmenter("Chinese_adaboost"),
                "根据最新的财报数据显示，该公司的市盈率已经达到了历史最低点，但是其核心竞争力依然保持稳定增长的态势。"
            ),
            reference_scores(include_str!("../../tests/adaboost/python_test_output.txt"))
        );
    }

    #[test]
    fn japanese_scores_match_python() {
        assert_eq!(
            predict(segmenter("Japanese_adaboost"), "これはひらがなです"),
            [-7391, -5818, 4449, -8527, -7223, -249, -5514, -3336]
        );
    }

    #[test]
    fn thai_scores_match_python() {
        // Nothing uses the Thai model yet; this keeps its baked data checked
        assert_eq!(
            predict(
                segmenter("Thai_adaboost"),
                "ประเทศไทย หรือชื่อทางการว่า ราชอาณาจักรไทย เดิมเรียกว่า สยาม"
            ),
            reference_scores(include_str!(
                "../../tests/adaboost/python_test_output_thai.txt"
            ))
        );
    }

    #[test]
    fn streaming_matches_batch() {
        for (name, input) in [
            (
                "Chinese_adaboost",
                "根据最新的财报数据显示，该公司的市盈率已经达到了历史最低点。",
            ),
            ("Japanese_adaboost", "これはひらがなです。東京へ行きました"),
            ("Thai_adaboost", "ประเทศไทย หรือชื่อทางการว่า ราชอาณาจักรไทย"),
        ] {
            assert_eq!(
                breaks(segmenter(name), input),
                batch_breaks(segmenter(name), input),
                "{input}"
            );
        }
    }

    #[test]
    fn input_shorter_than_the_window() {
        for input in ["", "中", "中国", "中国人"] {
            assert_eq!(
                breaks(segmenter("Chinese_adaboost"), input),
                batch_breaks(segmenter("Chinese_adaboost"), input),
                "{input}"
            );
        }
    }

    #[test]
    fn bias_decides_without_features() {
        let never = bias_only(-1);
        // Some(RADICALS), so the radical lookups also run on a model without radical maps
        let never = AdaboostSegmenter::new(never.get(), Some(RADICALS));
        assert_eq!(breaks(never, ""), [0usize; 0]);
        assert_eq!(breaks(never, "甲"), [3]);
        assert_eq!(breaks(never, "甲乙丙"), [9]);

        let always = bias_only(1);
        let always = AdaboostSegmenter::new(always.get(), Some(RADICALS));
        assert_eq!(breaks(always, "甲乙丙"), [3, 6, 9]);
        assert_eq!(breaks(always, "𠀀甲"), [4, 7]); // 4-byte scalar
        assert_eq!(breaks(always, "AB"), [1, 2]); // no radical

        let zero = bias_only(0);
        let zero = AdaboostSegmenter::new(zero.get(), None);
        assert_eq!(breaks(zero, "AB"), [2]); // 0 is not a break
    }

    #[test]
    fn encodings_agree() {
        check_complex(
            "根据最新的财报数据显示",
            &["根据", "最新", "的", "财报数据", "显示"],
            ComplexPayloadBorrowed::Adaboost {
                model: model("Chinese_adaboost"),
                radicals: Some(RADICALS),
            },
        );
        check_complex(
            "これはひらがなです",
            &["これは", "ひらがなです"],
            ComplexPayloadBorrowed::Adaboost {
                model: model("Japanese_adaboost"),
                radicals: None,
            },
        );
    }
}
