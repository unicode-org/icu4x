// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Forward-streaming collation element iteration and string search matching.

#![cfg_attr(not(feature = "unstable"), allow(dead_code))]

use crate::comparison::{CollatorBorrowed, NormTrie};
#[cfg(feature = "unstable")]
use crate::elements::{CASE_MASK, TERTIARY_MASK};
use crate::elements::{CollationElement, CollationElements, NO_CE};
#[cfg(feature = "unstable")]
use crate::options::{CollatorOptions, Strength};
#[cfg(feature = "unstable")]
use crate::provider::{
    CollationDiacriticsV1, CollationJamoV1, CollationRootV2, CollationSearchV1,
    CollationSpecialPrimariesV1,
};
#[cfg(feature = "unstable")]
use crate::{Collator, CollatorPreferences};
#[cfg(feature = "unstable")]
use alloc::collections::VecDeque;
use core::iter::FusedIterator;
#[cfg(feature = "unstable")]
use core::ops::Range;
#[cfg(all(any(test, feature = "unstable"), feature = "latin1"))]
use icu_collections::codepointtrie::iter::Latin1CharsWithTrie;
use icu_collections::codepointtrie::iter::WithTrie;
#[cfg(any(test, feature = "unstable"))]
use icu_collections::codepointtrie::iter::{
    CharsWithTrieDefaultForAscii, Utf8CharsWithTrieDefaultForAscii, Utf16CharsWithTrie,
};
#[cfg(feature = "unstable")]
use icu_normalizer::provider::{NormalizerNfdDataV1, NormalizerNfdTablesV1};
#[cfg(feature = "unstable")]
use icu_properties::{
    CodePointMapData, CodePointMapDataBorrowed, props::GraphemeClusterBreak,
    provider::PropertyEnumGraphemeClusterBreakV1,
};
#[cfg(feature = "unstable")]
use icu_provider::prelude::*;
#[cfg(feature = "unstable")]
use smallvec::SmallVec;

use crate::spans::{RemainingLen, SourceSpan, SpanStream, TrackSpans};

/// Forward-streaming iterator yielding `(CollationElement, SourceSpan)` pairs
/// over any slice-backed `WithTrie` character stream.
///
/// Each emitted `SourceSpan` gives the half-open byte or code-unit range in the
/// source slice corresponding to that collation element, partitioning `0..len`
/// without gaps across contractions, expansions, Hangul syllables, numeric runs,
/// and reordered combining marks.
pub(crate) struct SearchCollationElements<'data, I>
where
    I: Iterator<Item = (char, u32)> + WithTrie<'data, NormTrie<'data>, u32> + RemainingLen,
{
    elements: CollationElements<'data, SpanStream<I>, NormTrie<'data>, TrackSpans>,
}

impl<'data, I> SearchCollationElements<'data, I>
where
    I: Iterator<Item = (char, u32)> + WithTrie<'data, NormTrie<'data>, u32> + RemainingLen,
{
    /// Creates a forward-streaming search collation element iterator from a
    /// slice-backed `WithTrie` iterator carrying `collator.norm_trie()`.
    #[inline(always)]
    pub(crate) fn new(collator: &CollatorBorrowed<'data>, iter: I) -> Self {
        let mut ret = Self {
            elements: collator.collation_elements_with_spans(SpanStream::new(iter)),
        };
        // Initialize in place so `upcoming` does not move after population.
        ret.elements.init();
        ret
    }
}

impl<'data, I> core::fmt::Debug for SearchCollationElements<'data, I>
where
    I: Iterator<Item = (char, u32)> + WithTrie<'data, NormTrie<'data>, u32> + RemainingLen,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SearchCollationElements")
            .finish_non_exhaustive()
    }
}

impl<'data, I> Iterator for SearchCollationElements<'data, I>
where
    I: Iterator<Item = (char, u32)> + WithTrie<'data, NormTrie<'data>, u32> + RemainingLen,
{
    type Item = (CollationElement, SourceSpan);

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        let (ce, span) = self.elements.next();
        if ce == NO_CE { None } else { Some((ce, span)) }
    }
}

impl<'data, I> FusedIterator for SearchCollationElements<'data, I> where
    I: Iterator<Item = (char, u32)> + WithTrie<'data, NormTrie<'data>, u32> + RemainingLen
{
}

impl<'data> CollatorBorrowed<'data> {
    /// Streams `(CollationElement, SourceSpan)` pairs forward over a UTF-8 `&str`.
    #[cfg(test)]
    #[inline(always)]
    pub(crate) fn search_elements<'s>(
        &self,
        s: &'s str,
    ) -> SearchCollationElements<'data, CharsWithTrieDefaultForAscii<'s, 'data, NormTrie<'data>, u32>>
    {
        self.search_elements_iter(CharsWithTrieDefaultForAscii::new(s, self.norm_trie()))
    }

    /// Streams `(CollationElement, SourceSpan)` pairs forward over potentially ill-formed UTF-8.
    #[cfg(test)]
    #[inline(always)]
    pub(crate) fn search_elements_utf8<'s>(
        &self,
        slice: &'s [u8],
    ) -> SearchCollationElements<
        'data,
        Utf8CharsWithTrieDefaultForAscii<'s, 'data, NormTrie<'data>, u32>,
    > {
        self.search_elements_iter(Utf8CharsWithTrieDefaultForAscii::new(
            slice,
            self.norm_trie(),
        ))
    }

    /// Streams `(CollationElement, SourceSpan)` pairs forward over potentially ill-formed UTF-16.
    #[cfg(test)]
    #[inline(always)]
    pub(crate) fn search_elements_utf16<'s>(
        &self,
        slice: &'s [u16],
    ) -> SearchCollationElements<'data, Utf16CharsWithTrie<'s, 'data, NormTrie<'data>, u32>> {
        self.search_elements_iter(Utf16CharsWithTrie::new(slice, self.norm_trie()))
    }

    /// Streams `(CollationElement, SourceSpan)` pairs forward over a Latin-1 byte slice.
    #[cfg(all(test, feature = "latin1"))]
    #[inline(always)]
    pub(crate) fn search_elements_latin1<'s>(
        &self,
        slice: &'s [u8],
    ) -> SearchCollationElements<'data, Latin1CharsWithTrie<'s, 'data, NormTrie<'data>, u32>> {
        self.search_elements_iter(Latin1CharsWithTrie::new(slice, self.norm_trie()))
    }

    /// Streams `(CollationElement, SourceSpan)` pairs forward over any `SpanStream`-compatible iterator.
    #[inline(always)]
    pub(crate) fn search_elements_iter<I>(&self, iter: I) -> SearchCollationElements<'data, I>
    where
        I: Iterator<Item = (char, u32)> + WithTrie<'data, NormTrie<'data>, u32> + RemainingLen,
    {
        SearchCollationElements::new(self, iter)
    }
}

