// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::SourceDataProvider;
use crate::cldr_serde;

use icu::locale::fallback::provider::*;
use icu::locale::subtags::{Language, Region, Script, script};
use icu_provider::prelude::*;
use potential_utf::PotentialUtf8;
use std::collections::{BTreeMap, HashSet};
use writeable::Writeable;

impl DataProvider<LocaleParentsV1> for SourceDataProvider {
    fn load(&self, req: DataRequest) -> Result<DataResponse<LocaleParentsV1>, DataError> {
        self.check_req::<LocaleParentsV1>(req)?;
        let parents_data: &cldr_serde::parent_locales::Resource = self
            .cldr()?
            .core()
            .read_and_parse("supplemental/parentLocales.json")?;

        let likely_subtags = DataProvider::<LocaleLikelySubtagsLanguageV1>::load(self, req)?;

        let metadata = DataResponseMetadata::default();
        Ok(DataResponse {
            metadata,
            payload: DataPayload::from_owned(parents_from_cldr(
                parents_data,
                likely_subtags.payload.get(),
            )),
        })
    }
}

impl crate::IterableDataProviderCached<LocaleParentsV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        Ok(HashSet::from_iter([Default::default()]))
    }
}

/// Removes the script if it is implied by the language and region.
///
/// This matches `LocaleFallbacker`'s normalization, which is applied to
/// locales before they are looked up in the parents map.
fn remove_implied_script(
    likely_subtags: &LikelySubtagsForLanguage,
    language: Language,
    script: &mut Option<Script>,
    region: Option<Region>,
) {
    let implied_script = region
        .and_then(|region| {
            likely_subtags.language_region.get_copied(&(
                language.to_tinystr().to_unvalidated(),
                region.to_tinystr().to_unvalidated(),
            ))
        })
        .or_else(|| {
            likely_subtags
                .language
                .get_copied(&language.to_tinystr().to_unvalidated())
                .map(|(s, _r)| s)
        });
    if *script == implied_script {
        *script = None;
    }
}

fn parents_from_cldr(
    source_data: &cldr_serde::parent_locales::Resource,
    likely_subtags: &LikelySubtagsForLanguage,
) -> Parents<'static> {
    let mut parents = BTreeMap::<_, (Language, Option<Script>, Option<Region>)>::new();

    for (source, target) in source_data.supplemental.parent_locales.parent_locale.iter() {
        assert!(!source.language.is_unknown());
        if source.script.is_some() && source.region.is_none() && target.is_unknown() {
            // We always fall back from language-script to und
            continue;
        }
        // The fallbacker looks up and produces normalized locales, so
        // `zh-Hant-MO -> zh-Hant-HK` has to be stored as `zh-MO -> zh-HK`.
        let mut source = source.clone();
        remove_implied_script(
            likely_subtags,
            source.language,
            &mut source.script,
            source.region,
        );
        let (language, mut script, region) = target.into();
        remove_implied_script(likely_subtags, language, &mut script, region);
        let previous = parents.insert(
            source.write_to_string().into_owned(),
            (language, script, region),
        );
        assert_eq!(previous, None, "duplicate parent for {source}");
    }

    parents.insert(
        "und-Hant".into(),
        (Language::UNKNOWN, Some(script!("Hani")), None),
    );
    parents.insert(
        "und-Hans".into(),
        (Language::UNKNOWN, Some(script!("Hani")), None),
    );

    Parents {
        parents: parents
            .iter()
            .map(|(k, v)| (<&PotentialUtf8>::from(k.as_str()), v))
            .collect(),
    }
}

#[test]
fn test_basic() {
    use icu::locale::{LanguageIdentifier, langid};

    let provider = SourceDataProvider::new_testing();

    let parents: DataResponse<LocaleParentsV1> = provider.load(Default::default()).unwrap();

    let get = |key: &str| {
        parents
            .payload
            .get()
            .parents
            .get_copied(key.into())
            .map(LanguageIdentifier::from)
    };

    assert_eq!(get("en-150"), Some(langid!("en-001")));
    assert_eq!(get("hi-Latn"), Some(langid!("en-IN")));
    // Keys and values are normalized like `LocaleFallbacker` normalizes its
    // input: CLDR has `zh-Hant-MO -> zh-Hant-HK`, but `Hant` is implied.
    assert_eq!(get("zh-MO"), Some(langid!("zh-HK")));
    assert_eq!(get("zh-Hant-MO"), None);
}

#[test]
fn test_keys_are_normalized() {
    use icu::locale::LanguageIdentifier;
    use icu::locale::fallback::{LocaleFallbackConfig, LocaleFallbacker};

    let provider = SourceDataProvider::new_testing();
    let fallbacker = LocaleFallbacker::try_new_unstable(&provider).unwrap();
    let fallbacker = fallbacker.for_config(LocaleFallbackConfig::default());

    let parents: DataResponse<LocaleParentsV1> = provider.load(Default::default()).unwrap();

    // A key that the fallbacker normalizes to something else can never be found
    let parents = &parents.payload.get().parents;
    for key in parents.iter_keys() {
        let (language, script, region) = parents.get_copied(key).unwrap();
        let key = core::str::from_utf8(key.as_bytes()).unwrap();
        for langid in [
            key.parse::<LanguageIdentifier>().unwrap(),
            LanguageIdentifier::from((language, script, region)),
        ] {
            let normalized = fallbacker.fallback_for((&langid).into());
            assert_eq!(
                normalized.get().to_string(),
                langid.to_string(),
                "parents entry for {key}"
            );
        }
    }
}
