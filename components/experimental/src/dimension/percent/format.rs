// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use core::convert::Infallible;
use either::Either;
use fixed_decimal::{Decimal, Sign};
use icu_decimal::DecimalFormatter;
use icu_pattern::{MultiNamedPlaceholderKey, PlaceholderValueProvider};
use writeable::adapters::{Concat, WithPart, WriteableAsTryWriteableInfallible};
use writeable::{PartsWrite, Writeable};

use crate::dimension::provider::percent::PercentEssentials;

use super::options::{Display, PercentFormatterOptions};

/// [`Part`](writeable::Part)s used by [`FormattedPercent`].
pub mod parts {
    use writeable::Part;

    /// A [`Part`] used by [`FormattedPercent`](super::FormattedPercent) to mark the percent sign.
    pub const PERCENT_SIGN: Part = Part {
        category: "percent",
        value: "percentSign",
    };

    /// A [`Part`] used by [`FormattedPercent`](super::FormattedPercent) to mark the approximately sign.
    pub const APPROXIMATELY_SIGN: Part = Part {
        category: "percent",
        value: "approximatelySign",
    };
}

struct SignedPercentPlaceholders<V, S, P> {
    value: V,
    sign: S,
    percent: P,
}

impl<V, S, P> PlaceholderValueProvider<MultiNamedPlaceholderKey<'_>>
    for SignedPercentPlaceholders<V, S, P>
where
    V: Writeable,
    S: Writeable,
    P: Writeable,
{
    type Error = Infallible;

    type W<'a>
        =
        WriteableAsTryWriteableInfallible<Either<&'a V, Either<&'a S, Either<&'a P, &'static str>>>>
    where
        Self: 'a;

    type L<'a, 'l>
        = &'l str
    where
        Self: 'a;

    #[inline]
    fn value_for(&self, key: MultiNamedPlaceholderKey<'_>) -> Self::W<'_> {
        let writeable = match key.0 {
            "0" => Either::Left(&self.value),
            "1" => Either::Right(Either::Left(&self.sign)),
            "2" => Either::Right(Either::Right(Either::Left(&self.percent))),
            _ => {
                debug_assert!(false, "unexpected placeholder key: {}", key.0);
                Either::Right(Either::Right(Either::Right("")))
            }
        };
        WriteableAsTryWriteableInfallible(writeable)
    }

    #[inline]
    fn map_literal<'a, 'l>(&'a self, literal: &'l str) -> Self::L<'a, 'l> {
        literal
    }
}

#[derive(Debug)]
pub struct FormattedPercent<'l> {
    pub(crate) value: &'l Decimal,
    pub(crate) essential: &'l PercentEssentials<'l>,
    pub(crate) options: &'l PercentFormatterOptions,
    pub(crate) decimal_formatter: &'l DecimalFormatter,
}