#[cfg(feature = "unstable")]
const COMMON_WEIGHT16: u16 = 0x0500;

/// Element comparison mode for collation-based string search.
///
/// ✨ *Enabled with the `unstable` Cargo feature.*
#[cfg(feature = "unstable")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum ElementComparison {
    /// Standard UCA / ICU4C search comparison: target and pattern weights must
    /// match at all levels up to the collator's resolved strength.
    #[default]
    Standard,
    /// Asymmetric comparison ([UTS #10 §8.2](https://www.unicode.org/reports/tr10/#Searching),
    /// corresponding to ICU `USEARCH_PATTERN_BASE_WEIGHT_IS_WILDCARD`).
    ///
    /// Pattern base secondary/tertiary weights (`COMMON_WEIGHT16`) act as
    /// wildcards matching any target secondary/tertiary weight, and primary-ignorable
    /// combining marks in the target are skipped unless matched by the pattern.
    PatternBaseWeightIsWildcard,
}

/// Options controlling collation string search behavior.
///
/// ✨ *Enabled with the `unstable` Cargo feature.*
#[cfg(feature = "unstable")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct SearchOptions {
    /// Whether overlapping matches may be returned when iterating over all matches.
    pub overlap: bool,
    /// How collation elements are compared between the pattern and haystack.
    pub comparison: ElementComparison,
}

/// Owned locale-sensitive collation searcher with grapheme boundary data.
///
/// ✨ *Enabled with the `unstable` Cargo feature.*
#[cfg(feature = "unstable")]
#[derive(Debug)]
pub struct CollatorSearch {
    collator: Collator,
    gcb: CodePointMapData<GraphemeClusterBreak>,
    options: SearchOptions,
}

/// Borrowed locale-sensitive collation searcher for compiling patterns and searching text.
///
/// ✨ *Enabled with the `unstable` Cargo feature.*
#[cfg(feature = "unstable")]
#[derive(Debug)]
pub struct CollatorSearchBorrowed<'data> {
    collator: CollatorBorrowed<'data>,
    gcb: CodePointMapDataBorrowed<'data, GraphemeClusterBreak>,
    options: SearchOptions,
}

#[cfg(feature = "unstable")]
impl Clone for CollatorSearchBorrowed<'_> {
    fn clone(&self) -> Self {
        Self {
            collator: self.collator.copy_borrowed(),
            gcb: self.gcb,
            options: self.options,
        }
    }
}

#[cfg(feature = "unstable")]
impl CollatorSearch {
    /// Creates a [`CollatorSearchBorrowed`] for the given locale and options from compiled data.
    ///
    /// This uses search collation data (`CollationSearchV1`). Any `collation_type`
    /// preference in `prefs` is ignored.
    ///
    /// ✨ *Enabled with the `unstable` and `compiled_data` Cargo features.*
    #[cfg(feature = "compiled_data")]
    pub fn try_new(
        prefs: CollatorPreferences,
        collator_options: CollatorOptions,
        search_options: SearchOptions,
    ) -> Result<CollatorSearchBorrowed<'static>, DataError> {
        CollatorSearchBorrowed::try_new(prefs, collator_options, search_options)
    }

    /// Creates a [`CollatorSearch`] for the given locale and options from a buffer provider.
    ///
    /// ✨ *Enabled with the `unstable` and `serde` Cargo features.*
    #[cfg(feature = "serde")]
    #[doc = icu_provider::gen_buffer_unstable_docs!(BUFFER, Self::try_new)]
    pub fn try_new_with_buffer_provider(
        provider: &(impl BufferProvider + ?Sized),
        prefs: CollatorPreferences,
        collator_options: CollatorOptions,
        search_options: SearchOptions,
    ) -> Result<Self, DataError> {
        Ok(Self {
            collator: Collator::try_new_search_with_buffer_provider(
                provider,
                prefs,
                collator_options,
            )?,
            gcb: CodePointMapData::<GraphemeClusterBreak>::try_new_with_buffer_provider(provider)?,
            options: search_options,
        })
    }

    /// Creates a [`CollatorSearch`] for the given locale and options from a data provider.
    ///
    /// ✨ *Enabled with the `unstable` Cargo feature.*
    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new)]
    pub fn try_new_unstable<D>(
        provider: &D,
        prefs: CollatorPreferences,
        collator_options: CollatorOptions,
        search_options: SearchOptions,
    ) -> Result<Self, DataError>
    where
        D: DataProvider<CollationSpecialPrimariesV1>
            + DataProvider<CollationRootV2>
            + DataProvider<CollationSearchV1>
            + DataProvider<CollationDiacriticsV1>
            + DataProvider<CollationJamoV1>
            + DataProvider<NormalizerNfdDataV1>
            + DataProvider<NormalizerNfdTablesV1>
            + DataProvider<PropertyEnumGraphemeClusterBreakV1>
            + ?Sized,
    {
        Ok(Self {
            collator: Collator::try_new_search_unstable(provider, prefs, collator_options)?,
            gcb: CodePointMapData::<GraphemeClusterBreak>::try_new_unstable(provider)?,
            options: search_options,
        })
    }

    /// Wraps an existing [`Collator`] using compiled grapheme cluster break data.
    ///
    /// ✨ *Enabled with the `unstable` and `compiled_data` Cargo features.*
    #[cfg(feature = "compiled_data")]
    pub const fn from_collator(collator: Collator, options: SearchOptions) -> Self {
        Self {
            collator,
            gcb: CodePointMapDataBorrowed::<GraphemeClusterBreak>::new().static_to_owned(),
            options,
        }
    }

    /// Wraps an existing [`Collator`] and `GraphemeClusterBreak` property map.
    pub const fn from_collator_and_grapheme_data(
        collator: Collator,
        gcb: CodePointMapData<GraphemeClusterBreak>,
        options: SearchOptions,
    ) -> Self {
        Self {
            collator,
            gcb,
            options,
        }
    }

    /// Constructs a borrowed view of this searcher.
    pub fn as_borrowed(&self) -> CollatorSearchBorrowed<'_> {
        CollatorSearchBorrowed {
            collator: self.collator.as_borrowed(),
            gcb: self.gcb.as_borrowed(),
            options: self.options,
        }
    }
}

