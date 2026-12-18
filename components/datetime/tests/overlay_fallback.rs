// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#![cfg(feature = "compiled_data")]

use icu_calendar::Date;
use icu_calendar::cal::{
    Buddhist, ChineseTraditional, Coptic, Ethiopian, Gregorian, Hebrew, Indian, Japanese,
    KoreanTraditional, Persian, Roc, hijri::UmmAlQura,
};
#[cfg(feature = "unstable")]
use icu_datetime::fieldsets::YMDT;
use icu_datetime::fieldsets::{MD, YMD, enums::*};
#[cfg(feature = "unstable")]
use icu_datetime::input::{DateTime, Time};
use icu_datetime::provider::Baked;
use icu_datetime::provider::packed_pattern::PackedPatterns;
#[cfg(feature = "unstable")]
use icu_datetime::provider::range_patterns::*;
use icu_datetime::provider::semantic_skeletons::*;
#[cfg(feature = "unstable")]
use icu_datetime::range::{DateRangeFormatter, FixedCalendarDateRangeFormatter};
use icu_datetime::{DateTimeFormatter, FixedCalendarDateTimeFormatter};
use icu_locale_core::locale;
use icu_provider::prelude::*;

fn resolve_date_with_base<Overlay, Base>(
    locale: &DataLocale,
    attr: &DataMarkerAttributes,
) -> Result<DataPayload<icu_provider::marker::ErasedMarker<PackedPatterns<'static>>>, DataError>
where
    Overlay: DataMarker<DataStruct = PackedPatterns<'static>>,
    Base: DataMarker<DataStruct = PackedPatterns<'static>>,
    Baked: DataProvider<Overlay> + DataProvider<Base>,
{
    let req = DataRequest {
        id: DataIdentifierBorrowed::for_marker_attributes_and_locale(attr, locale),
        ..Default::default()
    };
    let mut overlay_req = req;
    overlay_req.metadata.silent = true;
    match DataProvider::<Overlay>::load(&Baked, overlay_req) {
        Ok(res) => Ok(res.payload.cast()),
        Err(DataError {
            kind: DataErrorKind::IdentifierNotFound,
            ..
        }) => DataProvider::<Base>::load(&Baked, req).map(|res| res.payload.cast()),
        Err(e) => Err(e),
    }
}

#[cfg(feature = "unstable")]
fn resolve_range_with_base<Overlay, Base>(
    locale: &DataLocale,
    attr: &DataMarkerAttributes,
) -> Result<DataPayload<icu_provider::marker::ErasedMarker<PackedRangePatterns<'static>>>, DataError>
where
    Overlay: DataMarker<DataStruct = PackedRangePatterns<'static>>,
    Base: DataMarker<DataStruct = PackedRangePatterns<'static>>,
    Baked: DataProvider<Overlay> + DataProvider<Base>,
{
    let req = DataRequest {
        id: DataIdentifierBorrowed::for_marker_attributes_and_locale(attr, locale),
        ..Default::default()
    };
    let mut overlay_req = req;
    overlay_req.metadata.silent = true;
    match DataProvider::<Overlay>::load(&Baked, overlay_req) {
        Ok(res) => Ok(res.payload.cast()),
        Err(DataError {
            kind: DataErrorKind::IdentifierNotFound,
            ..
        }) => DataProvider::<Base>::load(&Baked, req).map(|res| res.payload.cast()),
        Err(e) => Err(e),
    }
}

