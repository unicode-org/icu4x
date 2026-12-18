// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::SourceDataProvider;
use icu::calendar::Date;
use icu::calendar::cal::{ChineseTraditional, Coptic};
use icu::datetime::fieldsets::{MD, YMD, YMDT, enums::*};
use icu::datetime::input::{DateTime, Time};
use icu::datetime::provider::packed_pattern::PackedPatterns;
use icu::datetime::provider::range_patterns::*;
use icu::datetime::provider::semantic_skeletons::*;
use icu::datetime::range::{DateRangeFormatter, FixedCalendarDateRangeFormatter};
use icu::datetime::{DateTimeFormatter, FixedCalendarDateTimeFormatter};
use icu::locale::{DataLocale, LocaleFallbacker, data_locale, locale};
use icu_provider::export::*;
use icu_provider::prelude::*;
use icu_provider_adapters::fallback::LocaleFallbackProvider;
use icu_provider_blob::BlobDataProvider;
use icu_provider_export::blob_exporter::BlobExporter;
use icu_provider_export::prelude::*;
use writeable::assert_writeable_eq;

/// Wraps `BlobExporter` with `is_exact_version_only() == true` to exercise
/// exact-version-only overlay stripping (`BakedExporter` semantics) against
/// deserialized pattern structs and formatters.
struct ExactVersionBlobExporter<'w>(BlobExporter<'w>);

impl DataExporter for ExactVersionBlobExporter<'_> {
    fn put_payload(
        &self,
        marker: DataMarkerInfo,
        id: DataIdentifierBorrowed,
        payload: &DataPayload<ExportMarker>,
    ) -> Result<(), DataError> {
        self.0.put_payload(marker, id, payload)
    }

    fn flush_singleton(
        &self,
        marker: DataMarkerInfo,
        payload: &DataPayload<ExportMarker>,
        metadata: FlushMetadata,
    ) -> Result<(), DataError> {
        self.0.flush_singleton(marker, payload, metadata)
    }

    fn flush(&self, marker: DataMarkerInfo, metadata: FlushMetadata) -> Result<(), DataError> {
        self.0.flush(marker, metadata)
    }

    fn close(&mut self) -> Result<ExporterCloseMetadata, DataError> {
        self.0.close()
    }

    fn is_exact_version_only(&self) -> bool {
        true
    }
}

fn check_date_marker_equivalence<Overlay, Base>(
    source_fb: &LocaleFallbackProvider<SourceDataProvider>,
    exported_fb: &LocaleFallbackProvider<BlobDataProvider>,
    locales: &[DataLocale],
    attrs: &[&DataMarkerAttributes],
) where
    Overlay: DataMarker<DataStruct = PackedPatterns<'static>>,
    Base: DataMarker<DataStruct = PackedPatterns<'static>>,
    SourceDataProvider: DataProvider<Overlay>,
{
    let exported_deser = exported_fb.as_deserializing();
    for locale in locales {
        for &attr in attrs {
            let req = DataRequest {
                id: DataIdentifierBorrowed::for_marker_attributes_and_locale(attr, locale),
                ..Default::default()
            };
            let source_res = DataProvider::<Overlay>::load(source_fb, req);
            let exported_res: Result<
                DataPayload<icu_provider::marker::ErasedMarker<PackedPatterns<'static>>>,
                DataError,
            > = match DataProvider::<Overlay>::load(&exported_deser, req) {
                Ok(r) => Ok(r.payload.cast()),
                Err(DataError {
                    kind: DataErrorKind::IdentifierNotFound,
                    ..
                }) => DataProvider::<Base>::load(&exported_deser, req).map(|r| r.payload.cast()),
                Err(e) => Err(e),
            };
            let source_payload = source_res.map(|r| {
                r.payload
                    .cast::<icu_provider::marker::ErasedMarker<PackedPatterns<'static>>>()
            });
            assert_eq!(
                exported_res,
                source_payload,
                "Date pattern mismatch for {:?}/{}/{}",
                Overlay::INFO,
                locale,
                attr.as_str(),
            );
        }
    }
}