#[cfg(feature = "unstable")]
impl CollatorSearchBorrowed<'static> {
    /// Creates a [`CollatorSearchBorrowed`] for the given locale and options from compiled data.
    ///
    /// ✨ *Enabled with the `unstable` and `compiled_data` Cargo features.*
    #[cfg(feature = "compiled_data")]
    pub fn try_new(
        prefs: CollatorPreferences,
        collator_options: CollatorOptions,
        search_options: SearchOptions,
    ) -> Result<Self, DataError> {
        Ok(Self {
            collator: CollatorBorrowed::try_new_search(prefs, collator_options)?,
            gcb: CodePointMapData::<GraphemeClusterBreak>::new(),
            options: search_options,
        })
    }

    /// Cheaply converts a [`CollatorSearchBorrowed<'static>`] into an owned [`CollatorSearch`].
    pub const fn static_to_owned(self) -> CollatorSearch {
        CollatorSearch {
            collator: self.collator.static_to_owned(),
            gcb: self.gcb.static_to_owned(),
            options: self.options,
        }
    }
}

#[cfg(feature = "unstable")]
impl<'data> CollatorSearchBorrowed<'data> {
    /// Wraps an existing [`CollatorBorrowed`] using compiled grapheme cluster break data.
    ///
    /// ✨ *Enabled with the `unstable` and `compiled_data` Cargo features.*
    #[cfg(feature = "compiled_data")]
    pub const fn from_collator(collator: CollatorBorrowed<'data>, options: SearchOptions) -> Self {
        Self {
            collator,
            gcb: CodePointMapData::<GraphemeClusterBreak>::new(),
            options,
        }
    }

    /// Wraps an existing [`CollatorBorrowed`] and `GraphemeClusterBreak` property map.
    pub const fn from_collator_and_grapheme_data(
        collator: CollatorBorrowed<'data>,
        gcb: CodePointMapDataBorrowed<'data, GraphemeClusterBreak>,
        options: SearchOptions,
    ) -> Self {
        Self {
            collator,
            gcb,
            options,
        }
    }

    /// Returns a reference to the underlying [`CollatorBorrowed`].
    pub const fn collator(&self) -> &CollatorBorrowed<'data> {
        &self.collator
    }

    /// Returns the [`SearchOptions`] configured on this searcher.
    pub const fn options(&self) -> SearchOptions {
        self.options
    }

    /// Compiles a guaranteed well-formed UTF-8 pattern into a reusable [`SearchMatcher`].
    pub fn matcher(&self, pattern: &str) -> SearchMatcher<'data> {
        SearchMatcher::compile(self, pattern)
    }

    /// Compiles a potentially ill-formed UTF-8 pattern into a reusable [`SearchMatcher`].
    pub fn matcher_utf8(&self, pattern: &[u8]) -> SearchMatcher<'data> {
        SearchMatcher::compile(self, pattern)
    }

    /// Compiles a potentially ill-formed UTF-16 pattern into a reusable [`SearchMatcher`].
    pub fn matcher_utf16(&self, pattern: &[u16]) -> SearchMatcher<'data> {
        SearchMatcher::compile(self, pattern)
    }

    /// Compiles a Latin-1 byte slice pattern into a reusable [`SearchMatcher`].
    #[cfg(feature = "latin1")]
    pub fn matcher_latin1(&self, pattern: &[u8]) -> SearchMatcher<'data> {
        SearchMatcher::compile(self, Latin1Slice(pattern))
    }
}

#[cfg(feature = "unstable")]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct ProcessedCE {
    primary: u32,
    secondary: u16,
    tertiary: u16,
    quaternary: u32,
}

#[cfg(feature = "unstable")]
#[derive(Copy, Clone, PartialEq, Eq)]
enum CeCmp {
    Match,
    NoMatch,
    SkipTarg,
}

#[cfg(feature = "unstable")]
impl ProcessedCE {
    #[inline(always)]
    fn from_raw(
        ce: CollationElement,
        strength: Strength,
        case_level: bool,
        tertiary_mask: u16,
        variable_top: u32,
        shifted_prev: &mut bool,
    ) -> Option<Self> {
        let p = ce.primary();
        if variable_top > 0 {
            if (p != 0 && p < variable_top) || (*shifted_prev && p == 0) {
                if p == 0 {
                    return None;
                }
                *shifted_prev = true;
                if strength >= Strength::Quaternary {
                    // Store shifted primary in `primary` too so primary != 0 and
                    // `PatternBaseWeightIsWildcard` does not treat shifted variables as marks.
                    return Some(Self {
                        primary: p,
                        secondary: 0,
                        tertiary: 0,
                        quaternary: p,
                    });
                }
                return None;
            }
            *shifted_prev = false;
        }

        let mut s = 0u16;
        let mut t = 0u16;
        match strength {
            Strength::Primary => {
                if case_level && p != 0 {
                    t = ce.non_primary().case() | COMMON_WEIGHT16;
                }
            }
            Strength::Secondary => {
                s = ce.secondary();
                if case_level && s != 0 {
                    t = ce.non_primary().case() | COMMON_WEIGHT16;
                }
            }
            _ => {
                s = ce.secondary();
                let mask = if case_level && s != 0 {
                    CASE_MASK | TERTIARY_MASK
                } else {
                    tertiary_mask
                };
                t = ce.non_primary().tertiary_case_quarternary(mask);
            }
        }

        let q = if strength >= Strength::Quaternary && !ce.tertiary_ignorable() {
            ce.quaternary()
        } else {
            0
        };

        if p == 0 && s == 0 && t == 0 && q == 0 {
            None
        } else {
            Some(Self {
                primary: p,
                secondary: s,
                tertiary: t,
                quaternary: q,
            })
        }
    }
}

