// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;
use icu_provider::prelude::*;

macro_rules! cb {
    ($($marker_ty:ty:$marker:ident,)+ #[unstable] $($emarker_ty:ty:$emarker:ident,)+) => {
        /// Parses a compiled binary and returns a list of [`DataMarkerInfo`]s that it uses *at runtime*.
        ///
        /// This function is intended to be used for binaries that use `BufferProvider`,
        /// for which the compiler cannot remove unused data. Using this function on a binary that only
        /// uses compiled data (through the `compiled_data` feature or manual baked data) will not return
        /// any markers, as the markers only exist in the type system.
        ///
        /// Legacy markers superseded by a newer marker that is also present in the binary are omitted.
        /// Use `icu_provider_export::ExportDriver::compatible_with` (or `icu4x-datagen --compatible-with`)
        /// if you need to include legacy markers for compatibility with older ICU4X versions.
        ///
        /// # Example
        ///
        /// ```no_run
        /// # use icu_provider::DataMarker;
        /// # use std::path::Path;
        /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
        /// assert_eq!(
        ///     icu::markers_for_bin(&std::fs::read(Path::new("target/release/my-app"))?)?,
        ///     std::collections::BTreeSet::from_iter([
        ///         icu::list::provider::ListAndV1::INFO,
        ///         icu::list::provider::ListOrV1::INFO,
        ///     ]),
        /// );
        /// # Ok(())
        /// # }
        /// ```
        pub fn markers_for_bin(bytes: &[u8]) -> Result<BTreeSet<DataMarkerInfo>, DataError> {
            use crate as icu;
            let lookup =
                alloc::vec![
                    (icu_provider::hello_world::HelloWorldV1::INFO.id.hashed().to_bytes(), Ok(icu_provider::hello_world::HelloWorldV1::INFO)),
                    $(
                        (<$marker_ty>::INFO.id.hashed().to_bytes(), Ok(<$marker_ty>::INFO)),
                    )+
                    $(
                        #[cfg(feature = "unstable")]
                        (<$emarker_ty>::INFO.id.hashed().to_bytes(), Ok(<$emarker_ty>::INFO)),
                        #[cfg(not(feature = "unstable"))]
                        (icu_provider::marker::DataMarkerId::from_name(stringify!($emarker)).unwrap().hashed().to_bytes(), Err(stringify!($emarker))),
                    )+

                ]
                .into_iter()
                .collect::<BTreeMap<[u8; 4],Result<DataMarkerInfo, &'static str>>>();

            use memchr::memmem::*;

            let found: BTreeSet<DataMarkerInfo> = find_iter(bytes, icu_provider::marker::DataMarkerIdHash::LEADING_TAG)
                .map(|tag_position| tag_position + icu_provider::marker::DataMarkerIdHash::LEADING_TAG.len())
                .filter_map(|marker_start| bytes.get(marker_start..marker_start+4))
                .filter_map(|p| {
                    match lookup.get(p) {
                        Some(Ok(marker)) => Some(Ok(*marker)),
                        Some(Err(p)) => Some(Err(DataError::custom("This marker requires the `unstable` Cargo feature").with_display_context(p))),
                        None => None,
                    }
                })
                .collect::<Result<_, _>>()?;

            let found_ids: BTreeSet<icu_provider::marker::DataMarkerId> =
                found.iter().map(|m| m.id).collect();
            Ok(found
                .into_iter()
                .filter(|marker| !is_superseded_in_set(*marker, &found_ids, &lookup))
                .collect())
        }
    }
}
icu_provider_registry::registry!(cb);

fn is_superseded_in_set(
    marker: DataMarkerInfo,
    found_ids: &BTreeSet<icu_provider::marker::DataMarkerId>,
    lookup: &BTreeMap<[u8; 4], Result<DataMarkerInfo, &'static str>>,
) -> bool {
    let mut visited = BTreeSet::new();
    let mut stack = Vec::new();
    if let Some(sup) = marker.superseded {
        stack.extend(sup.by.iter().copied());
    }
    while let Some(next_id) = stack.pop() {
        if !visited.insert(next_id) {
            continue;
        }
        if found_ids.contains(&next_id) {
            return true;
        }
        if let Some(Ok(next_marker)) = lookup.get(&next_id.hashed().to_bytes())
            && let Some(sup) = next_marker.superseded
        {
            stack.extend(sup.by.iter().copied());
        }
    }
    false
}

#[test]
fn test_markers_for_bin() {
    assert_eq!(
        markers_for_bin(include_bytes!("../tests/data/tutorial_buffer.wasm")).unwrap(),
        [
            crate::datetime::provider::names::DayPeriodNamesV1::INFO,
            crate::datetime::provider::names::DatetimeNamesMonthGregorianV1::INFO,
            crate::datetime::provider::names::DatetimeNamesYearGregorianV1::INFO,
            crate::datetime::provider::semantic_skeletons::DatetimePatternsGlueV1::INFO,
            crate::datetime::provider::semantic_skeletons::DatetimePatternsDateGregorianV1::INFO,
            crate::datetime::provider::semantic_skeletons::DatetimePatternsTimeV1::INFO,
            crate::decimal::provider::DecimalSymbolsV1::INFO,
            crate::decimal::provider::DecimalDigitsV1::INFO,
        ]
        .into_iter()
        .collect(),
    );
}

#[cfg(test)]
fn encode_marker_hashes(markers: &[DataMarkerInfo]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for marker in markers {
        bytes.extend_from_slice(icu_provider::marker::DataMarkerIdHash::LEADING_TAG);
        bytes.extend_from_slice(&marker.id.hashed().to_bytes());
    }
    bytes
}

#[test]
fn test_markers_for_bin_filters_superseded_legacy_markers() {
    use crate::collator::provider::{
        CollationRootV1, CollationRootV2, CollationTailoringV1, CollationTailoringV2,
    };
    use crate::normalizer::provider::{NormalizerNfcV1, NormalizerNfcV2};

    let both_collation_root = encode_marker_hashes(&[CollationRootV1::INFO, CollationRootV2::INFO]);
    assert_eq!(
        markers_for_bin(&both_collation_root).unwrap(),
        BTreeSet::from_iter([CollationRootV2::INFO]),
    );

    let both_collation_tailoring =
        encode_marker_hashes(&[CollationTailoringV1::INFO, CollationTailoringV2::INFO]);
    assert_eq!(
        markers_for_bin(&both_collation_tailoring).unwrap(),
        BTreeSet::from_iter([CollationTailoringV2::INFO]),
    );

    let both_normalizer = encode_marker_hashes(&[NormalizerNfcV1::INFO, NormalizerNfcV2::INFO]);
    assert_eq!(
        markers_for_bin(&both_normalizer).unwrap(),
        BTreeSet::from_iter([NormalizerNfcV2::INFO]),
    );

    // An older binary that only embeds V1 still retains V1.
    let only_collation_v1 = encode_marker_hashes(&[CollationRootV1::INFO]);
    assert_eq!(
        markers_for_bin(&only_collation_v1).unwrap(),
        BTreeSet::from_iter([CollationRootV1::INFO]),
    );

    let only_normalizer_v1 = encode_marker_hashes(&[NormalizerNfcV1::INFO]);
    assert_eq!(
        markers_for_bin(&only_normalizer_v1).unwrap(),
        BTreeSet::from_iter([NormalizerNfcV1::INFO]),
    );
}
