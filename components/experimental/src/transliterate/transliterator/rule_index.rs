// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Runtime first-character indexing for UTS #35 [`RuleGroup`](super::RuleGroup)s.

use super::{QuantifierKind, SpecialMatcher};
use crate::transliterate::provider::{Rule, RuleULE, VarTable};
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::ops::RangeInclusive;
use icu_provider::prelude::zerofrom::ZeroFrom;
use zerovec::VarZeroSlice;
use zerovec::vecs::Index32;

/// Rules with at most this many possible first characters are stored in `exact`; rules matching
/// more (such as large `UnicodeSet`s or nullable patterns) go into `fallback`.
const MAX_FIRST_CHARS_PER_RULE: usize = 16;

/// Maps each input `char` to the subset of rules in a [`RuleGroup`](super::RuleGroup) that can match at it.
#[derive(Debug)]
pub(super) struct RuleGroupIndex {
    /// Sorted by `(first_char, rule_idx)` for rules with `<= MAX_FIRST_CHARS_PER_RULE` first chars.
    exact: Box<[(char, u32)]>,
    /// Ascending rule indices for wildcard / large-set rules checked for every char.
    fallback: Box<[u32]>,
    /// Bit `b` (0..128) is set iff any rule in the group can start with ASCII byte `b`.
    ascii_mask: u128,
}

struct RuleFirstChars<'a> {
    chars: &'a mut Vec<char>,
    is_fallback: bool,
    ascii_mask: u128,
}

impl RuleFirstChars<'_> {
    fn add_char(&mut self, c: char) {
        if c.is_ascii() {
            self.ascii_mask |= 1u128 << (c as u32);
        }
        if self.is_fallback || self.chars.contains(&c) {
            return;
        }
        if self.chars.len() < MAX_FIRST_CHARS_PER_RULE {
            self.chars.push(c);
        } else {
            self.is_fallback = true;
        }
    }

    fn add_range(&mut self, range: RangeInclusive<u32>) {
        let (start, end) = (*range.start(), *range.end());
        if start < 128 {
            for b in start..=end.min(127) {
                self.ascii_mask |= 1u128 << b;
            }
        }
        if self.is_fallback {
            return;
        }
        if end.saturating_sub(start) as usize >= MAX_FIRST_CHARS_PER_RULE {
            self.is_fallback = true;
            return;
        }
        for cp in start..=end {
            if let Some(c) = char::from_u32(cp) {
                self.add_char(c);
            }
        }
    }

    fn set_wildcard(&mut self) {
        self.is_fallback = true;
        self.ascii_mask = u128::MAX;
    }
}

/// Collects all possible first `char`s of `pattern` into `out` and returns `true` iff `pattern`
/// can match the empty string (is nullable).
fn collect_first_chars(
    pattern: &str,
    vt: &VarTable,
    out: &mut RuleFirstChars<'_>,
    depth: usize,
) -> bool {
    if depth > 64 {
        out.set_wildcard();
        return true;
    }
    for c in pattern.chars() {
        if !VarTable::ENCODE_RANGE.contains(&c) {
            out.add_char(c);
            return false;
        }
        match vt.lookup_matcher(c) {
            None | Some(SpecialMatcher::AnchorStart | SpecialMatcher::AnchorEnd) => {}
            Some(
                SpecialMatcher::Compound(sub)
                | SpecialMatcher::Quantifier(QuantifierKind::OneOrMore, sub),
            ) => {
                if !collect_first_chars(sub, vt, out, depth + 1) {
                    return false;
                }
            }
            Some(SpecialMatcher::Segment(seg)) => {
                if !collect_first_chars(&seg.content, vt, out, depth + 1) {
                    return false;
                }
            }
            Some(SpecialMatcher::Quantifier(
                QuantifierKind::ZeroOrOne | QuantifierKind::ZeroOrMore,
                sub,
            )) => {
                let _ = collect_first_chars(sub, vt, out, depth + 1);
            }
            Some(SpecialMatcher::UnicodeSet(set)) => {
                for range in set.code_points().iter_ranges() {
                    out.add_range(range);
                }
                let mut nullable = false;
                for s in set.strings().iter() {
                    // `SpecialMatcher::matches` treats `""` in `strings()` as matching 0 bytes
                    // even when the remaining input is non-empty.
                    if s.is_empty() {
                        nullable = true;
                    }
                    if let Some(fc) = s.chars().next() {
                        out.add_char(fc);
                    }
                }
                if !nullable {
                    return false;
                }
            }
        }
    }
    true
}

