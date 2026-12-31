// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[cfg(feature = "unstable")]
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;

use crate::IterableDataProviderCached;
use crate::SourceDataProvider;
use crate::cldr_serde;
use icu::locale::LanguageIdentifier;
#[cfg(feature = "unstable")]
use icu::plurals::PluralCategory;
use icu::plurals::provider::rules::runtime::ast::Rule;
use icu::plurals::provider::*;
use icu_provider::prelude::*;
#[cfg(feature = "unstable")]
use zerovec::ZeroMap;

impl SourceDataProvider {
    fn get_rules_for(
        &self,
        marker: DataMarkerInfo,
    ) -> Result<&cldr_serde::plurals::Rules, DataError> {
        if marker == PluralsCardinalV1::INFO {
            self.cldr()?
                .core()
                .read_and_parse::<cldr_serde::plurals::Resource>("supplemental/plurals.json")?
                .supplemental
                .plurals_type_cardinal
                .as_ref()
        } else if marker == PluralsOrdinalV1::INFO {
            self.cldr()?
                .core()
                .read_and_parse::<cldr_serde::plurals::Resource>("supplemental/ordinals.json")?
                .supplemental
                .plurals_type_ordinal
                .as_ref()
        } else {
            None
        }
        .ok_or(DataError::custom("Unknown marker for PluralRules"))
    }

    #[cfg(feature = "unstable")]
    fn get_plural_ranges(&self) -> Result<&cldr_serde::plural_ranges::PluralRanges, DataError> {
        Ok(&self
            .cldr()?
            .core()
            .read_and_parse::<cldr_serde::plural_ranges::Resource>(
                "supplemental/pluralRanges.json",
            )?
            .supplemental
            .plurals)
    }

    /// Returns the `language-script` locales in CLDR's parent locales, each with its language.
    ///
    /// CLDR does not use the parent locales of the main component for plural rules
    /// ([UTS #35]), so a locale without plural rules of its own has the rules of its
    /// language: `sr-Latn` has the rules of `sr`. Locale fallback does not get there.
    /// It goes from `sr-Latn` to `und`, and from `hi-Latn` to `en-IN`. So these locales
    /// get the plural data of their language under their own identifier.
    ///
    /// [UTS #35]: https://unicode.org/reports/tr35/#Parent_Locales
    fn script_locales_with_language(
        &self,
    ) -> Result<impl Iterator<Item = (&LanguageIdentifier, LanguageIdentifier)>, DataError> {
        Ok(self
            .cldr()?
            .core()
            .read_and_parse::<cldr_serde::parent_locales::Resource>(
                "supplemental/parentLocales.json",
            )?
            .supplemental
            .parent_locales
            .parent_locale
            .keys()
            .filter(|locale| {
                locale.script.is_some() && locale.region.is_none() && locale.variants.is_empty()
            })
            .map(|locale| (locale, LanguageIdentifier::from(locale.language))))
    }

    /// Returns the plural data of `locale` in `data`: its own entry or, for a
    /// `language-script` locale without one, the entry of its language.
    fn plural_data_for<'a, T>(
        &self,
        data: &'a HashMap<LanguageIdentifier, T>,
        locale: &DataLocale,
    ) -> Result<&'a T, DataError> {
        let langid = LanguageIdentifier::from((locale.language, locale.script, locale.region));
        if let Some(own) = data.get(&langid) {
            return Ok(own);
        }
        self.script_locales_with_language()?
            .find(|(script_locale, _)| **script_locale == langid)
            .and_then(|(_, language)| data.get(&language))
            .ok_or(DataErrorKind::IdentifierNotFound.into_error())
    }

    /// Returns the identifiers that [`Self::plural_data_for`] finds data for.
    fn plural_ids<T>(
        &self,
        data: &HashMap<LanguageIdentifier, T>,
    ) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        Ok(data
            .keys()
            .chain(
                self.script_locales_with_language()?
                    .filter(|(_, language)| data.contains_key(language))
                    .map(|(script_locale, _)| script_locale),
            )
            .map(|locale| DataIdentifierCow::from_locale(DataLocale::from(locale)))
            .collect())
    }
}

macro_rules! implement {
    ($marker:ident) => {
        impl DataProvider<$marker> for SourceDataProvider {
            fn load(&self, req: DataRequest) -> Result<DataResponse<$marker>, DataError> {
                self.check_req::<$marker>(req)?;
                Ok(DataResponse {
                    metadata: Default::default(),
                    payload: DataPayload::from_owned(PluralRulesData::from(self.plural_data_for(
                        &self.get_rules_for(<$marker>::INFO)?.0,
                        req.id.locale,
                    )?)),
                })
            }
        }

        impl IterableDataProviderCached<$marker> for SourceDataProvider {
            fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
                self.plural_ids(&self.get_rules_for(<$marker>::INFO)?.0)
            }
        }
    };
}

