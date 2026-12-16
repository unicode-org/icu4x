// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::preferences::{CalendarAlgorithm, CalendarNamesPreferences};
use crate::provider::CalendarNamesV1;
use icu_provider::DataPayloadOr;
use icu_provider::prelude::*;

/// A localized display name for a single calendar system, owned version.
///
/// Names are full default CLDR names, such as "Gregorian Calendar", not menu
/// fragments or alternate names. The display locale is independent of the
/// calendar being named: the `ca` extension on the display locale does not
/// select a name.
///
/// To name a calendar given as a Unicode `ca` value such as `islamic-umalqura`,
/// parse it into a [`CalendarAlgorithm`] first.
///
/// There are fallible (`try_new*`) and infallible ([`Self::new_with_fallback`])
/// constructors.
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
/// use icu::calendar::{CalendarDisplayName, preferences::CalendarAlgorithm};
/// use icu::locale::{extensions::unicode::Value, locale};
/// use writeable::assert_writeable_eq;
///
/// let name =
///     CalendarDisplayName::try_new(locale!("en").into(), CalendarAlgorithm::Buddhist)
///         .unwrap();
/// assert_writeable_eq!(name, "Buddhist Calendar");
///
/// let value = Value::try_from_str("islamic-umalqura").unwrap();
/// let calendar = CalendarAlgorithm::try_from(&value).unwrap();
/// let name = CalendarDisplayName::try_new(locale!("en").into(), calendar).unwrap();
/// assert_writeable_eq!(name, "Hijri Calendar (Umm al-Qura)");
/// ```
#[derive(Debug, Clone)]
pub struct CalendarDisplayName {
    payload: DataPayloadOr<CalendarNamesV1, CalendarAlgorithm>,
}

impl CalendarDisplayName {
    /// Loads a calendar display name in a display locale using compiled data.
    ///
    /// If the display name is not found in data, the calendar's Unicode `ca` value
    /// is returned. To detect this case and return an error instead, use
    /// [`CalendarDisplayName::try_new()`].
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::calendar::{CalendarDisplayName, preferences::CalendarAlgorithm};
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// assert_writeable_eq!(
    ///     CalendarDisplayName::new_with_fallback(
    ///         locale!("fr").into(),
    ///         CalendarAlgorithm::Gregory
    ///     ),
    ///     "calendrier grégorien"
    /// );
    ///
    /// assert_writeable_eq!(
    ///     CalendarDisplayName::new_with_fallback(
    ///         locale!("und").into(),
    ///         CalendarAlgorithm::Gregory
    ///     ),
    ///     "gregory"
    /// );
    /// ```
    #[cfg(feature = "compiled_data")]
    pub fn new_with_fallback(prefs: CalendarNamesPreferences, calendar: CalendarAlgorithm) -> Self {
        Self::try_new(prefs, calendar).unwrap_or(Self {
            payload: DataPayloadOr::from_other(calendar),
        })
    }

    icu_provider::gen_buffer_data_constructors!(
        (prefs: CalendarNamesPreferences, calendar: CalendarAlgorithm) -> result: Result<Self, DataError>,
        /// Loads a calendar display name in a display locale using compiled data.
        ///
        /// Returns an error if the display name is not found in data. To return the
        /// calendar's Unicode `ca` value instead, use
        /// [`CalendarDisplayName::new_with_fallback()`].
        ///
        /// ✨ *Enabled with the `compiled_data` Cargo feature.*
        ///
        /// # Examples
        ///
        /// ```
        /// use icu::calendar::{CalendarDisplayName, preferences::CalendarAlgorithm};
        /// use icu::locale::locale;
        /// use writeable::assert_writeable_eq;
        ///
        /// let name =
        ///     CalendarDisplayName::try_new(locale!("ja").into(), CalendarAlgorithm::Japanese)
        ///         .unwrap();
        /// assert_writeable_eq!(name, "和暦");
        ///
        /// assert!(
        ///     CalendarDisplayName::try_new(locale!("und").into(), CalendarAlgorithm::Japanese)
        ///         .is_err()
        /// );
        /// ```
        functions: [
            try_new,
            try_new_with_buffer_provider,
            try_new_unstable,
            Self
        ]
    );

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new)]
    pub fn try_new_unstable<D>(
        provider: &D,
        prefs: CalendarNamesPreferences,
        calendar: CalendarAlgorithm,
    ) -> Result<Self, DataError>
    where
        D: DataProvider<CalendarNamesV1> + ?Sized,
    {
        let attributes = DataMarkerAttributes::try_from_str(calendar.as_str())
            .map_err(|_| DataError::custom("Calendar has no display name attribute"))?;
        let locale = CalendarNamesV1::make_locale(prefs.locale_preferences);
        let mut metadata = DataRequestMetadata::default();
        metadata.silent = true;
        let payload = provider
            .load(DataRequest {
                id: DataIdentifierBorrowed::for_marker_attributes_and_locale(attributes, &locale),
                metadata,
            })?
            .payload;
        Ok(Self {
            payload: DataPayloadOr::from_payload(payload),
        })
    }

    fn borrow_str(&self) -> &str {
        match self.payload.get() {
            Ok(name) => name,
            Err(calendar) => calendar.as_str(),
        }
    }

    /// Returns a borrowed version of this display name.
    pub fn as_borrowed(&self) -> CalendarDisplayNameBorrowed<'_> {
        CalendarDisplayNameBorrowed {
            value: self.borrow_str(),
        }
    }
}

