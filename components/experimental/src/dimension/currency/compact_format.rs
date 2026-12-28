// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[cfg(test)]
mod tests {
    use icu::locale::locale;
    use icu::locale::preferences::extensions::unicode::keywords::currency;
    use icu_decimal::CompactDecimalFormatter;
    use writeable::assert_writeable_eq;

    use crate::dimension::currency::{
        formatter::CurrencyFormatter,
        options::{CurrencyFormatterOptions, CurrencySign, CurrencyUsage},
    };

    /// Formats `value` with `formatter` and checks the result.
    #[track_caller]
    fn check(formatter: &CurrencyFormatter<CompactDecimalFormatter>, value: &str, expected: &str) {
        let decimal = value.parse().unwrap();
        assert_writeable_eq!(formatter.format_fixed_decimal(&decimal), expected);
    }

    fn accounting() -> CurrencyFormatterOptions {
        CurrencyFormatterOptions {
            sign: CurrencySign::Accounting,
            ..Default::default()
        }
    }

    #[test]
    pub fn test_en_us() {
        let prefs = locale!("en-US").into();
        let usd = currency!("USD");
        let fmt =
            CurrencyFormatter::try_new_compact_symbol(prefs, usd, Default::default()).unwrap();
        let fmt_accounting =
            CurrencyFormatter::try_new_compact_symbol(prefs, usd, accounting()).unwrap();
        let fmt_narrow =
            CurrencyFormatter::try_new_compact_symbol_narrow(prefs, usd, Default::default())
                .unwrap();
        let fmt_narrow_accounting =
            CurrencyFormatter::try_new_compact_symbol_narrow(prefs, usd, accounting()).unwrap();

        check(&fmt, "12345.67", "$12K");
        check(&fmt, "-12345.67", "-$12K");
        check(&fmt, "1299", "$1.3K");
        check(&fmt_accounting, "12345.67", "$12K");
        check(&fmt_accounting, "-12345.67", "($12K)");
        check(&fmt_narrow, "12345.67", "$12K");
        check(&fmt_narrow, "-12345.67", "-$12K");
        check(&fmt_narrow_accounting, "12345.67", "$12K");
        check(&fmt_narrow_accounting, "-12345.67", "($12K)");
    }

    #[test]
    pub fn test_fr_fr() {
        let fmt = CurrencyFormatter::try_new_compact_symbol(
            locale!("fr-FR").into(),
            currency!("EUR"),
            Default::default(),
        )
        .unwrap();
        check(&fmt, "12345.67", "12\u{a0}k\u{a0}€");
        check(&fmt, "-12345.67", "-12\u{a0}k\u{a0}€");
    }

    #[test]
    pub fn test_zh_cn() {
        let fmt = CurrencyFormatter::try_new_compact_symbol(
            locale!("zh-CN").into(),
            currency!("CNY"),
            Default::default(),
        )
        .unwrap();
        check(&fmt, "12345.67", "¥1.2万");
        check(&fmt, "-12345.67", "-¥1.2万");
    }

    #[test]
    pub fn test_ar_eg() {
        let fmt = CurrencyFormatter::try_new_compact_symbol(
            locale!("ar-EG").into(),
            currency!("EGP"),
            Default::default(),
        )
        .unwrap();
        check(&fmt, "12345.67", "\u{200f}١٢\u{a0}ألف\u{a0}ج.م.\u{200f}"); // "١٢ ألف ج.م."
        check(
            &fmt,
            "-12345.67",
            "\u{61c}-\u{200f}١٢\u{a0}ألف\u{a0}ج.م.\u{200f}",
        );
    }