implement!(PluralsCardinalV1);
implement!(PluralsOrdinalV1);

impl From<&cldr_serde::plurals::LocalePluralRules> for PluralRulesData<'static> {
    fn from(other: &cldr_serde::plurals::LocalePluralRules) -> Self {
        /// Removes samples from plural rule strings. Takes an owned [`String`] reference and
        /// returns a new [`String`] in a [`Cow::Owned`].
        fn convert(s: &str) -> Rule<'static> {
            s.parse().expect("Rule parsing failed.")
        }
        Self {
            zero: other.zero.as_deref().map(convert),
            one: other.one.as_deref().map(convert),
            two: other.two.as_deref().map(convert),
            few: other.few.as_deref().map(convert),
            many: other.many.as_deref().map(convert),
        }
    }
}

#[cfg(feature = "unstable")]
impl DataProvider<PluralsRangesV1> for SourceDataProvider {
    fn load(&self, req: DataRequest) -> Result<DataResponse<PluralsRangesV1>, DataError> {
        self.check_req::<PluralsRangesV1>(req)?;
        if req.id.locale.is_unknown() {
            Ok(DataResponse {
                metadata: Default::default(),
                payload: DataPayload::from_owned(PluralRanges {
                    ranges: ZeroMap::default(),
                }),
            })
        } else {
            Ok(DataResponse {
                metadata: Default::default(),
                payload: DataPayload::from_owned(PluralRanges::from(
                    self.plural_data_for(&self.get_plural_ranges()?.0, req.id.locale)?,
                )),
            })
        }
    }
}

#[cfg(feature = "unstable")]
impl IterableDataProviderCached<PluralsRangesV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        let mut ids = self.plural_ids(&self.get_plural_ranges()?.0)?;
        // `und` is not included in the locales of plural ranges.
        ids.insert(Default::default());
        Ok(ids)
    }
}

#[cfg(feature = "unstable")]
impl From<&cldr_serde::plural_ranges::LocalePluralRanges> for PluralRanges<'static> {
    fn from(other: &cldr_serde::plural_ranges::LocalePluralRanges) -> Self {
        fn convert(s: &str) -> RawPluralCategory {
            PluralCategory::get_for_cldr_string(s)
                .expect("category parsing failed.")
                .into()
        }
        let mut map: BTreeMap<(RawPluralCategory, RawPluralCategory), RawPluralCategory> =
            BTreeMap::new();
        for (range, result) in &other.0 {
            let start = convert(&range.start);
            let end = convert(&range.end);
            let result = convert(result);

            // <https://unicode.org/reports/tr35/tr35-numbers.html#Plural_Ranges>
            // "If there is no value for a <start,end> pair, the default result is end."
            //
            // We can use that to save a lot of memory by not inserting the ranges that
            // have end == result.
            if end != result {
                map.insert((start, end), result);
            }
        }

        PluralRanges {
            ranges: map
                .into_iter()
                .map(|((start, end), result)| {
                    (UnvalidatedPluralRange::from_range(start, end), result)
                })
                .collect(),
        }
    }
}

#[test]
fn test_basic() {
    use icu::locale::data_locale;

    let provider = SourceDataProvider::new_testing();

    // Spot-check locale 'cs' since it has some interesting entries
    let cs_rules: DataResponse<PluralsCardinalV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_locale(&data_locale!("cs")),
            ..Default::default()
        })
        .unwrap();

    assert_eq!(None, cs_rules.payload.get().zero);
    assert_eq!(
        Some("i = 1 and v = 0".parse().expect("Failed to parse rule")),
        cs_rules.payload.get().one
    );
    assert_eq!(None, cs_rules.payload.get().two);
    assert_eq!(
        Some("i = 2..4 and v = 0".parse().expect("Failed to parse rule")),
        cs_rules.payload.get().few
    );
    assert_eq!(
        Some("v != 0".parse().expect("Failed to parse rule")),
        cs_rules.payload.get().many
    );
}

