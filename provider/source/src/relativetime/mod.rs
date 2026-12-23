// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::IterableDataProviderCached;
use crate::SourceDataProvider;
use crate::cldr_serde;
use icu::experimental::relativetime::provider::*;
use icu::plurals::PluralElements;
use icu::plurals::provider::PluralElementsPackedCow;
use icu_pattern::SinglePlaceholderPattern;
use icu_provider::prelude::*;
use std::collections::HashSet;

impl SourceDataProvider {
    fn relativetime_load_field(
        &self,
        locale: &DataLocale,
        field: &str,
    ) -> Result<RelativeTimePatternData<'static>, DataError> {
        let resource: &cldr_serde::date_fields::Resource = self
            .cldr()?
            .dates(None)
            .read_and_parse(locale, "dateFields.json")?;
        let data = resource
            .main
            .value
            .dates
            .fields
            .0
            .get(field)
            .ok_or_else(|| DataError::custom("Field not found in relative time format data."))?;

        let min_count = data.relatives.keys().next().copied().unwrap_or(0).min(0);
        let max_count = data.relatives.keys().next_back().copied().unwrap_or(-1);
        let relatives_vec: Vec<&str> = (min_count..=max_count)
            .map(|c| data.relatives.get(&c).map(String::as_str).unwrap_or(""))
            .collect();

        Ok(RelativeTimePatternData {
            zero_index: min_count.unsigned_abs(),
            relatives: zerovec::VarZeroVec::from(&relatives_vec),
            past: (&data.past).into(),
            future: (&data.future).into(),
        })
    }
}

macro_rules! make_data_provider {
    (@impl $marker:ident, $field:expr) => {
        impl DataProvider<$marker> for SourceDataProvider {
            fn load(&self, req: DataRequest) -> Result<DataResponse<$marker>, DataError> {
                self.check_req::<$marker>(req)?;
                Ok(DataResponse {
                    metadata: Default::default(),
                    payload: DataPayload::from_owned(
                        self.relativetime_load_field(req.id.locale, $field)?,
                    ),
                })
            }
        }

        impl IterableDataProviderCached<$marker> for SourceDataProvider {
            fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
                let dates = self.cldr()?.dates(None);
                let mut ids = HashSet::new();
                for locale in dates.list_locales()? {
                    if dates.file_exists(&locale, "dateFields.json")? {
                        ids.insert(DataIdentifierCow::from_locale(locale));
                    }
                }
                Ok(ids)
            }
        }
    };
    ($(($unit:literal, $long:ident, $short:ident, $narrow:ident)),+ $(,)?) => {
        $(
            make_data_provider!(@impl $long, $unit);
            make_data_provider!(@impl $short, concat!($unit, "-short"));
            make_data_provider!(@impl $narrow, concat!($unit, "-narrow"));
        )+
    };
}

impl From<&cldr_serde::date_fields::PluralRulesPattern>
    for PluralElementsPackedCow<'_, SinglePlaceholderPattern>
{
    fn from(field: &cldr_serde::date_fields::PluralRulesPattern) -> Self {
        PluralElements::new(&*field.other)
            .with_zero_value(field.zero.as_deref())
            .with_one_value(field.one.as_deref())
            .with_two_value(field.two.as_deref())
            .with_few_value(field.few.as_deref())
            .with_many_value(field.many.as_deref())
            .with_explicit_one_value(field.explicit_one.as_deref())
            .with_explicit_zero_value(field.explicit_zero.as_deref())
            .into()
    }
}

make_data_provider!(
    (
        "second",
        RelativetimeSecondLongV1,
        RelativetimeSecondShortV1,
        RelativetimeSecondNarrowV1
    ),
    (
        "minute",
        RelativetimeMinuteLongV1,
        RelativetimeMinuteShortV1,
        RelativetimeMinuteNarrowV1
    ),
    (
        "hour",
        RelativetimeHourLongV1,
        RelativetimeHourShortV1,
        RelativetimeHourNarrowV1
    ),
    (
        "day",
        RelativetimeDayLongV1,
        RelativetimeDayShortV1,
        RelativetimeDayNarrowV1
    ),
    (
        "week",
        RelativetimeWeekLongV1,
        RelativetimeWeekShortV1,
        RelativetimeWeekNarrowV1
    ),
    (
        "month",
        RelativetimeMonthLongV1,
        RelativetimeMonthShortV1,
        RelativetimeMonthNarrowV1
    ),
    (
        "quarter",
        RelativetimeQuarterLongV1,
        RelativetimeQuarterShortV1,
        RelativetimeQuarterNarrowV1
    ),
    (
        "year",
        RelativetimeYearLongV1,
        RelativetimeYearShortV1,
        RelativetimeYearNarrowV1
    ),
);