    #[test]
    pub fn test_code() {
        let prefs = locale!("en-US").into();
        let usd = currency!("USD");
        let fmt = CurrencyFormatter::try_new_compact_code(prefs, usd, Default::default()).unwrap();
        let fmt_accounting =
            CurrencyFormatter::try_new_compact_code(prefs, usd, accounting()).unwrap();
        let fmt_long =
            CurrencyFormatter::try_new_compact_long_code(prefs, usd, Default::default()).unwrap();
        let fmt_long_accounting =
            CurrencyFormatter::try_new_compact_long_code(prefs, usd, accounting()).unwrap();

        check(&fmt, "12345.67", "USD\u{a0}12K");
        check(&fmt, "-12345.67", "-USD\u{a0}12K");
        check(&fmt_accounting, "12345.67", "USD\u{a0}12K");
        check(&fmt_accounting, "-12345.67", "(USD\u{a0}12K)");
        check(&fmt_long, "12345.67", "USD\u{a0}12 thousand");
        check(&fmt_long, "-12345.67", "-USD\u{a0}12 thousand");
        check(&fmt_long_accounting, "12345.67", "USD\u{a0}12 thousand");
        check(&fmt_long_accounting, "-12345.67", "(USD\u{a0}12 thousand)");
    }

    #[test]
    pub fn test_name() {
        let fmt =
            CurrencyFormatter::try_new_compact_name(locale!("en-US").into(), currency!("USD"))
                .unwrap();
        check(&fmt, "12345.67", "12K US dollars");
    }

    #[test]
    pub fn test_name_unit_pattern() {
        // `ja` joins the number and the name without a space: `{0}{1}`.
        let ja = CurrencyFormatter::try_new_compact_name(locale!("ja").into(), currency!("USD"))
            .unwrap();
        check(&ja, "12345.67", "1.2万米ドル");
        check(&ja, "-12345.67", "-1.2万米ドル");

        // `to` has the name first: `{1} {0}`. The sign stays with the number.
        let to = CurrencyFormatter::try_new_compact_name(locale!("to").into(), currency!("TOP"))
            .unwrap();
        check(&to, "-2000000", "Paʻanga fakatonga -2M");

        // `ro` has `{0} de {1}` for the plural form `other`, also for a currency
        // without a name, which shows its ISO code.
        let ro =
            CurrencyFormatter::try_new_compact_long_name(locale!("ro").into(), currency!("XYZ"))
                .unwrap();
        check(&ro, "12345.67", "12 mii de XYZ");
    }

    #[test]
    pub fn test_long_name() {
        let usd = currency!("USD");

        let en =
            CurrencyFormatter::try_new_compact_long_name(locale!("en-US").into(), usd).unwrap();
        check(&en, "12345.67", "12 thousand US dollars");
        check(&en, "-12345.67", "-12 thousand US dollars");
        check(&en, "12345000.67", "12 million US dollars");
        check(&en, "-12345000.67", "-12 million US dollars");

        let fr =
            CurrencyFormatter::try_new_compact_long_name(locale!("fr-FR").into(), usd).unwrap();
        check(&fr, "12345.67", "12 mille dollars des États-Unis");
        check(&fr, "-12345.67", "-12 mille dollars des États-Unis");
        check(&fr, "12345000.67", "12 millions dollars des États-Unis");
        check(&fr, "-12345000.67", "-12 millions dollars des États-Unis");
    }

    #[test]
    pub fn test_long_symbol() {
        let prefs = locale!("en-US").into();
        let usd = currency!("USD");
        let fmt =
            CurrencyFormatter::try_new_compact_long_symbol(prefs, usd, Default::default()).unwrap();
        let fmt_accounting =
            CurrencyFormatter::try_new_compact_long_symbol(prefs, usd, accounting()).unwrap();

        check(&fmt, "12345.67", "$12 thousand");
        check(&fmt, "-12345.67", "-$12 thousand");
        check(&fmt_accounting, "12345.67", "$12 thousand");
        check(&fmt_accounting, "-12345.67", "($12 thousand)");
    }

    #[test]
    pub fn test_tr35_rule_3_below_1000() {
        // UTS #35 (Compact Number Formats), step 3: "If the element value of P is "0", then use
        // the corresponding non-compact number formatting instead, and skip the rest of these
        // steps — but adjust the precision as described below."
        //
        // So an amount below 1,000 gets the standard currency pattern without "K" or "M", and
        // the precision of compact formatting: 12 USD is `$12`, not `$12.00`.
        let fmt_usd = CurrencyFormatter::try_new_compact_symbol(
            locale!("en-US").into(),
            currency!("USD"),
            Default::default(),
        )
        .unwrap();

        check(&fmt_usd, "12", "$12");
        check(&fmt_usd, "990", "$990");
        check(&fmt_usd, "1200", "$1.2K");

        // Negative cases (pattern selection and Rule 3 fallback operate on absolute magnitude)
        check(&fmt_usd, "-12", "-$12");
        check(&fmt_usd, "-990", "-$990");
        check(&fmt_usd, "-1200", "-$1.2K");
    }

