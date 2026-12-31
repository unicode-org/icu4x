// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use elsa::sync::FrozenMap;
use icu_locale_fallback::LocaleFallbacker;
use icu_provider::export::ExportMarker;
use icu_provider::hello_world::HelloWorld;
use icu_provider::marker::OverlayBase;
use icu_provider::prelude::*;
use icu_provider_export::prelude::*;
use postcard::ser_flavors::{AllocVec, Flavor};
use std::collections::{BTreeMap, BTreeSet};

icu_provider::data_marker!(TestBaseV1, HelloWorld<'static>);
icu_provider::data_marker!(
    TestOverlayAlwaysV1,
    HelloWorld<'static>,
    overlay_base = Some(OverlayBase::always(&TestBaseV1::INFO)),
);
icu_provider::data_marker!(
    TestOverlayExactV1,
    HelloWorld<'static>,
    overlay_base = Some(OverlayBase::exact_version_only(&TestBaseV1::INFO)),
);
icu_provider::data_marker!(
    TestChainV1,
    HelloWorld<'static>,
    overlay_base = Some(OverlayBase::always(&TestOverlayAlwaysV1::INFO)),
);

struct MultiMarkerProvider {
    markers: BTreeMap<DataMarkerInfo, BTreeMap<(&'static str, &'static str), &'static str>>,
}

impl MultiMarkerProvider {
    fn load_raw(
        &self,
        marker: DataMarkerInfo,
        req: DataRequest,
    ) -> Result<HelloWorld<'static>, DataError> {
        let map = self
            .markers
            .get(&marker)
            .ok_or_else(|| DataErrorKind::MarkerNotFound.with_req(marker, req))?;
        let locale_str = req.id.locale.to_string();
        let val = map
            .get(&(locale_str.as_str(), req.id.marker_attributes.as_str()))
            .ok_or_else(|| DataErrorKind::IdentifierNotFound.with_req(marker, req))?;
        Ok(HelloWorld {
            message: (*val).into(),
        })
    }

    fn iter_for(&self, marker: DataMarkerInfo) -> BTreeSet<DataIdentifierCow<'static>> {
        self.markers
            .get(&marker)
            .map(|map| {
                map.keys()
                    .map(|(l, a)| {
                        DataIdentifierCow::from_owned(
                            DataMarkerAttributes::from_str_or_panic(a).to_owned(),
                            l.parse().unwrap(),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

macro_rules! impl_provider {
    ($marker:ident) => {
        impl DataProvider<$marker> for MultiMarkerProvider {
            fn load(&self, req: DataRequest) -> Result<DataResponse<$marker>, DataError> {
                Ok(DataResponse {
                    metadata: Default::default(),
                    payload: DataPayload::from_owned(self.load_raw($marker::INFO, req)?),
                })
            }
        }

        impl IterableDataProvider<$marker> for MultiMarkerProvider {
            fn iter_ids(&self) -> Result<BTreeSet<DataIdentifierCow<'_>>, DataError> {
                Ok(self.iter_for($marker::INFO))
            }
        }
    };
}

impl_provider!(TestBaseV1);
impl_provider!(TestOverlayAlwaysV1);
impl_provider!(TestOverlayExactV1);
impl_provider!(TestChainV1);

extern crate alloc;
icu_provider::export::make_exportable_provider!(
    MultiMarkerProvider,
    [
        TestBaseV1,
        TestOverlayAlwaysV1,
        TestOverlayExactV1,
        TestChainV1,
    ]
);

struct RecordingExporter {
    exact_version_only: bool,
    entries: FrozenMap<(DataMarkerInfo, String), Vec<u8>>,
}

impl RecordingExporter {
    fn new(exact_version_only: bool) -> Self {
        Self {
            exact_version_only,
            entries: FrozenMap::new(),
        }
    }

    fn into_map(self) -> BTreeMap<(DataMarkerInfo, String), String> {
        self.entries
            .into_tuple_vec()
            .into_iter()
            .map(|((marker, key), buf)| {
                let hw: HelloWorld = postcard::from_bytes(&buf).unwrap();
                ((marker, key), hw.message.into_owned())
            })
            .collect()
    }
}

impl DataExporter for &mut RecordingExporter {
    fn is_exact_version_only(&self) -> bool {
        self.exact_version_only
    }

    fn put_payload(
        &self,
        marker: DataMarkerInfo,
        id: DataIdentifierBorrowed,
        payload: &DataPayload<ExportMarker>,
    ) -> Result<(), DataError> {
        let mut serializer = postcard::Serializer {
            output: AllocVec::new(),
        };
        payload.serialize(&mut serializer)?;
        let output = serializer.output.finalize().unwrap();
        let mut key = id.locale.to_string();
        if !id.marker_attributes.is_empty() {
            key.push('/');
            key.push_str(id.marker_attributes.as_str());
        }
        self.entries.insert((marker, key), output);
        Ok(())
    }
}

fn export_with(
    provider: &MultiMarkerProvider,
    markers: &[DataMarkerInfo],
    strategy: DeduplicationStrategy,
    overlay_strategy: OverlayDeduplicationStrategy,
    exact_version_only: bool,
) -> Result<BTreeMap<(DataMarkerInfo, String), String>, DataError> {
    let mut exporter = RecordingExporter::new(exact_version_only);
    ExportDriver::new(
        [DataLocaleFamily::FULL],
        strategy.into(),
        LocaleFallbacker::new_without_data(),
    )
    .with_markers(markers.iter().copied())
    .with_overlay_deduplication(overlay_strategy)
    .export(provider, &mut exporter)?;
    Ok(exporter.into_map())
}

fn keys_for(
    map: &BTreeMap<(DataMarkerInfo, String), String>,
    marker: DataMarkerInfo,
) -> BTreeMap<String, String> {
    map.iter()
        .filter(|((m, _), _)| *m == marker)
        .map(|((_, k), v)| (k.clone(), v.clone()))
        .collect()
}

fn resolve_overlay(
    map: &BTreeMap<(DataMarkerInfo, String), String>,
    overlay: DataMarkerInfo,
    base: DataMarkerInfo,
    locale_str: &str,
) -> Option<String> {
    let fallbacker = LocaleFallbacker::new_without_data();
    let fb = fallbacker.for_config(overlay.fallback_config);
    for marker in [overlay, base] {
        let mut iter = fb.fallback_for(locale_str.parse().unwrap());
        loop {
            if let Some(val) = map.get(&(marker, iter.get().to_string())) {
                return Some(val.clone());
            }
            if iter.get().is_unknown() {
                break;
            }
            iter.step();
        }
    }
    None
}

#[test]
fn maximal_overlay_prevents_ancestor_shadowing() {
    let provider = MultiMarkerProvider {
        markers: BTreeMap::from([
            (
                TestBaseV1::INFO,
                BTreeMap::from([
                    (("und", ""), "U"),
                    (("ar", ""), "X"),
                    (("ar-EG", ""), "Y"),
                    (("fr", ""), "F"),
                ]),
            ),
            (
                TestOverlayAlwaysV1::INFO,
                BTreeMap::from([
                    (("und", ""), "U"),
                    (("ar", ""), "Z"),
                    (("ar-EG", ""), "Y"),
                    (("fr", ""), "F"),
                ]),
            ),
        ]),
    };

    let exported = export_with(
        &provider,
        &[TestBaseV1::INFO, TestOverlayAlwaysV1::INFO],
        DeduplicationStrategy::Maximal,
        OverlayDeduplicationStrategy::Auto,
        false,
    )
    .unwrap();

    // `und` and `fr` match base (and have no differing overlay ancestors) -> omitted.
    // `ar` differs from base -> kept.
    // `ar-EG` matches base, but `ar` is a kept differing ancestor in overlay -> MUST be kept!
    let overlay_keys = keys_for(&exported, TestOverlayAlwaysV1::INFO);
    assert_eq!(
        overlay_keys,
        BTreeMap::from([("ar".into(), "Z".into()), ("ar-EG".into(), "Y".into()),])
    );

    // Every locale resolves identically at runtime via try overlay -> try base.
    for (loc, expected) in [
        ("und", "U"),
        ("ar", "Z"),
        ("ar-EG", "Y"),
        ("ar-SA", "Z"),
        ("fr", "F"),
    ] {
        assert_eq!(
            resolve_overlay(&exported, TestOverlayAlwaysV1::INFO, TestBaseV1::INFO, loc).as_deref(),
            Some(expected),
            "mismatch for {loc}"
        );
    }
}

#[test]
fn exact_version_only_respects_exporter_mode() {
    let provider = MultiMarkerProvider {
        markers: BTreeMap::from([
            (
                TestBaseV1::INFO,
                BTreeMap::from([(("und", ""), "U"), (("fr", ""), "F")]),
            ),
            (
                TestOverlayExactV1::INFO,
                BTreeMap::from([(("und", ""), "U"), (("fr", ""), "F"), (("de", ""), "D")]),
            ),
        ]),
    };

    // Serde/version-stable exporter (is_exact_version_only == false): keep full payloads.
    let serde_exported = export_with(
        &provider,
        &[TestBaseV1::INFO, TestOverlayExactV1::INFO],
        DeduplicationStrategy::Maximal,
        OverlayDeduplicationStrategy::Auto,
        false,
    )
    .unwrap();
    assert_eq!(
        keys_for(&serde_exported, TestOverlayExactV1::INFO),
        BTreeMap::from([
            ("de".into(), "D".into()),
            ("fr".into(), "F".into()),
            ("und".into(), "U".into()),
        ])
    );

    // Exact-version exporter (is_exact_version_only == true): strip matching entries.
    let baked_exported = export_with(
        &provider,
        &[TestBaseV1::INFO, TestOverlayExactV1::INFO],
        DeduplicationStrategy::Maximal,
        OverlayDeduplicationStrategy::Auto,
        true,
    )
    .unwrap();
    assert_eq!(
        keys_for(&baked_exported, TestOverlayExactV1::INFO),
        BTreeMap::from([("de".into(), "D".into())])
    );
}

#[test]
fn zero_key_overlay_and_missing_base_and_opt_out() {
    let provider = MultiMarkerProvider {
        markers: BTreeMap::from([
            (
                TestBaseV1::INFO,
                BTreeMap::from([(("und", ""), "U"), (("fr", ""), "F")]),
            ),
            (
                TestOverlayAlwaysV1::INFO,
                BTreeMap::from([(("und", ""), "U"), (("fr", ""), "F")]),
            ),
        ]),
    };

    // 1. Identical overlay strips down to 0 keys cleanly.
    let empty_overlay = export_with(
        &provider,
        &[TestBaseV1::INFO, TestOverlayAlwaysV1::INFO],
        DeduplicationStrategy::Maximal,
        OverlayDeduplicationStrategy::Auto,
        false,
    )
    .unwrap();
    assert!(keys_for(&empty_overlay, TestOverlayAlwaysV1::INFO).is_empty());

    // 2. Exporting without base emits full data.
    let without_base = export_with(
        &provider,
        &[TestOverlayAlwaysV1::INFO],
        DeduplicationStrategy::Maximal,
        OverlayDeduplicationStrategy::Auto,
        true,
    )
    .unwrap();
    assert_eq!(
        keys_for(&without_base, TestOverlayAlwaysV1::INFO),
        BTreeMap::from([("fr".into(), "F".into()), ("und".into(), "U".into())])
    );

    // 3. Explicit opt-out emits full data even with exact-version exporter.
    let opt_out = export_with(
        &provider,
        &[TestBaseV1::INFO, TestOverlayAlwaysV1::INFO],
        DeduplicationStrategy::Maximal,
        OverlayDeduplicationStrategy::None,
        true,
    )
    .unwrap();
    assert_eq!(
        keys_for(&opt_out, TestOverlayAlwaysV1::INFO),
        BTreeMap::from([("fr".into(), "F".into()), ("und".into(), "U".into())])
    );
}

#[test]
fn deduplication_none_and_retain_base_languages() {
    let provider = MultiMarkerProvider {
        markers: BTreeMap::from([
            (
                TestBaseV1::INFO,
                // `en` is omitted from base's supported locales (`en` inherits `und` in base).
                // `fr` has `"F"` in base. `de` is omitted from base (`de` inherits `und` in base).
                BTreeMap::from([(("und", ""), "U"), (("fr", ""), "F")]),
            ),
            (
                TestOverlayAlwaysV1::INFO,
                BTreeMap::from([
                    (("und", ""), "U"),
                    (("en", ""), "U"),
                    (("en-GB", ""), "U"),
                    (("fr", ""), "F"),
                    (("fr-CA", ""), "F"),
                    (("es-419", ""), "U"),
                ]),
            ),
        ]),
    };

    // Under DeduplicationStrategy::None: `en`, `en-GB`, `fr-CA`, `es-419` are NOT direct keys in base,
    // so non-fallback lookups require keeping them in overlay; `und` and `fr` match directly.
    let none_exported = export_with(
        &provider,
        &[TestBaseV1::INFO, TestOverlayAlwaysV1::INFO],
        DeduplicationStrategy::None,
        OverlayDeduplicationStrategy::Auto,
        false,
    )
    .unwrap();
    assert_eq!(
        keys_for(&none_exported, TestOverlayAlwaysV1::INFO),
        BTreeMap::from([
            ("en".into(), "U".into()),
            ("en-GB".into(), "U".into()),
            ("es-419".into(), "U".into()),
            ("fr-CA".into(), "F".into()),
        ])
    );

    // Under RetainBaseLanguages:
    // - `en` is kept because base doesn't export `en` (`base_resolved` is `und`);
    // - `en-GB` deduplicates to kept `en` in overlay;
    // - `fr` is omitted because base exports `fr`;
    // - `fr-CA` is omitted because it resolves to `base[fr]` (not `und`);
    // - `es-419` (depth 2, with `es` absent from both base and overlay) is kept because it only
    //   resolves to `base[und]`, so retaining base languages requires keeping it in the overlay.
    let retain_exported = export_with(
        &provider,
        &[TestBaseV1::INFO, TestOverlayAlwaysV1::INFO],
        DeduplicationStrategy::RetainBaseLanguages,
        OverlayDeduplicationStrategy::Auto,
        false,
    )
    .unwrap();
    assert_eq!(
        keys_for(&retain_exported, TestOverlayAlwaysV1::INFO),
        BTreeMap::from([("en".into(), "U".into()), ("es-419".into(), "U".into())])
    );
}

#[test]
fn multi_hop_overlay_chain_exports_in_topological_order() {
    let provider = MultiMarkerProvider {
        markers: BTreeMap::from([
            (
                TestBaseV1::INFO,
                BTreeMap::from([(("und", ""), "U"), (("fr", ""), "F")]),
            ),
            (
                TestOverlayAlwaysV1::INFO,
                BTreeMap::from([(("und", ""), "U"), (("fr", ""), "F2"), (("de", ""), "D")]),
            ),
            (
                TestChainV1::INFO,
                BTreeMap::from([(("und", ""), "U"), (("fr", ""), "F2"), (("de", ""), "D2")]),
            ),
        ]),
    };

    // Pass markers in reverse dependency order to verify topological scheduling.
    let exported = export_with(
        &provider,
        &[
            TestChainV1::INFO,
            TestOverlayAlwaysV1::INFO,
            TestBaseV1::INFO,
        ],
        DeduplicationStrategy::Maximal,
        OverlayDeduplicationStrategy::Auto,
        true,
    )
    .unwrap();

    assert_eq!(
        keys_for(&exported, TestOverlayAlwaysV1::INFO),
        BTreeMap::from([("de".into(), "D".into()), ("fr".into(), "F2".into())])
    );
    assert_eq!(
        keys_for(&exported, TestChainV1::INFO),
        BTreeMap::from([("de".into(), "D2".into())])
    );
}

#[cfg(feature = "baked_exporter")]
#[test]
fn baked_exporter_reports_exact_version_only() {
    let dir = std::env::temp_dir().join("icu4x_overlay_baked_exporter_check");
    let _ = std::fs::remove_dir_all(&dir);
    let exporter =
        icu_provider_export::baked_exporter::BakedExporter::new(dir.clone(), Default::default())
            .unwrap();
    assert!(exporter.is_exact_version_only());
    drop(exporter);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(feature = "blob_exporter")]
#[test]
fn blob_exporter_is_not_exact_version_only() {
    let mut buf = Vec::new();
    let exporter =
        icu_provider_export::blob_exporter::BlobExporter::new_with_sink(Box::new(&mut buf));
    assert!(!exporter.is_exact_version_only());
}