#[test]
fn baked_overlay_markers_resolve_all_calendars_and_attrs() {
    // Direct queries to stripped overlay markers must return IdentifierNotFound so runtime
    // fallback to SharedEra / SharedCyclic is exercised.
    for loc in ["und", "en", "zh"] {
        let loc = loc.parse().unwrap();
        let req = DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::from_str_or_panic("ym0d"),
                &loc,
            ),
            ..Default::default()
        };
        assert!(matches!(
            DataProvider::<DatetimePatternsDateChineseV1>::load(&Baked, req),
            Err(DataError {
                kind: DataErrorKind::IdentifierNotFound,
                ..
            })
        ));
        assert!(matches!(
            DataProvider::<DatetimePatternsDateCopticV1>::load(&Baked, req),
            Err(DataError {
                kind: DataErrorKind::IdentifierNotFound,
                ..
            })
        ));
    }

    let sample_locales: Vec<DataLocale> = [
        "und", "en", "en-001", "fr", "ja", "zh", "zh-Hant", "ko", "th", "ar", "ar-EG", "he", "fa",
        "am", "bn", "hi",
    ]
    .into_iter()
    .map(|s| s.parse().unwrap())
    .collect();

    let mut attrs: Vec<&'static DataMarkerAttributes> = Vec::new();
    attrs.extend_from_slice(DateFieldSet::ALL_DATA_MARKER_ATTRIBUTES);
    attrs.extend_from_slice(CalendarPeriodFieldSet::ALL_DATA_MARKER_ATTRIBUTES);
    attrs.extend_from_slice(DateAndTimeFieldSet::ALL_DATA_MARKER_ATTRIBUTES);

    for locale in &sample_locales {
        for &attr in &attrs {
            resolve_date_with_base::<DatetimePatternsDateBuddhistV1, DatetimePatternsDateSharedEraV1>(
                locale, attr,
            )
            .unwrap();
            resolve_date_with_base::<
                DatetimePatternsDateChineseV1,
                DatetimePatternsDateSharedCyclicV1,
            >(locale, attr)
            .unwrap();
            resolve_date_with_base::<DatetimePatternsDateCopticV1, DatetimePatternsDateSharedEraV1>(
                locale, attr,
            )
            .unwrap();
            resolve_date_with_base::<
                DatetimePatternsDateDangiV1,
                DatetimePatternsDateSharedCyclicV1,
            >(locale, attr)
            .unwrap();
            resolve_date_with_base::<
                DatetimePatternsDateEthiopianV1,
                DatetimePatternsDateSharedEraV1,
            >(locale, attr)
            .unwrap();
            resolve_date_with_base::<
                DatetimePatternsDateGregorianV1,
                DatetimePatternsDateGregorianV1,
            >(locale, attr)
            .unwrap();
            resolve_date_with_base::<DatetimePatternsDateHebrewV1, DatetimePatternsDateSharedEraV1>(
                locale, attr,
            )
            .unwrap();
            resolve_date_with_base::<DatetimePatternsDateIndianV1, DatetimePatternsDateSharedEraV1>(
                locale, attr,
            )
            .unwrap();
            resolve_date_with_base::<DatetimePatternsDateHijriV1, DatetimePatternsDateSharedEraV1>(
                locale, attr,
            )
            .unwrap();
            resolve_date_with_base::<DatetimePatternsDateJapaneseV1, DatetimePatternsDateSharedEraV1>(
                locale, attr,
            )
            .unwrap();
            resolve_date_with_base::<DatetimePatternsDatePersianV1, DatetimePatternsDateSharedEraV1>(
                locale, attr,
            )
            .unwrap();
            resolve_date_with_base::<DatetimePatternsDateRocV1, DatetimePatternsDateSharedEraV1>(
                locale, attr,
            )
            .unwrap();

            #[cfg(feature = "unstable")]
            {
                resolve_range_with_base::<
                    DatetimePatternsRangeDateBuddhistV1,
                    DatetimePatternsRangeDateSharedEraV1,
                >(locale, attr)
                .unwrap();
                resolve_range_with_base::<
                    DatetimePatternsRangeDateChineseV1,
                    DatetimePatternsRangeDateSharedCyclicV1,
                >(locale, attr)
                .unwrap();
                resolve_range_with_base::<
                    DatetimePatternsRangeDateCopticV1,
                    DatetimePatternsRangeDateSharedEraV1,
                >(locale, attr)
                .unwrap();
                resolve_range_with_base::<
                    DatetimePatternsRangeDateDangiV1,
                    DatetimePatternsRangeDateSharedCyclicV1,
                >(locale, attr)
                .unwrap();
                resolve_range_with_base::<
                    DatetimePatternsRangeDateEthiopianV1,
                    DatetimePatternsRangeDateSharedEraV1,
                >(locale, attr)
                .unwrap();
                resolve_range_with_base::<
                    DatetimePatternsRangeDateGregorianV1,
                    DatetimePatternsRangeDateGregorianV1,
                >(locale, attr)
                .unwrap();
                resolve_range_with_base::<
                    DatetimePatternsRangeDateHebrewV1,
                    DatetimePatternsRangeDateSharedEraV1,
                >(locale, attr)
                .unwrap();
                resolve_range_with_base::<
                    DatetimePatternsRangeDateIndianV1,
                    DatetimePatternsRangeDateSharedEraV1,
                >(locale, attr)
                .unwrap();
                resolve_range_with_base::<
                    DatetimePatternsRangeDateHijriV1,
                    DatetimePatternsRangeDateSharedEraV1,
                >(locale, attr)
                .unwrap();
                resolve_range_with_base::<
                    DatetimePatternsRangeDateJapaneseV1,
                    DatetimePatternsRangeDateSharedEraV1,
                >(locale, attr)
                .unwrap();
                resolve_range_with_base::<
                    DatetimePatternsRangeDatePersianV1,
                    DatetimePatternsRangeDateSharedEraV1,
                >(locale, attr)
                .unwrap();
                resolve_range_with_base::<
                    DatetimePatternsRangeDateRocV1,
                    DatetimePatternsRangeDateSharedEraV1,
                >(locale, attr)
                .unwrap();
            }
        }
    }
}

