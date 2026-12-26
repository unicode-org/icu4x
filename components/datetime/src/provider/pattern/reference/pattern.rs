// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[cfg(any(feature = "serde", test))]
use super::super::runtime;
use super::{
    super::{PatternError, PatternItem, TimeGranularity},
    Parser,
};
use alloc::vec::Vec;
use core::str::FromStr;

/// A fully-owned, non-zero-copy type corresponding to [`Pattern`](super::super::runtime::Pattern).
///
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. While the serde representation of data structs is guaranteed
/// to be stable, their Rust representation might not be. Use with caution.
/// </div>
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Pattern {
    pub(crate) items: Vec<PatternItem>,
    pub(crate) time_granularity: TimeGranularity,
}

impl Pattern {
    /// Convert a [`Pattern`] to a vector of pattern items.
    ///
    /// The [`Pattern`] can be restored via `From<Vec<PatternItem>>`.
    ///
    /// For in-place 1-to-1 item replacement, prefer `Pattern::maybe_replace` (available
    /// with the `datagen` feature). For modifications that add or remove items, moving
    /// the inner `Vec` out and back (e.g., via
    /// `let mut items = core::mem::take(pattern).into_items();` followed by
    /// `*pattern = items.into();` when updating through `&mut Pattern`) avoids heap
    /// reallocation (since [`Pattern::default()`] holds an empty `Vec`) while ensuring
    /// derived metadata such as [`TimeGranularity`] stays consistent.
    pub fn into_items(self) -> Vec<PatternItem> {
        self.items
    }

    /// Calls `f` on each item in this [`Pattern`]. Whenever `f` returns `Some(new_item)`
    /// with `new_item != item`, replaces the item in place and recomputes [`TimeGranularity`].
    ///
    /// Returns `true` if any item was replaced.
    #[cfg(feature = "datagen")]
    pub fn maybe_replace(
        &mut self,
        mut f: impl FnMut(&PatternItem) -> Option<PatternItem>,
    ) -> bool {
        let mut modified = false;
        for item in &mut self.items {
            if let Some(new_item) = f(item)
                && new_item != *item
            {
                *item = new_item;
                modified = true;
            }
        }
        if modified {
            self.time_granularity = TimeGranularity::from_iter_items(self.items.iter().copied());
        }
        modified
    }

    #[cfg(feature = "datagen")]
    pub(crate) fn items(&self) -> &[PatternItem] {
        &self.items
    }

    #[cfg(feature = "datagen")]
    pub(crate) fn items_mut(&mut self) -> &mut [PatternItem] {
        &mut self.items
    }

    #[cfg(any(feature = "serde", test))]
    pub(crate) fn to_runtime_pattern(&self) -> runtime::Pattern<'static> {
        runtime::Pattern::from(self)
    }
}

impl From<Vec<PatternItem>> for Pattern {
    fn from(items: Vec<PatternItem>) -> Self {
        Self {
            time_granularity: TimeGranularity::from_iter_items(items.iter().copied()),
            items,
        }
    }
}

impl From<&str> for Pattern {
    fn from(items: &str) -> Self {
        Self {
            time_granularity: TimeGranularity::default(),
            items: items.chars().map(|ch| ch.into()).collect(),
        }
    }
}

impl FromStr for Pattern {
    type Err = PatternError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Parser::new(s).parse().map(Self::from)
    }
}

#[cfg(all(test, feature = "datagen"))]
mod tests {
    use super::*;
    use crate::provider::fields::{Field, FieldSymbol, Hour, Year};

    #[test]
    fn test_maybe_replace() {
        // Replaces all matching items and returns true
        let mut pat: Pattern = "u – u".parse().unwrap();
        assert!(pat.maybe_replace(|item| match item {
            PatternItem::Field(
                field @ Field {
                    symbol: FieldSymbol::Year(Year::Extended),
                    ..
                },
            ) => Some(PatternItem::Field(Field {
                symbol: FieldSymbol::Year(Year::Calendar),
                ..*field
            })),
            _ => None,
        }));
        assert_eq!(pat.to_runtime_pattern().to_string(), "y – y");
        assert_eq!(pat.time_granularity, TimeGranularity::None);

        // No-op when callback returns None or an identical item: returns false
        assert!(!pat.maybe_replace(|_| None));
        assert!(!pat.maybe_replace(|item| Some(*item)));

        // Recomputes time_granularity when time fields change
        let mut time_pat: Pattern = "h – h".parse().unwrap();
        assert_eq!(time_pat.time_granularity, TimeGranularity::Hours);
        assert!(time_pat.maybe_replace(|item| match item {
            PatternItem::Field(
                field @ Field {
                    symbol: FieldSymbol::Hour(Hour::H12),
                    ..
                },
            ) => Some(PatternItem::Field(Field {
                symbol: FieldSymbol::Hour(Hour::H23),
                ..*field
            })),
            _ => None,
        }));
        assert_eq!(time_pat.to_runtime_pattern().to_string(), "H – H");
        assert_eq!(time_pat.time_granularity, TimeGranularity::None);
    }
}