#[cfg(feature = "unstable")]
#[inline(always)]
fn compare_pce(targ: ProcessedCE, pat: ProcessedCE, cmp_mode: ElementComparison) -> CeCmp {
    if targ == pat {
        return CeCmp::Match;
    }
    if cmp_mode == ElementComparison::Standard {
        return CeCmp::NoMatch;
    }
    if targ.primary != pat.primary {
        return if targ.primary == 0 {
            CeCmp::SkipTarg
        } else {
            CeCmp::NoMatch
        };
    }
    if targ.secondary != pat.secondary {
        if targ.secondary == 0 {
            return CeCmp::SkipTarg;
        }
        return if pat.secondary == COMMON_WEIGHT16 {
            CeCmp::Match
        } else {
            CeCmp::NoMatch
        };
    }
    if targ.tertiary != pat.tertiary && pat.tertiary != COMMON_WEIGHT16 {
        return CeCmp::NoMatch;
    }
    if targ.quaternary != pat.quaternary {
        return CeCmp::NoMatch;
    }
    CeCmp::Match
}

#[cfg(feature = "unstable")]
#[inline]
fn is_grapheme_boundary_pair(
    prev: char,
    curr: char,
    gcb: CodePointMapDataBorrowed<'_, GraphemeClusterBreak>,
) -> bool {
    if prev < '\u{0300}' && curr < '\u{0300}' {
        return !(prev == '\r' && curr == '\n');
    }
    let p = gcb.get(prev);
    let c = gcb.get(curr);
    if p == GraphemeClusterBreak::CR && c == GraphemeClusterBreak::LF {
        return false;
    }
    if matches!(
        p,
        GraphemeClusterBreak::Control | GraphemeClusterBreak::CR | GraphemeClusterBreak::LF
    ) || matches!(
        c,
        GraphemeClusterBreak::Control | GraphemeClusterBreak::CR | GraphemeClusterBreak::LF
    ) {
        return true;
    }
    // Hangul Jamo syllables (UAX #29 GB6, GB7, GB8)
    if p == GraphemeClusterBreak::L
        && matches!(
            c,
            GraphemeClusterBreak::L
                | GraphemeClusterBreak::V
                | GraphemeClusterBreak::LV
                | GraphemeClusterBreak::LVT
        )
    {
        return false;
    }
    if matches!(p, GraphemeClusterBreak::LV | GraphemeClusterBreak::V)
        && matches!(c, GraphemeClusterBreak::V | GraphemeClusterBreak::T)
    {
        return false;
    }
    if matches!(p, GraphemeClusterBreak::LVT | GraphemeClusterBreak::T)
        && c == GraphemeClusterBreak::T
    {
        return false;
    }
    !matches!(
        c,
        GraphemeClusterBreak::Extend
            | GraphemeClusterBreak::ZWJ
            | GraphemeClusterBreak::SpacingMark
    ) && p != GraphemeClusterBreak::Prepend
}

#[cfg(feature = "unstable")]
trait SearchSlice<'h>: Copy {
    type CharWithTrie<'data>: Iterator<Item = (char, u32)>
        + WithTrie<'data, NormTrie<'data>, u32>
        + RemainingLen
    where
        Self: 'h;

    fn len(self) -> usize;
    fn slice_from_to(self, start: usize, end: usize) -> Self;
    fn to_chars_with_trie<'data>(self, trie: &'data NormTrie<'data>) -> Self::CharWithTrie<'data>;
    fn decode_fwd(self, idx: usize) -> Option<(char, usize)>;
    fn decode_bwd(self, idx: usize) -> Option<(char, usize)>;

    #[inline]
    fn is_grapheme_boundary(
        self,
        idx: usize,
        gcb: CodePointMapDataBorrowed<'_, GraphemeClusterBreak>,
    ) -> bool {
        if idx == 0 || idx >= self.len() {
            return true;
        }
        let Some((prev, _)) = self.decode_bwd(idx) else {
            return true;
        };
        let Some((curr, _)) = self.decode_fwd(idx) else {
            return true;
        };
        is_grapheme_boundary_pair(prev, curr, gcb)
    }

    #[inline]
    fn next_grapheme_boundary_after(
        self,
        start_idx: usize,
        gcb: CodePointMapDataBorrowed<'_, GraphemeClusterBreak>,
    ) -> usize {
        let len = self.len();
        if start_idx >= len {
            return len;
        }
        let Some((mut prev, first_len)) = self.decode_fwd(start_idx) else {
            return len;
        };
        let mut idx = start_idx + first_len;
        while let Some((curr, clen)) = self.decode_fwd(idx) {
            if is_grapheme_boundary_pair(prev, curr, gcb) {
                break;
            }
            prev = curr;
            idx += clen;
        }
        idx
    }
}

#[cfg(feature = "unstable")]
impl<'h> SearchSlice<'h> for &'h str {
    type CharWithTrie<'data> = CharsWithTrieDefaultForAscii<'h, 'data, NormTrie<'data>, u32>;

    #[inline(always)]
    fn len(self) -> usize {
        str::len(self)
    }

    #[inline(always)]
    fn slice_from_to(self, start: usize, end: usize) -> Self {
        self.get(start..end).unwrap_or_default()
    }

    #[inline(always)]
    fn to_chars_with_trie<'data>(self, trie: &'data NormTrie<'data>) -> Self::CharWithTrie<'data> {
        CharsWithTrieDefaultForAscii::new(self, trie)
    }

    #[inline]
    fn decode_fwd(self, idx: usize) -> Option<(char, usize)> {
        let tail = self.get(idx..)?;
        let c = tail.chars().next()?;
        Some((c, c.len_utf8()))
    }

    #[inline]
    fn decode_bwd(self, idx: usize) -> Option<(char, usize)> {
        let head = self.get(..idx)?;
        let c = head.chars().next_back()?;
        Some((c, c.len_utf8()))
    }
}

