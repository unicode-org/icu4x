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
