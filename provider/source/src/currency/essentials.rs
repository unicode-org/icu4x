// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use super::symbols::currency_patterns;
use crate::IterableDataProviderCached;
use crate::SourceDataProvider;
use crate::cldr_serde;
use crate::cldr_serde::numbers::NumberPattern;
use crate::cldr_serde::numbers::NumberPatternItem;

use std::borrow::Cow;
use std::collections::HashSet;

use icu_pattern::DoublePlaceholderKey;
use icu_pattern::DoublePlaceholderPattern;
use icu_pattern::PatternItemCow;

use icu_provider::DataProvider;

use icu::experimental::dimension::provider::currency::essentials::*;
use icu_provider::prelude::*;

impl DataProvider<CurrencyEssentialsV1> for SourceDataProvider {
    fn load(&self, req: DataRequest) -> Result<DataResponse<CurrencyEssentialsV1>, DataError> {
        self.check_req::<CurrencyEssentialsV1>(req)?;

        let numbers_resource: &cldr_serde::numbers::Resource = self
            .cldr()?
            .numbers()
            .read_and_parse(req.id.locale, "numbers.json")?;

        // The attributes are a numbering system, or a currency that has its own pattern.
        let attributes = req.id.marker_attributes.as_str();
        let own_pattern = currency_patterns(self, req.id.locale)?
            .get(attributes)
            .and_then(|currency| currency.pattern.as_ref());
        let nsname = if attributes.is_empty() || own_pattern.is_some() {
            &numbers_resource.main.value.numbers.default_numbering_system
        } else {
            attributes
        };

        let result = extract_currency_essentials(numbers_resource, nsname, own_pattern);

        Ok(DataResponse {
            metadata: Default::default(),
            payload: DataPayload::from_owned(result?),
        })
    }
}

impl IterableDataProviderCached<CurrencyEssentialsV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        let mut ids = super::iter_numsys_pattern_ids(self, |patterns| {
            !patterns.standard.positive.is_empty()
        })?;

        // The currencies that have their own pattern.
        for locale in self.cldr()?.numbers().list_locales()? {
            for (iso_code, currency) in currency_patterns(self, &locale)? {
                if currency.pattern.is_some()
                    && let Ok(attributes) = DataMarkerAttributes::try_from_string(iso_code.clone())
                {
                    ids.insert(DataIdentifierCow::from_owned(attributes, locale));
                }
            }
        }
        Ok(ids)
    }
}

/// Adds a space between the currency and the number, if there is none. This is what the
/// `alphaNextToNumber` patterns do, but CLDR has no such variant for a currency's own pattern.
///
/// The space is the `<insertBetween>` of `<currencySpacing>`, which is the same in all locales.
fn alpha_next_to_number(pattern: &NumberPattern) -> NumberPattern {
    use NumberPatternItem::{Currency, Literal, MandatoryDigit, OptionalDigit};

    let add_space = |items: &Vec<NumberPatternItem>| {
        let mut result = Vec::new();
        for item in items {
            if let (Some(Currency), MandatoryDigit | OptionalDigit)
            | (Some(MandatoryDigit | OptionalDigit), Currency) = (result.last(), item)
            {
                result.push(Literal("\u{a0}".into()));
            }
            result.push(item.clone());
        }
        result
    };

    NumberPattern {
        positive: add_space(&pattern.positive),
        negative: pattern.negative.as_ref().map(add_space),
    }
}