#[cfg(feature = "unstable")]
impl<'h> SearchSlice<'h> for &'h [u8] {
    type CharWithTrie<'data> = Utf8CharsWithTrieDefaultForAscii<'h, 'data, NormTrie<'data>, u32>;

    #[inline(always)]
    fn len(self) -> usize {
        <[u8]>::len(self)
    }

    #[inline(always)]
    fn slice_from_to(self, start: usize, end: usize) -> Self {
        self.get(start..end).unwrap_or_default()
    }

    #[inline(always)]
    fn to_chars_with_trie<'data>(self, trie: &'data NormTrie<'data>) -> Self::CharWithTrie<'data> {
        Utf8CharsWithTrieDefaultForAscii::new(self, trie)
    }

    #[inline]
    fn decode_fwd(self, idx: usize) -> Option<(char, usize)> {
        let tail = self.get(idx..)?;
        let first = *tail.first()?;
        if first < 0x80 {
            return Some((char::from(first), 1));
        }
        let chunk = tail.utf8_chunks().next()?;
        if let Some(c) = chunk.valid().chars().next() {
            Some((c, c.len_utf8()))
        } else {
            Some((char::REPLACEMENT_CHARACTER, chunk.invalid().len()))
        }
    }

    #[inline]
    fn decode_bwd(self, idx: usize) -> Option<(char, usize)> {
        let prefix = self.get(..idx)?;
        let &last = prefix.last()?;
        if last < 0x80 {
            return Some((char::from(last), 1));
        }
        let lookback = prefix.len().min(7);
        let tail = prefix.get(prefix.len() - lookback..)?;
        let mut last_item = None;
        for chunk in tail.utf8_chunks() {
            if let Some(c) = chunk.valid().chars().next_back() {
                last_item = Some((c, c.len_utf8()));
            }
            if !chunk.invalid().is_empty() {
                last_item = Some((char::REPLACEMENT_CHARACTER, chunk.invalid().len()));
            }
        }
        last_item
    }
}

#[cfg(feature = "unstable")]
impl<'h> SearchSlice<'h> for &'h [u16] {
    type CharWithTrie<'data> = Utf16CharsWithTrie<'h, 'data, NormTrie<'data>, u32>;

    #[inline(always)]
    fn len(self) -> usize {
        <[u16]>::len(self)
    }

    #[inline(always)]
    fn slice_from_to(self, start: usize, end: usize) -> Self {
        self.get(start..end).unwrap_or_default()
    }

    #[inline(always)]
    fn to_chars_with_trie<'data>(self, trie: &'data NormTrie<'data>) -> Self::CharWithTrie<'data> {
        Utf16CharsWithTrie::new(self, trie)
    }

    #[inline]
    fn decode_fwd(self, idx: usize) -> Option<(char, usize)> {
        let &u = self.get(idx)?;
        if (u & 0xF800) != 0xD800 {
            return Some((
                char::from_u32(u32::from(u)).unwrap_or(char::REPLACEMENT_CHARACTER),
                1,
            ));
        }
        if (0xD800..=0xDBFF).contains(&u)
            && let Some(&low) = self.get(idx + 1)
            && (0xDC00..=0xDFFF).contains(&low)
        {
            let cp = 0x10000 + ((u32::from(u) - 0xD800) << 10) + (u32::from(low) - 0xDC00);
            return Some((char::from_u32(cp).unwrap_or(char::REPLACEMENT_CHARACTER), 2));
        }
        Some((char::REPLACEMENT_CHARACTER, 1))
    }

    #[inline]
    fn decode_bwd(self, idx: usize) -> Option<(char, usize)> {
        let i = idx.checked_sub(1)?;
        let &u = self.get(i)?;
        if (u & 0xF800) != 0xD800 {
            return Some((
                char::from_u32(u32::from(u)).unwrap_or(char::REPLACEMENT_CHARACTER),
                1,
            ));
        }
        if (0xDC00..=0xDFFF).contains(&u)
            && let Some(high_idx) = i.checked_sub(1)
            && let Some(&high) = self.get(high_idx)
            && (0xD800..=0xDBFF).contains(&high)
        {
            let cp = 0x10000 + ((u32::from(high) - 0xD800) << 10) + (u32::from(u) - 0xDC00);
            return Some((char::from_u32(cp).unwrap_or(char::REPLACEMENT_CHARACTER), 2));
        }
        Some((char::REPLACEMENT_CHARACTER, 1))
    }
}

#[cfg(all(feature = "unstable", feature = "latin1"))]
#[derive(Copy, Clone)]
struct Latin1Slice<'h>(&'h [u8]);

#[cfg(all(feature = "unstable", feature = "latin1"))]
impl<'h> SearchSlice<'h> for Latin1Slice<'h> {
    type CharWithTrie<'data> = Latin1CharsWithTrie<'h, 'data, NormTrie<'data>, u32>;

    #[inline(always)]
    fn len(self) -> usize {
        self.0.len()
    }

    #[inline(always)]
    fn slice_from_to(self, start: usize, end: usize) -> Self {
        Self(self.0.get(start..end).unwrap_or_default())
    }

    #[inline(always)]
    fn to_chars_with_trie<'data>(self, trie: &'data NormTrie<'data>) -> Self::CharWithTrie<'data> {
        Latin1CharsWithTrie::new(self.0, trie)
    }

    #[inline(always)]
    fn decode_fwd(self, idx: usize) -> Option<(char, usize)> {
        self.0.get(idx).map(|&b| (char::from(b), 1))
    }

    #[inline(always)]
    fn decode_bwd(self, idx: usize) -> Option<(char, usize)> {
        idx.checked_sub(1)
            .and_then(|i| self.0.get(i))
            .map(|&b| (char::from(b), 1))
    }
}

/// Precompiled search pattern tied to a [`CollatorSearchBorrowed`] configuration.
///
/// A single `SearchMatcher` can search haystacks across UTF-8 (`&str` or `&[u8]`),
/// UTF-16 (`&[u16]`), and (with the `latin1` feature) Latin-1 (`&[u8]`), regardless
/// of which encoding was used to construct it.
///
/// ✨ *Enabled with the `unstable` Cargo feature.*
#[cfg(feature = "unstable")]
#[derive(Debug)]
pub struct SearchMatcher<'data> {
    collator: CollatorBorrowed<'data>,
    gcb: CodePointMapDataBorrowed<'data, GraphemeClusterBreak>,
    options: SearchOptions,
    strength: Strength,
    case_level: bool,
    tertiary_mask: u16,
    variable_top: u32,
    pat_pces: SmallVec<[ProcessedCE; 32]>,
    pat_nfd: SmallVec<[char; 32]>,
}

#[cfg(feature = "unstable")]
impl Clone for SearchMatcher<'_> {
    fn clone(&self) -> Self {
        Self {
            collator: self.collator.copy_borrowed(),
            gcb: self.gcb,
            options: self.options,
            strength: self.strength,
            case_level: self.case_level,
            tertiary_mask: self.tertiary_mask,
            variable_top: self.variable_top,
            pat_pces: self.pat_pces.clone(),
            pat_nfd: self.pat_nfd.clone(),
        }
    }
}

