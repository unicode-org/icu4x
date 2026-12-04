// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use std::borrow::Cow;
use std::collections::HashSet;

use crate::IterableDataProviderCached;
use crate::SourceDataProvider;
use crate::cldr_serde;

use icu::experimental::dimension::provider::percent::*;
use icu_pattern::DoublePlaceholder;
use icu_pattern::DoublePlaceholderPattern;
use icu_pattern::MultiNamedPlaceholder;
use icu_pattern::MultiNamedPlaceholderPattern;
use icu_pattern::Pattern;
use icu_provider::DataProvider;
use icu_provider::prelude::*;
use zerovec::VarZeroCow;

impl DataProvider<DecimalPercentV1> for SourceDataProvider {
    fn load(&self, req: DataRequest) -> Result<DataResponse<DecimalPercentV1>, DataError> {
        self.check_req::<DecimalPercentV1>(req)?;

        let numbers_resource: &cldr_serde::numbers::Resource = self
            .cldr()?
            .numbers()
            .read_and_parse(req.id.locale, "numbers.json")?;

        let result = extract_percent_essentials(numbers_resource);

        Ok(DataResponse {
            metadata: Default::default(),
            payload: DataPayload::from_owned(result?),
        })
    }
}

impl IterableDataProviderCached<DecimalPercentV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        Ok(self
            .cldr()?
            .numbers()
            .list_locales()?
            .map(DataIdentifierCow::from_locale)
            .collect())
    }
}

fn extract_percent_essentials<'data>(
    numbers_resource: &cldr_serde::numbers::Resource,
) -> Result<PercentEssentials<'data>, DataError> {
    // TODO(#3838): these patterns might be numbering system dependent.
    let percent_patterns = &&numbers_resource
        .main
        .value
        .numbers
        .numsys_data
        .percent_patterns
        .get("latn")
        .ok_or_else(|| DataError::custom("Could not find the standard pattern"))?;

    // TODO(#3838): these patterns might be numbering system dependent.
    let symbols = &&numbers_resource
        .main
        .value
        .numbers
        .numsys_data
        .symbols
        .get("latn")
        .ok_or_else(|| DataError::custom("Could not find the percent symbol"))?;

    let localized_approximately_sign = symbols.approximately_sign.to_owned();
    let localized_minus_sign = symbols.minus_sign.to_owned();
    let localized_percent_sign = symbols.percent_sign.to_owned();
    let localized_plus_sign = symbols.plus_sign.to_owned();

    let standard_pattern = percent_patterns.standard.to_owned();

    let mut split = standard_pattern.split(';');
    let unsigned_pattern = split.next().unwrap();

    let signed_pattern: Cow<str> = match split.next() {
        Some(negative) => Cow::Borrowed(negative),
        None if standard_pattern.contains('-') => Cow::Borrowed(&standard_pattern),
        // When there is no explicit negative subpattern,
        // an implicit negative subpattern is formed from the positive pattern with a prefixed "-"
        // Ex: "#,##0%" -> "-#,##0%" || "% #,##0" -> "-% #,##0"
        None => Cow::Owned(String::from("-") + &standard_pattern),
    };

    let (percent_bidi_prefix, core_percent_sign, percent_bidi_suffix) =
        split_bidi_marks(&localized_percent_sign);

    Ok(PercentEssentials {
        unsigned_pattern: create_unsigned_pattern(
            unsigned_pattern,
            percent_bidi_prefix,
            percent_bidi_suffix,
        )?,
        signed_pattern: create_signed_pattern(
            &signed_pattern,
            percent_bidi_prefix,
            percent_bidi_suffix,
        )?,
        percent_sign: core_percent_sign.to_owned().into(),
        approximately_sign: localized_approximately_sign.into(),
        minus_sign: localized_minus_sign.into(),
        plus_sign: localized_plus_sign.into(),
    })
}

/// Splits leading and trailing BiDi control marks (LRM, RLM, ALM) from a symbol
/// so they become pattern literals while the symbol itself can be tagged as its own part.
fn split_bidi_marks(s: &str) -> (&str, &str, &str) {
    let is_bidi_mark = |c: char| matches!(c, '\u{200E}' | '\u{200F}' | '\u{061C}');
    let trimmed_start = s.trim_start_matches(is_bidi_mark);
    let prefix = &s[..s.len() - trimmed_start.len()];
    let core = trimmed_start.trim_end_matches(is_bidi_mark);
    let suffix = &trimmed_start[core.len()..];
    (prefix, core, suffix)
}

