// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::CoverageLevel;
use crate::SourceDataProvider;
use crate::cldr_serde;
use crate::source::source_issue;
use icu::locale::LanguageIdentifier;
use icu::locale::fallback::provider::*;
use icu::locale::provider::*;
use icu::locale::subtags::{Language, Region, Script, region, script};
use icu_provider::prelude::*;
use std::collections::{BTreeMap, BTreeSet, HashSet};

impl DataProvider<LocaleLikelySubtagsExtendedV1> for SourceDataProvider {
    fn load(
        &self,
        req: DataRequest,
    ) -> Result<DataResponse<LocaleLikelySubtagsExtendedV1>, DataError> {
        self.check_req::<LocaleLikelySubtagsExtendedV1>(req)?;
        LikelySubtagsResources::try_from_cldr_cache(self.cldr()?)?.load(req)
    }
}

impl crate::IterableDataProviderCached<LocaleLikelySubtagsExtendedV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        Ok(HashSet::from_iter([Default::default()]))
    }
}

impl DataProvider<LocaleLikelySubtagsLanguageV1> for SourceDataProvider {
    fn load(
        &self,
        req: DataRequest,
    ) -> Result<DataResponse<LocaleLikelySubtagsLanguageV1>, DataError> {
        self.check_req::<LocaleLikelySubtagsLanguageV1>(req)?;
        LikelySubtagsResources::try_from_cldr_cache(self.cldr()?)?.load(req)
    }
}

impl crate::IterableDataProviderCached<LocaleLikelySubtagsLanguageV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        Ok(HashSet::from_iter([Default::default()]))
    }
}

impl DataProvider<LocaleLikelySubtagsScriptRegionV1> for SourceDataProvider {
    fn load(
        &self,
        req: DataRequest,
    ) -> Result<DataResponse<LocaleLikelySubtagsScriptRegionV1>, DataError> {
        self.check_req::<LocaleLikelySubtagsScriptRegionV1>(req)?;
        LikelySubtagsResources::try_from_cldr_cache(self.cldr()?)?.load(req)
    }
}

impl crate::IterableDataProviderCached<LocaleLikelySubtagsScriptRegionV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        Ok(HashSet::from_iter([Default::default()]))
    }
}

impl LikelySubtagsResources {
    // We need to store some und-S-R/und-S/und-R -> LSR expansion in `LikelySubtagsForLanguage::und`. For backward
    // compatibility, this is und-Latn-US.
    const UND_S: Script = script!("Latn");
    const UND_R: Region = region!("US");

    pub(crate) fn try_from_cldr_cache(
        cache: &super::super::CldrCache,
    ) -> Result<LikelySubtagsResources, DataError> {
        let likely_subtags: &cldr_serde::likely_subtags::Resource = cache
            .core()
            .read_and_parse("supplemental/likelySubtags.json")?;
        let territory_containment: &cldr_serde::territory_containment::Resource = cache
            .core()
            .read_and_parse("supplemental/territoryContainment.json")?;
        let core_languages = cache
            .locales([
                CoverageLevel::Basic,
                CoverageLevel::Moderate,
                CoverageLevel::Modern,
            ])?
            .into_iter()
            .map(|l| l.language)
            .filter(|l| !l.is_unknown())
            .collect();
        Ok(transform(
            likely_subtags.supplemental.likely_subtags.iter(),
            regions(territory_containment),
            core_languages,
        ))
    }
}

/// All regular regions in CLDR, i.e. no macroregions or deprecated regions.
fn regions(
    territory_containment: &cldr_serde::territory_containment::Resource,
) -> BTreeSet<Region> {
    let mut regions = BTreeSet::new();
    let mut containers = BTreeSet::new();
    for (key, containment) in &territory_containment.supplemental.territory_containment {
        if key.ends_with("-status-deprecated") {
            continue;
        }
        // Keys with a status suffix don't parse
        containers.extend(key.parse::<Region>().ok());
        regions.extend(containment.contains.iter().copied());
    }
    &regions - &containers
}

