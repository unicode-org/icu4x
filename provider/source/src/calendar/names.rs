// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::cldr_serde::displaynames::locale_display_pattern::Resource;
use crate::{IterableDataProviderCached, SourceDataProvider};
use icu::calendar::preferences::CalendarAlgorithm;
use icu::calendar::provider::CalendarNamesV1;
use icu::locale::extensions::unicode::Value;
use icu_provider::prelude::*;
use std::collections::{BTreeMap, HashSet};
use zerovec::VarZeroCow;

impl SourceDataProvider {
    /// Returns the full calendar names of a locale, keyed by Unicode `ca` value.
    fn calendar_names(
        &self,
        locale: &DataLocale,
    ) -> Result<BTreeMap<&'static str, &str>, DataError> {
        let data: &Resource = self
            .cldr()?
            .displaynames()
            .read_and_parse(locale, "localeDisplayNames.json")?;
        let mut names = BTreeMap::new();
        for (key, name) in &data.main.value.localedisplaynames.types.calendar.names {
            if key.alt.is_some() || key.menu.is_some() {
                continue;
            }
            let key = match key.t.as_str() {
                "gregorian" => "gregory",
                key => key,
            };
            let calendar = Value::try_from_str(key)
                .ok()
                .and_then(|value| CalendarAlgorithm::try_from(&value).ok())
                .ok_or_else(|| {
                    DataError::custom("Unknown CLDR calendar identifier").with_display_context(key)
                })?;
            names.insert(calendar.as_str(), name.as_str());
        }
        Ok(names)
    }
}

impl DataProvider<CalendarNamesV1> for SourceDataProvider {
    fn load(&self, req: DataRequest) -> Result<DataResponse<CalendarNamesV1>, DataError> {
        self.check_req::<CalendarNamesV1>(req)?;
        let names = self
            .calendar_names(req.id.locale)
            .map_err(|e| e.with_req(CalendarNamesV1::INFO, req))?;
        let name = names
            .get(req.id.marker_attributes.as_str())
            .ok_or_else(|| {
                DataErrorKind::IdentifierNotFound
                    .into_error()
                    .with_req(CalendarNamesV1::INFO, req)
            })?;
        Ok(DataResponse {
            metadata: Default::default(),
            payload: DataPayload::from_owned(VarZeroCow::from_encodeable(name)),
        })
    }
}

impl IterableDataProviderCached<CalendarNamesV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        let displaynames = self.cldr()?.displaynames();
        let mut ids = HashSet::new();
        for locale in displaynames.list_locales()? {
            if !displaynames.file_exists(&locale, "localeDisplayNames.json")? {
                continue;
            }
            for calendar in self.calendar_names(&locale)?.into_keys() {
                ids.insert(DataIdentifierCow::from_borrowed_and_owned(
                    DataMarkerAttributes::from_str_or_panic(calendar),
                    locale,
                ));
            }
        }
        Ok(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use icu::calendar::CalendarDisplayName;
    use icu::calendar::preferences::HijriCalendarAlgorithm;
    use icu::locale::{data_locale, locale};
    use writeable::assert_writeable_eq;

    #[test]
    fn full_calendar_names() {
        let provider = SourceDataProvider::new_testing();
        let name = |calendar| {
            CalendarDisplayName::try_new_unstable(&provider, locale!("en").into(), calendar)
                .unwrap()
        };
        assert_writeable_eq!(name(CalendarAlgorithm::Gregory), "Gregorian Calendar");
        assert_writeable_eq!(name(CalendarAlgorithm::Buddhist), "Buddhist Calendar");
        assert_writeable_eq!(
            name(CalendarAlgorithm::Ethioaa),
            "Ethiopic Amete Alem Calendar"
        );
        assert_writeable_eq!(
            name(CalendarAlgorithm::Iso8601),
            "Gregorian Calendar (ISO 8601 Weeks)"
        );
        assert_writeable_eq!(name(CalendarAlgorithm::Hijri(None)), "Hijri Calendar");
        assert_writeable_eq!(
            name(CalendarAlgorithm::Hijri(Some(
                HijriCalendarAlgorithm::Umalqura
            ))),
            "Hijri Calendar (Umm al-Qura)"
        );

        let ids = IterableDataProvider::<CalendarNamesV1>::iter_ids(&provider).unwrap();
        for (calendar, locale) in [
            ("gregory", data_locale!("en")),
            ("islamic-umalqura", data_locale!("en")),
            ("buddhist", data_locale!("fr")),
        ] {
            assert!(
                ids.contains(&DataIdentifierCow::from_borrowed_and_owned(
                    DataMarkerAttributes::from_str_or_panic(calendar),
                    locale,
                )),
                "{calendar}/{locale}"
            );
        }
        assert!(!ids.contains(&DataIdentifierCow::from_borrowed_and_owned(
            DataMarkerAttributes::from_str_or_panic("gregorian"),
            data_locale!("en"),
        )));
    }

    #[test]
    fn display_locale_does_not_select_calendar() {
        let provider = SourceDataProvider::new_testing();
        let fr = || locale!("fr-u-ca-buddhist").into();
        assert_writeable_eq!(
            CalendarDisplayName::try_new_unstable(&provider, fr(), CalendarAlgorithm::Gregory)
                .unwrap(),
            "calendrier grégorien"
        );
        assert_writeable_eq!(
            CalendarDisplayName::try_new_unstable(&provider, fr(), CalendarAlgorithm::Buddhist)
                .unwrap(),
            "calendrier bouddhiste"
        );
        for locale in [locale!("und"), locale!("zz")] {
            assert!(
                CalendarDisplayName::try_new_unstable(
                    &provider,
                    locale.into(),
                    CalendarAlgorithm::Gregory
                )
                .is_err()
            );
        }
    }
}