fn check_range_marker_equivalence<Overlay, Base>(
    source_fb: &LocaleFallbackProvider<SourceDataProvider>,
    exported_fb: &LocaleFallbackProvider<BlobDataProvider>,
    locales: &[DataLocale],
    attrs: &[&DataMarkerAttributes],
) where
    Overlay: DataMarker<DataStruct = PackedRangePatterns<'static>>,
    Base: DataMarker<DataStruct = PackedRangePatterns<'static>>,
    SourceDataProvider: DataProvider<Overlay>,
{
    let exported_deser = exported_fb.as_deserializing();
    for locale in locales {
        for &attr in attrs {
            let req = DataRequest {
                id: DataIdentifierBorrowed::for_marker_attributes_and_locale(attr, locale),
                ..Default::default()
            };
            let source_res = DataProvider::<Overlay>::load(source_fb, req);
            let exported_res: Result<
                DataPayload<icu_provider::marker::ErasedMarker<PackedRangePatterns<'static>>>,
                DataError,
            > = match DataProvider::<Overlay>::load(&exported_deser, req) {
                Ok(r) => Ok(r.payload.cast()),
                Err(DataError {
                    kind: DataErrorKind::IdentifierNotFound,
                    ..
                }) => DataProvider::<Base>::load(&exported_deser, req).map(|r| r.payload.cast()),
                Err(e) => Err(e),
            };
            let source_payload = source_res.map(|r| {
                r.payload
                    .cast::<icu_provider::marker::ErasedMarker<PackedRangePatterns<'static>>>()
            });
            assert_eq!(
                exported_res,
                source_payload,
                "Range date pattern mismatch for {:?}/{}/{}",
                Overlay::INFO,
                locale,
                attr.as_str(),
            );
        }
    }
}

include!("../../tests/locales.rs.data");