/// Builds the patterns of a locale and numbering system, or of a currency that has its own
/// pattern there.
fn extract_currency_essentials<'data>(
    numbers_resource: &cldr_serde::numbers::Resource,
    numsys_name: &str,
    own_pattern: Option<&NumberPattern>,
) -> Result<CurrencyEssentials<'data>, DataError> {
    let numbers_block = &numbers_resource.main.value.numbers;
    let currency_formats = numbers_block
        .numsys_data
        .currency_patterns
        .get(numsys_name)
        .ok_or_else(|| DataErrorKind::IdentifierNotFound.into_error())?;

    // We only generate CurrencyEssentials for locale/numsys pairs that possess a non-empty standard
    // currency pattern (verified during ID iteration in `iter_ids_cached`). Therefore, if this pattern
    // is missing or empty when `load` is called directly, the requested locale data is unsupported
    // or malformed, so we treat the identifier as not found.
    if currency_formats.standard.positive.is_empty() {
        return Err(DataErrorKind::IdentifierNotFound.into_error());
    }

    // A currency's own pattern replaces all the patterns of the locale, also the accounting
    // ones, so that the symbol is always on the same side of the number. If it is the same as
    // the standard pattern (`TRY` in `tr`), it replaces nothing.
    let own_pattern = own_pattern.filter(|own| **own != currency_formats.standard);
    let own_alpha_next_to_number = own_pattern.map(alpha_next_to_number);
    let own_alpha_next_to_number = own_alpha_next_to_number.as_ref();

    let standard = own_pattern.unwrap_or(&currency_formats.standard);
    let standard_alpha_next_to_number =
        own_alpha_next_to_number.or(currency_formats.standard_alpha_next_to_number.as_ref());
    let accounting = own_pattern.or(currency_formats.accounting.as_ref());
    let accounting_alpha_next_to_number =
        own_alpha_next_to_number.or(currency_formats.accounting_alpha_next_to_number.as_ref());

    let (minus_sign, plus_sign) =
        if let Some(symbols) = numbers_block.numsys_data.symbols.get(numsys_name) {
            (symbols.minus_sign.as_str(), symbols.plus_sign.as_str())
        } else {
            // TODO: shall we consider a fallback?
            ("-", "+")
        };

    fn convert_pattern_items<'a>(
        items: &'a [NumberPatternItem],
        minus_sign: &'a str,
        plus_sign: &'a str,
    ) -> impl Iterator<Item = PatternItemCow<'a, DoublePlaceholderKey>> + 'a {
        items.iter().flat_map(move |item| match item {
            NumberPatternItem::Currency => {
                Some(PatternItemCow::Placeholder(DoublePlaceholderKey::Place1))
            }
            NumberPatternItem::Literal(s) => Some(PatternItemCow::Literal(Cow::Borrowed(s))),
            NumberPatternItem::DecimalSeparator => {
                Some(PatternItemCow::Placeholder(DoublePlaceholderKey::Place0))
            }
            // TODO: In a follow-up PR, consider using a sign placeholder instead of baking the
            // sign symbol string directly into the pattern to avoid duplicating sign symbol data
            // from decimal symbols.
            NumberPatternItem::MinusSign => {
                Some(PatternItemCow::Literal(Cow::Borrowed(minus_sign)))
            }
            NumberPatternItem::PlusSign => Some(PatternItemCow::Literal(Cow::Borrowed(plus_sign))),
            _ => None,
        })
    }

    let create_positive_pattern =
        |pattern: &NumberPattern| -> Result<Cow<'data, DoublePlaceholderPattern>, DataError> {
            DoublePlaceholderPattern::try_from_items(convert_pattern_items(
                &pattern.positive,
                minus_sign,
                plus_sign,
            ))
            .map_err(|e| {
                DataError::custom("Could not parse positive pattern").with_display_context(&e)
            })
            .map(Cow::Owned)
        };

    let create_negative_pattern = |pattern: &NumberPattern| -> Result<
        Option<Cow<'data, DoublePlaceholderPattern>>,
        DataError,
    > {
        if let Some(negative_items) = &pattern.negative {
            DoublePlaceholderPattern::try_from_items(convert_pattern_items(
                negative_items,
                minus_sign,
                plus_sign,
            ))
            .map_err(|e| {
                DataError::custom("Could not parse negative pattern").with_display_context(&e)
            })
            .map(Cow::Owned)
            .map(Some)
        } else {
            Ok(None)
        }
    };

    let mut patterns = super::PatternSet::new();
    let standard_idx = patterns
        .add(Some(create_positive_pattern(standard)?))
        .unwrap();
    let standard_neg_idx = patterns.add(create_negative_pattern(standard)?);
    let standard_alpha_idx = patterns
        .add(
            standard_alpha_next_to_number
                .map(create_positive_pattern)
                .transpose()?,
        )
        .unwrap_or(standard_idx);
    // Per UTS #35 (Section 3.2.1), if an explicit negative subpattern is absent in CLDR,
    // the negative index is `None`. The runtime formatter then falls back to the
    // positive pattern of the same category and applies the localized minus sign.
    let standard_alpha_neg_idx = match standard_alpha_next_to_number {
        Some(p) => patterns.add(create_negative_pattern(p)?),
        None => None,
    };
    let accounting_pos_idx = patterns
        .add(accounting.map(create_positive_pattern).transpose()?)
        .unwrap_or(standard_idx);
    let accounting_neg_idx = match accounting {
        Some(p) => patterns.add(create_negative_pattern(p)?),
        None => None,
    };
    let accounting_alpha_pos_idx = patterns
        .add(
            accounting_alpha_next_to_number
                .map(create_positive_pattern)
                .transpose()?,
        )
        .unwrap_or(accounting_pos_idx);
    let accounting_alpha_neg_idx = match accounting_alpha_next_to_number {
        Some(p) => patterns.add(create_negative_pattern(p)?),
        // TODO(#8279, CLDR-19680): In the accounting case especially, fall back to accounting_neg_idx if
        // accounting alpha negative does not exist (to preserve accounting parentheses formatting).
        None => accounting_neg_idx,
    };

    let indices = PatternIndices {
        standard: standard_idx,
        standard_negative: standard_neg_idx,
        standard_alpha_next_to_number: standard_alpha_idx,
        standard_alpha_next_to_number_negative: standard_alpha_neg_idx,
        accounting_positive: accounting_pos_idx,
        accounting_negative: accounting_neg_idx,
        accounting_alpha_next_to_number_positive: accounting_alpha_pos_idx,
        accounting_alpha_next_to_number_negative: accounting_alpha_neg_idx,
    };

    Ok(CurrencyEssentials {
        patterns: patterns.into_var_zero_vec(),
        indices,
    })
}