/// Used to create a percent pattern for negative, approximate, or explicit plus.
fn create_signed_pattern<'a>(
    pattern: &str,
    bidi_prefix: &str,
    bidi_suffix: &str,
) -> Result<VarZeroCow<'a, Pattern<MultiNamedPlaceholder>>, DataError> {
    // While all locales use the `%`, some include non-breaking spaces.
    // Hence using the literal `%` char here.
    let percent_pattern_index = pattern.find('%').unwrap();
    let first_num_pattern_index = pattern.find(['0', '#']).unwrap();
    let last_num_pattern_index = pattern.rfind(['0', '#']).unwrap();
    let sign_pattern_index = pattern.rfind(['-']).unwrap();

    // Grab all the indexes
    let mut symbol_indexes = [
        sign_pattern_index,
        percent_pattern_index,
        first_num_pattern_index,
    ];
    // Sort them to get the correct order
    symbol_indexes.sort();

    // For the prefix, if the first character is a percent sign, then we have no prefix.
    // If the percent sign is first, then all characters before the percent sign are the prefix.
    // If the percent comes after, then all characters between final number and the percent sign are the prefix.
    let percent_prefix = if percent_pattern_index == 0 {
        ""
    } else if percent_pattern_index < first_num_pattern_index
        || percent_pattern_index < sign_pattern_index
    {
        let next_symbol_index = std::cmp::min(first_num_pattern_index, sign_pattern_index);
        &pattern[0..next_symbol_index]
    } else {
        &pattern[last_num_pattern_index + 1..percent_pattern_index]
    };

    // Index of the percent symbol inside the symbols vec.
    // Not to be confused with the index inside the pattern.
    let percent_symbol_index = symbol_indexes
        .iter()
        .position(|&i| i == percent_pattern_index)
        .unwrap();

    // If there are more symbols following the percent, then get all chars between.
    // Otherwise we're the last symbol, so get all chars until end of string
    let percent_suffix: &str = if symbol_indexes.len() > percent_symbol_index + 1 {
        let next_symbol_index = symbol_indexes.get(percent_symbol_index + 1).unwrap();
        &pattern[percent_pattern_index + 1..next_symbol_index.to_owned()]
    } else {
        &pattern[(percent_pattern_index + 1)..]
    };

    // Placeholder `{2}` represents the localized percent sign; surrounding whitespace
    // and BiDi marks remain literal text in the pattern.
    let percent_segment =
        format!("{percent_prefix}{bidi_prefix}{{2}}{bidi_suffix}{percent_suffix}");

    let pattern_vec: Vec<&str> = symbol_indexes
        .into_iter()
        .map(|index| {
            if index == percent_pattern_index {
                return percent_segment.as_str();
            }
            if index == sign_pattern_index {
                return "{1}";
            }

            "{0}"
        })
        .collect();

    // Example: "{1}{0}{2}", "{1}{0}\u{a0}{2}", "{1}{2}{0}", "{2}\u{a0}{1}{0}"
    let pattern =
        MultiNamedPlaceholderPattern::try_from_str(&pattern_vec.concat(), Default::default())
            .map_err(|e| DataError::custom("Could not parse pattern").with_display_context(&e))?;

    Ok(VarZeroCow::new_owned(pattern))
}

/// Used only for positive percents.
/// If you need an approximate, explicit plus, or negative percent, use the negative pattern.
fn create_unsigned_pattern<'a>(
    pattern: &str,
    bidi_prefix: &str,
    bidi_suffix: &str,
) -> Result<VarZeroCow<'a, Pattern<DoublePlaceholder>>, DataError> {
    // While all locales use the `%`, some include non-breaking spaces.
    // Hence using the literal `%` char here.
    let percent_sign_index = pattern.find('%').unwrap();
    let first_num_index = pattern.find(['0', '#']).unwrap();
    let last_num_index = pattern.rfind(['0', '#']).unwrap();

    // For the prefix, if the first character is a percent sign, then we have no prefix.
    // If the percent sign is first, then all characters before the percent sign are the prefix.
    // If the percent comes after, then all characters between final number and the percent sign are the prefix.
    let percent_prefix = if percent_sign_index == 0 {
        ""
    } else if percent_sign_index < first_num_index {
        &pattern[0..percent_sign_index]
    } else {
        &pattern[last_num_index + 1..percent_sign_index]
    };

    // For the suffix, if the first character is a percent sign, OR the percent sign is before the first number,
    // then all characters between are the suffix.
    // If the percent sign comes after the first number, then all proceeding characters are the suffix.
    let percent_suffix = if percent_sign_index == 0 || percent_sign_index < first_num_index {
        &pattern[percent_sign_index + 1..first_num_index]
    } else {
        &pattern[percent_sign_index + 1..]
    };

    // Placeholder `{1}` represents the localized percent sign; surrounding whitespace
    // and BiDi marks remain literal text in the pattern.
    let percent_segment =
        format!("{percent_prefix}{bidi_prefix}{{1}}{bidi_suffix}{percent_suffix}");

    // Example: "{0}{1}", "{0}\u{a0}{1}", "{1}{0}", "{1}\u{a0}{0}"
    let pattern = DoublePlaceholderPattern::try_from_str(
        &if percent_sign_index > first_num_index {
            format!("{{0}}{percent_segment}")
        } else {
            format!("{percent_segment}{{0}}")
        },
        Default::default(),
    )
    .map_err(|e| DataError::custom("Could not parse pattern").with_display_context(&e))?;

    Ok(VarZeroCow::new_owned(pattern))
}