#[test]
fn exported_exact_version_overlay_matches_source_on_all_testing_locales() {
    let source = SourceDataProvider::new_testing();
    let fallbacker = LocaleFallbacker::try_new_unstable(&source).unwrap();

    let locales: Vec<DataLocale> = LOCALES.to_vec();

    let mut markers = Vec::new();
    markers.extend_from_slice(icu::datetime::provider::MARKERS);
    markers.extend_from_slice(icu::calendar::provider::MARKERS);
    markers.extend_from_slice(icu::decimal::provider::MARKERS);
    markers.extend_from_slice(icu::plurals::provider::MARKERS);

    let mut blob = Vec::new();
    ExportDriver::new(
        locales.iter().cloned().map(DataLocaleFamily::single),
        DeduplicationStrategy::Maximal.into(),
        fallbacker.clone(),
    )
    .with_markers(markers)
    .export(
        &source,
        ExactVersionBlobExporter(BlobExporter::new_with_sink(Box::new(&mut blob))),
    )
    .unwrap();

    let blob_provider = BlobDataProvider::try_new_from_blob(blob.into_boxed_slice()).unwrap();

    // Confirm exact_version_only stripped matching date overlay entries as expected.
    assert!(
        blob_provider
            .iter_ids_for_marker(DatetimePatternsDateChineseV1::INFO)
            .unwrap()
            .is_empty(),
        "DatetimePatternsDateChineseV1 should strip to 0 keys in exact_version_only mode"
    );
    assert!(
        !blob_provider
            .iter_ids_for_marker(DatetimePatternsDateCopticV1::INFO)
            .unwrap()
            .iter()
            .any(|id| id.locale.is_unknown()),
        "DatetimePatternsDateCopticV1 should omit `und` in exact_version_only mode"
    );

    let exported_fb = LocaleFallbackProvider::new(blob_provider, fallbacker);
    let source_fb = LocaleFallbackProvider::new(
        SourceDataProvider::new_testing(),
        LocaleFallbacker::try_new_unstable(&source).unwrap(),
    );

    let mut attrs: Vec<&'static DataMarkerAttributes> = Vec::new();
    attrs.extend_from_slice(DateFieldSet::ALL_DATA_MARKER_ATTRIBUTES);
    attrs.extend_from_slice(CalendarPeriodFieldSet::ALL_DATA_MARKER_ATTRIBUTES);
    attrs.extend_from_slice(DateAndTimeFieldSet::ALL_DATA_MARKER_ATTRIBUTES);

    check_date_marker_equivalence::<DatetimePatternsDateBuddhistV1, DatetimePatternsDateSharedEraV1>(
        &source_fb,
        &exported_fb,
        &locales,
        &attrs,
    );
    check_date_marker_equivalence::<
        DatetimePatternsDateChineseV1,
        DatetimePatternsDateSharedCyclicV1,
    >(&source_fb, &exported_fb, &locales, &attrs);
    check_date_marker_equivalence::<DatetimePatternsDateCopticV1, DatetimePatternsDateSharedEraV1>(
        &source_fb,
        &exported_fb,
        &locales,
        &attrs,
    );
    check_date_marker_equivalence::<DatetimePatternsDateDangiV1, DatetimePatternsDateSharedCyclicV1>(
        &source_fb,
        &exported_fb,
        &locales,
        &attrs,
    );
    check_date_marker_equivalence::<DatetimePatternsDateEthiopianV1, DatetimePatternsDateSharedEraV1>(
        &source_fb,
        &exported_fb,
        &locales,
        &attrs,
    );
    check_date_marker_equivalence::<DatetimePatternsDateGregorianV1, DatetimePatternsDateGregorianV1>(
        &source_fb,
        &exported_fb,
        &locales,
        &attrs,
    );
    check_date_marker_equivalence::<DatetimePatternsDateHebrewV1, DatetimePatternsDateSharedEraV1>(
        &source_fb,
        &exported_fb,
        &locales,
        &attrs,
    );
    check_date_marker_equivalence::<DatetimePatternsDateIndianV1, DatetimePatternsDateSharedEraV1>(
        &source_fb,
        &exported_fb,
        &locales,
        &attrs,
    );
    check_date_marker_equivalence::<DatetimePatternsDateHijriV1, DatetimePatternsDateSharedEraV1>(
        &source_fb,
        &exported_fb,
        &locales,
        &attrs,
    );
    check_date_marker_equivalence::<DatetimePatternsDateJapaneseV1, DatetimePatternsDateSharedEraV1>(
        &source_fb,
        &exported_fb,
        &locales,
        &attrs,
    );
    check_date_marker_equivalence::<DatetimePatternsDatePersianV1, DatetimePatternsDateSharedEraV1>(
        &source_fb,
        &exported_fb,
        &locales,
        &attrs,
    );
    check_date_marker_equivalence::<DatetimePatternsDateRocV1, DatetimePatternsDateSharedEraV1>(
        &source_fb,
        &exported_fb,
        &locales,
        &attrs,
    );

    check_range_marker_equivalence::<
        DatetimePatternsRangeDateBuddhistV1,
        DatetimePatternsRangeDateSharedEraV1,
    >(&source_fb, &exported_fb, &locales, &attrs);
    check_range_marker_equivalence::<
        DatetimePatternsRangeDateChineseV1,
        DatetimePatternsRangeDateSharedCyclicV1,
    >(&source_fb, &exported_fb, &locales, &attrs);
    check_range_marker_equivalence::<
        DatetimePatternsRangeDateCopticV1,
        DatetimePatternsRangeDateSharedEraV1,
    >(&source_fb, &exported_fb, &locales, &attrs);
    check_range_marker_equivalence::<
        DatetimePatternsRangeDateDangiV1,
        DatetimePatternsRangeDateSharedCyclicV1,
    >(&source_fb, &exported_fb, &locales, &attrs);
    check_range_marker_equivalence::<
        DatetimePatternsRangeDateEthiopianV1,
        DatetimePatternsRangeDateSharedEraV1,
    >(&source_fb, &exported_fb, &locales, &attrs);
    check_range_marker_equivalence::<
        DatetimePatternsRangeDateGregorianV1,
        DatetimePatternsRangeDateGregorianV1,
    >(&source_fb, &exported_fb, &locales, &attrs);
    check_range_marker_equivalence::<
        DatetimePatternsRangeDateHebrewV1,
        DatetimePatternsRangeDateSharedEraV1,
    >(&source_fb, &exported_fb, &locales, &attrs);
    check_range_marker_equivalence::<
        DatetimePatternsRangeDateIndianV1,
        DatetimePatternsRangeDateSharedEraV1,
    >(&source_fb, &exported_fb, &locales, &attrs);
    check_range_marker_equivalence::<
        DatetimePatternsRangeDateHijriV1,
        DatetimePatternsRangeDateSharedEraV1,
    >(&source_fb, &exported_fb, &locales, &attrs);
    check_range_marker_equivalence::<
        DatetimePatternsRangeDateJapaneseV1,
        DatetimePatternsRangeDateSharedEraV1,
    >(&source_fb, &exported_fb, &locales, &attrs);
    check_range_marker_equivalence::<
        DatetimePatternsRangeDatePersianV1,
        DatetimePatternsRangeDateSharedEraV1,
    >(&source_fb, &exported_fb, &locales, &attrs);
    check_range_marker_equivalence::<
        DatetimePatternsRangeDateRocV1,
        DatetimePatternsRangeDateSharedEraV1,
    >(&source_fb, &exported_fb, &locales, &attrs);

    // End-to-end formatting over the stripped blob matches SourceDataProvider across all 12 calendars.
    let dt1 = DateTime {
        date: Date::try_new_gregorian(2024, 5, 17).unwrap(),
        time: Time::try_new(9, 15, 0, 0).unwrap(),
    };
    let dt2 = DateTime {
        date: Date::try_new_gregorian(2024, 6, 3).unwrap(),
        time: Time::try_new(17, 45, 0, 0).unwrap(),
    };

    for loc_str in [
        "en-u-ca-buddhist",
        "ja-u-ca-chinese",
        "en-u-ca-coptic",
        "ja-u-ca-dangi",
        "en-u-ca-ethiopic",
        "en-u-ca-gregory",
        "en-u-ca-hebrew",
        "en-u-ca-indian",
        "ar-u-ca-islamic-umalqura",
        "ja-u-ca-japanese",
        "fr-u-ca-persian",
        "th-u-ca-roc",
        "th-u-ca-buddhist",
        "und",
    ] {
        let prefs = loc_str.parse::<icu::locale::Locale>().unwrap().into();

        let exp_dtf =
            DateTimeFormatter::try_new_with_buffer_provider(&exported_fb, prefs, YMD::medium())
                .unwrap();
        let src_dtf =
            DateTimeFormatter::try_new_unstable(&source_fb, prefs, YMD::medium()).unwrap();
        assert_writeable_eq!(exp_dtf.format(&dt1), src_dtf.format(&dt1).to_string());

        let exp_md =
            DateTimeFormatter::try_new_with_buffer_provider(&exported_fb, prefs, MD::long())
                .unwrap();
        let src_md = DateTimeFormatter::try_new_unstable(&source_fb, prefs, MD::long()).unwrap();
        assert_writeable_eq!(exp_md.format(&dt1), src_md.format(&dt1).to_string());

        let exp_rng =
            DateRangeFormatter::try_new_with_buffer_provider(&exported_fb, prefs, YMD::medium())
                .unwrap();
        let src_rng =
            DateRangeFormatter::try_new_unstable(&source_fb, prefs, YMD::medium()).unwrap();
        assert_writeable_eq!(
            exp_rng.format(&dt1, &dt2),
            src_rng.format(&dt1, &dt2).to_string()
        );

        let exp_rng_dt =
            DateRangeFormatter::try_new_with_buffer_provider(&exported_fb, prefs, YMDT::short())
                .unwrap();
        let src_rng_dt =
            DateRangeFormatter::try_new_unstable(&source_fb, prefs, YMDT::short()).unwrap();
        assert_writeable_eq!(
            exp_rng_dt.format(&dt1, &dt2),
            src_rng_dt.format(&dt1, &dt2).to_string()
        );
    }

    let en = locale!("en").into();
    let d1_cop = dt1.date.to_calendar(Coptic);
    let d2_cop = dt2.date.to_calendar(Coptic);
    let fixed_cop = FixedCalendarDateTimeFormatter::<Coptic, _>::try_new_with_buffer_provider(
        &exported_fb,
        en,
        YMD::medium(),
    )
    .unwrap();
    let fixed_cop_src = FixedCalendarDateTimeFormatter::<Coptic, _>::try_new_unstable(
        &source_fb,
        en,
        YMD::medium(),
    )
    .unwrap();
    assert_writeable_eq!(
        fixed_cop.format(&d1_cop),
        fixed_cop_src.format(&d1_cop).to_string()
    );

    let ja = locale!("ja").into();
    let d1_chi = dt1.date.to_calendar(ChineseTraditional::new());
    let d2_chi = dt2.date.to_calendar(ChineseTraditional::new());
    let fixed_chi_rng =
        FixedCalendarDateRangeFormatter::<ChineseTraditional, _>::try_new_with_buffer_provider(
            &exported_fb,
            ja,
            YMD::medium(),
        )
        .unwrap();
    let fixed_chi_rng_src =
        FixedCalendarDateRangeFormatter::<ChineseTraditional, _>::try_new_unstable(
            &source_fb,
            ja,
            YMD::medium(),
        )
        .unwrap();
    assert_writeable_eq!(
        fixed_chi_rng.format(&d1_chi, &d2_chi),
        fixed_chi_rng_src.format(&d1_chi, &d2_chi).to_string()
    );

    let fixed_cop_rng = FixedCalendarDateRangeFormatter::<Coptic, _>::try_new_with_buffer_provider(
        &exported_fb,
        en,
        YMD::medium(),
    )
    .unwrap();
    let fixed_cop_rng_src = FixedCalendarDateRangeFormatter::<Coptic, _>::try_new_unstable(
        &source_fb,
        en,
        YMD::medium(),
    )
    .unwrap();
    assert_writeable_eq!(
        fixed_cop_rng.format(&d1_cop, &d2_cop),
        fixed_cop_rng_src.format(&d1_cop, &d2_cop).to_string()
    );
}

