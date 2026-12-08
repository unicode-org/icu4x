// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use fixed_decimal::{Decimal, Sign};
use icu_decimal::DecimalFormatter;

use crate::alloc::borrow::ToOwned;
use writeable::adapters::{Concat, WithPart};
use writeable::{PartsWrite, Writeable};

use crate::dimension::provider::percent::{PercentEssentials, SignPosition};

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

#[derive(Debug)]
pub struct FormattedPercent<'l> {
    pub(crate) value: &'l Decimal,
    pub(crate) essential: &'l PercentEssentials<'l>,
    pub(crate) options: &'l PercentFormatterOptions,
    pub(crate) decimal_formatter: &'l DecimalFormatter,
}

impl FormattedPercent<'_> {
    fn write_signed<V: Writeable, S: Writeable, P: Writeable, W: PartsWrite + ?Sized>(
        &self,
        value: V,
        sign: S,
        percent: P,
        sink: &mut W,
    ) -> Result<(), core::fmt::Error> {
        match self.essential.sign_position {
            SignPosition::BeforePattern => Concat(
                sign,
                self.essential
                    .unsigned_pattern
                    .interpolate((value, percent)),
            )
            .write_to_parts(sink),
            SignPosition::BeforeNumber => self
                .essential
                .unsigned_pattern
                .interpolate((Concat(sign, value), percent))
                .write_to_parts(sink),
        }
    }
}

impl Writeable for FormattedPercent<'_> {
    fn write_to_parts<S>(&self, sink: &mut S) -> Result<(), core::fmt::Error>
    where
        S: PartsWrite + ?Sized,
    {
        // Removing the sign from the value
        let abs_value = match self.value.sign() {
            Sign::Negative => self.value.clone().with_sign(Sign::None),
            _ => self.value.to_owned(),
        };

        let value = self.decimal_formatter.format(&abs_value);
        let percent = WithPart {
            part: parts::PERCENT_SIGN,
            writeable: &*self.essential.percent_sign,
        };
        let minus_sign = WithPart {
            part: icu_decimal::parts::MINUS_SIGN,
            writeable: &*self.essential.minus_sign,
        };
        let plus_sign = WithPart {
            part: icu_decimal::parts::PLUS_SIGN,
            writeable: &*self.essential.plus_sign,
        };
        let approximately_sign = WithPart {
            part: parts::APPROXIMATELY_SIGN,
            writeable: &*self.essential.approximately_sign,
        };

        match self.options.display {
            // In the Standard display, we take the unsigned pattern only when the value is positive.
            Display::Standard => {
                if self.value.sign() == Sign::Negative {
                    self.write_signed(value, minus_sign, percent, sink)?;
                } else {
                    self.essential
                        .unsigned_pattern
                        .interpolate((value, percent))
                        .write_to_parts(sink)?;
                }
            }
            Display::Approximate => {
                if self.value.sign() == Sign::Negative {
                    // The approximate sign gets pre-pended
                    self.write_signed(
                        value,
                        Concat(approximately_sign, minus_sign),
                        percent,
                        sink,
                    )?;
                } else {
                    self.write_signed(value, approximately_sign, percent, sink)?;
                }
            }
            Display::ExplicitSign => self.write_signed(
                value,
                if self.value.sign() == Sign::Negative {
                    minus_sign
                } else {
                    plus_sign
                },
                percent,
                sink,
            )?,
        };

        Ok(())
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
