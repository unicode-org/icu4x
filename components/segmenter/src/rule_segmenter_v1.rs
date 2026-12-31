// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::complex::ComplexPayloadsBorrowed;
use crate::provider::*;
use crate::scaffold::{PotentiallyIllFormedUtf8, RuleBreakType, Utf8, Utf16};
use alloc::vec::{self, Vec};

pub(crate) type ResultCache = vec::IntoIter<usize>;

mod script_iter;
use script_iter::*;

/// Converts complex-run-relative break offsets into distances in consumption order.
///
/// The first distance starts at `previous_offset`; later distances start at the
/// preceding break. `break_offsets` must be monotonically non-decreasing, and
/// its first element must be greater than or equal to `previous_offset`.
#[inline]
pub(crate) fn result_cache_from_offsets(
    mut break_offsets: Vec<usize>,
    mut previous_offset: usize,
) -> ResultCache {
    for break_offset in &mut break_offsets {
        let current_offset = *break_offset;
        debug_assert!(
            current_offset >= previous_offset,
            "complex break offsets must be monotonically non-decreasing"
        );
        *break_offset = current_offset - previous_offset;
        previous_offset = current_offset;
    }
    break_offsets.into_iter()
}

pub(crate) trait ComplexRunSegmenter: RuleBreakType {
    fn segment_complex_run(
        complex: ComplexPayloadsBorrowed<'_>,
        input: &Self::IterAttr<'_>,
        start: usize,
        end: usize,
    ) -> Vec<usize>;
}

impl ComplexRunSegmenter for Utf8 {
    fn segment_complex_run(
        complex: ComplexPayloadsBorrowed<'_>,
        input: &Self::IterAttr<'_>,
        start: usize,
        end: usize,
    ) -> Vec<usize> {
        #[allow(clippy::indexing_slicing)] // valid offsets from CharIndices
        let input = &input.as_str()[start..end];
        let mut result = Vec::new();
        let mut offset = 0;
        for (slice, complex_script) in ComplexScriptIterator(input) {
            match complex.select(complex_script) {
                Some(d) => result.extend(d.segment_str(slice, complex.grapheme, offset)),
                None => result.push(offset + slice.len()),
            }
            offset += slice.len();
        }
        result
    }
}

impl ComplexRunSegmenter for PotentiallyIllFormedUtf8 {
    fn segment_complex_run(
        complex: ComplexPayloadsBorrowed<'_>,
        input: &Self::IterAttr<'_>,
        start: usize,
        end: usize,
    ) -> Vec<usize> {
        #[allow(clippy::indexing_slicing)] // valid offsets from Utf8CharIndices
        let input = &input.as_slice()[start..end];
        let mut result = Vec::new();
        let mut offset = 0;
        for (slice, complex_script) in ComplexScriptIteratorUtf8(input) {
            match complex.select(complex_script) {
                Some(d) => result.extend(d.segment_utf8(slice, complex.grapheme, offset)),
                None => result.push(offset + slice.len()),
            }
            offset += slice.len();
        }
        result
    }
}

impl ComplexRunSegmenter for Utf16 {
    fn segment_complex_run(
        complex: ComplexPayloadsBorrowed<'_>,
        input: &Self::IterAttr<'_>,
        start: usize,
        end: usize,
    ) -> Vec<usize> {
        #[allow(clippy::indexing_slicing)] // valid offsets from Utf16Indices
        let input = &input.as_slice()[start..end];
        let mut result = Vec::new();
        let mut offset = 0;
        for (slice, complex_script) in ComplexScriptIteratorUtf16(input) {
            match complex.select(complex_script) {
                Some(d) => result.extend(d.segment_utf16(slice, complex.grapheme, offset)),
                None => result.push(offset + slice.len()),
            }
            offset += slice.len();
        }
        result
    }
}

/// Implements the [`Iterator`] trait over the segmenter boundaries of the given string.
///
/// Lifetimes:
///
/// - `'l` = lifetime of the segmenter object from which this iterator was created
/// - `'data` = lifetime of data borrowed by segmenter object
///   (this largely exists because segmenter data is invariant due to `ZeroMap` constraints,
///   think of it as a second 'l)
/// - `'s` = lifetime of the string being segmented
///
/// The [`Iterator::Item`] is an [`usize`] representing index of a code unit
/// _after_ the boundary (for a boundary at the end of text, this index is the length
/// of the [`str`] or array of code units).
#[derive(Debug)]
pub struct RuleBreakIterator<'data, 's, Y: RuleBreakType> {
    pub(crate) input: Y::IterAttr<'s>,
    pub(crate) iter: Y::IterAttr<'s>,
    pub(crate) len: usize,
    // The offset, the character, and its break property. The property is kept because
    // each character is first the right side of a rule, and then the left side.
    pub(crate) current_pos_data: Option<(usize, Y::CharType, u8)>,
    pub(crate) result_cache: ResultCache,
    pub(crate) data: &'data RuleBreakData<'data>,
    pub(crate) complex: Option<ComplexPayloadsBorrowed<'data>>,
    // The property associated with the previous break
    pub(crate) boundary_property: u8,
    pub(crate) locale_override: Option<&'data RuleBreakDataOverride<'data>>,
    // Should return None if there is no complex script handling
    pub(crate) handle_complex:
        fn(&mut RuleBreakIterator<'data, 's, Y>, Y::CharType) -> Option<usize>,
}