#[test]
fn blob_exporter_preserves_date_v1_and_strips_range_v1() {
    let source = SourceDataProvider::new_testing();
    let fallbacker = LocaleFallbacker::try_new_unstable(&source).unwrap();

    let mut markers = Vec::new();
    markers.extend_from_slice(icu::datetime::provider::MARKERS);
    markers.extend_from_slice(icu::calendar::provider::MARKERS);
    markers.extend_from_slice(icu::decimal::provider::MARKERS);
    markers.extend_from_slice(icu::plurals::provider::MARKERS);

    let families = [
        DataLocaleFamily::with_descendants("en".parse().unwrap()),
        DataLocaleFamily::with_descendants("fr".parse().unwrap()),
        DataLocaleFamily::with_descendants("ja".parse().unwrap()),
        DataLocaleFamily::with_descendants("th".parse().unwrap()),
        DataLocaleFamily::with_descendants("ar".parse().unwrap()),
        DataLocaleFamily::single(Default::default()),
    ];

    let mut blob = Vec::new();
    ExportDriver::new(
        families,
        DeduplicationStrategy::Maximal.into(),
        fallbacker.clone(),
    )
    .with_markers(markers)
    .export(&source, BlobExporter::new_with_sink(Box::new(&mut blob)))
    .unwrap();

    let blob_provider = BlobDataProvider::try_new_from_blob(blob.into_boxed_slice()).unwrap();

    // `DatetimePatternsDateCopticV1` uses `exact_version_only = true`, so BlobExporter retains
    // `und` and full payloads for 2.0/2.1 clients.
    let coptic_date_ids = blob_provider
        .iter_ids_for_marker(DatetimePatternsDateCopticV1::INFO)
        .unwrap();
    assert!(
        coptic_date_ids
            .iter()
            .any(|id| id.locale.is_unknown() && id.marker_attributes.as_str() == "ym0d"),
        "BlobExporter should keep `und/ym0d` on exact_version_only DatetimePatternsDateCopticV1"
    );

    // Unstable `DatetimePatternsRangeDateCopticV1` uses `OverlayBase::always`, so `und/ym0d`
    // matches `SharedEra` and is stripped from the blob.
    let coptic_range_ids = blob_provider
        .iter_ids_for_marker(DatetimePatternsRangeDateCopticV1::INFO)
        .unwrap();
    assert!(
        !coptic_range_ids.iter().any(|id| id.locale.is_unknown()),
        "BlobExporter should strip `und` entries from DatetimePatternsRangeDateCopticV1"
    );

    // Unstable `DatetimePatternsRangeDateChineseV1` is identical to `SharedCyclic`, so 0 keys.
    let chinese_range_ids = blob_provider
        .iter_ids_for_marker(DatetimePatternsRangeDateChineseV1::INFO)
        .unwrap();
    assert!(
        chinese_range_ids.is_empty(),
        "BlobExporter should strip all keys from DatetimePatternsRangeDateChineseV1"
    );

    let blob_fb = LocaleFallbackProvider::new(blob_provider, fallbacker);
    let src_fb = LocaleFallbackProvider::new(
        SourceDataProvider::new_testing(),
        LocaleFallbacker::try_new_unstable(&source).unwrap(),
    );

    let dt1 = DateTime {
        date: Date::try_new_gregorian(2024, 5, 17).unwrap(),
        time: Time::try_new(9, 15, 0, 0).unwrap(),
    };
    let dt2 = DateTime {
        date: Date::try_new_gregorian(2024, 6, 3).unwrap(),
        time: Time::try_new(17, 45, 0, 0).unwrap(),
    };

    for loc_str in [
        "en-u-ca-coptic",
        "fr-u-ca-coptic",
        "ja-u-ca-japanese",
        "th-u-ca-buddhist",
        "ar-u-ca-islamic-umalqura",
    ] {
        let prefs = loc_str.parse::<icu::locale::Locale>().unwrap().into();
        let blob_rng =
            DateRangeFormatter::try_new_with_buffer_provider(&blob_fb, prefs, YMD::medium())
                .unwrap();
        let src_rng = DateRangeFormatter::try_new_unstable(&src_fb, prefs, YMD::medium()).unwrap();
        assert_writeable_eq!(
            blob_rng.format(&dt1, &dt2),
            src_rng.format(&dt1, &dt2).to_string()
        );
    }

    let d1_cop = dt1.date.to_calendar(Coptic);
    let d2_cop = dt2.date.to_calendar(Coptic);
    let en = locale!("en").into();
    let blob_fixed_rng =
        FixedCalendarDateRangeFormatter::<Coptic, _>::try_new_with_buffer_provider(
            &blob_fb,
            en,
            YMD::medium(),
        )
        .unwrap();
    let src_fixed_rng =
        FixedCalendarDateRangeFormatter::<Coptic, _>::try_new_unstable(&src_fb, en, YMD::medium())
            .unwrap();
    assert_writeable_eq!(
        blob_fixed_rng.format(&d1_cop, &d2_cop),
        src_fixed_rng.format(&d1_cop, &d2_cop).to_string()
    );
}