pub(crate) struct LikelySubtagsResources {
    language_script: BTreeMap<(Language, Script), Region>,
    language_region: BTreeMap<(Language, Region), Script>,
    language: BTreeMap<Language, (Script, Region)>,
    script_region: BTreeMap<(Script, Region), Language>,
    script: BTreeMap<Script, (Language, Region)>,
    region: BTreeMap<Region, (Language, Script)>,
    und_l: Language,
    core_languages: HashSet<Language>,
}

impl DataProvider<LocaleLikelySubtagsLanguageV1> for LikelySubtagsResources {
    fn load(
        &self,
        _req: DataRequest,
    ) -> Result<DataResponse<LocaleLikelySubtagsLanguageV1>, DataError> {
        let langs = LikelySubtagsForLanguage {
            language_script: self
                .language_script
                .iter()
                .filter(|&(&(l, _), _)| self.core_languages.contains(&l))
                .map(|((k1, k2), v)| {
                    (
                        (
                            k1.to_tinystr().to_unvalidated(),
                            k2.to_tinystr().to_unvalidated(),
                        ),
                        v,
                    )
                })
                .collect(),
            language_region: self
                .language_region
                .iter()
                .filter(|&(&(l, _), _)| self.core_languages.contains(&l))
                .map(|((k1, k2), v)| {
                    (
                        (
                            k1.to_tinystr().to_unvalidated(),
                            k2.to_tinystr().to_unvalidated(),
                        ),
                        v,
                    )
                })
                .collect(),
            language: self
                .language
                .iter()
                .filter(|&(&l, _)| self.core_languages.contains(&l))
                .map(|(k, v)| (k.to_tinystr().to_unvalidated(), v))
                .collect(),
            und: (self.und_l, Self::UND_S, Self::UND_R),
        };

        Ok(DataResponse {
            payload: DataPayload::from_owned(langs),
            metadata: Default::default(),
        })
    }
}

impl DataProvider<LocaleLikelySubtagsScriptRegionV1> for LikelySubtagsResources {
    fn load(
        &self,
        _req: DataRequest,
    ) -> Result<DataResponse<LocaleLikelySubtagsScriptRegionV1>, DataError> {
        let script_region = LikelySubtagsForScriptRegion {
            script_region: self
                .script_region
                .iter()
                .filter(|&(_, &l)| self.core_languages.contains(&l))
                .map(|((k1, k2), v)| {
                    (
                        (
                            k1.to_tinystr().to_unvalidated(),
                            k2.to_tinystr().to_unvalidated(),
                        ),
                        v,
                    )
                })
                .collect(),
            script: self
                .script
                .iter()
                .filter(|&(_, &(l, _))| self.core_languages.contains(&l))
                .map(|(k, v)| (k.to_tinystr().to_unvalidated(), v))
                .collect(),
            region: self
                .region
                .iter()
                .filter(|&(_, &(l, _))| self.core_languages.contains(&l))
                .map(|(k, v)| (k.to_tinystr().to_unvalidated(), v))
                .collect(),
        };

        Ok(DataResponse {
            payload: DataPayload::from_owned(script_region),
            metadata: Default::default(),
        })
    }
}

impl DataProvider<LocaleLikelySubtagsExtendedV1> for LikelySubtagsResources {
    fn load(
        &self,
        _req: DataRequest,
    ) -> Result<DataResponse<LocaleLikelySubtagsExtendedV1>, DataError> {
        let extended = LikelySubtagsExtended {
            language_script: self
                .language_script
                .iter()
                .filter(|&(&(l, _), _)| !self.core_languages.contains(&l))
                .map(|((k1, k2), v)| {
                    (
                        (
                            k1.to_tinystr().to_unvalidated(),
                            k2.to_tinystr().to_unvalidated(),
                        ),
                        v,
                    )
                })
                .collect(),
            language_region: self
                .language_region
                .iter()
                .filter(|&(&(l, _), _)| !self.core_languages.contains(&l))
                .map(|((k1, k2), v)| {
                    (
                        (
                            k1.to_tinystr().to_unvalidated(),
                            k2.to_tinystr().to_unvalidated(),
                        ),
                        v,
                    )
                })
                .collect(),
            language: self
                .language
                .iter()
                .filter(|&(&l, _)| !self.core_languages.contains(&l))
                .map(|(k, v)| (k.to_tinystr().to_unvalidated(), v))
                .collect(),
            script_region: self
                .script_region
                .iter()
                .filter(|&(_, &l)| !self.core_languages.contains(&l))
                .map(|((k1, k2), v)| {
                    (
                        (
                            k1.to_tinystr().to_unvalidated(),
                            k2.to_tinystr().to_unvalidated(),
                        ),
                        v,
                    )
                })
                .collect(),
            script: self
                .script
                .iter()
                .filter(|&(_, &(l, _))| !self.core_languages.contains(&l))
                .map(|(k, v)| (k.to_tinystr().to_unvalidated(), v))
                .collect(),
            region: self
                .region
                .iter()
                .filter(|&(_, &(l, _))| !self.core_languages.contains(&l))
                .map(|(k, v)| (k.to_tinystr().to_unvalidated(), v))
                .collect(),
        };

        Ok(DataResponse {
            payload: DataPayload::from_owned(extended),
            metadata: Default::default(),
        })
    }
}