    #[test]
    pub fn test_rounds_once() {
        // UTS #35 (Compact Number Formats): "the significant digits are adjusted for
        // consistency, typically to 2 or 3 digits, and the maximum fractional digits are set
        // to 0 (for both currencies and plain decimal)". The currency's digits do not apply.
        let prefs = locale!("en-US").into();
        let usd = currency!("USD");
        let jpy = currency!("JPY");
        let fmt_usd =
            CurrencyFormatter::try_new_compact_symbol(prefs, usd, Default::default()).unwrap();
        let fmt_jpy =
            CurrencyFormatter::try_new_compact_symbol(prefs, jpy, Default::default()).unwrap();

        // More fraction digits than the currency has.
        check(&fmt_usd, "0.0083", "$0.0083");
        check(&fmt_jpy, "1.2", "¥1.2");
        check(&fmt_usd, "12.01", "$12");

        // Rounding to the currency's digits first made a tie of these and rounded it up.
        check(&fmt_usd, "1.3451", "$1.3");
        check(&fmt_usd, "1349.996", "$1.3K");
        check(&fmt_jpy, "1349.6", "¥1.3K");
    }

    #[test]
    pub fn test_alpha_next_to_number_and_small_numbers() {
        let prefs = locale!("en-US").into();
        let usd = currency!("USD");
        let sek = currency!("SEK");
        let fmt_usd =
            CurrencyFormatter::try_new_compact_symbol(prefs, usd, Default::default()).unwrap();
        let fmt_sek =
            CurrencyFormatter::try_new_compact_symbol(prefs, sek, Default::default()).unwrap();

        // Small number (magnitude < 3, no compact suffix): should fall back cleanly
        check(&fmt_usd, "123", "$123");
        check(&fmt_sek, "123", "SEK\u{a0}123");

        // Compact number with alphabetical currency code: should use alpha_next_to_number pattern with non-breaking space
        check(&fmt_sek, "12345.67", "SEK\u{a0}12K");
    }

    #[test]
    pub fn test_pt_pt_escudo_compact() {
        let prefs = locale!("pt-PT").into();
        let pte = currency!("PTE");
        let options = Default::default();

        // `PTE` has an empty symbol in `pt-PT` (U+200B in CLDR), so the compact symbol
        // formatters show the ISO code (see `EmptySymbolFallback`, TODO(#8454)).
        let fmt = CurrencyFormatter::try_new_compact_symbol(prefs, pte, options).unwrap();
        let fmt_narrow =
            CurrencyFormatter::try_new_compact_symbol_narrow(prefs, pte, options).unwrap();
        let fmt_long = CurrencyFormatter::try_new_compact_long_symbol(prefs, pte, options).unwrap();
        let fmt_long_narrow =
            CurrencyFormatter::try_new_compact_long_symbol_narrow(prefs, pte, options).unwrap();
        check(&fmt, "1299", "1,3 mil PTE");
        check(&fmt_narrow, "1299", "1,3 mil PTE");
        check(&fmt_long, "1299", "1,3 mil PTE");
        check(&fmt_long_narrow, "1299", "1,3 mil PTE");

        // The code and name formatters don't use the symbol, so they are not affected.
        let fmt_code = CurrencyFormatter::try_new_compact_code(prefs, pte, options).unwrap();
        let fmt_long_code =
            CurrencyFormatter::try_new_compact_long_code(prefs, pte, options).unwrap();
        let fmt_name = CurrencyFormatter::try_new_compact_name(prefs, pte).unwrap();
        let fmt_long_name = CurrencyFormatter::try_new_compact_long_name(prefs, pte).unwrap();
        check(&fmt_code, "1299", "1,3 mil PTE");
        check(&fmt_long_code, "1299", "1,3 mil PTE");
        check(&fmt_name, "1299", "1,3 mil escudos portugueses");
        check(&fmt_long_name, "1299", "1,3 mil escudos portugueses");
    }

