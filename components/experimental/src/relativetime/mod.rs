// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Locale-sensitive relative time formatting.
//!
//! This module provides [`RelativeTimeFormatter`], which formats signed numeric time
//! offsets into localized strings such as `"in 5 seconds"`, `"2 hours ago"`, or
//! `"yesterday"`.
//!
//! Each [`RelativeTimeFormatter`] constructor selects a specific time unit and width,
//! while [`options::RelativeTimeFormatterOptions`] controls
//! numeric-vs-named formatting ([`options::Numeric`]) and digit grouping
//! ([`options::GroupingStrategy`]).
//!
//! This module is part of [`icu_experimental`](crate) and its API is still unstable.
//! To track stabilization progress or share feedback, see
//! [icu4x#802](https://github.com/unicode-org/icu4x/issues/802).
//!
//! # Examples
//!
//! ```
//! use icu::experimental::relativetime::RelativeTimeFormatter;
//! use icu::experimental::relativetime::input::Decimal;
//! use icu::experimental::relativetime::options::{
//!     Numeric, RelativeTimeFormatterOptions,
//! };
//! use icu::locale::locale;
//! use writeable::assert_writeable_eq;
//!
//! // By default (`Numeric::Always`), all values use numeric formatting:
//! let always = RelativeTimeFormatter::try_new_long_day(
//!     locale!("en").into(),
//!     RelativeTimeFormatterOptions::default(),
//! )
//! .expect("locale should be present");
//!
//! let minus_one = Decimal::from(-1);
//! let zero = Decimal::from(0);
//! let five = Decimal::from(5);
//!
//! assert_writeable_eq!(always.format(&minus_one), "1 day ago");
//! assert_writeable_eq!(always.format(&zero), "in 0 days");
//! assert_writeable_eq!(always.format(&five), "in 5 days");
//!
//! // With `Numeric::Auto`, special relative phrases like "yesterday" are used when available:
//! let mut options = RelativeTimeFormatterOptions::default();
//! options.numeric = Some(Numeric::Auto);
//! let auto =
//!     RelativeTimeFormatter::try_new_long_day(locale!("en").into(), options)
//!         .expect("locale should be present");
//!
//! assert_writeable_eq!(auto.format(&minus_one), "yesterday");
//! assert_writeable_eq!(auto.format(&zero), "today");
//! assert_writeable_eq!(auto.format(&five), "in 5 days");
//! ```

mod format;
pub mod options;
pub mod provider;
mod relativetime;

pub use format::FormattedRelativeTime;
pub use format::parts;
pub use relativetime::RelativeTimeFormatter;
pub use relativetime::RelativeTimeFormatterPreferences;
pub use relativetime::preferences;

/// Types that can be fed to [`RelativeTimeFormatter`] and their utilities.
///
/// This module contains re-exports from the [`fixed_decimal`] crate.
pub mod input {
    pub use fixed_decimal::Decimal;
}