pub(crate) fn transform<'x>(
    it: impl Iterator<Item = (&'x LanguageIdentifier, &'x LanguageIdentifier)> + 'x,
    regions: impl IntoIterator<Item = Region> + Clone,
    core_languages: HashSet<Language>,
) -> LikelySubtagsResources {
    let mut language_script = BTreeMap::new();
    let mut language_region = BTreeMap::new();
    let mut language = BTreeMap::new();
    let mut script_region = BTreeMap::new();
    let mut script = BTreeMap::new();
    let mut region = BTreeMap::new();

    let mut und_l = None;

    for entry in it {
        // Computes the delta of the entry and assigns to the pattern.
        // Errors if the delta is not assignable to the pattern.
        macro_rules! with_diff {
            ($pat:pat => $stmt:expr ) => {
                if let $pat = (
                    if entry.0.language != entry.1.language {
                        entry.1.language
                    } else {
                        Language::UNKNOWN
                    },
                    if entry.0.script != entry.1.script {
                        entry.1.script
                    } else {
                        None
                    },
                    if entry.0.region != entry.1.region {
                        entry.1.region
                    } else {
                        None
                    },
                ) {
                    $stmt;
                } else {
                    log::error!(
                        "The expansion {:?} -> {:?} can not be stored in the pattern {}, skipping",
                        entry.0,
                        entry.1,
                        stringify!($pat)
                    );
                    continue;
                }
            };
        }

        if !entry.0.language.is_unknown() {
            let l = entry.0.language;
            if let Some(s) = entry.0.script {
                with_diff!((Language::UNKNOWN, None, Some(r)) => language_script.insert((l, s), r));
            } else if let Some(r) = entry.0.region {
                with_diff!((Language::UNKNOWN, Some(s), None) => language_region.insert((l, r), s));
            } else {
                with_diff!((Language::UNKNOWN, Some(s), Some(r)) => language.insert(l, (s, r)));
            }
        } else if let Some(s) = entry.0.script {
            if let Some(r) = entry.0.region {
                with_diff!((l, None, None) => script_region.insert((s, r), l));
            } else {
                with_diff!((l, None, Some(r)) => script.insert(s, (l, r)));
            }
        } else if let Some(r) = entry.0.region {
            with_diff!((l, Some(s), None) => region.insert(r, (l, s)));
        } else {
            with_diff!((l, Some(LikelySubtagsResources::UND_S), Some(LikelySubtagsResources::UND_R)) => {
                // CLDR <= 49 has a und->en-Latn-US expansion, which is stored in the und_l field.
                // Runtime code treats the field as
                // * und-Latn-US->en-Latn-US
                // * und-US->en-Latn-US
                // * und-Latn->en-Latn-US (with lower priority than any und-R expansion)
                und_l = Some(l);
                // CLDR <= 49 has no und-R expansions for regions that are covered by this expansion
                // (e.g. und-GB->en-Latn-GB), so backfill these.
                for r in regions.clone() {
                    if r != LikelySubtagsResources::UND_R {
                        region.entry(r).or_insert((l, LikelySubtagsResources::UND_S));
                    }
                }
            });
        }
    }

    let und_l = match und_l {
        Some(l) => l,
        None => {
            // CLDR >= 50 doesn't have an und->en-Latn-US expansion anymore. However, we still need
            // to put something in our data struct, and we can use it to reduce data size a bit.

            let (und_l, r) = script
                .remove(&LikelySubtagsResources::UND_S)
                .expect("CLDR has neither an und nor an und-Latn expansion");
            if r != LikelySubtagsResources::UND_R {
                source_issue!(
                    Default::default(),
                    "cannot store in und: und-Latn -> {und_l}-Latn-{r}"
                );
            }
            match region.remove(&LikelySubtagsResources::UND_R) {
                Some((l, s)) if (l, s) == (und_l, LikelySubtagsResources::UND_S) => {}
                Some((l, s)) => source_issue!(
                    Default::default(),
                    "cannot store in und: und-US -> {l}-{s}-US"
                ),
                None => source_issue!(
                    Default::default(),
                    "cannot store in und: no mapping for und-US"
                ),
            }

            // We need to look up und-Latn before und-R, but the special und-S expansion has lower
            // priority than und-R expansions. So we need explicit und-Latn-R expansions for
            // regions whose und-R expansion has a different language...
            for (&r, &(l, _)) in &region {
                if l != und_l {
                    script_region
                        .entry((LikelySubtagsResources::UND_S, r))
                        .or_insert(und_l);
                }
            }
            // ...and und-Latn-R expansions that yield the same language as the und-R expansion
            // are redundant.
            script_region.retain(|&(s, r), l| {
                s != LikelySubtagsResources::UND_S
                    || *l != region.get(&r).map_or(und_l, |&(l, _)| l)
            });

            und_l
        }
    };

    LikelySubtagsResources {
        language_script,
        language_region,
        language,
        script_region,
        script,
        region,
        und_l,
        core_languages,
    }
}