#[test]
fn baked_fixed_and_any_calendar_formatters_smoke() {
    let d1 = Date::try_new_gregorian(2024, 5, 17).unwrap();
    let en = locale!("en").into();

    assert!(
        !FixedCalendarDateTimeFormatter::<Buddhist, _>::try_new(en, YMD::medium())
            .unwrap()
            .format(&d1.to_calendar(Buddhist))
            .to_string()
            .is_empty()
    );
    assert!(
        !FixedCalendarDateTimeFormatter::<ChineseTraditional, _>::try_new(en, YMD::medium())
            .unwrap()
            .format(&d1.to_calendar(ChineseTraditional::new()))
            .to_string()
            .is_empty()
    );
    assert!(
        !FixedCalendarDateTimeFormatter::<Coptic, _>::try_new(en, YMD::medium())
            .unwrap()
            .format(&d1.to_calendar(Coptic))
            .to_string()
            .is_empty()
    );
    assert!(
        !FixedCalendarDateTimeFormatter::<KoreanTraditional, _>::try_new(en, YMD::medium())
            .unwrap()
            .format(&d1.to_calendar(KoreanTraditional::new()))
            .to_string()
            .is_empty()
    );
    assert!(
        !FixedCalendarDateTimeFormatter::<Ethiopian, _>::try_new(en, YMD::medium())
            .unwrap()
            .format(&d1.to_calendar(Ethiopian::new()))
            .to_string()
            .is_empty()
    );
    assert!(
        !FixedCalendarDateTimeFormatter::<Gregorian, _>::try_new(en, YMD::medium())
            .unwrap()
            .format(&d1.to_calendar(Gregorian))
            .to_string()
            .is_empty()
    );
    assert!(
        !FixedCalendarDateTimeFormatter::<Hebrew, _>::try_new(en, YMD::medium())
            .unwrap()
            .format(&d1.to_calendar(Hebrew))
            .to_string()
            .is_empty()
    );
    assert!(
        !FixedCalendarDateTimeFormatter::<Indian, _>::try_new(en, YMD::medium())
            .unwrap()
            .format(&d1.to_calendar(Indian))
            .to_string()
            .is_empty()
    );
    assert!(
        !FixedCalendarDateTimeFormatter::<icu_calendar::cal::Hijri<UmmAlQura>, _>::try_new(
            en,
            YMD::medium()
        )
        .unwrap()
        .format(&d1.to_calendar(icu_calendar::cal::Hijri::new_umm_al_qura()))
        .to_string()
        .is_empty()
    );
    assert!(
        !FixedCalendarDateTimeFormatter::<Japanese, _>::try_new(en, YMD::medium())
            .unwrap()
            .format(&d1.to_calendar(Japanese::new()))
            .to_string()
            .is_empty()
    );
    assert!(
        !FixedCalendarDateTimeFormatter::<Persian, _>::try_new(en, YMD::medium())
            .unwrap()
            .format(&d1.to_calendar(Persian))
            .to_string()
            .is_empty()
    );
    assert!(
        !FixedCalendarDateTimeFormatter::<Roc, _>::try_new(en, YMD::medium())
            .unwrap()
            .format(&d1.to_calendar(Roc))
            .to_string()
            .is_empty()
    );

    for prefs_str in ["en-u-ca-coptic", "ja-u-ca-chinese", "th-u-ca-buddhist"] {
        let prefs = prefs_str.parse::<icu_locale_core::Locale>().unwrap().into();
        let dtf = DateTimeFormatter::try_new(prefs, MD::long()).unwrap();
        assert!(!dtf.format(&d1).to_string().is_empty());

        #[cfg(feature = "unstable")]
        {
            let dt1 = DateTime {
                date: d1,
                time: Time::try_new(9, 0, 0, 0).unwrap(),
            };
            let dt2 = DateTime {
                date: Date::try_new_gregorian(2024, 6, 3).unwrap(),
                time: Time::try_new(17, 0, 0, 0).unwrap(),
            };
            let r = DateRangeFormatter::try_new(prefs, YMDT::short()).unwrap();
            assert!(!r.format(&dt1, &dt2).to_string().is_empty());
            let fixed_r =
                FixedCalendarDateRangeFormatter::<Coptic, _>::try_new(en, YMD::medium()).unwrap();
            assert!(
                !fixed_r
                    .format(&dt1.date.to_calendar(Coptic), &dt2.date.to_calendar(Coptic))
                    .to_string()
                    .is_empty()
            );
        }
    }
}
