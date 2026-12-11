// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::cldr_serde::displaynames::locale_display_pattern::Resource;
use crate::{IterableDataProviderCached, SourceDataProvider};
use icu::calendar::preferences::CalendarAlgorithm;
use icu::calendar::provider::{CalendarNamesData, CalendarNamesV1};
use icu::locale::extensions::unicode::Value;
use icu_provider::prelude::*;
use std::collections::HashSet;
use zerovec::VarZeroVec;

impl DataProvider<CalendarNamesV1> for SourceDataProvider {
    fn load(&self, req: DataRequest) -> Result<DataResponse<CalendarNamesV1>, DataError> {
        self.check_req::<CalendarNamesV1>(req)?;
        let data: &Resource = self
            .cldr()?
            .displaynames()
            .read_and_parse(req.id.locale, "localeDisplayNames.json")?;
        let mut names = [""; CalendarNamesData::CALENDARS.len()];
        for (key, name) in &data.main.value.localedisplaynames.types.calendar.names {
            if key.alt.is_some() || key.menu.is_some() {
                continue;
            }
            let key = match key.t.as_str() {
                "gregorian" => "gregory",
                key => key,
            };
            let index = Value::try_from_str(key)
                .ok()
                .and_then(|value| CalendarAlgorithm::try_from(&value).ok())
                .and_then(CalendarNamesData::index)
                .ok_or_else(|| {
                    DataError::custom("Unknown CLDR calendar identifier")
                        .with_display_context(key)
                        .with_req(CalendarNamesV1::INFO, req)
                })?;
            names[index] = name.as_str();
        }
        let len = names
            .iter()
            .rposition(|name| !name.is_empty())
            .map_or(0, |i| i + 1);
        Ok(DataResponse {
            metadata: Default::default(),
            payload: DataPayload::from_owned(CalendarNamesData {
                names: VarZeroVec::from(&names[..len]),
            }),
        })
    }
}

impl IterableDataProviderCached<CalendarNamesV1> for SourceDataProvider {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
        let displaynames = self.cldr()?.displaynames();
        let mut ids = HashSet::new();
        for locale in displaynames.list_locales()? {
            if displaynames.file_exists(&locale, "localeDisplayNames.json")? {
                ids.insert(DataIdentifierCow::from_locale(locale));
            }
        }
        Ok(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use icu::calendar::CalendarNames;
    use icu::calendar::preferences::HijriCalendarAlgorithm;
    use icu::locale::{data_locale, locale};

    #[test]
    fn full_calendar_names() {
        let provider = SourceDataProvider::new_testing();
        let _: DataResponse<icu::locale::provider::names::LocaleNamesEssentialsV1> = provider
            .load(DataRequest {
                id: DataIdentifierBorrowed::for_locale(&data_locale!("en")),
                ..Default::default()
            })
            .unwrap();
        let names = CalendarNames::try_new_unstable(&provider, locale!("en").into()).unwrap();
        assert_eq!(
            names.get(CalendarAlgorithm::Gregory),
            Some("Gregorian Calendar")
        );
        assert_eq!(names.get_for_str("buddhist"), Some("Buddhist Calendar"));
        assert_eq!(
            names.get_for_str("ethioaa"),
            Some("Ethiopic Amete Alem Calendar")
        );
        assert_eq!(
            names.get_for_str("iso8601"),
            Some("Gregorian Calendar (ISO 8601 Weeks)")
        );
        assert_eq!(names.get_for_str("islamic"), Some("Hijri Calendar"));
        assert_eq!(
            names.get(CalendarAlgorithm::Hijri(Some(
                HijriCalendarAlgorithm::Umalqura
            ))),
            Some("Hijri Calendar (Umm al-Qura)")
        );
        assert_eq!(
            names.get_for_str("islamicc"),
            names.get_for_str("islamic-civil")
        );
        assert_eq!(
            names.get_for_str("ethiopic-amete-alem"),
            names.get_for_str("ethioaa")
        );
        for key in ["unknown", "", "gregorian", "gregory-foo", "islamic-foo"] {
            assert_eq!(names.get_for_str(key), None, "{key}");
        }
        let ids = IterableDataProvider::<CalendarNamesV1>::iter_ids(&provider).unwrap();
        assert!(ids.contains(&DataIdentifierCow::from_locale(data_locale!("en"))));
        assert!(ids.contains(&DataIdentifierCow::from_locale(data_locale!("fr"))));
    }

    #[test]
    fn display_locale_does_not_select_calendar() {
        let provider = SourceDataProvider::new_testing();
        let names =
            CalendarNames::try_new_unstable(&provider, locale!("fr-u-ca-buddhist").into()).unwrap();
        assert_eq!(names.get_for_str("gregory"), Some("calendrier grégorien"));
        assert_eq!(names.get_for_str("buddhist"), Some("calendrier bouddhiste"));
        let root = CalendarNames::try_new_unstable(&provider, locale!("und").into()).unwrap();
        assert_eq!(root.get_for_str("gregory"), None);
        assert!(CalendarNames::try_new_unstable(&provider, locale!("zz").into()).is_err());
    }
}
