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
    use icu_locale_core::locale;
    use writeable::assert_writeable_eq;

    use crate::dimension::percent::{
        formatter::{PercentFormatter, PercentFormatterPreferences},
        options::{Display, PercentFormatterOptions},
    };

    #[test]
    pub fn test_en_us() {
        let prefs: PercentFormatterPreferences = locale!("en-US").into();
        // Positive case
        let positive_value = "12345.67".parse().unwrap();
        let default_fmt = PercentFormatter::try_new(prefs, Default::default()).unwrap();
        let formatted_percent = default_fmt.format(&positive_value);
        assert_writeable_eq!(formatted_percent, "12,345.67%");

        // Negative case
        let neg_value = "-12345.67".parse().unwrap();
        let formatted_percent = default_fmt.format(&neg_value);
        assert_writeable_eq!(formatted_percent, "-12,345.67%");

        // Approximate Case
        let approx_value = "12345.67".parse().unwrap();
        let approx_fmt = PercentFormatter::try_new(
            prefs,
            PercentFormatterOptions {
                display: Display::Approximate,
            },
        )
        .unwrap();
        let formatted_percent = approx_fmt.format(&approx_value);
        assert_writeable_eq!(formatted_percent, "~12,345.67%");

        // ExplicitSign Case
        let explicit_fmt = PercentFormatter::try_new(
            prefs,
            PercentFormatterOptions {
                display: Display::ExplicitSign,
            },
        )
        .unwrap();
        let formatted_percent = explicit_fmt.format(&positive_value);
        assert_writeable_eq!(formatted_percent, "+12,345.67%");
    }

    #[test]
    pub fn test_tr() {
        let prefs: PercentFormatterPreferences = locale!("tr").into();
        // Positive case
        let positive_value = "12345.67".parse().unwrap();
        let default_fmt = PercentFormatter::try_new(prefs, Default::default()).unwrap();
        let formatted_percent = default_fmt.format(&positive_value);
        assert_writeable_eq!(formatted_percent, "%12.345,67");

        // Negative case
        let neg_value = "-12345.67".parse().unwrap();
        let formatted_percent = default_fmt.format(&neg_value);
        assert_writeable_eq!(formatted_percent, "-%12.345,67");

        // Approximate Case
        let approx_value = "12345.67".parse().unwrap();
        let approx_fmt = PercentFormatter::try_new(
            prefs,
            PercentFormatterOptions {
                display: Display::Approximate,
            },
        )
        .unwrap();
        let formatted_percent = approx_fmt.format(&approx_value);
        assert_writeable_eq!(formatted_percent, "~%12.345,67");

        // ExplicitSign Case
        let explicit_fmt = PercentFormatter::try_new(
            prefs,
            PercentFormatterOptions {
                display: Display::ExplicitSign,
            },
        )
        .unwrap();
        let formatted_percent = explicit_fmt.format(&positive_value);
        assert_writeable_eq!(formatted_percent, "+%12.345,67");
    }

    #[test]
    pub fn test_blo() {
        let prefs: PercentFormatterPreferences = locale!("blo").into();
        // Positive case
        let positive_value = "12345.67".parse().unwrap();
        let default_fmt = PercentFormatter::try_new(prefs, Default::default()).unwrap();
        let formatted_percent = default_fmt.format(&positive_value);
        assert_writeable_eq!(formatted_percent, "%\u{a0}12\u{202f}345,67");

        // Negative case
        let neg_value = "-12345.67".parse().unwrap();
        let formatted_percent = default_fmt.format(&neg_value);
        assert_writeable_eq!(formatted_percent, "%\u{a0}-12\u{202f}345,67");

        // Approximate Case
        let approx_value = "12345.67".parse().unwrap();
        let approx_fmt = PercentFormatter::try_new(
            prefs,
            PercentFormatterOptions {
                display: Display::Approximate,
            },
        )
        .unwrap();
        let formatted_percent = approx_fmt.format(&approx_value);
        assert_writeable_eq!(formatted_percent, "%\u{a0}~12\u{202f}345,67");

        // ExplicitSign Case
        let explicit_fmt = PercentFormatter::try_new(
            prefs,
            PercentFormatterOptions {
                display: Display::ExplicitSign,
            },
        )
        .unwrap();
        let formatted_percent = explicit_fmt.format(&positive_value);
        assert_writeable_eq!(formatted_percent, "%\u{a0}+12\u{202f}345,67");
    }
}
