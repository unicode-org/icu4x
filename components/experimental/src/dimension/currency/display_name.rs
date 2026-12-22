// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! The display name of a currency on its own, such as "US Dollar".

use super::CurrencyType;
use crate::dimension::provider::currency::displayname::CurrencyDisplaynameV1;
use icu_locale_core::preferences::define_preferences;
use icu_provider::DataPayloadOr;
use icu_provider::prelude::*;
use tinystr::TinyAsciiStr;
use writeable::{LengthHint, Writeable};

define_preferences!(
    /// The preferences for currency display names.
    [Copy]
    CurrencyDisplayNamePreferences,
    {}
);

/// The localized display name of a single currency, such as "US Dollar".
///
/// This is the name on its own, without an amount, as in ECMA-402 `Intl.DisplayNames`
/// with `type: "currency"`. To format an amount together with the name of its currency,
/// use [`CurrencyFormatter::try_new_name`].
///
/// [`try_new`](Self::try_new) returns an error if the locale has no name for the currency,
/// and [`new_with_fallback`](Self::new_with_fallback) returns the ISO 4217 code instead.
///
/// # Examples
///
/// ```
/// use icu::experimental::dimension::currency::display_name::CurrencyDisplayName;
/// use icu::locale::locale;
/// use icu::locale::preferences::extensions::unicode::keywords::currency;
/// use writeable::assert_writeable_eq;
///
/// let name =
///     CurrencyDisplayName::try_new(locale!("en").into(), currency!("USD"))
///         .expect("Data should load successfully");
///
/// assert_writeable_eq!(name, "US Dollar");
/// ```
///
/// [`CurrencyFormatter::try_new_name`]: super::formatter::CurrencyFormatter::try_new_name
#[derive(Debug)]
pub struct CurrencyDisplayName {
    // The name, or the ISO 4217 code if the locale has no name for the currency.
    payload: DataPayloadOr<CurrencyDisplaynameV1, TinyAsciiStr<3>>,
}

impl CurrencyDisplayName {
    /// Loads the display name of a currency in a formatting locale using compiled data.
    ///
    /// If the locale has no name for the currency, the ISO 4217 code is used. To get an
    /// error in this case instead, use [`CurrencyDisplayName::try_new()`].
    ///
    /// ✨ *Enabled with the `compiled_data` Cargo feature.*
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::dimension::currency::display_name::CurrencyDisplayName;
    /// use icu::locale::locale;
    /// use icu::locale::preferences::extensions::unicode::keywords::currency;
    /// use writeable::assert_writeable_eq;
    ///
    /// assert_writeable_eq!(
    ///     CurrencyDisplayName::new_with_fallback(
    ///         locale!("fr").into(),
    ///         currency!("USD")
    ///     ),
    ///     "dollar des États-Unis"
    /// );
    ///
    /// // CLDR has no currency with the code XYZ
    /// assert_writeable_eq!(
    ///     CurrencyDisplayName::new_with_fallback(
    ///         locale!("fr").into(),
    ///         currency!("XYZ")
    ///     ),
    ///     "XYZ"
    /// );
    /// ```
    #[cfg(feature = "compiled_data")]
    pub fn new_with_fallback(
        prefs: CurrencyDisplayNamePreferences,
        currency: CurrencyType,
    ) -> Self {
        Self::try_new(prefs, currency).unwrap_or(Self {
            payload: DataPayloadOr::from_other(currency.iso_code()),
        })
    }

    icu_provider::gen_buffer_data_constructors!(
        (prefs: CurrencyDisplayNamePreferences, currency: CurrencyType) -> error: DataError,
        /// Loads the display name of a currency in a formatting locale using compiled data.
        ///
        /// Returns an error if the locale has no name for the currency. To get the ISO 4217
        /// code in this case instead, use [`CurrencyDisplayName::new_with_fallback()`].
        ///
        /// # Examples
        ///
        /// ```
        /// use icu::experimental::dimension::currency::display_name::CurrencyDisplayName;
        /// use icu::locale::locale;
        /// use icu::locale::preferences::extensions::unicode::keywords::currency;
        /// use writeable::assert_writeable_eq;
        ///
        /// let name = CurrencyDisplayName::try_new(locale!("ja").into(), currency!("JPY")).unwrap();
        /// assert_writeable_eq!(name, "日本円");
        ///
        /// // CLDR has no currency with the code XYZ
        /// CurrencyDisplayName::try_new(locale!("ja").into(), currency!("XYZ")).unwrap_err();
        /// ```
    );

    #[doc = icu_provider::gen_buffer_unstable_docs!(UNSTABLE, Self::try_new)]
    pub fn try_new_unstable<D>(
        provider: &D,
        prefs: CurrencyDisplayNamePreferences,
        currency: CurrencyType,
    ) -> Result<Self, DataError>
    where
        D: ?Sized + DataProvider<CurrencyDisplaynameV1>,
    {
        let locale = CurrencyDisplaynameV1::make_locale(prefs.locale_preferences);
        let iso_code = currency.iso_code();
        // An ISO 4217 code is three ASCII letters, which conforms to DataMarkerAttributes syntax.
        let attributes = DataMarkerAttributes::try_from_str(iso_code.as_str()).unwrap();
        // A missing name is reported to the caller, who may fall back to the code, so the
        // provider does not need to log it as well.
        let mut metadata = DataRequestMetadata::default();
        metadata.silent = true;
        let response = provider.load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes_and_locale(attributes, &locale),
            metadata,
        })?;
        Ok(Self {
            payload: DataPayloadOr::from_payload(response.payload),
        })
    }

    #[inline]
    fn as_str(&self) -> &str {
        match self.payload.get() {
            Ok(name) => name,
            Err(iso_code) => iso_code.as_str(),
        }
    }
}

impl Writeable for CurrencyDisplayName {
    #[inline]
    fn write_to<W: core::fmt::Write + ?Sized>(&self, sink: &mut W) -> core::fmt::Result {
        sink.write_str(self.as_str())
    }

    #[inline]
    fn writeable_length_hint(&self) -> LengthHint {
        LengthHint::exact(self.as_str().len())
    }

    #[inline]
    fn writeable_borrow(&self) -> Option<&str> {
        Some(self.as_str())
    }
}

writeable::impl_display_with_writeable!(CurrencyDisplayName);

#[cfg(feature = "compiled_data")]
#[cfg(test)]
mod tests {
    use super::*;
    use icu::locale::locale;
    use icu::locale::preferences::extensions::unicode::keywords::currency;
    use writeable::assert_writeable_eq;

    #[test]
    fn test_name_from_parent_locale() {
        // `fr-CA` has no name of its own for USD, so the name comes from `fr`.
        let name = CurrencyDisplayName::try_new(locale!("fr-CA").into(), currency!("USD")).unwrap();
        assert_writeable_eq!(name, "dollar des États-Unis");
    }

    #[test]
    fn test_missing_name() {
        // CLDR has no currency with the code XYZ.
        let prefs = locale!("en").into();
        let xyz = currency!("XYZ");

        let error = CurrencyDisplayName::try_new(prefs, xyz).unwrap_err();
        assert_eq!(error.kind, DataErrorKind::IdentifierNotFound);

        assert_writeable_eq!(CurrencyDisplayName::new_with_fallback(prefs, xyz), "XYZ");
    }
}