impl writeable::Writeable for CalendarDisplayName {
    #[inline]
    fn write_to<W: core::fmt::Write + ?Sized>(&self, sink: &mut W) -> core::fmt::Result {
        self.as_borrowed().write_to(sink)
    }

    #[inline]
    fn writeable_length_hint(&self) -> writeable::LengthHint {
        self.as_borrowed().writeable_length_hint()
    }

    #[inline]
    fn writeable_borrow(&self) -> Option<&str> {
        Some(self.borrow_str())
    }
}

writeable::impl_display_with_writeable!(CalendarDisplayName, #[cfg(feature = "alloc")]);

/// A localized display name for a single calendar system.
///
/// See [`CalendarDisplayName`].
///
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. It can be enabled with the `unstable` Cargo feature.
/// Use with caution.
///
/// Graduation tracking issue: [issue #8903](https://github.com/unicode-org/icu4x/issues/8903).
/// </div>
#[derive(Debug, Clone, Copy)]
pub struct CalendarDisplayNameBorrowed<'a> {
    value: &'a str,
}

impl writeable::Writeable for CalendarDisplayNameBorrowed<'_> {
    #[inline]
    fn write_to<W: core::fmt::Write + ?Sized>(&self, sink: &mut W) -> core::fmt::Result {
        sink.write_str(self.value)
    }

    #[inline]
    fn writeable_length_hint(&self) -> writeable::LengthHint {
        writeable::LengthHint::exact(self.value.len())
    }

    #[inline]
    fn writeable_borrow(&self) -> Option<&str> {
        Some(self.value)
    }
}

writeable::impl_display_with_writeable!(CalendarDisplayNameBorrowed<'_>, #[cfg(feature = "alloc")]);

#[cfg(all(test, feature = "compiled_data"))]
mod tests {
    use super::*;
    use icu_locale_core::locale;
    use writeable::assert_writeable_eq;

    #[test]
    fn compiled_names_and_locale_fallback() {
        let en = || locale!("en-US-u-ca-buddhist").into();
        for calendar in [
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
            let calendar = CalendarAlgorithm::try_from(
                &icu_locale_core::extensions::unicode::Value::try_from_str(calendar).unwrap(),
            )
            .unwrap();
            assert!(
                CalendarDisplayName::try_new(en(), calendar).is_ok(),
                "{calendar:?}"
            );
        }
        assert_writeable_eq!(
            CalendarDisplayName::try_new(en(), CalendarAlgorithm::Gregory).unwrap(),
            "Gregorian Calendar"
        );
        let iso = CalendarDisplayName::try_new(en(), CalendarAlgorithm::Iso8601).unwrap();
        assert_writeable_eq!(iso.as_borrowed(), "Gregorian Calendar (ISO 8601 Weeks)");
        assert_writeable_eq!(
            CalendarDisplayName::try_new(locale!("fr-CA").into(), CalendarAlgorithm::Gregory)
                .unwrap(),
            "calendrier grégorien"
        );
        assert!(
            CalendarDisplayName::try_new(locale!("und").into(), CalendarAlgorithm::Gregory)
                .is_err()
        );
        assert_writeable_eq!(
            CalendarDisplayName::new_with_fallback(
                locale!("und").into(),
                CalendarAlgorithm::Hijri(Some(
                    crate::preferences::HijriCalendarAlgorithm::Umalqura
                ))
            ),
            "islamic-umalqura"
        );
    }
}
