// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::cldr_serde;
use crate::{IterableDataProviderCached, SourceDataProvider};
use icu::datetime::DateTimeField;
use icu::datetime::provider::field_names::{
    DatetimeFieldNamesLongV1, DatetimeFieldNamesNarrowV1, DatetimeFieldNamesShortV1,
};
use icu::locale::fallback::LocaleFallbacker;
use icu_provider::prelude::*;
use std::collections::HashSet;
use zerovec::VarZeroCow;

const ALL_FIELDS: &[DateTimeField] = &[
    DateTimeField::Era,
    DateTimeField::Year,
    DateTimeField::Quarter,
    DateTimeField::Month,
    DateTimeField::WeekOfYear,
    DateTimeField::Weekday,
    DateTimeField::Day,
    DateTimeField::DayPeriod,
    DateTimeField::Hour,
    DateTimeField::Minute,
    DateTimeField::Second,
    DateTimeField::TimeZoneName,
];

impl SourceDataProvider {
    fn date_field_display_name(
        &self,
        locale: &DataLocale,
        cldr_key: &str,
    ) -> Result<Option<String>, DataError> {
        let dates = self.cldr()?.dates(None);
        if !dates.file_exists(locale, "dateFields.json")? {
            return Ok(None);
        }
        let resource: &cldr_serde::date_fields::Resource =
            dates.read_and_parse(locale, "dateFields.json")?;
        Ok(resource
            .main
            .value
            .dates
            .fields
            .0
            .get(cldr_key)
            .and_then(|f| f.display_name.clone()))
    }

    /// Loads a single field display name for `req`.
    ///
    /// CLDR root (`und`) is skipped so lookups for unsupported locales fail with
    /// `IdentifierNotFound` instead of returning English root placeholders (`"Dayperiod"`,
    /// `"Zone"`, etc.), matching `locale/names/*/v1` and `calendar/names/v1`.
    ///
    /// Non-`und` locales whose `displayName` happens to equal `und`'s value are intentionally
    /// retained: `cldr-dates-full` pre-resolves CLDR `root` inheritance into every locale's
    /// `dateFields.json`, legitimate translations collide verbatim with `und` (e.g. `de`
    /// `"Minute"`, `es-DO` `"Era"`), and keeping them matches ICU4C and V8 `Intl.DisplayNames`
    /// for partial-locale gaps such as `be` + `DayPeriod`.
    fn load_field_name<M: DataMarker<DataStruct = VarZeroCow<'static, str>>>(
        &self,
        req: DataRequest,
        suffix: &str,
    ) -> Result<DataResponse<M>, DataError>
    where
        Self: IterableDataProviderCached<M>,
    {
        self.check_req::<M>(req)?;
        let attr = req.id.marker_attributes.as_str();
        if req.id.locale.is_unknown() || !ALL_FIELDS.iter().any(|f| f.as_cldr_str() == attr) {
            return Err(DataErrorKind::IdentifierNotFound
                .into_error()
                .with_req(M::INFO, req));
        }
        let key = format!("{attr}{suffix}");
        let name = self
            .date_field_display_name(req.id.locale, &key)
            .map_err(|e| e.with_req(M::INFO, req))?
            .ok_or_else(|| {
                DataErrorKind::IdentifierNotFound
                    .into_error()
                    .with_req(M::INFO, req)
            })?;
        Ok(DataResponse {
            metadata: Default::default(),
            payload: DataPayload::from_owned(VarZeroCow::from_encodeable(&name)),
        })
    }

    fn iter_field_name_ids_sparse<M: DataMarker>(
        &self,
        suffix: &str,
    ) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        let fallbacker = LocaleFallbacker::try_new_unstable(self)?;
        let fallbacker = fallbacker.for_config(M::INFO.fallback_config);
        let dates = self.cldr()?.dates(None);

        let mut ids = HashSet::new();
        let locales: Vec<DataLocale> = dates.list_locales()?.collect();
        for field in ALL_FIELDS {
            let attr = field.as_cldr_str();
            let primary_key = format!("{attr}{suffix}");
            let short_key = format!("{attr}-short");
            for &locale in &locales {
                if locale.is_unknown() {
                    continue;
                }
                if Self::differs_in_fallback_chain(&fallbacker, locale, |loc| {
                    if loc.is_unknown() || !dates.file_exists(loc, "dateFields.json")? {
                        return Ok((None, None));
                    }
                    let resource: &cldr_serde::date_fields::Resource =
                        dates.read_and_parse(loc, "dateFields.json")?;
                    let fields = &resource.main.value.dates.fields.0;
                    Ok((
                        fields
                            .get(&primary_key)
                            .and_then(|f| f.display_name.as_deref()),
                        fields
                            .get(&short_key)
                            .and_then(|f| f.display_name.as_deref()),
                    ))
                })? {
                    ids.insert(DataIdentifierCow::from_borrowed_and_owned(
                        DataMarkerAttributes::from_str_or_panic(attr),
                        locale,
                    ));
                }
            }
        }
        Ok(ids)
    }
}

impl DataProvider<DatetimeFieldNamesLongV1> for SourceDataProvider {
    fn load(&self, req: DataRequest) -> Result<DataResponse<DatetimeFieldNamesLongV1>, DataError> {
        self.load_field_name(req, "")
    }
}

