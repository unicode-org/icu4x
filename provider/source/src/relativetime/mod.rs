// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::IterableDataProviderCached;
use crate::SourceDataProvider;
use crate::cldr_serde;
use icu::experimental::relativetime::provider::*;
use icu::locale::fallback::LocaleFallbacker;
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
            .ok_or(DataError::custom(
                "Field not found in relative time format data.",
            ))?;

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

    fn relativetime_iter_ids_cached<M: DataMarker>(
        &self,
        field: &str,
        short_field: &str,
    ) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        let fallbacker = LocaleFallbacker::try_new_unstable(self)?;
        let fallbacker = fallbacker.for_config(M::INFO.fallback_config);
        let dates = self.cldr()?.dates(None);

        let mut ids = HashSet::new();
        for locale in dates.list_locales()? {
            if Self::differs_in_fallback_chain(&fallbacker, locale, |loc| {
                if !dates.file_exists(loc, "dateFields.json")? {
                    return Ok((None, None));
                }
                let resource: &cldr_serde::date_fields::Resource =
                    dates.read_and_parse(loc, "dateFields.json")?;
                let fields = &resource.main.value.dates.fields.0;
                Ok((fields.get(field), fields.get(short_field)))
            })? {
                ids.insert(DataIdentifierCow::from_locale(locale));
            }
        }
        Ok(ids)
    }
}

macro_rules! make_data_provider {
    (@load $marker:ident, $field:expr) => {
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
    };
    ($(($unit:literal, $long:ident, $short:ident, $narrow:ident)),+ $(,)?) => {
        $(
            make_data_provider!(@load $long, $unit);
            impl IterableDataProviderCached<$long> for SourceDataProvider {
                fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
                    self.relativetime_iter_ids_cached::<$long>($unit, concat!($unit, "-short"))
                }
            }

            make_data_provider!(@load $short, concat!($unit, "-short"));
            impl IterableDataProviderCached<$short> for SourceDataProvider {
                fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
                    Ok(self
                        .cldr()?
                        .dates(None)
                        .list_locales()?
                        .map(DataIdentifierCow::from_locale)
                        .collect())
                }
            }

            make_data_provider!(@load $narrow, concat!($unit, "-narrow"));
            impl IterableDataProviderCached<$narrow> for SourceDataProvider {
                fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
                    self.relativetime_iter_ids_cached::<$narrow>(
                        concat!($unit, "-narrow"),
                        concat!($unit, "-short"),
                    )
                }
            }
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
        fn load<M>(
            provider: &SourceDataProvider,
            locale: DataLocale,
        ) -> Result<DataPayload<M>, DataError>
        where
            M: DataMarker,
            SourceDataProvider: DataProvider<M>,
        {
            provider
                .load(DataRequest {
                    id: DataIdentifierBorrowed::for_locale(&locale),
                    ..Default::default()
                })
                .map(|response| response.payload)
        }

        fn is_missing<M: DataMarker>(result: Result<DataPayload<M>, DataError>) -> bool {
            matches!(result, Err(e) if e.kind == DataErrorKind::IdentifierNotFound)
        }

        let provider = SourceDataProvider::new_testing();

        // Root (`und`): long and narrow patterns equal short across all fields.
        assert!(load::<RelativetimeDayShortV1>(&provider, data_locale!("und")).is_ok());
        assert!(is_missing(load::<RelativetimeDayLongV1>(
            &provider,
            data_locale!("und")
        )));
        assert!(is_missing(load::<RelativetimeDayNarrowV1>(
            &provider,
            data_locale!("und")
        )));

        // English: `day` long matches short, while `day` narrow differs (`in {0}d`).
        assert!(load::<RelativetimeDayShortV1>(&provider, data_locale!("en")).is_ok());
        assert!(is_missing(load::<RelativetimeDayLongV1>(
            &provider,
            data_locale!("en")
        )));
        assert!(load::<RelativetimeDayNarrowV1>(&provider, data_locale!("en")).is_ok());

        // `en-001` narrow `day` equals `en-001` short (`in {0} days`), while parent `en`
        // narrow differs (`in {0}d`), so `en-001` retains its narrow entry.
        let en_001_narrow =
            load::<RelativetimeDayNarrowV1>(&provider, data_locale!("en-001")).unwrap();
        let en_001_short =
            load::<RelativetimeDayShortV1>(&provider, data_locale!("en-001")).unwrap();
        let en_narrow = load::<RelativetimeDayNarrowV1>(&provider, data_locale!("en")).unwrap();
        assert_eq!(en_001_narrow.get(), en_001_short.get());
        assert_ne!(en_001_narrow.get(), en_narrow.get());

        // Arabic `year`: long matches short in CLDR and is omitted.
        assert!(load::<RelativetimeYearShortV1>(&provider, data_locale!("ar")).is_ok());
        assert!(is_missing(load::<RelativetimeYearLongV1>(
            &provider,
            data_locale!("ar")
        )));
    }
}