#[cfg(test)]
mod tests {
    use super::*;
    use icu::locale::{data_locale, locale};
    use icu::plurals::PluralRules;
    use writeable::assert_writeable_eq;

    #[test]
    fn test_basic() {
        let provider = SourceDataProvider::new_testing();
        let data: DataPayload<RelativetimeQuarterShortV1> = provider
            .load(DataRequest {
                id: DataIdentifierBorrowed::for_locale(&data_locale!("en")),
                ..Default::default()
            })
            .unwrap()
            .payload;
        let rules =
            PluralRules::try_new_cardinal_unstable(&provider, locale!("en").into()).unwrap();
        assert_eq!(data.get().get_relative(0).unwrap(), "this qtr.");
        assert_writeable_eq!(
            data.get().past.get(1.into(), &rules).interpolate([1]),
            "1 qtr. ago"
        );
        assert_writeable_eq!(
            data.get().past.get(2.into(), &rules).interpolate([2]),
            "2 qtrs. ago"
        );
        assert_writeable_eq!(
            data.get().future.get(1.into(), &rules).interpolate([1]),
            "in 1 qtr."
        );
    }

    #[test]
    fn test_singular_sub_pattern() {
        let provider = SourceDataProvider::new_testing();
        let data: DataPayload<RelativetimeYearShortV1> = provider
            .load(DataRequest {
                id: DataIdentifierBorrowed::for_locale(&data_locale!("ar")),
                ..Default::default()
            })
            .unwrap()
            .payload;
        let rules =
            PluralRules::try_new_cardinal_unstable(&provider, locale!("ar").into()).unwrap();
        assert_eq!(data.get().get_relative(-1).unwrap(), "السنة الماضية");

        // past.one, future.two are without a placeholder.
        assert_writeable_eq!(
            data.get().past.get(1.into(), &rules).interpolate([1]),
            "قبل سنة واحدة"
        );
        assert_writeable_eq!(
            data.get().future.get(2.into(), &rules).interpolate([2]),
            "خلال سنتين"
        );

        assert_writeable_eq!(
            data.get().past.get(15.into(), &rules).interpolate([15]),
            "قبل 15 سنة"
        );
        assert_writeable_eq!(
            data.get().future.get(100.into(), &rules).interpolate([100]),
            "خلال 100 سنة"
        );
    }