impl IterableDataProviderCached<DatetimeFieldNamesLongV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        self.iter_field_name_ids_sparse::<DatetimeFieldNamesLongV1>("")
    }
}

impl DataProvider<DatetimeFieldNamesShortV1> for SourceDataProvider {
    fn load(&self, req: DataRequest) -> Result<DataResponse<DatetimeFieldNamesShortV1>, DataError> {
        self.load_field_name(req, "-short")
    }
}

impl IterableDataProviderCached<DatetimeFieldNamesShortV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        let dates = self.cldr()?.dates(None);
        let mut ids = HashSet::new();
        for locale in dates.list_locales()? {
            if locale.is_unknown() || !dates.file_exists(&locale, "dateFields.json")? {
                continue;
            }
            let resource: &cldr_serde::date_fields::Resource =
                dates.read_and_parse(&locale, "dateFields.json")?;
            let fields = &resource.main.value.dates.fields.0;
            for field in ALL_FIELDS {
                let attr = field.as_cldr_str();
                if fields
                    .get(&format!("{attr}-short"))
                    .and_then(|f| f.display_name.as_deref())
                    .is_some()
                {
                    ids.insert(DataIdentifierCow::from_borrowed_and_owned(
                        DataMarkerAttributes::from_str_or_panic(attr),
                        locale,
                    ));
                }
            }
        }
        Ok(ids)
    }
}

impl DataProvider<DatetimeFieldNamesNarrowV1> for SourceDataProvider {
    fn load(
        &self,
        req: DataRequest,
    ) -> Result<DataResponse<DatetimeFieldNamesNarrowV1>, DataError> {
        self.load_field_name(req, "-narrow")
    }
}

impl IterableDataProviderCached<DatetimeFieldNamesNarrowV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        self.iter_field_name_ids_sparse::<DatetimeFieldNamesNarrowV1>("-narrow")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use icu::datetime::DateTimeFieldDisplayName;
    use icu::locale::locale;
    use writeable::assert_writeable_eq;

    #[test]
    fn test_all_fields_en_and_fr() {
        let provider = SourceDataProvider::new_testing();

        let en_expected = [
            (DateTimeField::Era, "era", "era", "era"),
            (DateTimeField::Year, "year", "yr.", "yr"),
            (DateTimeField::Quarter, "quarter", "qtr.", "qtr"),
            (DateTimeField::Month, "month", "mo.", "mo"),
            (DateTimeField::WeekOfYear, "week", "wk.", "wk"),
            (
                DateTimeField::Weekday,
                "day of the week",
                "day of wk.",
                "day of wk.",
            ),
            (DateTimeField::Day, "day", "day", "day"),
            (DateTimeField::DayPeriod, "AM/PM", "AM/PM", "AM/PM"),
            (DateTimeField::Hour, "hour", "hr.", "hr"),
            (DateTimeField::Minute, "minute", "min.", "min"),
            (DateTimeField::Second, "second", "sec.", "sec"),
            (DateTimeField::TimeZoneName, "time zone", "zone", "zone"),
        ];

        for (field, long, short, narrow) in en_expected {
            assert_writeable_eq!(
                DateTimeFieldDisplayName::try_new_long_unstable(
                    &provider,
                    locale!("en").into(),
                    field
                )
                .unwrap(),
                long
            );
            assert_writeable_eq!(
                DateTimeFieldDisplayName::try_new_short_unstable(
                    &provider,
                    locale!("en").into(),
                    field
                )
                .unwrap(),
                short
            );
            assert_writeable_eq!(
                DateTimeFieldDisplayName::try_new_narrow_unstable(
                    &provider,
                    locale!("en").into(),
                    field
                )
                .unwrap(),
                narrow
            );
        }

        // Verify sparse deduplication: Day in English has "day" across all three lengths, so
        // Long and Narrow omit ("day", "en").
        let long_ids =
            IterableDataProvider::<DatetimeFieldNamesLongV1>::iter_ids(&provider).unwrap();
        assert!(
            !long_ids.contains(&DataIdentifierCow::from_borrowed_and_owned(
                DataMarkerAttributes::from_str_or_panic("day"),
                icu::locale::data_locale!("en"),
            ))
        );
        assert!(
            long_ids.contains(&DataIdentifierCow::from_borrowed_and_owned(
                DataMarkerAttributes::from_str_or_panic("year"),
                icu::locale::data_locale!("en"),
            ))
        );

        // Verify CLDR root ("und") is skipped across all lengths.
        let short_ids =
            IterableDataProvider::<DatetimeFieldNamesShortV1>::iter_ids(&provider).unwrap();
        let narrow_ids =
            IterableDataProvider::<DatetimeFieldNamesNarrowV1>::iter_ids(&provider).unwrap();
        for ids in [&long_ids, &short_ids, &narrow_ids] {
            assert!(!ids.iter().any(|id| id.locale.is_unknown()));
        }
        assert!(
            DateTimeFieldDisplayName::try_new_long_unstable(
                &provider,
                icu::locale::locale!("und").into(),
                DateTimeField::DayPeriod,
            )
            .is_err()
        );
        assert!(
            DateTimeFieldDisplayName::try_new_short_unstable(
                &provider,
                icu::locale::locale!("und").into(),
                DateTimeField::TimeZoneName,
            )
            .is_err()
        );
    }
}
