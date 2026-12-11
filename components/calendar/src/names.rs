// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::preferences::{CalendarAlgorithm, CalendarNamesPreferences};
use crate::provider::CalendarNamesV1;
use icu_locale_core::extensions::unicode::Value;
use icu_provider::prelude::*;

/// Localized display names for calendar systems.
///
/// Names are full default CLDR names, not menu fragments or alternate names.
/// The display locale is independent of the calendar being named: the `ca`
/// extension on the display locale does not select a name.
///
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
/// Use with caution.
///
/// Graduation tracking issue: [issue #8903](https://github.com/unicode-org/icu4x/issues/8903).
/// </div>
///
/// # Examples
///
/// ```
/// use icu::calendar::{CalendarNames, preferences::CalendarAlgorithm};
/// use icu::locale::locale;
///
/// let names = CalendarNames::try_new(locale!("en").into()).unwrap();
/// assert_eq!(names.get(CalendarAlgorithm::Buddhist), Some("Buddhist Calendar"));
/// assert_eq!(
///     names.get_for_str("islamic-umalqura"),
///     Some("Hijri Calendar (Umm al-Qura)")
/// );
/// ```
#[derive(Debug, Clone)]
pub struct CalendarNames {
    data: DataPayload<CalendarNamesV1>,
}

impl CalendarNames {
    icu_provider::gen_buffer_data_constructors!(
        (prefs: CalendarNamesPreferences) -> error: DataError,
        /// Creates calendar display names for the given display locale.
    );

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new)]
    pub fn try_new_unstable<P>(
        provider: &P,
        prefs: CalendarNamesPreferences,
    ) -> Result<Self, DataError>
    where
        P: DataProvider<CalendarNamesV1> + ?Sized,
    {
        let locale = CalendarNamesV1::make_locale(prefs.locale_preferences);
        Ok(Self {
            data: provider
                .load(DataRequest {
                    id: DataIdentifierBorrowed::for_locale(&locale),
                    ..Default::default()
                })?
                .payload,
        })
    }

    /// Returns the localized name of a calendar, or `None` if it is not in the data.
    ///
    /// This includes calendar identifiers such as `islamic` and `islamic-rgsa`,
    /// even though ICU4X does not implement their calendar arithmetic.
    pub fn get(&self, calendar: CalendarAlgorithm) -> Option<&str> {
        self.data.get().names.get(calendar.as_str())
    }

    /// Returns the localized name for a Unicode `ca` keyword value.
    ///
    /// For example, `gregory` and `islamic-umalqura` are supported. Aliases
    /// recognized by [`CalendarAlgorithm`] (such as `islamicc`) are accepted.
    /// Invalid or unknown values, including ICU legacy keys such as `gregorian`,
    /// return `None`. No identifier-as-name fallback is performed.
    pub fn get_for_str(&self, calendar: &str) -> Option<&str> {
        self.get(CalendarAlgorithm::try_from(&Value::try_from_str(calendar).ok()?).ok()?)
    }
}

#[cfg(all(test, feature = "compiled_data"))]
mod tests {
    use super::*;
    use icu_locale_core::locale;

    #[test]
    fn compiled_names_and_locale_fallback() {
        let names = CalendarNames::try_new(locale!("en-US-u-ca-buddhist").into()).unwrap();
        for key in [
            "buddhist",
            "chinese",
            "coptic",
            "dangi",
            "ethioaa",
            "ethiopic",
            "gregory",
            "hebrew",
            "indian",
            "islamic",
            "islamic-civil",
            "islamic-rgsa",
            "islamic-tbla",
            "islamic-umalqura",
            "iso8601",
            "japanese",
            "persian",
            "roc",
        ] {
            assert!(names.get_for_str(key).is_some(), "{key}");
        }
        assert_eq!(
            names.get(CalendarAlgorithm::Gregory),
            Some("Gregorian Calendar")
        );
        assert_eq!(
            names.get_for_str("iso8601"),
            Some("Gregorian Calendar (ISO 8601 Weeks)")
        );
        let french = CalendarNames::try_new(locale!("fr-CA").into()).unwrap();
        assert_eq!(french.get_for_str("gregory"), Some("calendrier grégorien"));
        let root = CalendarNames::try_new(locale!("und").into()).unwrap();
        assert_eq!(root.get_for_str("gregory"), None);
    }
}
