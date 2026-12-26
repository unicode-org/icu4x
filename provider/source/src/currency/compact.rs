// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::IterableDataProviderCached;
use crate::SourceDataProvider;
use crate::cldr_serde;
use crate::cldr_serde::numbers::{NumberPattern, NumberPatternItem};
use crate::decimal::compact_decimal_pattern::compact_patterns;

use std::borrow::Cow;
use std::collections::HashSet;

use icu::decimal::provider::CompactPatterns;
use icu::experimental::dimension::provider::currency::compact::*;
use icu::plurals::PluralElements;
use icu_pattern::{DoublePlaceholder, DoublePlaceholderKey, PatternItemCow};
use icu_provider::prelude::*;

impl DataProvider<CurrencyCompactShortV1> for SourceDataProvider {
    fn load(&self, req: DataRequest) -> Result<DataResponse<CurrencyCompactShortV1>, DataError> {
        self.check_req::<CurrencyCompactShortV1>(req)?;

        let numbers_resource: &cldr_serde::numbers::Resource = self
            .cldr()?
            .numbers()
            .read_and_parse(req.id.locale, "numbers.json")?;
        let numbers = &numbers_resource.main.value.numbers;

        let nsname = if !req.id.marker_attributes.is_empty() {
            req.id.marker_attributes.as_str()
        } else {
            &numbers.default_numbering_system
        };

        // CLDR's root makes the currency formats of every other numbering system an
        // alias of the `latn` ones in the same locale. The CLDR JSON leaves the short
        // patterns out where they come from that alias (`ar-EG` and `sd` with `arab`).
        let short = [nsname, "latn"]
            .into_iter()
            .filter_map(|nsname| numbers.numsys_data.currency_patterns.get(nsname))
            .find_map(|patterns| patterns.compact_short.as_ref())
            .ok_or_else(|| DataErrorKind::IdentifierNotFound.into_error())?;
        let standard = &short.standard.standard;
        let alpha_next_to_number = &short.standard.alpha_next_to_number;

        // The runtime looks a number up in one of the two sets, so the second set also
        // needs the powers of ten that have no `alphaNextToNumber` pattern in CLDR.
        let with_standard = standard.iter().map(|(log10_type, pattern)| {
            (
                log10_type,
                alpha_next_to_number.get(log10_type).unwrap_or(pattern),
            )
        });

        Ok(DataResponse {
            metadata: Default::default(),
            payload: DataPayload::from_owned(CurrencyCompactPatterns {
                standard: convert(standard.iter())?,
                alpha_next_to_number: if alpha_next_to_number.is_empty() {
                    convert([])?
                } else {
                    convert(with_standard)?
                },
            }),
        })
    }
}

impl IterableDataProviderCached<CurrencyCompactShortV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        super::iter_numsys_pattern_ids(self, |_| true)
    }
}

/// Converts CLDR's compact currency patterns, with the number in `{0}` and the
/// currency in `{1}`.
fn convert<'p>(
    cldr_patterns: impl IntoIterator<Item = (&'p u8, &'p PluralElements<NumberPattern>)>,
) -> Result<CompactPatterns<'static, DoublePlaceholder>, DataError> {
    compact_patterns(cldr_patterns, |item| match item {
        NumberPatternItem::MandatoryDigit => {
            PatternItemCow::Placeholder(DoublePlaceholderKey::Place0)
        }
        NumberPatternItem::Currency => PatternItemCow::Placeholder(DoublePlaceholderKey::Place1),
        NumberPatternItem::Literal(s) => PatternItemCow::Literal(s.into()),
        // everything else is interpreted as a literal
        i => PatternItemCow::Literal(Cow::Borrowed(i.as_str())),
    })
    .map_err(|e| e.with_debug_context("compact currency patterns"))
}

#[test]
fn test_basic() {
    use icu::locale::data_locale;
    use icu_pattern::DoublePlaceholderPattern;

    let provider = SourceDataProvider::new_testing();
    let load = |locale| -> DataPayload<CurrencyCompactShortV1> {
        provider
            .load(DataRequest {
                id: DataIdentifierBorrowed::for_locale(&locale),
                ..Default::default()
            })
            .unwrap()
            .payload
    };

    /// Checks the first power of ten with a pattern, and its pattern for `other`.
    #[track_caller]
    fn check_first(patterns: &CompactPatterns<'_, DoublePlaceholder>, log10: u8, pattern: &str) {
        let entry = patterns.0.get(0).unwrap();
        assert_eq!(entry.sized, log10);
        assert_eq!(
            entry.variable.get_default().1,
            &*DoublePlaceholderPattern::try_from_str(pattern, Default::default()).unwrap()
        );
    }

    let en = load(data_locale!("en"));
    check_first(&en.get().standard, 3, "{1}{0}K");
    check_first(&en.get().alpha_next_to_number, 3, "{1}\u{a0}{0}K");

    // `ja` has the pattern `0` for thousands.
    let ja = load(data_locale!("ja"));
    check_first(&ja.get().standard, 4, "{1}{0}万");

    // `fr` has no `alphaNextToNumber` patterns.
    let fr = load(data_locale!("fr"));
    check_first(&fr.get().standard, 3, "{0}\u{a0}k\u{a0}{1}");
    assert!(fr.get().alpha_next_to_number.0.is_empty());

    // `ar-EG` has the short patterns for `latn` only, and its default numbering system
    // is `arab`.
    let ar_eg = load(data_locale!("ar-EG"));
    check_first(&ar_eg.get().standard, 3, "\u{200f}{0}\u{a0}ألف\u{a0}{1}");
}