#[cfg(feature = "unstable")]
impl<'data> SearchMatcher<'data> {
    fn compile<'p, S: SearchSlice<'p> + 'p>(
        searcher: &CollatorSearchBorrowed<'data>,
        pattern: S,
    ) -> Self {
        let collator = searcher.collator.copy_borrowed();
        let bitfield = collator.options_bitfield();
        let strength = bitfield.strength();
        let case_level = bitfield.case_level();
        let tertiary_mask = bitfield.tertiary_mask().unwrap_or(0);
        let variable_top = collator.variable_top();

        let mut pat_pces = SmallVec::new();
        let mut pat_nfd = SmallVec::new();

        if pattern.len() > 0 {
            let norm_trie = collator.norm_trie();
            let mut elems = collator.search_elements_iter(pattern.to_chars_with_trie(norm_trie));
            let mut shifted_prev = false;
            for (ce, _) in &mut elems {
                if let Some(pce) = ProcessedCE::from_raw(
                    ce,
                    strength,
                    case_level,
                    tertiary_mask,
                    variable_top,
                    &mut shifted_prev,
                ) {
                    pat_pces.push(pce);
                }
            }
            if !pat_pces.is_empty() && strength == Strength::Identical {
                pat_nfd.extend(icu_normalizer::new_decomposition(
                    pattern.to_chars_with_trie(norm_trie),
                    collator.tables(),
                ));
            }
        }

        Self {
            collator,
            gcb: searcher.gcb,
            options: searcher.options,
            strength,
            case_level,
            tertiary_mask,
            variable_top,
            pat_pces,
            pat_nfd,
        }
    }

    #[inline(always)]
    fn process_target_ce(
        &self,
        ce: CollationElement,
        shifted_prev: &mut bool,
    ) -> Option<ProcessedCE> {
        ProcessedCE::from_raw(
            ce,
            self.strength,
            self.case_level,
            self.tertiary_mask,
            self.variable_top,
            shifted_prev,
        )
    }

    /// Returns the UTF-8 byte range of the first match in `haystack`.
    pub fn find(&self, haystack: &str) -> Option<Range<usize>> {
        self.find_iter(haystack).next()
    }

    /// Returns the byte range of the first match in potentially ill-formed UTF-8 `haystack`.
    pub fn find_utf8(&self, haystack: &[u8]) -> Option<Range<usize>> {
        self.find_utf8_iter(haystack).next()
    }

    /// Returns the UTF-16 code-unit range of the first match in potentially ill-formed UTF-16 `haystack`.
    pub fn find_utf16(&self, haystack: &[u16]) -> Option<Range<usize>> {
        self.find_utf16_iter(haystack).next()
    }

    /// Returns the byte range of the first match in Latin-1 `haystack`.
    #[cfg(feature = "latin1")]
    pub fn find_latin1(&self, haystack: &[u8]) -> Option<Range<usize>> {
        self.find_latin1_iter(haystack).next()
    }

    /// Returns a forward-streaming iterator yielding match byte ranges in `haystack`.
    pub fn find_iter<'m, 'h>(&'m self, haystack: &'h str) -> SearchMatches<'m, 'data, 'h> {
        SearchMatches {
            kind: SearchMatchesKind::Str(SearchMatchesInner::new(self, haystack)),
        }
    }

    /// Returns a forward-streaming iterator yielding match byte ranges in potentially ill-formed UTF-8 `haystack`.
    pub fn find_utf8_iter<'m, 'h>(&'m self, haystack: &'h [u8]) -> SearchMatches<'m, 'data, 'h> {
        SearchMatches {
            kind: SearchMatchesKind::Utf8(SearchMatchesInner::new(self, haystack)),
        }
    }

    /// Returns a forward-streaming iterator yielding match code-unit ranges in potentially ill-formed UTF-16 `haystack`.
    pub fn find_utf16_iter<'m, 'h>(&'m self, haystack: &'h [u16]) -> SearchMatches<'m, 'data, 'h> {
        SearchMatches {
            kind: SearchMatchesKind::Utf16(SearchMatchesInner::new(self, haystack)),
        }
    }

    /// Returns a forward-streaming iterator yielding match byte ranges in Latin-1 `haystack`.
    #[cfg(feature = "latin1")]
    pub fn find_latin1_iter<'m, 'h>(&'m self, haystack: &'h [u8]) -> SearchMatches<'m, 'data, 'h> {
        SearchMatches {
            kind: SearchMatchesKind::Latin1(SearchMatchesInner::new(self, Latin1Slice(haystack))),
        }
    }
}

#[cfg(feature = "unstable")]
#[derive(Copy, Clone, Debug)]
struct TargetElement {
    pce: ProcessedCE,
    span: SourceSpan,
}

#[cfg(feature = "unstable")]
struct SearchMatchesInner<'m, 'data, S, I>
where
    I: Iterator<Item = (char, u32)> + WithTrie<'data, NormTrie<'data>, u32> + RemainingLen,
{
    matcher: &'m SearchMatcher<'data>,
    haystack: S,
    elems: SearchCollationElements<'data, I>,
    buf: VecDeque<TargetElement>,
    shifted_prev: bool,
    exhausted: bool,
}

