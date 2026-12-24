// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use core::fmt::Write;

use fixed_decimal::Decimal;
use writeable::Writeable;
use writeable::adapters::WithPart;

use crate::relativetime::{
    options::{Numeric, RelativeTimeFormatterOptions},
    relativetime::RelativeTimeFormatter,
};

/// [`Part`](writeable::Part)s used by [`FormattedRelativeTime`].
///
/// [`FormattedRelativeTime`] emits [`parts::LITERAL`] for [`Numeric::Auto`] special
/// relative phrases (such as `"yesterday"` or `"today"`) and [`parts::NUMBER`] around
/// the inner [`icu::decimal::parts`](icu_decimal::parts) parts.
///
/// # Examples
///
/// ```
/// use icu::decimal::parts as decimal_parts;
/// use icu::experimental::relativetime::input::Decimal;
/// use icu::experimental::relativetime::options::{
///     Numeric, RelativeTimeFormatterOptions,
/// };
/// use icu::experimental::relativetime::{RelativeTimeFormatter, parts};
/// use icu::locale::locale;
/// use writeable::assert_writeable_parts_eq;
///
/// let mut options = RelativeTimeFormatterOptions::default();
/// options.numeric = Some(Numeric::Auto);
///
/// let formatter =
///     RelativeTimeFormatter::try_new_long_day(locale!("en").into(), options)
///         .expect("locale should be present");
///
/// let minus_one = Decimal::from(-1);
/// assert_writeable_parts_eq!(
///     formatter.format(&minus_one),
///     "yesterday",
///     [(0, 9, parts::LITERAL)]
/// );
///
/// let five = Decimal::from(5);
/// assert_writeable_parts_eq!(
///     formatter.format(&five),
///     "in 5 days",
///     [
///         (3, 4, decimal_parts::INTEGER),
///         (3, 4, parts::NUMBER),
///     ]
/// );
/// ```
pub mod parts {
    use writeable::Part;

    /// The [`Part`] used by [`FormattedRelativeTime`](crate::relativetime::FormattedRelativeTime) to mark
    /// a [`Numeric::Auto`](crate::relativetime::options::Numeric::Auto) special relative phrase
    /// (such as `"yesterday"` or `"today"`).
    ///
    /// * `category`: `"datetimeRelative"`
    /// * `value`: `"literal"`
    pub const LITERAL: Part = Part {
        category: "datetimeRelative",
        value: "literal",
    };

    /// The [`Part`] used by [`FormattedRelativeTime`](crate::relativetime::FormattedRelativeTime) to mark the
    /// formatted number in a relative time string.
    ///
    /// * `category`: `"datetimeRelative"`
    /// * `value`: `"number"`
    pub const NUMBER: Part = Part {
        category: "datetimeRelative",
        value: "number",
    };
}

/// An intermediate structure returned by [`RelativeTimeFormatter`](crate::relativetime::RelativeTimeFormatter).
/// This structure can be consumed via [`Writeable`](Writeable) trait to a string or buffer.
#[derive(Debug)]
pub struct FormattedRelativeTime<'a> {
    pub(crate) formatter: &'a RelativeTimeFormatter,
    pub(crate) options: &'a RelativeTimeFormatterOptions,
    pub(crate) value: &'a Decimal,
    pub(crate) is_negative: bool,
}

impl Writeable for FormattedRelativeTime<'_> {
    fn write_to_parts<S: writeable::PartsWrite + ?Sized>(&self, sink: &mut S) -> core::fmt::Result {
        if self.options.numeric.unwrap_or_default() == Numeric::Auto
            && self.value.absolute.magnitude_range() == (0..=0)
        {
            // Can be cast without overflow as it is a single digit.
            let digit = self.value.absolute.digit_at(0) as i8;
            // Per ECMA-402 PartitionRelativeTimePattern, numeric: "auto" looks up
            // the relative literal by ToString(value), where ToString(-0) is "0".
            // Negating 0i8 yields 0i8, so -0 matches <relative type="0"> if present
            // and otherwise falls through to the `past` pattern below.
            let i8_value = if self.is_negative { -digit } else { digit };
            if let Some(v) = self.formatter.rt.get().get_relative(i8_value) {
                return sink.with_part(parts::LITERAL, |s| s.write_str(v));
            }
        }

        if self.is_negative {
            &self.formatter.rt.get().past
        } else {
            &self.formatter.rt.get().future
        }
        .get(self.value.into(), &self.formatter.plural_rules)
        .interpolate((WithPart {
            part: parts::NUMBER,
            writeable: self
                .formatter
                .decimal_formatter
                .format_unsigned(&self.value.absolute),
        },))
        .write_to_parts(sink)
    }
}

writeable::impl_display_with_writeable!(FormattedRelativeTime<'_>);
