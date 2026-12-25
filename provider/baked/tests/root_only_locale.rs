// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

extern crate alloc;

use icu_provider::hello_world::*;
use icu_provider::prelude::*;
use icu_provider_baked::export::*;
use icu_provider_export::prelude::*;

struct RootOnlyHello;
impl DataProvider<HelloWorldV1> for RootOnlyHello {
    fn load(&self, req: DataRequest) -> Result<DataResponse<HelloWorldV1>, DataError> {
        if req.id.locale.is_unknown() {
            HelloWorldProvider.load(DataRequest {
                id: DataIdentifierBorrowed::for_locale(&icu_locale_core::langid!("en").into()),
                ..req
            })
        } else {
            Err(DataErrorKind::IdentifierNotFound.with_req(HelloWorldV1::INFO, req))
        }
    }
}
impl IterableDataProvider<HelloWorldV1> for RootOnlyHello {
    fn iter_ids(&self) -> Result<std::collections::BTreeSet<DataIdentifierCow<'static>>, DataError> {
        Ok([DataIdentifierCow::from_locale(DataLocale::default())]
            .into_iter()
            .collect())
    }
}
icu_provider::export::make_exportable_provider!(RootOnlyHello, [HelloWorldV1,]);

#[test]
fn root_only_fallback_sets_locale() {
    let dir = std::env::temp_dir().join(format!("icu4x_baked_root_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut options = Options::default();
    options.use_internal_fallback = true;
    options.overwrite = true;
    let exporter = BakedExporter::new(dir.clone(), options).unwrap();
    ExportDriver::new(
        [DataLocaleFamily::FULL],
        DeduplicationStrategy::Maximal.into(),
        LocaleFallbacker::new_without_data(),
    )
    .with_markers([HelloWorldV1::INFO])
    .export(&RootOnlyHello, exporter)
    .unwrap();
    let generated = std::fs::read_to_string(dir.join("hello_world_v1.rs.data")).unwrap();
    let compact: String = generated.split_whitespace().collect();
    assert!(compact.contains("for_marker_attributes(req.id.marker_attributes)"), "{generated}");
    assert!(!compact.contains("req.id.locale=Default::default();letmetadata"), "{generated}");
    assert!(compact.contains("if!req.id.locale.is_unknown(){metadata.locale=Some(Default::default());}"), "{generated}");
    let _ = std::fs::remove_dir_all(&dir);
}
