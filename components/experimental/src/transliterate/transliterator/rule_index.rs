// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Runtime first-character indexing for UTS #35 [`RuleGroup`](super::RuleGroup)s.

use crate::transliterate::provider::{Rule, RuleULE, VarTable};
use alloc::boxed::Box;
use alloc::vec::Vec;
use icu_provider::prelude::zerofrom::ZeroFrom;
use zerovec::VarZeroSlice;
use zerovec::vecs::Index32;

/// Maps each input `char` to the subset of rules in a [`RuleGroup`](super::RuleGroup) that can match at it.
#[derive(Debug)]
pub(super) struct RuleGroupIndex {
    /// Sorted by `(first_char, rule_idx)` for rules with a known single literal first `char`.
    exact: Box<[(char, u32)]>,
    /// Ascending rule indices for rules without a single literal first `char` (such as `UnicodeSet`s).
    fallback: Box<[u32]>,
}

/// Returns the single literal first `char` required by `pattern` after peeling leading
/// start anchors and compound variables, or `None` if `pattern` starts with a set,
/// quantifier, segment, or empty key.
fn leading_literal_char<'a>(mut pattern: &'a str, vt: &'a VarTable<'a>) -> Option<char> {
    for _ in 0..=64 {
        let c = pattern.chars().next()?;
        if !VarTable::ENCODE_RANGE.contains(&c) {
            return Some(c);
        }
        if c == VarTable::RESERVED_ANCHOR_START {
            pattern = pattern.get(c.len_utf8()..)?;
            continue;
        }
        let idx = (c as u32).checked_sub(VarTable::BASE as u32)? as usize;
        pattern = vt.compounds.get(idx)?;
    }
    None
}

impl RuleGroupIndex {
    pub(super) fn build(rules: &VarZeroSlice<RuleULE, Index32>, vt: &VarTable) -> Self {
        let mut exact = Vec::new();
        let mut fallback = Vec::new();

        for (rule_idx, raw_rule) in rules.iter().enumerate() {
            let rule = Rule::zero_from(raw_rule);
            let rule_idx = rule_idx as u32;
            if let Some(ch) = leading_literal_char(&rule.key, vt) {
                exact.push((ch, rule_idx));
            } else {
                fallback.push(rule_idx);
            }
        }

        exact.sort_unstable();
        Self {
            exact: exact.into_boxed_slice(),
            fallback: fallback.into_boxed_slice(),
        }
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
