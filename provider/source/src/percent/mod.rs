// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use std::collections::HashSet;

use crate::IterableDataProviderCached;
use crate::SourceDataProvider;
use crate::cldr_serde;

use icu::experimental::dimension::provider::percent::*;
use icu_pattern::DoublePlaceholder;
use icu_pattern::DoublePlaceholderPattern;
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

        // The marker attribute names the numbering system. An identifier without
        // one is for the default numbering system of the locale.
        let nsname = if !req.id.marker_attributes.is_empty() {
            req.id.marker_attributes.as_str()
        } else {
            &numbers_resource.main.value.numbers.default_numbering_system
        };

        let result = extract_percent_essentials(numbers_resource, nsname);

        Ok(DataResponse {
            metadata: Default::default(),
            payload: DataPayload::from_owned(result?),
        })
    }
}

impl IterableDataProviderCached<DecimalPercentV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        self.iter_ids_for_numbers_with_locales()
    }
}

fn extract_percent_essentials<'data>(
    numbers_resource: &cldr_serde::numbers::Resource,
    numsys_name: &str,
) -> Result<PercentEssentials<'data>, DataError> {
    let numsys_data = &numbers_resource.main.value.numbers.numsys_data;

    // A locale has no percent data for a numbering system that lacks the
    // pattern or the symbols.
    let percent_patterns = numsys_data
        .percent_patterns
        .get(numsys_name)
        .ok_or_else(|| DataErrorKind::IdentifierNotFound.into_error())?;

    let symbols = numsys_data
        .symbols
        .get(numsys_name)
        .ok_or_else(|| DataErrorKind::IdentifierNotFound.into_error())?;

    let localized_approximately_sign = symbols.approximately_sign.to_owned();
    let localized_minus_sign = symbols.minus_sign.to_owned();
    let localized_percent_sign = symbols.percent_sign.to_owned();
    let localized_plus_sign = symbols.plus_sign.to_owned();

    let standard_pattern = percent_patterns.standard.to_owned();

    let mut split = standard_pattern.split(';');
    let unsigned_pattern = split.next().unwrap();
    let explicit_negative = split.next();

    let (percent_bidi_prefix, core_percent_sign, percent_bidi_suffix) =
        split_bidi_marks(&localized_percent_sign);

    Ok(PercentEssentials {
        unsigned_pattern: create_unsigned_pattern(
            unsigned_pattern,
            percent_bidi_prefix,
            percent_bidi_suffix,
        )?,
        sign_position: extract_sign_position(unsigned_pattern, explicit_negative)?,
        percent_sign: core_percent_sign.to_owned().into(),
        approximately_sign: localized_approximately_sign.into(),
        minus_sign: localized_minus_sign.into(),
        plus_sign: localized_plus_sign.into(),
    })
}

/// Splits leading and trailing bidi control marks (LRM, RLM, ALM) from a symbol
/// so they become pattern literals while the symbol itself can be tagged as its own part.
fn split_bidi_marks(s: &str) -> (&str, &str, &str) {
    let is_bidi_mark = |c: char| matches!(c, '\u{200E}' | '\u{200F}' | '\u{061C}');
    let trimmed_start = s.trim_start_matches(is_bidi_mark);
    let prefix = &s[..s.len() - trimmed_start.len()];
    let core = trimmed_start.trim_end_matches(is_bidi_mark);
    let suffix = &trimmed_start[core.len()..];
    (prefix, core, suffix)
}