impl Writeable for FormattedPercent<'_> {
    fn write_to_parts<S>(&self, sink: &mut S) -> Result<(), core::fmt::Error>
    where
        S: PartsWrite + ?Sized,
    {
        let value = self.decimal_formatter.format_unsigned(&self.value.absolute);
        let percent = WithPart {
            part: parts::PERCENT_SIGN,
            writeable: &*self.essential.percent_sign,
        };

        match (self.options.display, self.value.sign()) {
            // In the Standard display, use the unsigned pattern when there is no sign.
            (Display::Standard, Sign::None) => self
                .essential
                .unsigned_pattern
                .interpolate((value, percent))
                .write_to_parts(sink),
            (Display::Standard | Display::ExplicitSign, Sign::Negative) => self
                .essential
                .signed_pattern
                .interpolate(SignedPercentPlaceholders {
                    value,
                    sign: WithPart {
                        part: icu_decimal::parts::MINUS_SIGN,
                        writeable: &*self.essential.minus_sign,
                    },
                    percent,
                })
                .write_to_parts(sink),
            (Display::Standard, Sign::Positive)
            | (Display::ExplicitSign, Sign::Positive | Sign::None) => self
                .essential
                .signed_pattern
                .interpolate(SignedPercentPlaceholders {
                    value,
                    sign: WithPart {
                        part: icu_decimal::parts::PLUS_SIGN,
                        writeable: &*self.essential.plus_sign,
                    },
                    percent,
                })
                .write_to_parts(sink),
            (Display::Approximate, Sign::Negative) => self
                .essential
                .signed_pattern
                .interpolate(SignedPercentPlaceholders {
                    value,
                    // The approximate sign gets prepended to the minus sign.
                    sign: Concat(
                        WithPart {
                            part: parts::APPROXIMATELY_SIGN,
                            writeable: &*self.essential.approximately_sign,
                        },
                        WithPart {
                            part: icu_decimal::parts::MINUS_SIGN,
                            writeable: &*self.essential.minus_sign,
                        },
                    ),
                    percent,
                })
                .write_to_parts(sink),
            (Display::Approximate, Sign::Positive) => self
                .essential
                .signed_pattern
                .interpolate(SignedPercentPlaceholders {
                    value,
                    sign: Concat(
                        WithPart {
                            part: parts::APPROXIMATELY_SIGN,
                            writeable: &*self.essential.approximately_sign,
                        },
                        WithPart {
                            part: icu_decimal::parts::PLUS_SIGN,
                            writeable: &*self.essential.plus_sign,
                        },
                    ),
                    percent,
                })
                .write_to_parts(sink),
            (Display::Approximate, Sign::None) => self
                .essential
                .signed_pattern
                .interpolate(SignedPercentPlaceholders {
                    value,
                    sign: WithPart {
                        part: parts::APPROXIMATELY_SIGN,
                        writeable: &*self.essential.approximately_sign,
                    },
                    percent,
                })
                .write_to_parts(sink),
        }
    }
}

