// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use icu_locale_core::{data_locale, locale};
use icu_plurals::{PluralCategory, PluralRules, provider::PluralsCardinalV1};
use icu_provider::prelude::*;

#[test]
fn test_plural_rules() {
    assert_eq!(
        PluralRules::try_new(locale!("en").into(), Default::default())
            .unwrap()
            .category_for(5_usize),
        PluralCategory::Other
    );
}

#[test]
fn test_static_load_works() {
    DataProvider::<PluralsCardinalV1>::load(
        &icu_plurals::provider::Baked,
        DataRequest {
            id: DataIdentifierBorrowed::for_locale(&data_locale!("en")),
            ..Default::default()
        },
    )
    .expect("Failed to load payload");
}

#[test]
fn test_plural_category_all() {
    let categories: Vec<PluralCategory> = PluralCategory::all().collect();

    assert_eq!(categories.len(), 6);

    assert_eq!(categories[0], PluralCategory::Few);
    assert_eq!(categories[1], PluralCategory::Many);
    assert_eq!(categories[2], PluralCategory::One);
    assert_eq!(categories[3], PluralCategory::Other);
    assert_eq!(categories[4], PluralCategory::Two);
    assert_eq!(categories[5], PluralCategory::Zero);
}

#[test]
fn test_script_locales() {
    // A locale with a script has the plural rules of its language, not those of the root.
    for (locale, number, expected) in [
        (locale!("sr-Latn"), 2_usize, PluralCategory::Few),
        (locale!("sr-Latn-ME"), 2, PluralCategory::Few),
        // The likely script of `sr-ME` is `Latn`.
        (locale!("sr-ME"), 2, PluralCategory::Few),
        (locale!("bs-Cyrl"), 2, PluralCategory::Few),
        (locale!("uz-Cyrl"), 1, PluralCategory::One),
        // The parent locale of `hi-Latn` is `en-IN`. In `en`, 0 is `other`.
        (locale!("hi-Latn"), 0, PluralCategory::One),
    ] {
        assert_eq!(
            PluralRules::try_new_cardinal(locale.clone().into())
                .unwrap()
                .category_for(number),
            expected,
            "{locale}"
        );
    }

    assert_eq!(
        PluralRules::try_new_ordinal(locale!("kk-Arab").into())
            .unwrap()
            .category_for(6_usize),
        PluralCategory::Many
    );
}
