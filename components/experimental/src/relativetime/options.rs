// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

//! Options for configuring [`RelativeTimeFormatter`](crate::relativetime::RelativeTimeFormatter).

use icu_decimal::options::DecimalFormatterOptions;
/// **This is a reexport of a type in [`icu::decimal::options`](icu_decimal::options)**.
#[doc = "\n"] // prevent autoformatting
pub use icu_decimal::options::GroupingStrategy;

/// A bag of options for defining how to format time using
/// [`RelativeTimeFormatter`](crate::relativetime::RelativeTimeFormatter).
///
/// # Examples
///
/// ```
/// use icu::experimental::relativetime::RelativeTimeFormatter;
/// use icu::experimental::relativetime::input::Decimal;
/// use icu::experimental::relativetime::options::{
///     GroupingStrategy, Numeric, RelativeTimeFormatterOptions,
/// };
/// use icu::locale::locale;
/// use writeable::assert_writeable_eq;
///
/// let mut options = RelativeTimeFormatterOptions::default();
/// options.numeric = Some(Numeric::Auto);
/// options.grouping_strategy = Some(GroupingStrategy::Min2);
///
/// let formatter =
///     RelativeTimeFormatter::try_new_long_day(locale!("en").into(), options)
///         .expect("locale should be present");
///
/// let one = Decimal::from(1);
/// assert_writeable_eq!(formatter.format(&one), "tomorrow");
/// let one_thousand_five_hundred = Decimal::from(1500);
/// assert_writeable_eq!(
///     formatter.format(&one_thousand_five_hundred),
///     "in 1500 days"
/// );
/// let fifteen_thousand = Decimal::from(15000);
/// assert_writeable_eq!(
///     formatter.format(&fifteen_thousand),
///     "in 15,000 days"
/// );
/// ```
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct RelativeTimeFormatterOptions {
    /// Whether to always use numeric formatting for time, or to allow
    /// locale-specific non-numeric phrases like `"yesterday"` or `"today"`.
    ///
    /// Default is [`Numeric::Always`].
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::relativetime::RelativeTimeFormatter;
    /// use icu::experimental::relativetime::input::Decimal;
    /// use icu::experimental::relativetime::options::{
    ///     Numeric, RelativeTimeFormatterOptions,
    /// };
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// let mut options = RelativeTimeFormatterOptions::default();
    /// options.numeric = Some(Numeric::Auto);
    ///
    /// let formatter =
    ///     RelativeTimeFormatter::try_new_long_day(locale!("en").into(), options)
    ///         .expect("locale should be present");
    ///
    /// let minus_one = Decimal::from(-1);
    /// assert_writeable_eq!(formatter.format(&minus_one), "yesterday");
    /// let zero = Decimal::from(0);
    /// assert_writeable_eq!(formatter.format(&zero), "today");
    /// let two = Decimal::from(2);
    /// assert_writeable_eq!(formatter.format(&two), "in 2 days");
    /// ```
    pub numeric: Option<Numeric>,

    /// When to render grouping separators in the formatted number.
    ///
    /// Default is [`GroupingStrategy::Auto`].
    ///
    /// # Examples
    ///
    /// ```
    /// use icu::experimental::relativetime::RelativeTimeFormatter;
    /// use icu::experimental::relativetime::input::Decimal;
    /// use icu::experimental::relativetime::options::{
    ///     GroupingStrategy, RelativeTimeFormatterOptions,
    /// };
    /// use icu::locale::locale;
    /// use writeable::assert_writeable_eq;
    ///
    /// let mut options = RelativeTimeFormatterOptions::default();
    /// options.grouping_strategy = Some(GroupingStrategy::Never);
    ///
    /// let formatter =
    ///     RelativeTimeFormatter::try_new_long_day(locale!("en").into(), options)
    ///         .expect("locale should be present");
    ///
    /// let ten_thousand = Decimal::from(10000);
    /// assert_writeable_eq!(formatter.format(&ten_thousand), "in 10000 days");
    /// ```
    pub grouping_strategy: Option<GroupingStrategy>,
}

impl Default for RelativeTimeFormatterOptions {
    fn default() -> Self {
        Self::default()
    }
}

impl RelativeTimeFormatterOptions {
    /// Constructs a new [`RelativeTimeFormatterOptions`] with default values.
    pub const fn default() -> Self {
        Self {
            numeric: None,
            grouping_strategy: None,
        }
    }
}

impl From<RelativeTimeFormatterOptions> for DecimalFormatterOptions {
    fn from(options: RelativeTimeFormatterOptions) -> Self {
        let mut df_options = Self::default();
        df_options.grouping_strategy = options.grouping_strategy;
        df_options
    }
}

/// Configures whether to always use numeric formatting even when special formatting is available.
///
/// # Examples
///
/// ```
/// use icu::experimental::relativetime::RelativeTimeFormatter;
/// use icu::experimental::relativetime::input::Decimal;
/// use icu::experimental::relativetime::options::{
///     Numeric, RelativeTimeFormatterOptions,
/// };
/// use icu::locale::locale;
/// use writeable::assert_writeable_eq;
///
/// let mut always_options = RelativeTimeFormatterOptions::default();
/// always_options.numeric = Some(Numeric::Always);
/// let always = RelativeTimeFormatter::try_new_long_day(
///     locale!("en").into(),
///     always_options,
/// )
/// .expect("locale should be present");
///
/// let mut auto_options = RelativeTimeFormatterOptions::default();
/// auto_options.numeric = Some(Numeric::Auto);
/// let auto = RelativeTimeFormatter::try_new_long_day(
///     locale!("en").into(),
///     auto_options,
/// )
/// .expect("locale should be present");
///
/// let minus_one = Decimal::from(-1);
/// assert_writeable_eq!(always.format(&minus_one), "1 day ago");
/// assert_writeable_eq!(auto.format(&minus_one), "yesterday");
///
/// let zero = Decimal::from(0);
/// assert_writeable_eq!(always.format(&zero), "in 0 days");
/// assert_writeable_eq!(auto.format(&zero), "today");
///
/// let two = Decimal::from(2);
/// assert_writeable_eq!(always.format(&two), "in 2 days");
/// assert_writeable_eq!(auto.format(&two), "in 2 days");
/// ```
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default, Hash)]
#[non_exhaustive]
pub enum Numeric {
    /// Always use numeric formatting (for example, `"1 day ago"` or `"in 0 days"`).
    ///
    /// This is the default.
    #[default]
    Always,

    /// Automatically select special non-numeric formatting when available (for example,
    /// `"yesterday"` or `"today"`), falling back to numeric formatting otherwise.
    Auto,
}
