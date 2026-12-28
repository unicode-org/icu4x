// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::cldr_serde;
use crate::{IterableDataProviderCached, SourceDataProvider};
use icu::datetime::provider::field_names::*;
use icu::locale::fallback::LocaleFallbacker;
use icu_provider::prelude::*;
use std::collections::HashSet;
use zerovec::VarZeroCow;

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
        cldr_key: &str,
    ) -> Result<DataResponse<M>, DataError>
    where
        Self: IterableDataProviderCached<M>,
    {
        self.check_req::<M>(req)?;
        if req.id.locale.is_unknown() {
            return Err(DataErrorKind::IdentifierNotFound
                .into_error()
                .with_req(M::INFO, req));
        }
        let name = self
            .date_field_display_name(req.id.locale, cldr_key)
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

    fn iter_field_name_ids_short(
        &self,
        short_key: &str,
    ) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        let dates = self.cldr()?.dates(None);
        let mut ids = HashSet::new();
        for locale in dates.list_locales()? {
            if !locale.is_unknown() && self.date_field_display_name(&locale, short_key)?.is_some() {
                ids.insert(DataIdentifierCow::from_locale(locale));
            }
        }
        Ok(ids)
    }

    /// Iterates locale IDs for a `Long` or `Narrow` marker that is sparse relative to `Short`.
    ///
    /// Reuses [`SourceDataProvider::differs_in_fallback_chain`] alongside `relativetime`
    /// until first-class horizontal marker fallback is implemented
    /// (<https://github.com/unicode-org/icu4x/issues/9063>).
    fn iter_field_name_ids_sparse<M: DataMarker>(
        &self,
        primary_key: &str,
        short_key: &str,
    ) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        let fallbacker = LocaleFallbacker::try_new_unstable(self)?;
        let fallbacker = fallbacker.for_config(M::INFO.fallback_config);
        let dates = self.cldr()?.dates(None);

        let mut ids = HashSet::new();
        for locale in dates.list_locales()? {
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
                        .get(primary_key)
                        .and_then(|f| f.display_name.as_deref()),
                    fields
                        .get(short_key)
                        .and_then(|f| f.display_name.as_deref()),
                ))
            })? {
                ids.insert(DataIdentifierCow::from_locale(locale));
            }
        }
        Ok(ids)
    }
}

macro_rules! make_data_provider {
    (@load $marker:ident, $key:expr) => {
        impl DataProvider<$marker> for SourceDataProvider {
            fn load(&self, req: DataRequest) -> Result<DataResponse<$marker>, DataError> {
                self.load_field_name(req, $key)
            }
        }
    };
    ($(($field:literal, $long:ident, $short:ident, $narrow:ident)),+ $(,)?) => {
        $(
            make_data_provider!(@load $long, $field);
            impl IterableDataProviderCached<$long> for SourceDataProvider {
                fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
                    self.iter_field_name_ids_sparse::<$long>($field, concat!($field, "-short"))
                }
            }

            make_data_provider!(@load $short, concat!($field, "-short"));
            impl IterableDataProviderCached<$short> for SourceDataProvider {
                fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
                    self.iter_field_name_ids_short(concat!($field, "-short"))
                }
            }

            make_data_provider!(@load $narrow, concat!($field, "-narrow"));
            impl IterableDataProviderCached<$narrow> for SourceDataProvider {
                fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
                    self.iter_field_name_ids_sparse::<$narrow>(
                        concat!($field, "-narrow"),
                        concat!($field, "-short"),
                    )
                }
            }
        )+
    };
}

make_data_provider!(
    (
        "era",
        DatetimeFieldNamesEraLongV1,
        DatetimeFieldNamesEraShortV1,
        DatetimeFieldNamesEraNarrowV1
    ),
    (
        "year",
        DatetimeFieldNamesYearLongV1,
        DatetimeFieldNamesYearShortV1,
        DatetimeFieldNamesYearNarrowV1
    ),
    (
        "quarter",
        DatetimeFieldNamesQuarterLongV1,
        DatetimeFieldNamesQuarterShortV1,
        DatetimeFieldNamesQuarterNarrowV1
    ),
    (
        "month",
        DatetimeFieldNamesMonthLongV1,
        DatetimeFieldNamesMonthShortV1,
        DatetimeFieldNamesMonthNarrowV1
    ),
    (
        "week",
        DatetimeFieldNamesWeekLongV1,
        DatetimeFieldNamesWeekShortV1,
        DatetimeFieldNamesWeekNarrowV1
    ),
    (
        "weekday",
        DatetimeFieldNamesWeekdayLongV1,
        DatetimeFieldNamesWeekdayShortV1,
        DatetimeFieldNamesWeekdayNarrowV1
    ),
    (
        "day",
        DatetimeFieldNamesDayLongV1,
        DatetimeFieldNamesDayShortV1,
        DatetimeFieldNamesDayNarrowV1
    ),
    (
        "dayperiod",
        DatetimeFieldNamesDayperiodLongV1,
        DatetimeFieldNamesDayperiodShortV1,
        DatetimeFieldNamesDayperiodNarrowV1
    ),
    (
        "hour",
        DatetimeFieldNamesHourLongV1,
        DatetimeFieldNamesHourShortV1,
        DatetimeFieldNamesHourNarrowV1
    ),
    (
        "minute",
        DatetimeFieldNamesMinuteLongV1,
        DatetimeFieldNamesMinuteShortV1,
        DatetimeFieldNamesMinuteNarrowV1
    ),
    (
        "second",
        DatetimeFieldNamesSecondLongV1,
        DatetimeFieldNamesSecondShortV1,
        DatetimeFieldNamesSecondNarrowV1
    ),
    (
        "zone",
        DatetimeFieldNamesZoneLongV1,
        DatetimeFieldNamesZoneShortV1,
        DatetimeFieldNamesZoneNarrowV1
    ),
);
