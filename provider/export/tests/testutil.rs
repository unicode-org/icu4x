// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#![allow(dead_code)]

use elsa::sync::FrozenMap;
use icu_provider::export::ExportMarker;
use icu_provider::prelude::*;
use icu_provider_export::prelude::*;

#[derive(Default)]
pub(crate) struct TestingExporter(FrozenMap<DataIdentifierCow<'static>, &'static str>);

impl DataExporter for &mut TestingExporter {
    fn put_payload(
        &self,
        marker: DataMarkerInfo,
        id: DataIdentifierBorrowed,
        _payload: &DataPayload<ExportMarker>,
    ) -> Result<(), DataError> {
        println!(
            "Putting: {marker:?}/{marker_attributes}/{locale}",
            marker_attributes = id.marker_attributes.as_str(),
            locale = id.locale
        );
        self.0.insert(id.into_owned(), "");
        Ok(())
    }
}

impl TestingExporter {
    /// Returns the exported identifiers as sorted `locale[/attributes]` strings.
    pub fn finish(self) -> Vec<String> {
        let mut ids: Vec<String> = self
            .0
            .into_tuple_vec()
            .into_iter()
            .map(|(id, _)| {
                let mut string = id.locale.to_string();
                if !id.marker_attributes.is_empty() {
                    string.push('/');
                    string.push_str(id.marker_attributes.as_str());
                }
                string
            })
            .collect();
        ids.sort();
        ids
    }
}