pub(crate) fn empty_handle_complex<Y: RuleBreakType>(
    _i: &mut RuleBreakIterator<'_, '_, Y>,
    _c: Y::CharType,
) -> Option<usize> {
    debug_assert!(
        false,
        "grapheme/sentence segmenters should never need complex handling"
    );
    None
}

impl<Y: RuleBreakType> Iterator for RuleBreakIterator<'_, '_, Y> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        // If we have break point cache by previous run, return this result
        if let Some(&first_result) = self.result_cache.as_slice().first() {
            return Some(self.advance_to_cached_break(first_result));
        }

        if self.is_eof() {
            self.advance_iter();
            if self.is_eof() && self.len == 0 {
                // Empty string. Since `self.current_pos_data` is always going to be empty,
                // we never read `self.len` except for here, so we can use it to mark that
                // we have already returned the single empty-string breakpoint.
                self.len = 1;
                return Some(0);
            }
            let Some(right_prop) = self.get_current_break_property() else {
                // iterator already reaches to EOT. Reset boundary property.
                self.boundary_property = 0;
                return None;
            };
            // SOT x anything
            if matches!(
                self.data
                    .get_break_state_from_table(self.data.sot_property, right_prop),
                BreakState::Break | BreakState::NoMatch
            ) {
                self.boundary_property = 0; // SOT is special type
                return self.get_current_position();
            }
        }

        debug_assert!(!self.is_eof());
        let mut left_pos_data = self.current_pos_data?;
        // The loop uses a local copy of the iterator. `stop_at` writes it back.
        let mut iter = self.iter.clone();

        'a: loop {
            let (_, left_codepoint, left_prop) = left_pos_data;
            let pos_data = self.next_pos_data(&mut iter);

            let Some(right_pos_data @ (_, _, right_prop)) = pos_data else {
                return Some(self.stop_at(iter, None, left_prop));
            };

            // Some scripts rules doesn't have segmentation rules, we have to use LSTM (or dictionary) segmenter.
            // If property is marked as SA, use it
            if Y::CAN_CONTAIN_SA && right_prop == self.data.complex_property {
                if left_prop != self.data.complex_property {
                    // break before SA
                    return Some(self.stop_at(iter, pos_data, left_prop));
                }
                self.iter = iter.clone();
                self.current_pos_data = pos_data;
                let break_offset = (self.handle_complex)(self, left_codepoint);
                self.boundary_property = self.data.complex_property;
                if break_offset.is_some() {
                    return break_offset;
                }
            }

            match self.data.get_break_state_from_table(left_prop, right_prop) {
                BreakState::Keep => {
                    left_pos_data = right_pos_data;
                }
                BreakState::Break | BreakState::NoMatch => {
                    return Some(self.stop_at(iter, pos_data, left_prop));
                }
                BreakState::Index(mut index) | BreakState::Intermediate(mut index) => {
                    // This isn't simple rule set. We need marker to restore iterator to previous position.
                    let mut previous_iter = iter.clone();
                    let mut previous_pos_data = pos_data;
                    let mut previous_left_prop = left_prop;

                    loop {
                        let pos_data = self.next_pos_data(&mut iter);

                        let Some(right_pos_data @ (_, _, prop)) = pos_data else {
                            // Reached EOF. But we are analyzing multiple characters now, so next break may be previous point.
                            if self
                                .data
                                .get_break_state_from_table(index, self.data.eot_property)
                                == BreakState::NoMatch
                            {
                                return Some(self.stop_at(
                                    previous_iter,
                                    previous_pos_data,
                                    previous_left_prop,
                                ));
                            }
                            // EOF
                            return Some(self.stop_at(iter, None, index));
                        };

                        let previous_break_state_is_cp_prop =
                            index <= self.data.last_codepoint_property;

                        match self.data.get_break_state_from_table(index, prop) {
                            BreakState::Keep => {
                                left_pos_data = right_pos_data;
                                continue 'a;
                            }
                            BreakState::NoMatch => {
                                return Some(self.stop_at(
                                    previous_iter,
                                    previous_pos_data,
                                    previous_left_prop,
                                ));
                            }
                            BreakState::Break => {
                                // The property of the text before this break is the one kept with
                                // the marker, e.g. ALetter for ALetter Extend* (WB4).
                                return Some(self.stop_at(iter, pos_data, previous_left_prop));
                            }
                            BreakState::Intermediate(i) => {
                                index = i;
                                if previous_break_state_is_cp_prop {
                                    // Move marker
                                    previous_left_prop = index;
                                }
                                previous_iter = iter.clone();
                                previous_pos_data = pos_data;
                            }
                            BreakState::Index(i) => {
                                if previous_break_state_is_cp_prop {
                                    // Move marker. The text before it is in the state before this
                                    // character, e.g. ALetter Extend* is ALetter (WB4), not the
                                    // state this character starts, e.g. ALetter_MidNumLet.
                                    previous_iter = iter.clone();
                                    previous_pos_data = pos_data;
                                    previous_left_prop = index;
                                }
                                index = i;
                            }
                        }
                    }
                }
            }
        }
    }
}