impl RuleGroupIndex {
    pub(super) fn build(rules: &VarZeroSlice<RuleULE, Index32>, vt: &VarTable) -> Self {
        let mut exact = Vec::new();
        let mut fallback = Vec::new();
        let mut scratch = Vec::new();
        let mut ascii_mask = 0u128;

        for (rule_idx, raw_rule) in rules.iter().enumerate() {
            let rule = Rule::zero_from(raw_rule);
            scratch.clear();
            let mut fc = RuleFirstChars {
                chars: &mut scratch,
                is_fallback: false,
                ascii_mask: 0,
            };
            if collect_first_chars(&rule.key, vt, &mut fc, 0)
                && collect_first_chars(&rule.post, vt, &mut fc, 0)
            {
                fc.set_wildcard();
            }
            ascii_mask |= fc.ascii_mask;
            let rule_idx = rule_idx as u32;
            if fc.is_fallback {
                fallback.push(rule_idx);
            } else {
                for &c in scratch.iter() {
                    exact.push((c, rule_idx));
                }
            }
        }

        exact.sort_unstable();
        Self {
            exact: exact.into_boxed_slice(),
            fallback: fallback.into_boxed_slice(),
            ascii_mask,
        }
    }

    pub(super) fn ascii_mask(&self) -> u128 {
        self.ascii_mask
    }

    pub(super) fn is_empty(&self) -> bool {
        self.exact.is_empty() && self.fallback.is_empty()
    }

    /// Yields candidate rule indices that can match at `ch`, in ascending rule-priority order.
    pub(super) fn candidates(&self, ch: char) -> impl Iterator<Item = u32> + '_ {
        let start = self.exact.partition_point(|&(c, _)| c < ch);
        let rest = self.exact.get(start..).unwrap_or_default();
        let len = rest.iter().take_while(|&&(c, _)| c == ch).count();
        Candidates {
            exact: rest.get(..len).unwrap_or_default(),
            fallback: &self.fallback,
        }
    }
}

struct Candidates<'a> {
    exact: &'a [(char, u32)],
    fallback: &'a [u32],
}

impl Iterator for Candidates<'_> {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        match (self.exact.split_first(), self.fallback.split_first()) {
            (Some((&(_, e), e_rest)), Some((&f, f_rest))) => {
                if e <= f {
                    self.exact = e_rest;
                    Some(e)
                } else {
                    self.fallback = f_rest;
                    Some(f)
                }
            }
            (Some((&(_, e), e_rest)), None) => {
                self.exact = e_rest;
                Some(e)
            }
            (None, Some((&f, f_rest))) => {
                self.fallback = f_rest;
                Some(f)
            }
            (None, None) => None,
        }
    }
}

#[cfg(all(test, feature = "compiled_data"))]
mod tests {
    #![allow(unused_qualifications)]
    use super::*;
    use crate::transliterate::provider::TransliteratorRulesV1;
    use crate::transliterate::{RuleCollection, Transliterator, TransliteratorBuilder};
    use alloc::string::ToString;
    use icu_collections::codepointinvlist::{
        CodePointInversionList, CodePointInversionListBuilder,
    };
    use icu_collections::codepointinvliststringlist::CodePointInversionListAndStringList;
    use icu_provider::prelude::*;
    use zerovec::VarZeroVec;

    fn build_collection(rules: &str) -> RuleCollection {
        let mut collection = RuleCollection::default();
        collection.register_source(&"und-x-test".parse().unwrap(), rules, [], false, true);
        collection
    }

    fn translit_from_source(rules: &str) -> Transliterator {
        let collection = build_collection(rules);
        Transliterator::try_new_unstable(
            &collection.as_provider(),
            &icu_normalizer::provider::Baked,
            &icu_casemap::provider::Baked,
            &"und-x-test".parse().unwrap(),
        )
        .unwrap()
    }