    #[test]
    fn test_long_and_narrow_differ_from_short() {
        use icu::locale::fallback::LocaleFallbacker;
        use icu_provider_adapters::fallback::LocaleFallbackProvider;
        use icu_provider_blob::BlobDataProvider;
        use icu_provider_export::blob_exporter::BlobExporter;
        use icu_provider_export::prelude::*;

        fn load<M>(provider: &impl DataProvider<M>, locale: DataLocale) -> Option<DataPayload<M>>
        where
            M: DataMarker,
        {
            provider
                .load(DataRequest {
                    id: DataIdentifierBorrowed::for_locale(&locale),
                    ..Default::default()
                })
                .allow_identifier_not_found()
                .unwrap()
                .map(|response| response.payload)
        }

        fn load_with_base<O, B>(
            provider: &(impl DataProvider<O> + DataProvider<B>),
            locale: DataLocale,
        ) -> DataPayload<icu_provider::marker::ErasedMarker<RelativeTimePatternData<'static>>>
        where
            O: DataMarker<DataStruct = RelativeTimePatternData<'static>>,
            B: DataMarker<DataStruct = RelativeTimePatternData<'static>>,
        {
            match load::<O>(provider, locale) {
                Some(p) => p.cast(),
                None => load::<B>(provider, locale).unwrap().cast(),
            }
        }

        let provider = SourceDataProvider::new_testing();

        // SourceDataProvider stays pure and serves full data directly for every width.
        assert_eq!(
            load::<RelativetimeDayLongV1>(&provider, data_locale!("und"))
                .unwrap()
                .get(),
            load::<RelativetimeDayShortV1>(&provider, data_locale!("und"))
                .unwrap()
                .get(),
        );
        assert_eq!(
            load::<RelativetimeDayLongV1>(&provider, data_locale!("en"))
                .unwrap()
                .get(),
            load::<RelativetimeDayShortV1>(&provider, data_locale!("en"))
                .unwrap()
                .get(),
        );

        let fallbacker = LocaleFallbacker::try_new_unstable(&provider).unwrap();
        let mut blob_bytes = Vec::new();
        ExportDriver::new(
            [DataLocaleFamily::FULL],
            DeduplicationStrategy::Maximal.into(),
            fallbacker.clone(),
        )
        .with_markers([
            RelativetimeDayLongV1::INFO,
            RelativetimeDayShortV1::INFO,
            RelativetimeDayNarrowV1::INFO,
            RelativetimeYearLongV1::INFO,
            RelativetimeYearShortV1::INFO,
            RelativetimeYearNarrowV1::INFO,
        ])
        .export(
            &provider,
            BlobExporter::new_with_sink(Box::new(&mut blob_bytes)),
        )
        .unwrap();

        let blob = BlobDataProvider::try_new_from_blob(blob_bytes.into()).unwrap();
        let blob_deser = blob.as_deserializing();

        // Root (`und`): long and narrow patterns equal short across all fields.
        assert!(load::<RelativetimeDayShortV1>(&blob_deser, data_locale!("und")).is_some());
        assert!(load::<RelativetimeDayLongV1>(&blob_deser, data_locale!("und")).is_none());
        assert!(load::<RelativetimeDayNarrowV1>(&blob_deser, data_locale!("und")).is_none());

        // English: `day` long matches short, while `day` narrow differs (`in {0}d`).
        assert!(load::<RelativetimeDayShortV1>(&blob_deser, data_locale!("en")).is_some());
        assert!(load::<RelativetimeDayLongV1>(&blob_deser, data_locale!("en")).is_none());
        assert!(load::<RelativetimeDayNarrowV1>(&blob_deser, data_locale!("en")).is_some());

        let blob_fb = LocaleFallbackProvider::new(&blob, fallbacker.clone());
        let blob_fb_deser = blob_fb.as_deserializing();

        // `en-001` narrow `day` equals `en-001` short (`in {0} days`), while parent `en`
        // narrow differs (`in {0}d`), so `en-001` retains its narrow entry even though
        // `en-001` short was vertically deduplicated.
        let en_001_narrow =
            load::<RelativetimeDayNarrowV1>(&blob_deser, data_locale!("en-001")).unwrap();
        let en_001_short =
            load::<RelativetimeDayShortV1>(&blob_fb_deser, data_locale!("en-001")).unwrap();
        let en_narrow = load::<RelativetimeDayNarrowV1>(&blob_deser, data_locale!("en")).unwrap();
        assert_eq!(en_001_narrow.get(), en_001_short.get());
        assert_ne!(en_001_narrow.get(), en_narrow.get());

        // Arabic `year`: long matches short in CLDR and is omitted.
        assert!(load::<RelativetimeYearShortV1>(&blob_deser, data_locale!("ar")).is_some());
        assert!(load::<RelativetimeYearLongV1>(&blob_deser, data_locale!("ar")).is_none());

        // With fallback enabled on top of the exported blob, every locale resolves identically
        // to SourceDataProvider.
        let source_fb = LocaleFallbackProvider::new(&provider, fallbacker.clone());
        for loc in [
            data_locale!("und"),
            data_locale!("en"),
            data_locale!("en-001"),
            data_locale!("ar"),
            data_locale!("ar-EG"),
        ] {
            assert_eq!(
                load_with_base::<RelativetimeDayLongV1, RelativetimeDayShortV1>(
                    &blob_fb_deser,
                    loc
                )
                .get(),
                load::<RelativetimeDayLongV1>(&source_fb, loc)
                    .unwrap()
                    .get(),
                "DayLong mismatch for {loc}"
            );
            assert_eq!(
                load_with_base::<RelativetimeDayNarrowV1, RelativetimeDayShortV1>(
                    &blob_fb_deser,
                    loc
                )
                .get(),
                load::<RelativetimeDayNarrowV1>(&source_fb, loc)
                    .unwrap()
                    .get(),
                "DayNarrow mismatch for {loc}"
            );
            assert_eq!(
                load_with_base::<RelativetimeYearLongV1, RelativetimeYearShortV1>(
                    &blob_fb_deser,
                    loc
                )
                .get(),
                load::<RelativetimeYearLongV1>(&source_fb, loc)
                    .unwrap()
                    .get(),
                "YearLong mismatch for {loc}"
            );
        }

        // Partial export omitting the Short base emits full data for the overlay marker.
        let mut partial_bytes = Vec::new();
        ExportDriver::new(
            [DataLocaleFamily::FULL],
            DeduplicationStrategy::Maximal.into(),
            fallbacker,
        )
        .with_markers([RelativetimeDayLongV1::INFO])
        .export(
            &provider,
            BlobExporter::new_with_sink(Box::new(&mut partial_bytes)),
        )
        .unwrap();
        let partial_blob = BlobDataProvider::try_new_from_blob(partial_bytes.into()).unwrap();
        let partial_deser = partial_blob.as_deserializing();
        assert!(load::<RelativetimeDayLongV1>(&partial_deser, data_locale!("und")).is_some());
        assert!(load::<RelativetimeDayLongV1>(&partial_deser, data_locale!("en")).is_some());
    }
}