#[test]
fn test_essentials() {
    use icu::locale::data_locale;
    use writeable::assert_writeable_eq;

    let provider = SourceDataProvider::new_testing();

    // `$` has no letters; an ISO code like `USD` is all letters.
    let dollar = SymbolEdgeLetters::Neither;
    let usd = SymbolEdgeLetters::Both;

    let en: DataPayload<CurrencyEssentialsV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_locale(&data_locale!("en")),
            ..Default::default()
        })
        .unwrap()
        .payload;

    assert_writeable_eq!(en.get().get_positive(dollar).interpolate((3, "$")), "$3");

    assert_writeable_eq!(
        en.get().get_positive(usd).interpolate((3, "USD")),
        "USD\u{a0}3"
    );
    assert_writeable_eq!(
        en.get()
            .get_positive_accounting(dollar)
            .interpolate((3, "$")),
        "$3"
    );
    assert_writeable_eq!(
        en.get()
            .get_negative_accounting(dollar)
            .unwrap()
            .interpolate((3, "$")),
        "($3)"
    );
    assert_writeable_eq!(
        en.get()
            .get_positive_accounting(usd)
            .interpolate((3, "USD")),
        "USD\u{a0}3"
    );
    assert_writeable_eq!(
        en.get()
            .get_negative_accounting(usd)
            .unwrap()
            .interpolate((3, "USD")),
        "(USD\u{a0}3)"
    );

    let ar_eg: DataPayload<CurrencyEssentialsV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_locale(&data_locale!("ar-EG")),
            ..Default::default()
        })
        .unwrap()
        .payload;

    assert_writeable_eq!(
        ar_eg.get().get_positive(dollar).interpolate((3, "$")),
        "\u{200f}3\u{a0}$"
    );

    // The `latn` patterns for `ar-EG` have an explicit standard negative subpattern
    // (`\u{200f}#,##0.00\u{a0}\u{a4};\u{200f}-#,##0.00\u{a0}\u{a4}`), which is baked
    // as-is, sign character included.
    let ar_eg_latn: DataPayload<CurrencyEssentialsV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                data_marker_attributes!("latn"),
                &data_locale!("ar-EG"),
            ),
            ..Default::default()
        })
        .unwrap()
        .payload;

    assert_writeable_eq!(
        ar_eg_latn
            .get()
            .get_negative(dollar)
            .unwrap()
            .interpolate((3, "$")),
        "\u{200f}\u{200e}-3\u{a0}$"
    );

    // `en` has no explicit standard negative subpattern, so `get_negative` is `None`
    // and the formatter falls back to the positive pattern, applying the sign itself.
    assert!(en.get().get_negative(dollar).is_none());
}

#[test]
fn test_own_pattern() {
    use icu::locale::data_locale;
    use writeable::assert_writeable_eq;

    let provider = SourceDataProvider::new_testing();

    // `fr` has the symbol after the number, and parentheses for accounting. The own pattern
    // of a currency replaces both.
    let numbers = provider.cldr().unwrap().numbers();
    let fr = numbers
        .read_and_parse(&data_locale!("fr"), "numbers.json")
        .unwrap();
    let own = NumberPattern::try_from_str("¤#,##0.00").unwrap();
    let essentials = extract_currency_essentials(fr, "latn", Some(&own)).unwrap();

    let euro = SymbolEdgeLetters::Neither;
    let eur = SymbolEdgeLetters::Both;
    assert_writeable_eq!(essentials.get_positive(euro).interpolate((3, "€")), "€3");
    assert_writeable_eq!(
        essentials.get_positive(eur).interpolate((3, "EUR")),
        "EUR 3"
    );
    let accounting = essentials.get_positive_accounting(euro);
    assert_writeable_eq!(accounting.interpolate((3, "€")), "€3");
    let accounting = essentials.get_positive_accounting(eur);
    assert_writeable_eq!(accounting.interpolate((3, "EUR")), "EUR 3");
    assert!(essentials.get_negative(euro).is_none());
    assert!(essentials.get_negative_accounting(euro).is_none());

    // The space goes on the side of the number, also in a negative subpattern.
    let own = NumberPattern::try_from_str("#,##0.00¤;(#,##0.00¤)").unwrap();
    assert_eq!(
        alpha_next_to_number(&own).to_string(),
        "#,##0.00 ¤;(#,##0.00 ¤)"
    );

    // The own pattern of `TRY` in `tr` is the same as the standard one, so `TRY` has all the
    // patterns of the locale, with parentheses for accounting.
    let load = |attributes| -> DataPayload<CurrencyEssentialsV1> {
        let id = DataIdentifierBorrowed::for_marker_attributes_and_locale(
            attributes,
            &data_locale!("tr"),
        );
        let req = DataRequest {
            id,
            ..Default::default()
        };
        provider.load(req).unwrap().payload
    };
    let lira = load(data_marker_attributes!("TRY"));
    assert_eq!(lira.get(), load(Default::default()).get());
    let negative = lira.get().get_negative_accounting(euro).unwrap();
    assert_writeable_eq!(negative.interpolate((3, "₺")), "(₺3)");
}
