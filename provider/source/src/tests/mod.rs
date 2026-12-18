// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Module for tests that need to access `#[cfg(test)]` code and dependencies.
//!
//! Most tests should either be in-module unit tests or integration tests.

#[cfg(feature = "networking")]
mod download_repo_sources;
mod make_testdata;

include!("data.rs");

use crate::SourceDataProvider;
use crate::cldr_cache::CldrCache;
use crate::source::{RscdCache, SerdeCache, TzdbCache};
use std::sync::{Arc, OnceLock};

impl SourceDataProvider {
    // This is equivalent to `new` for the files defined in `tools/testdata-scripts/globs.rs.data`.
    pub(crate) fn new_testing() -> Self {
        // Singleton so that all instantiations share the same caches.
        static SINGLETON: OnceLock<SourceDataProvider> = OnceLock::new();
        SINGLETON
            .get_or_init(|| Self {
                cldr_paths: Some(Arc::new(CldrCache::new(cldr_data()))),
                icuexport_paths: Some(Arc::new(SerdeCache::new(icuexport_data()))),
                segmenter_lstm_paths: Some(Arc::new(SerdeCache::new(lstm_data()))),
                rscd_paths: Some(Arc::new(RscdCache::new(rscd_data()))),
                tzdb_paths: Some(Arc::new(TzdbCache::new(tzdb_data()))),
                ..SourceDataProvider::new_custom()
            })
            .clone()
    }
}

#[test]
fn test_compatible_with_superseded_markers() {
    use icu::collator::provider::{
        CollationRootV1, CollationRootV2, CollationTailoringV1, CollationTailoringV2,
    };
    use icu::normalizer::provider::{NormalizerNfcV1, NormalizerNfcV2};
    use icu_provider::export::{DataExporter, ExportMarker, ExportableProvider, FlushMetadata};
    use icu_provider::{DataError, DataIdentifierBorrowed, DataPayload};
    use icu_provider_export::prelude::*;
    use std::collections::BTreeSet;
    use std::sync::Mutex;

    let provider = SourceDataProvider::new_testing();

    let supported = provider.supported_markers();
    let default_markers: BTreeSet<_> = supported
        .iter()
        .copied()
        .filter(|m| m.is_needed_for(None))
        .collect();
    assert!(!default_markers.contains(&CollationRootV1::INFO));
    assert!(!default_markers.contains(&CollationTailoringV1::INFO));
    assert!(!default_markers.contains(&NormalizerNfcV1::INFO));
    assert!(default_markers.contains(&CollationRootV2::INFO));
    assert!(default_markers.contains(&CollationTailoringV2::INFO));
    assert!(default_markers.contains(&NormalizerNfcV2::INFO));

    let markers_25: BTreeSet<_> = supported
        .iter()
        .copied()
        .filter(|m| m.is_needed_for(Some(Icu4xVersion::new(2, 5, 0))))
        .collect();
    assert_eq!(markers_25, default_markers);

    let markers_24: BTreeSet<_> = supported
        .iter()
        .copied()
        .filter(|m| m.is_needed_for(Some(Icu4xVersion::new(2, 4, 0))))
        .collect();
    assert!(markers_24.contains(&CollationRootV1::INFO));
    assert!(markers_24.contains(&CollationTailoringV1::INFO));
    assert!(markers_24.contains(&NormalizerNfcV1::INFO));
    assert!(markers_24.contains(&CollationRootV2::INFO));
    assert!(markers_24.contains(&CollationTailoringV2::INFO));
    assert!(markers_24.contains(&NormalizerNfcV2::INFO));

    #[derive(Default)]
    struct MarkerTrackingExporter(Mutex<BTreeSet<DataMarkerInfo>>);

    impl DataExporter for &mut MarkerTrackingExporter {
        fn put_payload(
            &self,
            marker: DataMarkerInfo,
            _id: DataIdentifierBorrowed,
            _payload: &DataPayload<ExportMarker>,
        ) -> Result<(), DataError> {
            self.0.lock().unwrap().insert(marker);
            Ok(())
        }

        fn flush(
            &self,
            _marker: DataMarkerInfo,
            _metadata: FlushMetadata,
        ) -> Result<(), DataError> {
            Ok(())
        }
    }

    let run_export = |compat: Option<Icu4xVersion>| {
        let mut driver = ExportDriver::new(
            [DataLocaleFamily::single(data_locale!("ar"))],
            DeduplicationStrategy::None.into(),
            LocaleFallbacker::try_new_unstable(&provider).unwrap(),
        )
        .with_markers([
            CollationRootV2::INFO,
            CollationTailoringV2::INFO,
            NormalizerNfcV2::INFO,
        ]);
        if let Some(version) = compat {
            driver = driver.compatible_with(version);
        }
        let mut exporter = MarkerTrackingExporter::default();
        driver.export(&provider, &mut exporter).unwrap();
        exporter.0.into_inner().unwrap()
    };

    assert_eq!(
        run_export(None),
        BTreeSet::from_iter([
            CollationRootV2::INFO,
            CollationTailoringV2::INFO,
            NormalizerNfcV2::INFO,
        ])
    );
    assert_eq!(
        run_export(Some(Icu4xVersion::new(2, 5, 0))),
        BTreeSet::from_iter([
            CollationRootV2::INFO,
            CollationTailoringV2::INFO,
            NormalizerNfcV2::INFO,
        ])
    );
    assert_eq!(
        run_export(Some(Icu4xVersion::new(2, 4, 0))),
        BTreeSet::from_iter([
            CollationRootV1::INFO,
            CollationRootV2::INFO,
            CollationTailoringV1::INFO,
            CollationTailoringV2::INFO,
            NormalizerNfcV1::INFO,
            NormalizerNfcV2::INFO,
        ])
    );
}