writeable::impl_display_with_writeable!(FormattedPercent<'_>);

#[cfg(test)]
mod tests {
    use icu_decimal::parts as decimal_parts;
    use icu_locale_core::locale;
    use writeable::assert_writeable_parts_eq;

    use crate::dimension::percent::{
        formatter::{PercentFormatter, PercentFormatterPreferences},
        options::{Display, PercentFormatterOptions},
        parts,
    };

    #[test]
    pub fn test_en_us() {
        let prefs: PercentFormatterPreferences = locale!("en-US").into();
        // Positive case
        let positive_value = "12345.67".parse().unwrap();
        let default_fmt = PercentFormatter::try_new(prefs, Default::default()).unwrap();
        let formatted_percent = default_fmt.format(&positive_value);
        assert_writeable_parts_eq!(
            formatted_percent,
            "12,345.67%",
            [
                (0, 6, decimal_parts::INTEGER),
                (2, 3, decimal_parts::GROUP),
                (6, 7, decimal_parts::DECIMAL),
                (7, 9, decimal_parts::FRACTION),
                (9, 10, parts::PERCENT_SIGN),
            ]
        );

        // Negative case
        let neg_value = "-12345.67".parse().unwrap();
        let formatted_percent = default_fmt.format(&neg_value);
        assert_writeable_parts_eq!(
            formatted_percent,
            "-12,345.67%",
            [
                (0, 1, decimal_parts::MINUS_SIGN),
                (1, 7, decimal_parts::INTEGER),
                (3, 4, decimal_parts::GROUP),
                (7, 8, decimal_parts::DECIMAL),
                (8, 10, decimal_parts::FRACTION),
                (10, 11, parts::PERCENT_SIGN),
            ]
        );

        // Explicit positive sign on Decimal in Standard display
        let explicit_pos_value = "+12345.67".parse().unwrap();
        let formatted_percent = default_fmt.format(&explicit_pos_value);
        assert_writeable_parts_eq!(
            formatted_percent,
            "+12,345.67%",
            [
                (0, 1, decimal_parts::PLUS_SIGN),
                (1, 7, decimal_parts::INTEGER),
                (3, 4, decimal_parts::GROUP),
                (7, 8, decimal_parts::DECIMAL),
                (8, 10, decimal_parts::FRACTION),
                (10, 11, parts::PERCENT_SIGN),
            ]
        );

        // Approximate cases
        let approx_fmt = PercentFormatter::try_new(
            prefs,
            PercentFormatterOptions {
                display: Display::Approximate,
            },
        )
        .unwrap();
        assert_writeable_parts_eq!(
            approx_fmt.format(&positive_value),
            "~12,345.67%",
            [
                (0, 1, parts::APPROXIMATELY_SIGN),
                (1, 7, decimal_parts::INTEGER),
                (3, 4, decimal_parts::GROUP),
                (7, 8, decimal_parts::DECIMAL),
                (8, 10, decimal_parts::FRACTION),
                (10, 11, parts::PERCENT_SIGN),
            ]
        );
        assert_writeable_parts_eq!(
            approx_fmt.format(&neg_value),
            "~-12,345.67%",
            [
                (0, 1, parts::APPROXIMATELY_SIGN),
                (1, 2, decimal_parts::MINUS_SIGN),
                (2, 8, decimal_parts::INTEGER),
                (4, 5, decimal_parts::GROUP),
                (8, 9, decimal_parts::DECIMAL),
                (9, 11, decimal_parts::FRACTION),
                (11, 12, parts::PERCENT_SIGN),
            ]
        );

        // ExplicitSign cases
        let explicit_fmt = PercentFormatter::try_new(
            prefs,
            PercentFormatterOptions {
                display: Display::ExplicitSign,
            },
        )
        .unwrap();
        assert_writeable_parts_eq!(
            explicit_fmt.format(&positive_value),
            "+12,345.67%",
            [
                (0, 1, decimal_parts::PLUS_SIGN),
                (1, 7, decimal_parts::INTEGER),
                (3, 4, decimal_parts::GROUP),
                (7, 8, decimal_parts::DECIMAL),
                (8, 10, decimal_parts::FRACTION),
                (10, 11, parts::PERCENT_SIGN),
            ]
        );
        assert_writeable_parts_eq!(
            explicit_fmt.format(&neg_value),
            "-12,345.67%",
            [
                (0, 1, decimal_parts::MINUS_SIGN),
                (1, 7, decimal_parts::INTEGER),
                (3, 4, decimal_parts::GROUP),
                (7, 8, decimal_parts::DECIMAL),
                (8, 10, decimal_parts::FRACTION),
                (10, 11, parts::PERCENT_SIGN),
            ]
        );
    }

    #[test]
    pub fn test_fr_fr() {
        // fr-FR has a non-breaking space literal (\u{a0}, 2 bytes) between the number and `%`,
        // a narrow no-break space group separator (\u{202f}, 3 bytes), and `≃` (3 bytes) as
        // the approximate sign.
        let prefs: PercentFormatterPreferences = locale!("fr-FR").into();
        let positive_value = "12345.67".parse().unwrap();
        let neg_value = "-12345.67".parse().unwrap();

        let default_fmt = PercentFormatter::try_new(prefs, Default::default()).unwrap();
        assert_writeable_parts_eq!(
            default_fmt.format(&positive_value),
            "12\u{202f}345,67\u{a0}%",
            [
                (0, 8, decimal_parts::INTEGER),
                (2, 5, decimal_parts::GROUP),
                (8, 9, decimal_parts::DECIMAL),
                (9, 11, decimal_parts::FRACTION),
                // (11, 13) is the untagged "\u{a0}" literal
                (13, 14, parts::PERCENT_SIGN),
            ]
        );
        assert_writeable_parts_eq!(
            default_fmt.format(&neg_value),
            "-12\u{202f}345,67\u{a0}%",
            [
                (0, 1, decimal_parts::MINUS_SIGN),
                (1, 9, decimal_parts::INTEGER),
                (3, 6, decimal_parts::GROUP),
                (9, 10, decimal_parts::DECIMAL),
                (10, 12, decimal_parts::FRACTION),
                // (12, 14) is the untagged "\u{a0}" literal
                (14, 15, parts::PERCENT_SIGN),
            ]
        );

        let approx_fmt = PercentFormatter::try_new(
            prefs,
            PercentFormatterOptions {
                display: Display::Approximate,
            },
        )
        .unwrap();
        assert_writeable_parts_eq!(
            approx_fmt.format(&neg_value),
            "≃-12\u{202f}345,67\u{a0}%",
            [
                (0, 3, parts::APPROXIMATELY_SIGN),
                (3, 4, decimal_parts::MINUS_SIGN),
                (4, 12, decimal_parts::INTEGER),
                (6, 9, decimal_parts::GROUP),
                (12, 13, decimal_parts::DECIMAL),
                (13, 15, decimal_parts::FRACTION),
                // (15, 17) is the untagged "\u{a0}" literal
                (17, 18, parts::PERCENT_SIGN),
            ]
        );
    }

    #[test]
    pub fn test_tr() {
        let prefs: PercentFormatterPreferences = locale!("tr").into();
        // Positive case
        let positive_value = "12345.67".parse().unwrap();
        let default_fmt = PercentFormatter::try_new(prefs, Default::default()).unwrap();
        assert_writeable_parts_eq!(
            default_fmt.format(&positive_value),
            "%12.345,67",
            [
                (0, 1, parts::PERCENT_SIGN),
                (1, 7, decimal_parts::INTEGER),
                (3, 4, decimal_parts::GROUP),
                (7, 8, decimal_parts::DECIMAL),
                (8, 10, decimal_parts::FRACTION),
            ]
        );

        // Negative case
        let neg_value = "-12345.67".parse().unwrap();
        assert_writeable_parts_eq!(
            default_fmt.format(&neg_value),
            "-%12.345,67",
            [
                (0, 1, decimal_parts::MINUS_SIGN),
                (1, 2, parts::PERCENT_SIGN),
                (2, 8, decimal_parts::INTEGER),
                (4, 5, decimal_parts::GROUP),
                (8, 9, decimal_parts::DECIMAL),
                (9, 11, decimal_parts::FRACTION),
            ]
        );

        // Approximate cases
        let approx_fmt = PercentFormatter::try_new(
            prefs,
            PercentFormatterOptions {
                display: Display::Approximate,
            },
        )
        .unwrap();
        assert_writeable_parts_eq!(
            approx_fmt.format(&positive_value),
            "~%12.345,67",
            [
                (0, 1, parts::APPROXIMATELY_SIGN),
                (1, 2, parts::PERCENT_SIGN),
                (2, 8, decimal_parts::INTEGER),
                (4, 5, decimal_parts::GROUP),
                (8, 9, decimal_parts::DECIMAL),
                (9, 11, decimal_parts::FRACTION),
            ]
        );
        assert_writeable_parts_eq!(
            approx_fmt.format(&neg_value),
            "~-%12.345,67",
            [
                (0, 1, parts::APPROXIMATELY_SIGN),
                (1, 2, decimal_parts::MINUS_SIGN),
                (2, 3, parts::PERCENT_SIGN),
                (3, 9, decimal_parts::INTEGER),
                (5, 6, decimal_parts::GROUP),
                (9, 10, decimal_parts::DECIMAL),
                (10, 12, decimal_parts::FRACTION),
            ]
        );

        // ExplicitSign case
        let explicit_fmt = PercentFormatter::try_new(
            prefs,
            PercentFormatterOptions {
                display: Display::ExplicitSign,
            },
        )
        .unwrap();
        assert_writeable_parts_eq!(
            explicit_fmt.format(&positive_value),
            "+%12.345,67",
            [
                (0, 1, decimal_parts::PLUS_SIGN),
                (1, 2, parts::PERCENT_SIGN),
                (2, 8, decimal_parts::INTEGER),
                (4, 5, decimal_parts::GROUP),
                (8, 9, decimal_parts::DECIMAL),
                (9, 11, decimal_parts::FRACTION),
            ]
        );
    }

    #[test]
    pub fn test_blo() {
        let prefs: PercentFormatterPreferences = locale!("blo").into();
        // Positive case
        let positive_value = "12345.67".parse().unwrap();
        let default_fmt = PercentFormatter::try_new(prefs, Default::default()).unwrap();
        assert_writeable_parts_eq!(
            default_fmt.format(&positive_value),
            "%\u{a0}12\u{202f}345,67",
            [
                (0, 1, parts::PERCENT_SIGN),
                // (1, 3) is the untagged "\u{a0}" literal
                (3, 11, decimal_parts::INTEGER),
                (5, 8, decimal_parts::GROUP),
                (11, 12, decimal_parts::DECIMAL),
                (12, 14, decimal_parts::FRACTION),
            ]
        );

        // Negative case
        let neg_value = "-12345.67".parse().unwrap();
        assert_writeable_parts_eq!(
            default_fmt.format(&neg_value),
            "%\u{a0}-12\u{202f}345,67",
            [
                (0, 1, parts::PERCENT_SIGN),
                // (1, 3) is the untagged "\u{a0}" literal
                (3, 4, decimal_parts::MINUS_SIGN),
                (4, 12, decimal_parts::INTEGER),
                (6, 9, decimal_parts::GROUP),
                (12, 13, decimal_parts::DECIMAL),
                (13, 15, decimal_parts::FRACTION),
            ]
        );

        // Approximate cases
        let approx_fmt = PercentFormatter::try_new(
            prefs,
            PercentFormatterOptions {
                display: Display::Approximate,
            },
        )
        .unwrap();
        assert_writeable_parts_eq!(
            approx_fmt.format(&positive_value),
            "%\u{a0}~12\u{202f}345,67",
            [
                (0, 1, parts::PERCENT_SIGN),
                (3, 4, parts::APPROXIMATELY_SIGN),
                (4, 12, decimal_parts::INTEGER),
                (6, 9, decimal_parts::GROUP),
                (12, 13, decimal_parts::DECIMAL),
                (13, 15, decimal_parts::FRACTION),
            ]
        );
        assert_writeable_parts_eq!(
            approx_fmt.format(&neg_value),
            "%\u{a0}~-12\u{202f}345,67",
            [
                (0, 1, parts::PERCENT_SIGN),
                (3, 4, parts::APPROXIMATELY_SIGN),
                (4, 5, decimal_parts::MINUS_SIGN),
                (5, 13, decimal_parts::INTEGER),
                (7, 10, decimal_parts::GROUP),
                (13, 14, decimal_parts::DECIMAL),
                (14, 16, decimal_parts::FRACTION),
            ]
        );

        // ExplicitSign case
        let explicit_fmt = PercentFormatter::try_new(
            prefs,
            PercentFormatterOptions {
                display: Display::ExplicitSign,
            },
        )
        .unwrap();
        assert_writeable_parts_eq!(
            explicit_fmt.format(&positive_value),
            "%\u{a0}+12\u{202f}345,67",
            [
                (0, 1, parts::PERCENT_SIGN),
                (3, 4, decimal_parts::PLUS_SIGN),
                (4, 12, decimal_parts::INTEGER),
                (6, 9, decimal_parts::GROUP),
                (12, 13, decimal_parts::DECIMAL),
                (13, 15, decimal_parts::FRACTION),
            ]
        );
    }

    #[test]
    pub fn test_ar_eg_bidi_marks() {
        // ar-EG-u-nu-latn wraps `%` with LRM (\u{200e}, 3 bytes each), which must be
        // untagged literals rather than part of `PERCENT_SIGN`.
        let prefs: PercentFormatterPreferences = locale!("ar-EG-u-nu-latn").into();
        let default_fmt = PercentFormatter::try_new(prefs, Default::default()).unwrap();

        let positive_value = "12345.67".parse().unwrap();
        assert_writeable_parts_eq!(
            default_fmt.format(&positive_value),
            "12,345.67\u{200e}%\u{200e}",
            [
                (0, 6, decimal_parts::INTEGER),
                (2, 3, decimal_parts::GROUP),
                (6, 7, decimal_parts::DECIMAL),
                (7, 9, decimal_parts::FRACTION),
                // (9, 12) is the untagged "\u{200e}" literal
                (12, 13, parts::PERCENT_SIGN),
                // (13, 16) is the untagged "\u{200e}" literal
            ]
        );

        let neg_value = "-12345.67".parse().unwrap();
        assert_writeable_parts_eq!(
            default_fmt.format(&neg_value),
            "\u{200e}-12,345.67\u{200e}%\u{200e}",
            [
                (0, 4, decimal_parts::MINUS_SIGN),
                (4, 10, decimal_parts::INTEGER),
                (6, 7, decimal_parts::GROUP),
                (10, 11, decimal_parts::DECIMAL),
                (11, 13, decimal_parts::FRACTION),
                // (13, 16) is the untagged "\u{200e}" literal
                (16, 17, parts::PERCENT_SIGN),
                // (17, 20) is the untagged "\u{200e}" literal
            ]
        );
    }
}
