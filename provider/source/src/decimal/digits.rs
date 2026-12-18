// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::IterableDataProviderCached;
use crate::SourceDataProvider;
use icu::decimal::provider::*;
use icu_provider::prelude::*;
use std::collections::HashSet;

impl DataProvider<DecimalDigitsV1> for SourceDataProvider {
    fn load(&self, req: DataRequest) -> Result<DataResponse<DecimalDigitsV1>, DataError> {
        self.check_req::<DecimalDigitsV1>(req)?;

        let nsname = req.id.marker_attributes.as_str();

        if nsname.is_empty() {
            panic!("Found empty numbering system")
        }

        let result = self.get_digits_for_numbering_system(nsname)?;

        Ok(DataResponse {
            metadata: Default::default(),
            payload: DataPayload::from_owned(result),
        })
    }
}

impl IterableDataProviderCached<DecimalDigitsV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        self.iter_all_number_ids()
    }
}

#[test]
fn test_all_numeric_numbering_systems() {
    let provider = SourceDataProvider::new_testing();
    let ids = IterableDataProviderCached::<DecimalDigitsV1>::iter_ids_cached(&provider).unwrap();

    // Verify a numeric numbering system not referenced in any locale's numbers.json is included
    let ahom_id = DataIdentifierBorrowed::for_marker_attributes(
        DataMarkerAttributes::from_str_or_panic("ahom"),
    );
    assert!(ids.contains(&ahom_id.into_owned()));

    // Verify algorithmic numbering systems are excluded
    let roman_id = DataIdentifierBorrowed::for_marker_attributes(
        DataMarkerAttributes::from_str_or_panic("roman"),
    );
    assert!(!ids.contains(&roman_id.into_owned()));

    // Verify loading ahom digits works
    let ahom_digits: DataResponse<DecimalDigitsV1> = provider
        .load(DataRequest {
            id: ahom_id,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(
        ahom_digits.payload.get(),
        &['𑜰', '𑜱', '𑜲', '𑜳', '𑜴', '𑜵', '𑜶', '𑜷', '𑜸', '𑜹']
    );

    // Verify every emitted ID loads cleanly
    for id in &ids {
        DataProvider::<DecimalDigitsV1>::load(
            &provider,
            DataRequest {
                id: id.as_borrowed(),
                ..Default::default()
            },
        )
        .unwrap_or_else(|e| panic!("Failed to load DecimalDigitsV1 for {id:?}: {e}"));
    }
}
