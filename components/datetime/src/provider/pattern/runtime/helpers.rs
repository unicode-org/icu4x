// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[cfg(feature = "datagen")]
use super::{super::PatternItem, Pattern, PatternMetadata};
#[cfg(feature = "datagen")]
use zerovec::ule::AsULE;

/// Helper function which takes a runtime `Pattern` and calls
/// the callback function passing each item.
/// If the callback returns a new value, the old one gets
/// replaced with it.
///
/// The utility of this function is to allow for a pattern
/// to be altered, allocating the `Pattern` only if needed.
#[cfg(feature = "datagen")]
pub fn maybe_replace(pattern: &mut Pattern, f: impl Fn(&PatternItem) -> Option<PatternItem>) {
    let result = pattern
        .items
        .iter()
        .enumerate()
        .find_map(|(i, item)| f(&item).map(|result| (i, result)));
    #[expect(clippy::indexing_slicing)] // i was produced by enumerate
    if let Some((i, result)) = result {
        let owned = pattern.items.to_mut_slice();
        owned[i] = result.to_unaligned();
        owned.iter_mut().skip(i + 1).for_each(|item| {
            if let Some(new_item) = f(&PatternItem::from_unaligned(*item)) {
                *item = new_item.to_unaligned();
            }
        });
        // Keep the pattern metadata up-to-date since replacing a field could change it
        pattern.metadata = PatternMetadata::from_iter_items(pattern.items.iter());
    }
}

#[cfg(all(test, feature = "datagen"))]
mod tests {
    use super::*;
    use crate::options::SubsecondDigits;
    use crate::provider::fields::{Field, FieldLength, FieldSymbol, Hour, Month};
    use crate::provider::pattern::TimeGranularity;
    use core::cell::Cell;

    #[test]
    fn test_maybe_replace_edge_cases() {
        // 0 matches: callback sees every item once, pattern stays unchanged
        let mut pat: Pattern = "MMMM d, y".parse().unwrap();
        let calls = Cell::new(0);
        maybe_replace(&mut pat, |_| {
            calls.set(calls.get() + 1);
            None
        });
        assert_eq!(calls.get(), pat.items.len());
        assert_eq!(pat.to_string(), "MMMM d, y");

        // Multiple matches (including first and last items): replaces all, visits each item once
        let mut pat: Pattern = "MMM d – MMM".parse().unwrap();
        let calls = Cell::new(0);
        maybe_replace(&mut pat, |item| {
            calls.set(calls.get() + 1);
            match item {
                PatternItem::Field(Field {
                    symbol: FieldSymbol::Month(Month::Format),
                    length: FieldLength::Three,
                }) => Some(PatternItem::Field(Field {
                    symbol: FieldSymbol::Month(Month::Format),
                    length: FieldLength::Four,
                })),
                _ => None,
            }
        });
        assert_eq!(calls.get(), pat.items.len());
        assert_eq!(pat.to_string(), "MMMM d – MMMM");

        // Single match at the very last item
        let mut pat: Pattern = "d MMM".parse().unwrap();
        maybe_replace(&mut pat, |item| match item {
            PatternItem::Field(Field {
                symbol: FieldSymbol::Month(Month::Format),
                ..
            }) => Some(PatternItem::Field(Field {
                symbol: FieldSymbol::Month(Month::Format),
                length: FieldLength::Four,
            })),
            _ => None,
        });
        assert_eq!(pat.to_string(), "d MMMM");

        // Replacing Hour::H23 with Hour::H12 updates PatternMetadata time_granularity
        let mut pat: Pattern = "H – H".parse().unwrap();
        assert_eq!(pat.metadata.time_granularity(), TimeGranularity::None);
        maybe_replace(&mut pat, |item| match item {
            PatternItem::Field(
                field @ Field {
                    symbol: FieldSymbol::Hour(Hour::H23),
                    ..
                },
            ) => Some(PatternItem::Field(Field {
                symbol: FieldSymbol::Hour(Hour::H12),
                ..*field
            })),
            _ => None,
        });
        assert_eq!(pat.to_string(), "h – h");
        assert_eq!(pat.metadata.time_granularity(), TimeGranularity::Hours);

        // Replacing Second with DecimalSecond updates PatternMetadata to Nanoseconds
        let mut pat: Pattern = "H:mm:ss".parse().unwrap();
        assert_eq!(pat.metadata.time_granularity(), TimeGranularity::Seconds);
        maybe_replace(&mut pat, |item| match item {
            PatternItem::Field(
                field @ Field {
                    symbol: FieldSymbol::Second(_),
                    ..
                },
            ) => Some(PatternItem::Field(Field {
                symbol: FieldSymbol::from_subsecond_digits(SubsecondDigits::S2),
                ..*field
            })),
            _ => None,
        });
        assert_eq!(
            pat.metadata.time_granularity(),
            TimeGranularity::Nanoseconds
        );
    }
}
