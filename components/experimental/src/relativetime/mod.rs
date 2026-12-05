// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Locale-sensitive relative time formatting.
//!
//! This module provides [`RelativeTimeFormatter`], which formats signed numeric time
//! offsets into localized strings such as `"in 5 seconds"`, `"2 hours ago"`, or
//! `"yesterday"`.
//!
//! Each [`RelativeTimeFormatter`] constructor selects a specific time unit (`second`,
//! `minute`, `hour`, `day`, `week`, `month`, `quarter`, or `year`) and width (`long`,
//! `short`, or `narrow`), while [`options::RelativeTimeFormatterOptions`] controls
//! numeric-vs-named formatting ([`options::Numeric`]) and digit grouping
//! ([`options::GroupingStrategy`]).
//!
//! This module is part of [`icu_experimental`](crate) and its API is still unstable.
//! To track stabilization progress or share feedback, see
//! [icu4x#802](https://github.com/unicode-org/icu4x/issues/802).
//!
//! # Examples
//!
//! ## Formatting relative times (`Numeric::Always` vs `Numeric::Auto`)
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
//!
//! ## Configuring grouping strategy
//!
//! ```
//! use icu::experimental::relativetime::RelativeTimeFormatter;
//! use icu::experimental::relativetime::input::Decimal;
//! use icu::experimental::relativetime::options::{
//!     GroupingStrategy, RelativeTimeFormatterOptions,
//! };
//! use icu::locale::locale;
//! use writeable::assert_writeable_eq;
//!
//! let mut options = RelativeTimeFormatterOptions::default();
//! options.grouping_strategy = Some(GroupingStrategy::Min2);
//!
//! let formatter =
//!     RelativeTimeFormatter::try_new_long_day(locale!("en").into(), options)
//!         .expect("locale should be present");
//!
//! let one_thousand_five_hundred = Decimal::from(1500);
//! let fifteen_thousand = Decimal::from(15000);
//!
//! assert_writeable_eq!(
//!     formatter.format(&one_thousand_five_hundred),
//!     "in 1500 days"
//! );
//! assert_writeable_eq!(formatter.format(&fifteen_thousand), "in 15,000 days");
//! ```
//!
//! ## Formatting to parts with [`Writeable`](writeable::Writeable)
//!
//! [`FormattedRelativeTime`] implements [`Writeable`](writeable::Writeable), emitting
//! [`parts::LITERAL`] and [`parts::NUMBER`] around the inner
//! [`icu::decimal::parts`](icu_decimal::parts) parts.
//!
//! ```
//! use icu::decimal::parts as decimal_parts;
//! use icu::experimental::relativetime::input::Decimal;
//! use icu::experimental::relativetime::options::{
//!     Numeric, RelativeTimeFormatterOptions,
//! };
//! use icu::experimental::relativetime::{RelativeTimeFormatter, parts};
//! use icu::locale::locale;
//! use writeable::assert_writeable_parts_eq;
//!
//! let mut options = RelativeTimeFormatterOptions::default();
//! options.numeric = Some(Numeric::Auto);
//!
//! let formatter =
//!     RelativeTimeFormatter::try_new_long_day(locale!("en").into(), options)
//!         .expect("locale should be present");
//!
//! let minus_one = Decimal::from(-1);
//! assert_writeable_parts_eq!(
//!     formatter.format(&minus_one),
//!     "yesterday",
//!     [(0, 9, parts::LITERAL)]
//! );
//!
//! let five = Decimal::from(5);
//! assert_writeable_parts_eq!(
//!     formatter.format(&five),
//!     "in 5 days",
//!     [
//!         (0, 3, parts::LITERAL),
//!         (3, 4, decimal_parts::INTEGER),
//!         (3, 4, parts::NUMBER),
//!         (4, 9, parts::LITERAL),
//!     ]
//! );
//! ```
//!
//! ## Using numbering system preferences
//!
//! Numbering systems specified in the `-u-nu` subtag (or via
//! [`RelativeTimeFormatterPreferences::numbering_system`]) are honored when
//! formatting numeric values.
//!
//! ```
//! use icu::experimental::relativetime::RelativeTimeFormatter;
//! use icu::experimental::relativetime::input::Decimal;
//! use icu::experimental::relativetime::options::RelativeTimeFormatterOptions;
//! use icu::locale::locale;
//! use writeable::assert_writeable_eq;
//!
//! let bn_default = RelativeTimeFormatter::try_new_long_day(
//!     locale!("bn").into(),
//!     RelativeTimeFormatterOptions::default(),
//! )
//! .expect("locale should be present");
//!
//! let bn_latn = RelativeTimeFormatter::try_new_long_day(
//!     locale!("bn-u-nu-latn").into(),
//!     RelativeTimeFormatterOptions::default(),
//! )
//! .expect("locale should be present");
//!
//! let fifty_five = Decimal::from(55);
//! assert_writeable_eq!(bn_default.format(&fifty_five), "৫৫ দিনের মধ্যে");
//! assert_writeable_eq!(bn_latn.format(&fifty_five), "55 দিনের মধ্যে");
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