impl<'s, Y: RuleBreakType> RuleBreakIterator<'_, 's, Y> {
    /// Moves to a break and returns its offset. `pos_data` is `None` at the end of the text.
    #[inline]
    fn stop_at(
        &mut self,
        iter: Y::IterAttr<'s>,
        pos_data: Option<(usize, Y::CharType, u8)>,
        boundary_property: u8,
    ) -> usize {
        self.iter = iter;
        self.current_pos_data = pos_data;
        self.boundary_property = boundary_property;
        pos_data.map_or(self.len, |(pos, _, _)| pos)
    }

    pub(crate) fn advance_iter(&mut self) {
        let mut iter = self.iter.clone();
        self.current_pos_data = self.next_pos_data(&mut iter);
        self.iter = iter;
    }

    #[inline]
    fn next_pos_data(&self, iter: &mut Y::IterAttr<'s>) -> Option<(usize, Y::CharType, u8)> {
        iter.next()
            .map(|(pos, codepoint)| (pos, codepoint, self.get_break_property(codepoint)))
    }

    /// Moves to the next break in `result_cache`, which is `distance` code units
    /// after the current position, and returns its offset.
    pub(crate) fn advance_to_cached_break(&mut self, distance: usize) -> usize {
        let break_pos = self.get_current_position().unwrap_or(self.len) + distance;
        let mut iter = self.iter.clone();
        let mut pos_data = self.current_pos_data;
        if distance > 0 {
            pos_data = iter
                .find(|&(pos, _)| pos >= break_pos)
                .map(|(pos, codepoint)| (pos, codepoint, self.get_break_property(codepoint)));
        }
        debug_assert_eq!(
            pos_data.map_or(self.len, |(pos, _, _)| pos),
            break_pos,
            "a complex break should be at a character boundary"
        );
        if pos_data.is_some() {
            self.result_cache.next();
        } else {
            self.result_cache = Default::default();
        }
        self.stop_at(iter, pos_data, self.data.complex_property)
    }

    pub(crate) fn is_eof(&self) -> bool {
        self.current_pos_data.is_none()
    }

    pub(crate) fn get_current_break_property(&self) -> Option<u8> {
        self.current_pos_data.map(|(_, _, property)| property)
    }

    pub(crate) fn get_current_position(&self) -> Option<usize> {
        self.current_pos_data.map(|(pos, _, _)| pos)
    }

    pub(crate) fn get_break_property(&self, codepoint: Y::CharType) -> u8 {
        // Note: Default value is 0 == UNKNOWN
        if let Some(locale_override) = &self.locale_override {
            let property = locale_override
                .property_table_override
                .get32(codepoint.into());
            if property != 0 {
                return property;
            }
        }
        self.data.property_table.get32(codepoint.into())
    }

    /// Return the status value of break boundary.
    pub(crate) fn rule_status(&self) -> u8 {
        if self.boundary_property == 0 {
            // break position is SOT / Any
            return 0;
        }
        self.data
            .rule_status_table
            .get((self.boundary_property - 1) as usize)
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use utf8_iter::Utf8CharIndices;

    use super::*;

    #[test]
    fn result_cache_stores_distances_between_breaks() {
        let cache = result_cache_from_offsets(vec![12, 21, 33], 3);

        assert_eq!(cache.collect::<Vec<_>>(), [9, 9, 12]);
    }

    #[test]
    fn result_cache_allows_break_at_current_position() {
        let cache = result_cache_from_offsets(vec![3, 12], 3);

        assert_eq!(cache.collect::<Vec<_>>(), [0, 9]);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "complex break offsets must be monotonically non-decreasing")]
    fn result_cache_rejects_offsets_before_current_position() {
        let _ = result_cache_from_offsets(vec![2], 3);
    }

    #[test]
    fn no_model_utf8_fallback() {
        let thai = "ภาษาไทย".as_bytes();
        assert_eq!(
            PotentiallyIllFormedUtf8::segment_complex_run(
                ComplexPayloadsBorrowed::new(),
                &Utf8CharIndices::new(thai),
                0,
                thai.len()
            ),
            [thai.len()]
        );

        let mut malformed = thai.to_vec();
        malformed.push(0xFF);
        malformed.extend_from_slice(thai);
        assert_eq!(
            PotentiallyIllFormedUtf8::segment_complex_run(
                ComplexPayloadsBorrowed::new(),
                &Utf8CharIndices::new(&malformed),
                0,
                malformed.len()
            ),
            [thai.len(), thai.len() + 1, malformed.len()]
        );
    }
}
