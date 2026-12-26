// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::SourceDataProvider;
use crate::cldr_serde;
use crate::source::source_issue;

use icu::locale::fallback::provider::*;
use icu::locale::subtags::{Language, Region, Script, script};
use icu_provider::prelude::*;
use potential_utf::PotentialUtf8;
use std::collections::{BTreeMap, HashSet};
use writeable::Writeable;

impl DataProvider<LocaleParentsV1> for SourceDataProvider {
    fn load(&self, req: DataRequest) -> Result<DataResponse<LocaleParentsV1>, DataError> {
        self.check_req::<LocaleParentsV1>(req)?;
        let cldr = self.cldr()?;
        let parents_data: &cldr_serde::parent_locales::Resource = cldr
            .core()
            .read_and_parse("supplemental/parentLocales.json")?;

        let mut parents = BTreeMap::<_, (Language, Option<Script>, Option<Region>)>::new();

        for (source, target) in parents_data
            .supplemental
            .parent_locales
            .parent_locale
            .iter()
        {
            let source = DataLocale::from(source);
            let target = DataLocale::from(target);

            if source.language.is_unknown() {
                source_issue!(DataLocale::default(), "und parent source {source}");
            }
            if source.script.is_some() && source.region.is_none() && target.is_unknown() {
                // We always fall back from language-script to und
                continue;
            }
            // The data struct requires minimized locales, so
            // `zh-Hant-MO -> zh-Hant-HK` has to be stored as `zh-MO -> zh-HK`.
            let source = cldr.remove_script_extended(&source)?.unwrap_or(source);
            let target = cldr.remove_script_extended(&target)?.unwrap_or(target);
            let previous = parents.insert(
                source.write_to_string().into_owned(),
                (target.language, target.script, target.region),
            );
            if previous.is_some() {
                source_issue!(DataLocale::default(), "duplicate parent for {source}");
            }
        }

        parents.insert(
            "und-Hant".into(),
            (Language::UNKNOWN, Some(script!("Hani")), None),
        );
        parents.insert(
            "und-Hans".into(),
            (Language::UNKNOWN, Some(script!("Hani")), None),
        );

        Ok(DataResponse {
            metadata: DataResponseMetadata::default(),
            payload: DataPayload::from_owned({
                Parents {
                    parents: parents
                        .iter()
                        .map(|(k, v)| (<&PotentialUtf8>::from(k.as_str()), v))
                        .collect(),
                }
            }),
        })
    }
}

impl crate::IterableDataProviderCached<LocaleParentsV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        Ok(HashSet::from_iter([Default::default()]))
    }
}

#[test]
fn test_basic() {
    use icu::locale::{LanguageIdentifier, langid};

    let provider = SourceDataProvider::new_testing();

    let parents: DataResponse<LocaleParentsV1> = provider.load(Default::default()).unwrap();

    let parent = |key: &str| {
        parents
            .payload
            .get()
            .parents
            .get_copied(key.into())
            .map(LanguageIdentifier::from)
    };

    assert_eq!(parent("en-150"), Some(langid!("en-001")));
    assert_eq!(parent("hi-Latn"), Some(langid!("en-IN")));
    // Keys and values are minimized like `LocaleFallbacker` minimizes its
    // input: CLDR has `zh-Hant-MO -> zh-Hant-HK`, but `Hant` is implied.
    assert_eq!(parent("zh-MO"), Some(langid!("zh-HK")));
    assert_eq!(parent("zh-Hant-MO"), None);
}

#[test]
fn test_minimized() {
    use icu::locale::fallback::{LocaleFallbackConfig, LocaleFallbacker};

    let provider = SourceDataProvider::new_testing();
    let fallbacker = LocaleFallbacker::try_new_unstable(&provider).unwrap();
    let fallbacker = fallbacker.for_config(LocaleFallbackConfig::default());

    let parents: DataResponse<LocaleParentsV1> = provider.load(Default::default()).unwrap();

    for (source, target) in parents.payload.get().parents.iter_copied_values() {
        let source = DataLocale::try_from_utf8(source.as_bytes()).unwrap();
        let target = DataLocale::from(target);
        assert_eq!(
            fallbacker.fallback_for(source).get(),
            &source,
            "parents entry for {source} -> {target}"
        );
        assert_eq!(
            fallbacker.fallback_for(target).get(),
            &target,
            "parents entry for {source} -> {target}"
        );
    }
}