#[cfg(feature = "unstable")]
impl<'m, 'data, 'h, S: SearchSlice<'h> + 'h>
    SearchMatchesInner<'m, 'data, S, S::CharWithTrie<'data>>
{
    fn new(matcher: &'m SearchMatcher<'data>, haystack: S) -> Self {
        let elems = matcher
            .collator
            .search_elements_iter(haystack.to_chars_with_trie(matcher.collator.norm_trie()));
        let empty = matcher.pat_pces.is_empty() || haystack.len() == 0;
        Self {
            matcher,
            haystack,
            elems,
            buf: VecDeque::new(),
            shifted_prev: false,
            exhausted: empty,
        }
    }

    #[inline]
    fn fetch(&mut self, idx: usize) -> Option<TargetElement> {
        while self.buf.len() <= idx && !self.exhausted {
            match self.elems.next() {
                Some((ce, span)) => {
                    if let Some(pce) = self.matcher.process_target_ce(ce, &mut self.shifted_prev) {
                        self.buf.push_back(TargetElement { pce, span });
                    }
                }
                None => {
                    self.exhausted = true;
                }
            }
        }
        self.buf.get(idx).copied()
    }

    fn next_match(&mut self) -> Option<Range<usize>> {
        if self.matcher.pat_pces.is_empty() {
            return None;
        }
        let haystack_len = self.haystack.len();

        loop {
            let first = self.fetch(0)?;
            let mut matched = true;
            let mut consumed = 0usize;
            let mut last_pat = None;
            let mut hit_eof = false;

            for &pat_ce in &self.matcher.pat_pces {
                last_pat = Some(pat_ce);
                loop {
                    let Some(targ) = self.fetch(consumed) else {
                        matched = false;
                        hit_eof = true;
                        break;
                    };
                    consumed += 1;
                    match compare_pce(targ.pce, pat_ce, self.matcher.options.comparison) {
                        CeCmp::Match => break,
                        CeCmp::SkipTarg => continue,
                        CeCmp::NoMatch => {
                            matched = false;
                            break;
                        }
                    }
                }
                if !matched {
                    break;
                }
            }

            if !matched {
                if hit_eof {
                    self.buf.clear();
                    self.exhausted = true;
                    return None;
                }
                self.buf.pop_front();
                continue;
            }

            let last_pat = last_pat?;
            let Some(last_cei) = consumed.checked_sub(1).and_then(|i| self.fetch(i)) else {
                self.buf.pop_front();
                continue;
            };

            let m_start = first.span.start;
            let min_limit = last_cei.span.start;
            let last_high = last_cei.span.end;

            // Reject matches starting on continuation CEs or mid-grapheme-cluster.
            if first.span.is_empty()
                || !self
                    .haystack
                    .is_grapheme_boundary(m_start, self.matcher.gcb)
            {
                self.buf.pop_front();
                continue;
            }

            let mut next_cei: Option<TargetElement> = None;
            let mut max_limit = haystack_len;
            if self.matcher.options.comparison == ElementComparison::Standard {
                if let Some(nxt) = self.fetch(consumed) {
                    max_limit = nxt.span.start;
                    if nxt.span.is_empty() {
                        self.buf.pop_front();
                        continue;
                    }
                    next_cei = Some(nxt);
                }
            } else {
                let mut extra = consumed;
                let mut ok = true;
                loop {
                    let Some(nxt) = self.fetch(extra) else {
                        max_limit = haystack_len;
                        break;
                    };
                    max_limit = nxt.span.start;
                    if nxt.pce.primary == 0 {
                        if compare_pce(nxt.pce, last_pat, self.matcher.options.comparison)
                            != CeCmp::SkipTarg
                        {
                            ok = false;
                            break;
                        }
                        extra += 1;
                    } else if nxt.span.is_empty() {
                        ok = false;
                        break;
                    } else {
                        next_cei = Some(nxt);
                        break;
                    }
                }
                if !ok {
                    self.buf.pop_front();
                    continue;
                }
            }

            let allow_midcluster = if max_limit < haystack_len
                && let Some(nxt) = next_cei
                && nxt.pce.primary != 0
                && max_limit >= last_high
                && nxt.span.end > max_limit
                && let Some((c_at, _)) = self.haystack.decode_fwd(max_limit)
            {
                self.matcher.collator.nfd_has_boundary_before(c_at)
            } else {
                false
            };

            let mut m_limit = max_limit;
            if min_limit < max_limit {
                if min_limit == last_high
                    && self
                        .haystack
                        .is_grapheme_boundary(min_limit, self.matcher.gcb)
                {
                    m_limit = min_limit;
                } else {
                    let nba = self
                        .haystack
                        .next_grapheme_boundary_after(min_limit, self.matcher.gcb);
                    if nba >= last_high && (!allow_midcluster || nba < max_limit) {
                        m_limit = nba;
                    }
                }
            }

            if !allow_midcluster
                && (m_limit > max_limit
                    || !self
                        .haystack
                        .is_grapheme_boundary(m_limit, self.matcher.gcb))
            {
                self.buf.pop_front();
                continue;
            }

            if self.matcher.strength == Strength::Identical {
                let matched_slice = self.haystack.slice_from_to(m_start, m_limit);
                let hay_nfd = icu_normalizer::new_decomposition(
                    matched_slice.to_chars_with_trie(self.matcher.collator.norm_trie()),
                    self.matcher.collator.tables(),
                );
                if !hay_nfd.eq(self.matcher.pat_nfd.iter().copied()) {
                    self.buf.pop_front();
                    continue;
                }
            }

            if self.matcher.options.overlap || m_start == m_limit {
                while self.buf.front().is_some_and(|el| el.span.start <= m_start) {
                    self.buf.pop_front();
                }
            } else {
                while self.buf.front().is_some_and(|el| el.span.start < m_limit) {
                    self.buf.pop_front();
                }
            }

            return Some(m_start..m_limit);
        }
    }
}

#[cfg(feature = "unstable")]
enum SearchMatchesKind<'m, 'data, 'h> {
    Str(
        SearchMatchesInner<
            'm,
            'data,
            &'h str,
            CharsWithTrieDefaultForAscii<'h, 'data, NormTrie<'data>, u32>,
        >,
    ),
    Utf8(
        SearchMatchesInner<
            'm,
            'data,
            &'h [u8],
            Utf8CharsWithTrieDefaultForAscii<'h, 'data, NormTrie<'data>, u32>,
        >,
    ),
    Utf16(
        SearchMatchesInner<
            'm,
            'data,
            &'h [u16],
            Utf16CharsWithTrie<'h, 'data, NormTrie<'data>, u32>,
        >,
    ),
    #[cfg(feature = "latin1")]
    Latin1(
        SearchMatchesInner<
            'm,
            'data,
            Latin1Slice<'h>,
            Latin1CharsWithTrie<'h, 'data, NormTrie<'data>, u32>,
        >,
    ),
}

/// Forward-streaming iterator yielding collation match ranges in a haystack.
///
/// ✨ *Enabled with the `unstable` Cargo feature.*
#[cfg(feature = "unstable")]
pub struct SearchMatches<'m, 'data, 'h> {
    kind: SearchMatchesKind<'m, 'data, 'h>,
}

#[cfg(feature = "unstable")]
impl core::fmt::Debug for SearchMatches<'_, '_, '_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SearchMatches").finish_non_exhaustive()
    }
}