#[test]
fn test_basic() {
    use icu::locale::subtags::{language, region, script};

    let provider = SourceDataProvider::new_testing();
    let result_common_sr: DataResponse<LocaleLikelySubtagsScriptRegionV1> =
        provider.load(Default::default()).unwrap();
    let result_extended: DataResponse<LocaleLikelySubtagsExtendedV1> =
        provider.load(Default::default()).unwrap();

    let entry = result_common_sr
        .payload
        .get()
        .script
        .get_copied(&script!("Hant").to_tinystr().to_unvalidated())
        .unwrap();
    assert_eq!(entry.0, language!("zh"));
    assert_eq!(entry.1, region!("TW"));

    let entry = result_extended
        .payload
        .get()
        .script
        .get_copied(&script!("Glag").to_tinystr().to_unvalidated())
        .unwrap();
    assert_eq!(entry.0, language!("cu"));
    assert_eq!(entry.1, region!("BG"));
}

#[test]
fn test_exhaustive() {
    use icu::locale::langid;

    let provider = SourceDataProvider::new_testing();
    let expander = icu::locale::LocaleExpander::try_new_extended_unstable(&provider).unwrap();

    for (source, mut expected) in provider
        .cldr()
        .unwrap()
        .core()
        .read_and_parse::<cldr_serde::likely_subtags::Resource>("supplemental/likelySubtags.json")
        .unwrap()
        .supplemental
        .likely_subtags
        .clone()
        .into_iter()
        .chain([
            (langid!("tlh"), langid!("tlh")),
            (langid!("tlh-Arab"), langid!("tlh-Arab")),
            (langid!("tlh-Latn"), langid!("tlh-Latn")),
            (langid!("tlh-US"), langid!("tlh-US")),
            (langid!("tlh-SA"), langid!("tlh-SA")),
            // Regions without und-R expansion use the und expansion
            (langid!("und-GB"), langid!("en-Latn-GB")),
            // ... but macroregions don't
            (langid!("und-001"), langid!("und-001")),
            // ... and it has lower priority than und-R expansions
            (langid!("und-Latn-AT"), langid!("de-Latn-AT")),
        ])
    {
        if source.is_unknown() {
            expected = LanguageIdentifier::UNKNOWN;
        }

        let mut actual = source.clone();
        let r = expander.maximize(&mut actual);
        assert_eq!(
            r,
            if source != expected {
                icu::locale::TransformResult::Modified
            } else {
                icu::locale::TransformResult::Unmodified
            }
        );
        assert_eq!(actual, expected);

        assert_eq!(expander.get_likely_script(&source), expected.script);
    }
}