#[test]
fn simulated_legacy_blob_without_shared_base_markers() {
    let source = SourceDataProvider::new_testing();
    let fallbacker = LocaleFallbacker::try_new_unstable(&source).unwrap();

    // Simulate a 2.0/2.1 buffer provider that does NOT contain SharedEra or SharedCyclic markers.
    let mut markers = Vec::new();
    markers.extend(
        icu::datetime::provider::MARKERS
            .iter()
            .copied()
            .filter(|&m| {
                m != DatetimePatternsDateSharedEraV1::INFO
                    && m != DatetimePatternsDateSharedCyclicV1::INFO
                    && m != DatetimePatternsRangeDateSharedEraV1::INFO
                    && m != DatetimePatternsRangeDateSharedCyclicV1::INFO
            }),
    );
    markers.extend_from_slice(icu::calendar::provider::MARKERS);
    markers.extend_from_slice(icu::decimal::provider::MARKERS);
    markers.extend_from_slice(icu::plurals::provider::MARKERS);

    let families = [
        DataLocaleFamily::with_descendants("en".parse().unwrap()),
        DataLocaleFamily::with_descendants("fr".parse().unwrap()),
        DataLocaleFamily::single(Default::default()),
    ];

    let mut blob = Vec::new();
    ExportDriver::new(
        families,
        DeduplicationStrategy::Maximal.into(),
        fallbacker.clone(),
    )
    .with_markers(markers)
    .with_overlay_deduplication(OverlayDeduplicationStrategy::None)
    .export(&source, BlobExporter::new_with_sink(Box::new(&mut blob)))
    .unwrap();

    let blob_provider = BlobDataProvider::try_new_from_blob(blob.into_boxed_slice()).unwrap();
    let blob_fb = LocaleFallbackProvider::new(blob_provider, fallbacker);
    let src_fb = LocaleFallbackProvider::new(
        SourceDataProvider::new_testing(),
        LocaleFallbacker::try_new_unstable(&source).unwrap(),
    );

    let d1 = Date::try_new_gregorian(2024, 5, 17).unwrap();
    let en_coptic = locale!("en-u-ca-coptic").into();
    let legacy_dtf =
        DateTimeFormatter::try_new_with_buffer_provider(&blob_fb, en_coptic, YMD::medium())
            .unwrap();
    let src_dtf = DateTimeFormatter::try_new_unstable(&src_fb, en_coptic, YMD::medium()).unwrap();
    assert_writeable_eq!(legacy_dtf.format(&d1), src_dtf.format(&d1).to_string());

    let d1_cop = d1.to_calendar(Coptic);
    let en = locale!("en").into();
    let legacy_fixed = FixedCalendarDateTimeFormatter::<Coptic, _>::try_new_with_buffer_provider(
        &blob_fb,
        en,
        YMD::medium(),
    )
    .unwrap();
    let src_fixed =
        FixedCalendarDateTimeFormatter::<Coptic, _>::try_new_unstable(&src_fb, en, YMD::medium())
            .unwrap();
    assert_writeable_eq!(
        legacy_fixed.format(&d1_cop),
        src_fixed.format(&d1_cop).to_string()
    );

    // If an identifier is missing from Coptic in a legacy blob (no SharedEraV1 marker in blob),
    // fallback must surface the original IdentifierNotFound rather than MarkerNotFound.
    let mut partial_blob = Vec::new();
    ExportDriver::new(
        [DataLocaleFamily::single("fr".parse().unwrap())],
        DeduplicationStrategy::None.into(),
        LocaleFallbacker::try_new_unstable(&source).unwrap(),
    )
    .with_markers([DatetimePatternsDateCopticV1::INFO])
    .export(
        &source,
        BlobExporter::new_with_sink(Box::new(&mut partial_blob)),
    )
    .unwrap();
    let partial_provider =
        BlobDataProvider::try_new_from_blob(partial_blob.into_boxed_slice()).unwrap();
    let err = FixedCalendarDateTimeFormatter::<Coptic, _>::try_new_with_buffer_provider(
        &partial_provider,
        en,
        YMD::medium(),
    )
    .unwrap_err();
    assert!(
        matches!(
            err,
            icu::datetime::DateTimeFormatterLoadError::Data(DataError {
                kind: DataErrorKind::IdentifierNotFound,
                ..
            })
        ),
        "expected IdentifierNotFound, got {err:?}"
    );
}
