// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Options for [`CurrencyFormatter`](crate::dimension::currency::formatter::CurrencyFormatter).

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A collection of configuration options that determine the formatting behavior of
/// [`CurrencyFormatter`](crate::dimension::currency::formatter::CurrencyFormatter).
#[derive(Copy, Debug, Eq, PartialEq, Clone, Default, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub struct CurrencyFormatterOptions {
    /// Whether to use standard or accounting currency patterns.
    pub sign: CurrencySign,
    /// Whether to round the amount for standard or cash use.
    pub usage: CurrencyUsage,
}

impl From<CurrencySign> for CurrencyFormatterOptions {
    fn from(sign: CurrencySign) -> Self {
        Self {
            sign,
            ..Default::default()
        }
    }
}

impl From<CurrencyUsage> for CurrencyFormatterOptions {
    fn from(usage: CurrencyUsage) -> Self {
        Self {
            usage,
            ..Default::default()
        }
    }
}

/// Controls whether currency formatting uses standard or accounting patterns.
///
/// Corresponds to ECMA-402 `currencySign`.
#[derive(Copy, Debug, Eq, PartialEq, Clone, Default, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum CurrencySign {
    /// Standard currency formatting (default).
    ///
    /// Negative values typically use a leading minus sign, e.g. `-$1,234.56`.
    #[default]
    Standard,

    /// Accounting currency formatting.
    ///
    /// Negative values may use locale-specific accounting patterns such as
    /// parentheses, e.g. `($1,234.56)` in `en-US`.
    Accounting,
}

/// Controls the number of fraction digits and the rounding increment of the amount.
///
/// Corresponds to `CurrencyUsage` in ICU.
///
/// # Examples
///
/// ```
/// use icu::experimental::dimension::currency::formatter::CurrencyFormatter;
/// use icu::experimental::dimension::currency::options::CurrencyUsage;
/// use icu::locale::locale;
/// use icu::locale::preferences::extensions::unicode::keywords::currency;
/// use writeable::assert_writeable_eq;
///
/// let prefs = locale!("en-CA").into();
/// let cad = currency!("CAD");
/// let value = "1.03".parse().unwrap();
///
/// let standard =
///     CurrencyFormatter::try_new_symbol(prefs, cad, Default::default())
///         .unwrap();
/// assert_writeable_eq!(standard.format_fixed_decimal(&value), "$1.03");
///
/// // Cash amounts in CAD are multiples of 0.05.
/// let cash =
///     CurrencyFormatter::try_new_symbol(prefs, cad, CurrencyUsage::Cash.into())
///         .unwrap();
/// assert_writeable_eq!(cash.format_fixed_decimal(&value), "$1.05");
/// ```
#[derive(Copy, Debug, Eq, PartialEq, Clone, Default, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[non_exhaustive]
pub enum CurrencyUsage {
    /// The fraction digits and the rounding increment of the currency (default).
    #[default]
    Standard,

    /// The fraction digits and the rounding increment of the currency for cash
    /// payments, where they differ, e.g. `CHF 0.95` for 0.97 Swiss francs.
    Cash,
}
