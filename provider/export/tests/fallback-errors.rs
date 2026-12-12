// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use icu_locale::langid;
use icu_provider::export::*;
use icu_provider::hello_world::*;
use icu_provider::prelude::*;
use icu_provider_export::prelude::*;
use std::collections::BTreeSet;
use std::sync::Mutex;

struct TestLogger(Mutex<Vec<String>>);

impl log::Log for TestLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Warn
    }

    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            self.0.lock().unwrap().push(record.args().to_string());
        }
    }

    fn flush(&self) {}
}

static LOGGER: TestLogger = TestLogger(Mutex::new(Vec::new()));

#[derive(Default)]
struct TestingExporter(Mutex<Vec<String>>);

impl DataExporter for &mut TestingExporter {
    fn put_payload(
        &self,
        _marker: DataMarkerInfo,
        id: DataIdentifierBorrowed,
        _payload: &DataPayload<ExportMarker>,
    ) -> Result<(), DataError> {
        self.0.lock().unwrap().push(id.to_string());
        Ok(())
    }
}

struct TestingProvider {
    error: Option<DataErrorKind>,
    attach_request: bool,
    missing: bool,
    requests: Mutex<Vec<String>>,
}

impl DataProvider<HelloWorldV1> for TestingProvider {
    fn load(&self, req: DataRequest) -> Result<DataResponse<HelloWorldV1>, DataError> {
        assert!(req.metadata.silent);
        self.requests.lock().unwrap().push(req.id.to_string());
        if req.id.locale == &langid!("en").into() && !self.missing {
            if let Some(kind) = self.error {
                return Err(if self.attach_request {
                    kind.with_req(HelloWorldV1::INFO, req)
                } else {
                    kind.into_error()
                });
            }
            return Ok(DataResponse {
                metadata: Default::default(),
                payload: DataPayload::from_owned(HelloWorld {
                    message: "Hello".into(),
                }),
            });
        }
        Err(DataErrorKind::IdentifierNotFound.with_req(HelloWorldV1::INFO, req))
    }
}

impl IterableDataProvider<HelloWorldV1> for TestingProvider {
    fn iter_ids(&self) -> Result<BTreeSet<DataIdentifierCow<'_>>, DataError> {
        Ok([DataIdentifierCow::from_locale(langid!("en").into())].into())
    }
}

extern crate alloc;
make_exportable_provider!(TestingProvider, [HelloWorldV1,]);

#[test]
fn fallback_reports_real_errors_but_not_missing_identifiers() {
    log::set_logger(&LOGGER).unwrap();
    log::set_max_level(log::LevelFilter::Warn);

    for (error, attach_request, missing) in [
        (None, false, false),
        (None, false, true),
        (Some(DataErrorKind::Custom), false, false),
        (Some(DataErrorKind::Deserialize), true, false),
        (Some(DataErrorKind::MarkerNotFound), true, false),
    ] {
        LOGGER.0.lock().unwrap().clear();
        let provider = TestingProvider {
            error,
            attach_request,
            missing,
            requests: Mutex::new(Vec::new()),
        };
        let mut exporter = TestingExporter::default();
        let result = ExportDriver::new(
            [DataLocaleFamily::single(langid!("en-US").into())],
            DeduplicationStrategy::None.into(),
            LocaleFallbacker::new().static_to_owned(),
        )
        .with_markers([HelloWorldV1::INFO])
        .export(&provider, &mut exporter);

        let requests = provider.requests.lock().unwrap();
        assert_eq!(requests.first().map(String::as_str), Some("en-US"));
        assert!(requests.iter().any(|id| id == "en"));
        let warnings = LOGGER.0.lock().unwrap();
        if let Some(kind) = error {
            let err = result.unwrap_err();
            assert_eq!(err.kind, kind);
            assert_eq!(err.marker, Some(HelloWorldV1::INFO.id));
            assert!(!err.silent);
            match kind {
                DataErrorKind::Custom => assert_eq!(
                    *warnings,
                    [format!(
                        "ICU4X data error (marker: {:?}, request: en)",
                        HelloWorldV1::INFO
                    )]
                ),
                DataErrorKind::Deserialize => assert_eq!(
                    *warnings,
                    [format!(
                        "ICU4X data error: Deserialize (marker: {:?}) (marker: {:?}, request: en)",
                        HelloWorldV1::INFO.id,
                        HelloWorldV1::INFO
                    )]
                ),
                DataErrorKind::MarkerNotFound => assert!(warnings.is_empty(), "{warnings:?}"),
                _ => panic!("unexpected error kind: {kind:?}"),
            }
        } else {
            result.unwrap();
            assert!(warnings.is_empty(), "{warnings:?}");
            let exported = exporter.0.lock().unwrap();
            assert_eq!(exported.iter().any(|id| id == "en-US"), !missing);
            if missing {
                assert!(requests.iter().any(|id| id == "und"));
            }
        }
    }
}