#[test]
fn test_basic() {
    use icu::experimental::dimension::provider::percent::*;
    use icu::locale::data_locale;
    use std::collections::BTreeMap;
    use writeable::assert_writeable_eq;

    let provider = SourceDataProvider::new_testing();

    let en: DataResponse<DecimalPercentV1> = provider
        .load(DataRequest {
            id: DataIdentifierCow::from_locale(data_locale!("en")).as_borrowed(),
            ..Default::default()
        })
        .unwrap();

    // en should resemble "#,##0%"
    let en_pattern = en.payload.get().to_owned();
    assert_eq!(en_pattern.percent_sign, "%");
    assert_writeable_eq!(
        en_pattern
            .unsigned_pattern
            .interpolate(["123", &en_pattern.percent_sign]),
        "123%"
    );
    let en_signed_vals = BTreeMap::from([
        ("0", "123"),
        ("1", "+"),
        ("2", en_pattern.percent_sign.as_ref()),
    ]);
    assert_eq!(
        en_pattern
            .signed_pattern
            .try_interpolate_to_string(&en_signed_vals)
            .unwrap(),
        "+123%"
    );

    let tr: DataResponse<DecimalPercentV1> = provider
        .load(DataRequest {
            id: DataIdentifierCow::from_locale(data_locale!("tr")).as_borrowed(),
            ..Default::default()
        })
        .unwrap();

    // tr should resemble "%#,##0"
    let tr_pattern = tr.payload.get().to_owned();
    assert_eq!(tr_pattern.percent_sign, "%");
    assert_writeable_eq!(
        tr_pattern
            .unsigned_pattern
            .interpolate(["345", &tr_pattern.percent_sign]),
        "%345"
    );
    let tr_signed_vals = BTreeMap::from([
        ("0", "345"),
        ("1", "+"),
        ("2", tr_pattern.percent_sign.as_ref()),
    ]);
    assert_eq!(
        tr_pattern
            .signed_pattern
            .try_interpolate_to_string(&tr_signed_vals)
            .unwrap(),
        "+%345"
    );

    let ar_eg: DataResponse<DecimalPercentV1> = provider
        .load(DataRequest {
            id: DataIdentifierCow::from_locale(data_locale!("ar-EG")).as_borrowed(),
            ..Default::default()
        })
        .unwrap();

    // ar_eg should resemble "#,##0\u{200e}%\u{200e}" with bare "%" as percent_sign
    let ar_eg_pattern = ar_eg.payload.get().to_owned();
    assert_eq!(ar_eg_pattern.percent_sign, "%");
    assert_writeable_eq!(
        ar_eg_pattern
            .unsigned_pattern
            .interpolate(["456", &ar_eg_pattern.percent_sign]),
        "456\u{200e}%\u{200e}"
    );
    let ar_eg_signed_vals = BTreeMap::from([
        ("0", "456"),
        ("1", "+"),
        ("2", ar_eg_pattern.percent_sign.as_ref()),
    ]);
    assert_eq!(
        ar_eg_pattern
            .signed_pattern
            .try_interpolate_to_string(&ar_eg_signed_vals)
            .unwrap(),
        "+456\u{200e}%\u{200e}"
    );
}

#[test]
fn blo_test() {
    use std::collections::BTreeMap;
    use writeable::assert_writeable_eq;

    let blo_positive_pattern = create_unsigned_pattern("%\u{a0}#,#0", "", "").unwrap();
    assert_writeable_eq!(blo_positive_pattern.interpolate(["123", "%"]), "%\u{a0}123");

    let blo_negative_pattern = create_signed_pattern("%\u{a0}-#,#0", "", "").unwrap();
    for (sign, expected) in [
        ("+", "%\u{a0}+123"),
        ("-", "%\u{a0}-123"),
        ("~", "%\u{a0}~123"),
    ] {
        let vals = BTreeMap::from([("0", "123"), ("1", sign), ("2", "%")]);
        assert_eq!(
            blo_negative_pattern
                .try_interpolate_to_string(&vals)
                .unwrap(),
            expected
        );
    }
}