    #[test]
    pub fn test_fr_ch() {
        // `fr-CH` has the decimal separator `.` for all currencies (`currencyDecimal` in
        // CLDR), instead of its standard `,`.
        let prefs = locale!("fr-CH").into();
        let eur = currency!("EUR");
        let usd = currency!("USD");
        let options = Default::default();

        let fmt_eur = CurrencyFormatter::try_new_compact_symbol(prefs, eur, options).unwrap();
        check(&fmt_eur, "-1230.05", "-1.2 k €");
        check(&fmt_eur, "1234565.0", "1.2 M €");

        let fmt_usd = CurrencyFormatter::try_new_compact_symbol(prefs, usd, options).unwrap();
        check(&fmt_usd, "-1230.05", "-1.2 k $US");
        check(&fmt_usd, "1234565.0", "1.2 M $US");

        let fmt_code = CurrencyFormatter::try_new_compact_code(prefs, eur, options).unwrap();
        check(&fmt_code, "-1230.05", "-1.2 k EUR");

        let fmt_name = CurrencyFormatter::try_new_compact_name(prefs, eur).unwrap();
        check(&fmt_name, "-1230.05", "-1.2 k euros");

        let fmt_long_name = CurrencyFormatter::try_new_compact_long_name(prefs, eur).unwrap();
        check(&fmt_long_name, "-1230.05", "-1.2 millier euros");
    }

    #[test]
    pub fn test_de_at() {
        // `de-AT` has the grouping separator `.` for all currencies (`currencyGroup` in
        // CLDR), instead of its standard U+00A0. German has no short form for thousands,
        // so the grouping separator shows.
        let prefs = locale!("de-AT").into();
        let eur = currency!("EUR");

        let fmt =
            CurrencyFormatter::try_new_compact_symbol(prefs, eur, Default::default()).unwrap();
        check(&fmt, "12345.67", "€ 12.346");

        let fmt_name = CurrencyFormatter::try_new_compact_name(prefs, eur).unwrap();
        check(&fmt_name, "12345.67", "12.346 Euro");
    }

    #[test]
    pub fn test_compact_symbol_equal_to_iso_code() {
        // `en-AU` uses "USD" as the standard symbol for USD, while `en-001` uses "US$".
        let prefs = locale!("en-AU").into();
        let usd = currency!("USD");
        let value = "12345.67".parse().unwrap();

        let fmt_short =
            CurrencyFormatter::try_new_compact_symbol(prefs, usd, Default::default()).unwrap();
        assert_writeable_eq!(fmt_short.format_fixed_decimal(&value), "USD 12K");

        let fmt_short_narrow =
            CurrencyFormatter::try_new_compact_symbol_narrow(prefs, usd, Default::default())
                .unwrap();
        assert_writeable_eq!(fmt_short_narrow.format_fixed_decimal(&value), "$12K");

        let fmt_long =
            CurrencyFormatter::try_new_compact_long_symbol(prefs, usd, Default::default()).unwrap();
        assert_writeable_eq!(fmt_long.format_fixed_decimal(&value), "USD 12 thousand");

        let fmt_long_narrow =
            CurrencyFormatter::try_new_compact_long_symbol_narrow(prefs, usd, Default::default())
                .unwrap();
        assert_writeable_eq!(fmt_long_narrow.format_fixed_decimal(&value), "$12 thousand");
    }

    #[test]
    pub fn test_cash() {
        let fmt = CurrencyFormatter::try_new_compact_symbol(
            locale!("en").into(),
            currency!("CHF"),
            CurrencyUsage::Cash.into(),
        )
        .unwrap();
        // The compact form shows fraction digits for small values only, so the cash
        // rounding to 0.05 shows there.
        check(&fmt, "0.97", "CHF 0.95");
        check(&fmt, "12345.67", "CHF 12K");

        // Without cash rounding, the compact formatter alone rounds the amount.
        let fmt_standard = CurrencyFormatter::try_new_compact_symbol(
            locale!("en").into(),
            currency!("CHF"),
            Default::default(),
        )
        .unwrap();
        check(&fmt_standard, "0.97", "CHF 0.97");
    }
}