#[test]
#[cfg(feature = "unstable")]
fn test_ranges() {
    use icu::locale::data_locale;

    let provider = SourceDataProvider::new_testing();

    // locale 'sl' seems to have a lot of interesting cases.
    let plural_ranges: DataResponse<PluralsRangesV1> = provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_locale(&data_locale!("sl")),
            ..Default::default()
        })
        .unwrap();

    assert_eq!(
        plural_ranges
            .payload
            .get()
            .ranges
            .get_copied(&UnvalidatedPluralRange::from_range(
                RawPluralCategory::Few,
                RawPluralCategory::One
            )),
        Some(RawPluralCategory::Few)
    );
    assert_eq!(
        plural_ranges
            .payload
            .get()
            .ranges
            .get_copied(&UnvalidatedPluralRange::from_range(
                RawPluralCategory::Other,
                RawPluralCategory::One
            )),
        Some(RawPluralCategory::Few)
    );
    assert!(
        plural_ranges
            .payload
            .get()
            .ranges
            .get_copied(&UnvalidatedPluralRange::from_range(
                RawPluralCategory::Zero,
                RawPluralCategory::One
            ))
            .is_none()
    );
    assert!(
        plural_ranges
            .payload
            .get()
            .ranges
            .get_copied(&UnvalidatedPluralRange::from_range(
                RawPluralCategory::One,
                RawPluralCategory::Zero
            ))
            .is_none()
    );

    // tests that the space optimization succeeds
    assert!(
        plural_ranges
            .payload
            .get()
            .ranges
            .get_copied(&UnvalidatedPluralRange::from_range(
                RawPluralCategory::One,
                RawPluralCategory::Other
            ))
            .is_none()
    );
    assert!(
        plural_ranges
            .payload
            .get()
            .ranges
            .get_copied(&UnvalidatedPluralRange::from_range(
                RawPluralCategory::Few,
                RawPluralCategory::Two
            ))
            .is_none()
    );
}

#[test]
fn test_script_locales() {
    use icu::locale::data_locale;

    let provider = SourceDataProvider::new_testing();
    let load = |locale: DataLocale| {
        DataProvider::<PluralsCardinalV1>::load(
            &provider,
            DataRequest {
                id: DataIdentifierBorrowed::for_locale(&locale),
                ..Default::default()
            },
        )
    };

    // CLDR has no plural rules for `sr-Latn`. It has the rules of `sr`.
    let sr = load(data_locale!("sr")).unwrap();
    let sr_latn = load(data_locale!("sr-Latn")).unwrap();
    assert!(sr.payload.get().few.is_some());
    assert_eq!(sr_latn.payload.get(), sr.payload.get());

    // The parent locale of `hi-Latn` is `en-IN`. It has the rules of `hi`, not those of `en`.
    let hi = load(data_locale!("hi")).unwrap();
    let hi_latn = load(data_locale!("hi-Latn")).unwrap();
    let en = load(data_locale!("en")).unwrap();
    assert_eq!(hi_latn.payload.get(), hi.payload.get());
    assert_ne!(hi_latn.payload.get(), en.payload.get());

    let ids = IterableDataProviderCached::<PluralsCardinalV1>::iter_ids_cached(&provider).unwrap();
    assert!(ids.contains(&DataIdentifierCow::from_locale(data_locale!("sr-Latn"))));
    assert!(ids.contains(&DataIdentifierCow::from_locale(data_locale!("hi-Latn"))));

    // A script locale that is not in CLDR's parent locales has no data.
    assert!(!ids.contains(&DataIdentifierCow::from_locale(data_locale!("ru-Latn"))));
    core::assert_matches!(
        load(data_locale!("ru-Latn")),
        Err(DataError {
            kind: DataErrorKind::IdentifierNotFound,
            ..
        })
    );
}

#[test]
#[cfg(feature = "unstable")]
fn test_ranges_script_locales() {
    use icu::locale::data_locale;

    let provider = SourceDataProvider::new_testing();
    let load = |locale: DataLocale| {
        DataProvider::<PluralsRangesV1>::load(
            &provider,
            DataRequest {
                id: DataIdentifierBorrowed::for_locale(&locale),
                ..Default::default()
            },
        )
    };

    // CLDR has no plural ranges for `sd-Deva`. It has the ranges of `sd`.
    let sd = load(data_locale!("sd")).unwrap();
    let sd_deva = load(data_locale!("sd-Deva")).unwrap();
    assert_eq!(
        sd.payload
            .get()
            .ranges
            .get_copied(&UnvalidatedPluralRange::from_range(
                RawPluralCategory::One,
                RawPluralCategory::One
            )),
        Some(RawPluralCategory::Other)
    );
    assert_eq!(sd_deva.payload.get(), sd.payload.get());

    let ids = IterableDataProviderCached::<PluralsRangesV1>::iter_ids_cached(&provider).unwrap();
    assert!(ids.contains(&DataIdentifierCow::from_locale(data_locale!("sd-Deva"))));
    assert!(ids.contains(&DataIdentifierCow::from_locale(data_locale!("und"))));
}