#[cfg(feature = "unstable")]
impl Iterator for SearchMatches<'_, '_, '_> {
    type Item = Range<usize>;

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.kind {
            SearchMatchesKind::Str(inner) => inner.next_match(),
            SearchMatchesKind::Utf8(inner) => inner.next_match(),
            SearchMatchesKind::Utf16(inner) => inner.next_match(),
            #[cfg(feature = "latin1")]
            SearchMatchesKind::Latin1(inner) => inner.next_match(),
        }
    }
}

#[cfg(feature = "unstable")]
impl FusedIterator for SearchMatches<'_, '_, '_> {}

#[cfg(all(test, feature = "compiled_data"))]
mod tests {
    use super::*;
    use crate::CollatorPreferences;
    use crate::options::CollatorOptions;
    use crate::preferences::CollationNumericOrdering;
    use crate::spans::NoSpans;
    use icu_locale_core::locale;

    fn make_collator(
        prefs: impl Into<CollatorPreferences>,
        numeric: bool,
    ) -> CollatorBorrowed<'static> {
        let mut prefs = prefs.into();
        if numeric {
            prefs.numeric_ordering = Some(CollationNumericOrdering::True);
        }
        CollatorBorrowed::try_new(prefs, CollatorOptions::default()).unwrap()
    }

    fn collect_and_verify<I>(
        mut iter: SearchCollationElements<'static, I>,
        mut baseline: CollationElements<'static, I, NormTrie<'static>, NoSpans>,
        total_len: usize,
    ) -> Vec<(CollationElement, SourceSpan)>
    where
        I: Iterator<Item = (char, u32)> + WithTrie<'static, NormTrie<'static>, u32> + RemainingLen,
    {
        baseline.init();
        let mut out = Vec::new();
        let mut prev_end = 0;

        for (ce, span) in &mut iter {
            let base_ce = baseline.next();
            assert_ne!(base_ce, NO_CE, "baseline ended early");
            assert_eq!(ce, base_ce);
            assert_eq!(span.start, prev_end, "span gap/overlap at {span:?}");
            assert!(span.end >= span.start, "backward span {span:?}");
            assert!(span.end <= total_len, "span past end {span:?}");
            prev_end = span.end;
            out.push((ce, span));
        }

        assert_eq!(baseline.next(), NO_CE, "baseline had extra CEs");
        assert_eq!(prev_end, total_len, "spans did not cover entire input");
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
        out
    }

    #[test]
    fn test_forward_str_contractions_prefixes_and_reordering() {
        let cases: &[(&str, icu_locale_core::Locale, bool)] = &[
            ("", locale!("en"), false),
            ("abc", locale!("en"), false),
            ("c'h", locale!("br"), false),
            ("cha", locale!("cs"), false),
            ("baad", locale!("da"), false),
            ("o\u{0323}\u{0308}", locale!("sv"), false),
            ("xはゞyばゞ", locale!("ja"), false),
            ("Straße", locale!("de"), false),
            ("각", locale!("en"), false),
            ("가\u{0301}", locale!("en"), false),
            ("a42b", locale!("en"), true),
            ("e\u{0301}\u{0323}", locale!("en"), false),
            ("\u{0301}\u{0323}", locale!("en"), false),
            ("i\u{0307}\u{0301}", locale!("lt"), false),
            ("a😀b", locale!("en"), false),
        ];

        for &(input, ref loc, numeric) in cases {
            let collator = make_collator(loc.clone(), numeric);
            let iter = collator.search_elements(input);
            let baseline = collator.collation_elements_with_spans(
                CharsWithTrieDefaultForAscii::new(input, collator.norm_trie()),
            );
            let items = collect_and_verify(iter, baseline, input.len());
            if input.is_empty() {
                assert!(items.is_empty());
            } else {
                assert!(!items.is_empty());
            }
        }
    }

    #[test]
    fn test_utf8_utf16_and_generic_iter() {
        let collator_cs = make_collator(locale!("cs"), false);
        let utf8 = b"a\xF0\x9Fb\x80\x80c\xCC\x81cha";
        let utf8_items = collect_and_verify(
            collator_cs.search_elements_utf8(utf8),
            collator_cs.collation_elements_with_spans(Utf8CharsWithTrieDefaultForAscii::new(
                utf8,
                collator_cs.norm_trie(),
            )),
            utf8.len(),
        );
        assert!(!utf8_items.is_empty());

        let utf16: &[u16] = &[
            u16::from(b'a'),
            0xD83D,
            0xDE00,
            0xD800,
            u16::from(b'c'),
            u16::from(b'h'),
            u16::from(b'a'),
        ];
        let utf16_items = collect_and_verify(
            collator_cs.search_elements_utf16(utf16),
            collator_cs.collation_elements_with_spans(Utf16CharsWithTrie::new(
                utf16,
                collator_cs.norm_trie(),
            )),
            utf16.len(),
        );
        assert!(!utf16_items.is_empty());

        let via_iter = collator_cs.search_elements_iter(CharsWithTrieDefaultForAscii::new(
            "chacha",
            collator_cs.norm_trie(),
        ));
        let via_str = collator_cs.search_elements("chacha");
        assert_eq!(via_iter.collect::<Vec<_>>(), via_str.collect::<Vec<_>>());
    }

    #[cfg(feature = "latin1")]
    #[test]
    fn test_latin1_search_elements() {
        let collator_fi = make_collator(locale!("fi"), false);
        let latin1: &[u8] = &[b'a', 0xE9, b'y', 0xE4];
        let items = collect_and_verify(
            collator_fi.search_elements_latin1(latin1),
            collator_fi.collation_elements_with_spans(Latin1CharsWithTrie::new(
                latin1,
                collator_fi.norm_trie(),
            )),
            latin1.len(),
        );
        assert!(!items.is_empty());
    }

    #[test]
    fn test_non_static_haystack_lifetime_and_debug() {
        let collator = make_collator(locale!("en"), false);
        let owned = String::from("e\u{0301}x");
        let iter = collator.search_elements(owned.as_str());
        assert!(format!("{iter:?}").contains("SearchCollationElements"));
        let collected: Vec<_> = iter.collect();
        assert_eq!(
            collected.iter().map(|&(_, s)| s).collect::<Vec<_>>(),
            vec![
                SourceSpan::new(0, 1),
                SourceSpan::new(1, 3),
                SourceSpan::new(3, 4),
            ]
        );
    }
}