    fn build_index_from_source(rules: &str) -> RuleGroupIndex {
        let collection = build_collection(rules);
        let req = DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes(
                DataMarkerAttributes::try_from_str("und-x-test").unwrap(),
            ),
            ..Default::default()
        };
        let payload = DataProvider::<TransliteratorRulesV1>::load(&collection.as_provider(), req)
            .unwrap()
            .payload;
        let rbt = payload.get();
        RuleGroupIndex::build(rbt.rule_group_list.get(0).unwrap(), &rbt.variable_table)
    }

    #[test]
    fn test_exact_and_fallback_priority_interleaving() {
        // `[a-z]` has 26 code points (> MAX_FIRST_CHARS_PER_RULE), so rule 1 lands in `fallback`,
        // interleaved in priority between exact rules 0 (`ab`) and 2 (`a`).
        let rules = r#"
            ab > AB;
            [a-z] > LOW;
            a > A;
        "#;
        let index = build_index_from_source(rules);
        assert_eq!(&*index.fallback, &[1]);
        assert_eq!(index.candidates('a').collect::<Vec<_>>(), [0, 1, 2]);
        assert_eq!(index.candidates('m').collect::<Vec<_>>(), [1]);

        let t = translit_from_source(rules);
        assert_eq!(t.transliterate("ab a m".to_string()), "AB LOW LOW");
    }

    #[test]
    fn test_ascii_mask_accuracy() {
        let non_ascii = build_index_from_source("[:Mn:]+ > ;");
        assert_eq!(&*non_ascii.fallback, &[0]);
        assert_eq!(non_ascii.ascii_mask(), 0);

        let lower = build_index_from_source("[a-z] > X;");
        assert_eq!(&*lower.fallback, &[0]);
        let expected_lower: u128 = (b'a'..=b'z').fold(0, |acc, b| acc | (1u128 << b));
        assert_eq!(lower.ascii_mask(), expected_lower);

        let wildcard = build_index_from_source("a {} > X;");
        assert_eq!(&*wildcard.fallback, &[0]);
        assert_eq!(wildcard.ascii_mask(), u128::MAX);
    }

    #[test]
    fn test_rule_group_index_matcher_edge_cases() {
        let rules = r#"
            ::[[:Latin:][:Mark:] a b c x y z \^ \$ \u00F6 \u0161];
            ^start > START;
            end$ > END;
            ab > AB;
            a > A;
            \u0161 > s;
            x? y > Y;
            [ö {o \u0308}] > oe;
            b {} z > MATCH;
            [c d] > CD;
            $var = q;
            $var > Q;
        "#;
        let t = translit_from_source(rules);
        assert_eq!(
            t.transliterate("start ab a \u{0161} xy y ö o\u{0308} bz c q end".to_string()),
            "START AB A s Y Y oe oe bMATCHz CD Q END"
        );

        let quantifiers = translit_from_source(
            r#"
            (x+) > '[' $1 ']';
            m {} n > N;
            (a* b) > '<' $1 '>';
            ^z > Z;
        "#,
        );
        assert_eq!(
            quantifiers.transliterate("z xxx mn ab b \u{F0000}\u{FFFFD}\0".to_string()),
            "Z [xxx] mNn <ab> <b> \u{F0000}\u{FFFFD}\0"
        );

        // Wildcard rule (empty key + empty post with ante context) matches any code point.
        let wildcard = translit_from_source("a {} > X;");
        assert_eq!(wildcard.transliterate("ab".to_string()), "aXb");
    }

    #[test]
    fn test_builder_with_index() {
        let mut cp_builder = CodePointInversionListBuilder::new();
        cp_builder.add_char('ü');
        let cp_list = cp_builder.build();
        let matcher =
            CodePointInversionListAndStringList::from_parts_unchecked(cp_list, VarZeroVec::new());
        let t = TransliteratorBuilder::default()
            .null()
            .replace(matcher, "ue".to_string())
            .call(
                crate::provider::Baked::TRANSLITERATOR_RULES_V1_UND_UND_HIRA_T_UND_KANA,
                CodePointInversionList::all(),
            )
            .load_nfc()
            .load_nfkc()
            .build()
            .unwrap();
        assert_eq!(
            t.transliterate("über カタカナ".to_string()),
            "ueber かたかな"
        );
    }
}