/// Determines where the sign is placed relative to `unsigned_pattern`, validating that any
/// explicit negative subpattern matches one of the supported [`SignPosition`] variants.
fn extract_sign_position(
    unsigned_pattern: &str,
    explicit_negative: Option<&str>,
) -> Result<SignPosition, DataError> {
    let Some(negative) = explicit_negative else {
        if unsigned_pattern.contains('-') {
            return Err(
                DataError::custom("Unexpected '-' in unsigned percent pattern")
                    .with_display_context(unsigned_pattern),
            );
        }
        return Ok(SignPosition::BeforePattern);
    };

    if negative
        .strip_prefix('-')
        .is_some_and(|rest| rest == unsigned_pattern)
    {
        return Ok(SignPosition::BeforePattern);
    }

    if let Some((prefix, suffix)) = unsigned_pattern
        .find(['0', '#'])
        .and_then(|i| unsigned_pattern.split_at_checked(i))
        && negative
            .strip_prefix(prefix)
            .and_then(|rest| rest.strip_prefix('-'))
            .is_some_and(|rest| rest == suffix)
    {
        return Ok(SignPosition::BeforeNumber);
    }

    Err(DataError::custom("Unsupported negative percent pattern").with_display_context(negative))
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
        &pattern[1..first_num_index]
    } else {
        &pattern[percent_sign_index + 1..]
    };

    let percent_symbol = format!("{percent_prefix}{bidi_prefix}{{1}}{bidi_suffix}{percent_suffix}");

    // Example: "#,##0%", "#,##0 %", "%#,##0", "% #,##0"
    let pattern = DoublePlaceholderPattern::try_from_str(
        &if percent_sign_index > first_num_index {
            "{0}".to_owned() + &percent_symbol
        } else {
            percent_symbol + "{0}"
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
    use writeable::assert_writeable_eq;

    let provider = SourceDataProvider::new_testing();

    let en: DataResponse<DecimalPercentV1> = provider
        .load(DataRequest {
            id: DataIdentifierCow::from_locale(data_locale!("en")).as_borrowed(),
            ..Default::default()
        })
        .unwrap();

    // en Should resemble "#,##0%"
    let en_pattern = en.payload.get().to_owned();
    assert_eq!(en_pattern.percent_sign, "%");
    assert_writeable_eq!(
        en_pattern
            .unsigned_pattern
            .interpolate(["123", &en_pattern.percent_sign]),
        "123%"
    );
    assert_eq!(en_pattern.sign_position, SignPosition::BeforePattern);

    let tr: DataResponse<DecimalPercentV1> = provider
        .load(DataRequest {
            id: DataIdentifierCow::from_locale(data_locale!("tr")).as_borrowed(),
            ..Default::default()
        })
        .unwrap();

    // tr Should resemble "%#,##0"
    let tr_pattern = tr.payload.get().to_owned();
    assert_eq!(tr_pattern.percent_sign, "%");
    assert_writeable_eq!(
        tr_pattern
            .unsigned_pattern
            .interpolate(["345", &tr_pattern.percent_sign]),
        "%345"
    );
    assert_eq!(tr_pattern.sign_position, SignPosition::BeforePattern);

    // `latn` is not the default numbering system of `ar-EG`, so it is a marker attribute.
    let ar_eg: DataResponse<DecimalPercentV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::from_str_or_panic("latn"),
                &data_locale!("ar-EG"),
            ),
            ..Default::default()
        })
        .unwrap();

    // ar_eg Should resemble "#,##0‎%‎"
    let ar_eg_pattern = ar_eg.payload.get().to_owned();
    assert_eq!(ar_eg_pattern.percent_sign, "%");
    assert_writeable_eq!(
        ar_eg_pattern
            .unsigned_pattern
            .interpolate(["456", &ar_eg_pattern.percent_sign]),
        "456\u{200e}%\u{200e}"
    );
    assert_eq!(ar_eg_pattern.sign_position, SignPosition::BeforePattern);
}

#[test]
fn test_numbering_systems() {
    use icu::locale::data_locale;
    use writeable::assert_writeable_eq;

    let provider = SourceDataProvider::new_testing();

    // `arab` is the default numbering system of `ar-EG`, so the identifier has no attribute.
    let ar_eg: DataResponse<DecimalPercentV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_locale(&data_locale!("ar-EG")),
            ..Default::default()
        })
        .unwrap();

    // The ALM after the percent sign is a pattern literal.
    let ar_eg_pattern = ar_eg.payload.get();
    assert_eq!(ar_eg_pattern.percent_sign, "٪");
    assert_writeable_eq!(
        ar_eg_pattern
            .unsigned_pattern
            .interpolate(["456", &ar_eg_pattern.percent_sign]),
        "456٪\u{061C}"
    );
    assert_eq!(ar_eg_pattern.minus_sign, "\u{061C}-");
    assert_eq!(ar_eg_pattern.plus_sign, "\u{061C}+");

    // `latn` is the default numbering system of `ar`, so `arab` is a marker attribute.
    let ar_arab: DataResponse<DecimalPercentV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::from_str_or_panic("arab"),
                &data_locale!("ar"),
            ),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(ar_arab.payload.get(), ar_eg_pattern);

    // There is no identifier with the default numbering system as the attribute,
    // and none for a numbering system that the locale has no data for.
    for attributes in ["arab", "thai"] {
        let result: Result<DataResponse<DecimalPercentV1>, _> = provider.load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::from_str_or_panic(attributes),
                &data_locale!("ar-EG"),
            ),
            ..Default::default()
        });
        assert!(matches!(
            result,
            Err(DataError {
                kind: DataErrorKind::IdentifierNotFound,
                ..
            })
        ));
    }
}

#[test]
fn blo_test() {
    use icu::experimental::dimension::provider::percent::SignPosition;
    use writeable::assert_writeable_eq;

    let blo_positive_pattern = create_unsigned_pattern("% #,#0", "", "").unwrap();
    assert_writeable_eq!(blo_positive_pattern.interpolate(["123", "%"]), "% 123");

    assert_eq!(
        extract_sign_position("% #,#0", Some("% -#,#0")).unwrap(),
        SignPosition::BeforeNumber
    );
    assert_eq!(
        extract_sign_position("%#,##0", None).unwrap(),
        SignPosition::BeforePattern
    );
    assert!(extract_sign_position("#,##0%", Some("#,##0%-")).is_err());
}
