// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[cfg(test)]
mod tests {
    use icu::locale::locale;
    use icu::locale::preferences::extensions::unicode::keywords::currency;
    use icu_decimal::DecimalFormatter;
    use writeable::assert_writeable_eq;

    use crate::dimension::currency::{
        formatter::{CurrencyFormatter, CurrencyFormatterPreferences},
        options::{CurrencyFormatterOptions, CurrencySign, CurrencyUsage},
    };

    /// Formats `value` with `formatter` and checks the result.
    #[track_caller]
    fn check(formatter: &CurrencyFormatter<DecimalFormatter>, value: &str, expected: &str) {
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

        // Short / Symbol
        let fmt_symbol = CurrencyFormatter::try_new_symbol(prefs, usd, Default::default()).unwrap();
        let fmt_symbol_accounting =
            CurrencyFormatter::try_new_symbol(prefs, usd, accounting()).unwrap();
        check(&fmt_symbol, "12345.67", "$12,345.67");
        check(&fmt_symbol_accounting, "12345.67", "$12,345.67");
        check(&fmt_symbol, "-12345.67", "-$12,345.67");
        check(&fmt_symbol_accounting, "-12345.67", "($12,345.67)");
        check(&fmt_symbol, "123", "$123.00");
        check(&fmt_symbol, "123.4567", "$123.46");

        // Narrow / Symbol Narrow
        let fmt_symbol_narrow =
            CurrencyFormatter::try_new_symbol_narrow(prefs, usd, Default::default()).unwrap();
        let fmt_symbol_narrow_accounting =
            CurrencyFormatter::try_new_symbol_narrow(prefs, usd, accounting()).unwrap();
        check(&fmt_symbol_narrow, "12345.67", "$12,345.67");
        check(&fmt_symbol_narrow_accounting, "12345.67", "$12,345.67");
        check(&fmt_symbol_narrow, "-12345.67", "-$12,345.67");
        check(&fmt_symbol_narrow_accounting, "-12345.67", "($12,345.67)");
        check(&fmt_symbol_narrow, "123", "$123.00");
        check(&fmt_symbol_narrow, "123.4567", "$123.46");

        // Long / Name
        let fmt_name = CurrencyFormatter::try_new_name(prefs, usd).unwrap();
        check(&fmt_name, "12345.67", "12,345.67 US dollars");
        check(&fmt_name, "-12345.67", "-12,345.67 US dollars");
        check(&fmt_name, "123", "123.00 US dollars");
        check(&fmt_name, "123.4567", "123.46 US dollars");
    }

    #[test]
    pub fn test_pt_pt_escudo() {
        let prefs = locale!("pt-PT").into();
        let pte = currency!("PTE");

        // `PTE` has an empty symbol in `pt-PT` (U+200B in CLDR), so the symbol formatters
        // use the no-currency pattern, and the `$` decimal separator shows the currency
        // (see `EmptySymbolFallback`).
        let escudo = CurrencyFormatter::try_new_symbol(prefs, pte, Default::default()).unwrap();
        check(&escudo, "12345.67", "12,345$67");

        let escudo_narrow =
            CurrencyFormatter::try_new_symbol_narrow(prefs, pte, Default::default()).unwrap();
        // Narrow symbol for PTE is not defined in pt-PT CLDR data, so the narrow data entry
        // carries the standard symbol (#8486), matching `try_new_symbol` above.
        check(&escudo_narrow, "12345.67", "12,345$67");

        let escudo_code = CurrencyFormatter::try_new_code(prefs, pte, Default::default()).unwrap();
        check(&escudo_code, "12345.67", "12,345$67 PTE");

        let escudo_name = CurrencyFormatter::try_new_name(prefs, pte).unwrap();
        check(&escudo_name, "12345.67", "12,345$67 escudos portugueses");

        let escudo_no_currency =
            CurrencyFormatter::try_new_no_currency(prefs, pte, Default::default()).unwrap();
        check(&escudo_no_currency, "12345.67", "12,345$67");

        // Currencies the locale does not single out keep its standard separators.
        let euro =
            CurrencyFormatter::try_new_symbol(prefs, currency!("EUR"), Default::default()).unwrap();
        check(&euro, "12345.67", "12 345,67 €");
    }

    #[test]
    pub fn test_fr_ch() {
        // `fr-CH` has the decimal separator `.` for all currencies (`currencyDecimal` in
        // CLDR), instead of its standard `,`. The grouping separator stays the standard `'`.
        let prefs = locale!("fr-CH").into();
        let symbol = |currency| {
            CurrencyFormatter::try_new_symbol(prefs, currency, Default::default()).unwrap()
        };
        let narrow = |currency| {
            CurrencyFormatter::try_new_symbol_narrow(prefs, currency, Default::default()).unwrap()
        };
        let code = |currency| {
            CurrencyFormatter::try_new_code(prefs, currency, Default::default()).unwrap()
        };
        let name = |currency| CurrencyFormatter::try_new_name(prefs, currency).unwrap();

        let eur = currency!("EUR");
        check(&symbol(eur), "1.2", "1.20 €");
        check(&symbol(eur), "-1230.05", "-1'230.05 €");
        check(&narrow(eur), "1.2", "1.20 €");
        check(&narrow(eur), "-1230.05", "-1'230.05 €");
        check(&code(eur), "1.2", "1.20 EUR");
        check(&code(eur), "-1230.05", "-1'230.05 EUR");
        check(&name(eur), "1.2", "1.20 euro");
        check(&name(eur), "-1230.05", "-1'230.05 euros");

        let usd = currency!("USD");
        check(&symbol(usd), "1.2", "1.20 $US");
        check(&symbol(usd), "-1230.05", "-1'230.05 $US");
        check(&narrow(usd), "1.2", "1.20 $");
        check(&narrow(usd), "-1230.05", "-1'230.05 $");
        check(&code(usd), "1.2", "1.20 USD");
        check(&code(usd), "-1230.05", "-1'230.05 USD");
        check(&name(usd), "1.2", "1.20 dollar des États-Unis");
        check(&name(usd), "-1230.05", "-1'230.05 dollars des États-Unis");

        let symbol_accounting =
            CurrencyFormatter::try_new_symbol(prefs, eur, accounting()).unwrap();
        check(&symbol_accounting, "-1230.05", "(1'230.05 €)");

        let no_currency =
            CurrencyFormatter::try_new_no_currency(prefs, eur, Default::default()).unwrap();
        check(&no_currency, "-1230.05", "-1'230.05");

        // The same when the locale names its default numbering system.
        let latn = CurrencyFormatter::try_new_symbol(
            locale!("fr-CH-u-nu-latn").into(),
            eur,
            Default::default(),
        )
        .unwrap();
        check(&latn, "-1230.05", "-1'230.05 €");
    }

    #[test]
    pub fn test_de_at() {
        // `de-AT` has the grouping separator `.` for all currencies (`currencyGroup` in
        // CLDR), instead of its standard U+00A0. The decimal separator stays the standard `,`.
        let prefs = locale!("de-AT").into();
        let eur = currency!("EUR");

        let symbol = CurrencyFormatter::try_new_symbol(prefs, eur, Default::default()).unwrap();
        check(&symbol, "1.2", "€ 1,20");
        check(&symbol, "-1230.05", "-€ 1.230,05");

        let code = CurrencyFormatter::try_new_code(prefs, eur, Default::default()).unwrap();
        check(&code, "-1230.05", "-EUR 1.230,05");

        let name = CurrencyFormatter::try_new_name(prefs, eur).unwrap();
        check(&name, "-1230.05", "-1.230,05 Euro");

        let no_currency =
            CurrencyFormatter::try_new_no_currency(prefs, eur, Default::default()).unwrap();
        check(&no_currency, "-1230.05", "-1.230,05");
    }

    #[test]
    pub fn test_fr_fr() {
        let prefs = locale!("fr-FR").into();
        let eur = currency!("EUR");

        // Short / Symbol
        let fmt_symbol = CurrencyFormatter::try_new_symbol(prefs, eur, Default::default()).unwrap();
        check(&fmt_symbol, "12345.67", "12\u{202f}345,67\u{a0}€");
        check(&fmt_symbol, "-12345.67", "-12\u{202f}345,67\u{a0}€");

        // Narrow / Symbol Narrow
        let fmt_symbol_narrow =
            CurrencyFormatter::try_new_symbol_narrow(prefs, eur, Default::default()).unwrap();
        check(&fmt_symbol_narrow, "12345.67", "12\u{202f}345,67\u{a0}€");
        check(&fmt_symbol_narrow, "-12345.67", "-12\u{202f}345,67\u{a0}€");

        // Long / Name
        let fmt_name = CurrencyFormatter::try_new_name(prefs, eur).unwrap();
        check(&fmt_name, "12345.67", "12\u{202f}345,67 euros");
        check(&fmt_name, "-12345.67", "-12\u{202f}345,67 euros");
    }

    #[test]
    pub fn test_ar_eg() {
        let prefs = locale!("ar-EG").into();
        let egp = currency!("EGP");

        // Short / Symbol
        let fmt_symbol = CurrencyFormatter::try_new_symbol(prefs, egp, Default::default()).unwrap();
        check(
            &fmt_symbol,
            "12345.67",
            "\u{200f}١٢٬٣٤٥٫٦٧\u{a0}ج.م.\u{200f}",
        );
        check(
            &fmt_symbol,
            "-12345.67",
            "\u{61c}-\u{200f}١٢٬٣٤٥٫٦٧\u{a0}ج.م.\u{200f}",
        );

        // Narrow / Symbol Narrow
        let fmt_symbol_narrow =
            CurrencyFormatter::try_new_symbol_narrow(prefs, egp, Default::default()).unwrap();
        check(&fmt_symbol_narrow, "12345.67", "\u{200f}١٢٬٣٤٥٫٦٧\u{a0}E£");
        check(
            &fmt_symbol_narrow,
            "-12345.67",
            "\u{61c}-\u{200f}١٢٬٣٤٥٫٦٧\u{a0}E£",
        );

        // Long / Name
        let fmt_name = CurrencyFormatter::try_new_name(prefs, egp).unwrap();
        check(&fmt_name, "12345.67", "١٢٬٣٤٥٫٦٧ جنيه مصري");
        check(&fmt_name, "-12345.67", "\u{61c}-١٢٬٣٤٥٫٦٧ جنيه مصري");
    }

    #[test]
    pub fn test_usd_in_fr_fr() {
        let prefs = locale!("fr-FR").into();
        let usd = currency!("USD");

        // Short / Symbol USD in fr-FR should be US$ or $US
        let fmt_symbol = CurrencyFormatter::try_new_symbol(prefs, usd, Default::default()).unwrap();
        check(&fmt_symbol, "12345.67", "12\u{202f}345,67\u{a0}$US");

        // Narrow / Symbol Narrow USD in fr-FR should be $
        let fmt_symbol_narrow =
            CurrencyFormatter::try_new_symbol_narrow(prefs, usd, Default::default()).unwrap();
        check(&fmt_symbol_narrow, "12345.67", "12\u{202f}345,67\u{a0}$");
    }

    #[test]
    pub fn test_explicit_negative_pattern() {
        // `ar` with `latn` numbers has an explicit standard negative subpattern:
        // - Escaped: "\u{200f}#,##0.00\u{a0}\u{a4};\u{200f}-#,##0.00\u{a0}\u{a4}"
        // - Literal: "‏#,##0.00 ¤;‏-#,##0.00 ¤"
        // The explicit negative pattern is used as-is for negative values instead of
        // prepending a minus sign to the positive pattern.
        let fmt_symbol = CurrencyFormatter::try_new_symbol(
            locale!("ar-EG-u-nu-latn").into(),
            currency!("EGP"),
            Default::default(),
        )
        .unwrap();
        // Expected output:
        // - Escaped: "\u{200f}\u{200e}-12,345.67\u{a0}\u{62c}.\u{645}.\u{200f}"
        // - Literal: "‏\u{200e}-12,345.67 ج.م.‏"
        check(
            &fmt_symbol,
            "-12345.67",
            "\u{200f}\u{200e}-12,345.67 ج.م.\u{200f}",
        );

        // `de-CH` places the minus sign between the currency symbol and the number:
        // - Escaped: "\u{a4}\u{a0}#,##0.00;\u{a4}-#,##0.00"
        // - Literal: "¤ #,##0.00;¤-#,##0.00"
        // This behavior can only be expressed via an explicit negative pattern.
        let fmt_symbol = CurrencyFormatter::try_new_symbol(
            locale!("de-CH").into(),
            currency!("CHF"),
            Default::default(),
        )
        .unwrap();
        check(&fmt_symbol, "-12345.67", "CHF-12'345.67");
    }

    #[test]
    pub fn test_numbering_system_override() {
        // `test_ar_eg` covers the default `arab` digits, so this test covers only `-u-nu-latn`.
        let prefs = locale!("ar-EG-u-nu-latn").into();
        let egp = currency!("EGP");

        let fmt_latn_symbol =
            CurrencyFormatter::try_new_symbol(prefs, egp, Default::default()).unwrap();
        check(
            &fmt_latn_symbol,
            "12345.67",
            "\u{200f}12,345.67\u{a0}ج.م.\u{200f}",
        );

        let fmt_latn_symbol_narrow =
            CurrencyFormatter::try_new_symbol_narrow(prefs, egp, Default::default()).unwrap();
        check(
            &fmt_latn_symbol_narrow,
            "12345.67",
            "\u{200f}12,345.67\u{a0}E£",
        );

        let fmt_latn_name = CurrencyFormatter::try_new_name(prefs, egp).unwrap();
        check(&fmt_latn_name, "12345.67", "12,345.67 جنيه مصري");
    }

    #[test]
    pub fn test_en_us_cad() {
        let prefs = locale!("en-US").into();
        let cad = currency!("CAD");

        // Short / Symbol
        let fmt_symbol = CurrencyFormatter::try_new_symbol(prefs, cad, Default::default()).unwrap();
        check(&fmt_symbol, "12345.67", "CA$12,345.67");

        // Narrow / Symbol Narrow
        let fmt_symbol_narrow =
            CurrencyFormatter::try_new_symbol_narrow(prefs, cad, Default::default()).unwrap();
        check(&fmt_symbol_narrow, "12345.67", "$12,345.67");
    }

    #[test]
    pub fn test_code() {
        let prefs_en = locale!("en-US").into();
        let usd = currency!("USD");

        let fmt_code_en =
            CurrencyFormatter::try_new_code(prefs_en, usd, Default::default()).unwrap();
        let fmt_code_en_accounting =
            CurrencyFormatter::try_new_code(prefs_en, usd, accounting()).unwrap();
        check(&fmt_code_en, "12345.67", "USD\u{a0}12,345.67");
        check(&fmt_code_en_accounting, "12345.67", "USD\u{a0}12,345.67");
        check(&fmt_code_en, "-12345.67", "-USD\u{a0}12,345.67");
        check(&fmt_code_en_accounting, "-12345.67", "(USD\u{a0}12,345.67)");

        let fmt_code_fr = CurrencyFormatter::try_new_code(
            locale!("fr-FR").into(),
            currency!("EUR"),
            Default::default(),
        )
        .unwrap();
        check(&fmt_code_fr, "12345.67", "12\u{202f}345,67\u{a0}EUR");
    }

    #[test]
    pub fn test_name_fallback_to_iso_code_name() {
        // Unknown currency code should gracefully fall back to IsoCodeName instead of DataError(IdentifierNotFound)
        let fmt_name =
            CurrencyFormatter::try_new_name(locale!("en-US").into(), currency!("XYZ")).unwrap();
        check(&fmt_name, "12345.67", "12,345.67 XYZ");
    }

    #[test]
    pub fn test_name_unit_pattern() {
        // The number and the currency name are joined with the pattern of the locale
        // (`unitPattern` in CLDR). Most locales have root's `{0} {1}`.
        let name = |prefs, currency| CurrencyFormatter::try_new_name(prefs, currency).unwrap();

        // `ja` has no space: `{0}{1}`.
        let ja = name(locale!("ja").into(), currency!("USD"));
        check(&ja, "1234.56", "1,234.56米ドル");
        check(&ja, "-1234.56", "-1,234.56米ドル");

        // `fr-CA` has a no-break space (U+00A0), where `fr` has a space.
        let fr_ca = name(locale!("fr-CA").into(), currency!("CAD"));
        check(&fr_ca, "1.2", "1,20 dollar canadien");
        let fr = name(locale!("fr").into(), currency!("CAD"));
        check(&fr, "1.2", "1,20 dollar canadien");

        // `to` has the name first: `{1} {0}`. The sign stays with the number.
        let to = name(locale!("to").into(), currency!("TOP"));
        check(&to, "1.2", "Paʻanga fakatonga 1.20");
        check(&to, "-1.2", "Paʻanga fakatonga -1.20");

        // `ro` has `{0} de {1}` for the plural form `other`, and `{0} {1}` for `one`
        // and `few`.
        let ro = name(locale!("ro").into(), currency!("JPY"));
        check(&ro, "1", "1 yen japonez");
        check(&ro, "2", "2 yeni japonezi");
        check(&ro, "20", "20 de yeni japonezi");
        check(&ro, "-20", "-20 de yeni japonezi");
    }

    #[test]
    pub fn test_iso_code_name_unit_pattern() {
        // A currency without a name shows its ISO code in the same pattern as a name.
        let name = |prefs| CurrencyFormatter::try_new_name(prefs, currency!("XYZ")).unwrap();

        // `si` has the name first and no space: `{1}{0}`.
        let si = name(locale!("si").into());
        check(&si, "1.2", "XYZ1.20");
        check(&si, "-1.2", "XYZ-1.20");

        // `1,20` has the plural form `few` in `ro`, which has no `de`.
        let ro = name(locale!("ro").into());
        check(&ro, "1.2", "1,20 XYZ");
    }

    #[test]
    pub fn test_symbol_fallback_to_iso_code_symbol() {
        let prefs = locale!("en-US").into();
        // Unknown currency code should gracefully fall back to IsoCodeSymbol instead of DataError(IdentifierNotFound)
        let xyz = currency!("XYZ");

        let fmt_symbol = CurrencyFormatter::try_new_symbol(prefs, xyz, Default::default()).unwrap();
        check(&fmt_symbol, "12345.67", "XYZ\u{a0}12,345.67");

        let fmt_symbol_narrow =
            CurrencyFormatter::try_new_symbol_narrow(prefs, xyz, Default::default()).unwrap();
        check(&fmt_symbol_narrow, "12345.67", "XYZ\u{a0}12,345.67");
    }

    #[test]
    pub fn test_narrow_symbol_fallback_to_standard_symbol() {
        // Test currency where standard symbol is defined, but narrow symbol is not in CLDR.
        // Per UTS #35 lateral inheritance, narrow symbols fall back to standard symbols before
        // the ISO code. The fallback is resolved at datagen time, so the narrow data entry
        // already carries the standard symbol.
        let prefs = locale!("fr-FR").into();
        let frf = currency!("FRF");

        let fmt_symbol = CurrencyFormatter::try_new_symbol(prefs, frf, Default::default()).unwrap();
        let fmt_narrow =
            CurrencyFormatter::try_new_symbol_narrow(prefs, frf, Default::default()).unwrap();

        // Both use "F" (standard symbol) instead of falling back to ISO code "FRF"
        check(&fmt_symbol, "12345.67", "12\u{202f}345,67\u{a0}F");
        check(&fmt_narrow, "12345.67", "12\u{202f}345,67\u{a0}F");
    }

    #[test]
    pub fn test_jpy() {
        let prefs = locale!("en-US").into();
        let jpy = currency!("JPY");

        // JPY has 0 decimals (defined in global CurrencyFractionsV1)
        // Short / Symbol
        let fmt_symbol = CurrencyFormatter::try_new_symbol(prefs, jpy, Default::default()).unwrap();
        check(&fmt_symbol, "12345.67", "¥12,346");

        // Narrow / Symbol Narrow
        let fmt_symbol_narrow =
            CurrencyFormatter::try_new_symbol_narrow(prefs, jpy, Default::default()).unwrap();
        check(&fmt_symbol_narrow, "12345.67", "¥12,346");

        // Long / Name
        let fmt_name = CurrencyFormatter::try_new_name(prefs, jpy).unwrap();
        check(&fmt_name, "12345.67", "12,346 Japanese yen");
    }

    #[test]
    pub fn test_no_currency() {
        let prefs_en = locale!("en-US").into();
        let usd = currency!("USD");
        let jpy = currency!("JPY");
        let bhd = currency!("BHD");

        // USD: 2 decimal places
        let fmt_usd =
            CurrencyFormatter::try_new_no_currency(prefs_en, usd, Default::default()).unwrap();
        let fmt_usd_acc =
            CurrencyFormatter::try_new_no_currency(prefs_en, usd, accounting()).unwrap();
        check(&fmt_usd, "12345.67", "12,345.67");
        check(&fmt_usd, "-12345.67", "-12,345.67");
        check(&fmt_usd_acc, "-12345.67", "(12,345.67)");
        check(&fmt_usd, "123", "123.00");

        // JPY: 0 decimal places
        let fmt_jpy =
            CurrencyFormatter::try_new_no_currency(prefs_en, jpy, Default::default()).unwrap();
        check(&fmt_jpy, "12345.67", "12,346");

        // BHD: 3 decimal places
        let fmt_bhd =
            CurrencyFormatter::try_new_no_currency(prefs_en, bhd, Default::default()).unwrap();
        check(&fmt_bhd, "12345.67", "12,345.670");

        // French locale EUR: 2 decimal places with French grouping
        let prefs_fr = locale!("fr-FR").into();
        let eur = currency!("EUR");
        let fmt_eur_fr =
            CurrencyFormatter::try_new_no_currency(prefs_fr, eur, Default::default()).unwrap();
        check(&fmt_eur_fr, "12345.67", "12\u{202f}345,67");

        // Arabic locale ar-EG EGP: 2 decimal places with Arabic-Indic digits, BiDi marks and accounting format
        let prefs_ar = locale!("ar-EG").into();
        let egp = currency!("EGP");
        let fmt_egp_ar =
            CurrencyFormatter::try_new_no_currency(prefs_ar, egp, Default::default()).unwrap();
        let fmt_egp_ar_acc =
            CurrencyFormatter::try_new_no_currency(prefs_ar, egp, accounting()).unwrap();
        check(&fmt_egp_ar, "12345.67", "١٢\u{66c}٣٤٥\u{66b}٦٧");
        check(
            &fmt_egp_ar_acc,
            "-12345.67",
            "\u{061c}-١٢\u{66c}٣٤٥\u{66b}٦٧",
        );
    }

    #[test]
    pub fn test_symbol_equal_to_iso_code() {
        // When a locale's CLDR currency symbol equals the 3-letter ISO code, datagen
        // emits a `CurrencySymbol::use_iso_code()` entry so runtime lookup does not
        // fall back to an ancestor locale's symbol.
        #[track_caller]
        fn check(
            locale_str: &str,
            currency_str: &str,
            expected_short: &str,
            expected_narrow: &str,
        ) {
            let prefs: CurrencyFormatterPreferences =
                locale_str.parse::<icu::locale::Locale>().unwrap().into();
            let currency = currency_str.parse().unwrap();
            let value = "12345.67".parse().unwrap();

            let fmt_short =
                CurrencyFormatter::try_new_symbol(prefs, currency, Default::default()).unwrap();
            assert_writeable_eq!(fmt_short.format_fixed_decimal(&value), expected_short);

            let fmt_narrow =
                CurrencyFormatter::try_new_symbol_narrow(prefs, currency, Default::default())
                    .unwrap();
            assert_writeable_eq!(fmt_narrow.format_fixed_decimal(&value), expected_narrow);
        }

        // `en-AU` uses "USD" as the standard symbol for USD, while `en-001` uses "US$".
        check("en-AU", "USD", "USD 12,345.67", "$12,345.67");

        // `pt-CV` uses "PTE" for PTE, while its parent `pt-PT` uses U+200B (no symbol).
        check("pt-CV", "PTE", "12,345$67 PTE", "12,345$67 PTE");

        // `es-AR` (via `es-419`) uses "EUR" as the standard symbol for EUR, while `es` uses "€".
        check("es-AR", "EUR", "EUR 12.345,67", "€ 12.345,67");

        // `fr-FR` uses "JPY" as the standard symbol for JPY, while root (`und`) uses "JP¥".
        check("fr-FR", "JPY", "12 346 JPY", "12 346 ¥");

        // `de-CH` uses "EUR" for EUR, while `de` uses "€".
        check("de-CH", "EUR", "EUR 12'345.67", "EUR 12'345.67");
    }

    #[test]
    pub fn test_own_pattern() {
        // `en-150` has the symbol after the number, but `EUR` has its own pattern there
        // (`pattern` in CLDR), with the symbol before it.
        let prefs = locale!("en-150").into();
        let eur = currency!("EUR");
        let usd = currency!("USD");
        let symbol = |prefs, currency| {
            CurrencyFormatter::try_new_symbol(prefs, currency, Default::default()).unwrap()
        };
        check(&symbol(prefs, eur), "1234.5", "€1,234.50");
        check(&symbol(prefs, eur), "-1234.5", "-€1,234.50");
        check(&symbol(prefs, usd), "1234.5", "1,234.50 US$");

        // A code has a space, as in the `alphaNextToNumber` patterns.
        let code = CurrencyFormatter::try_new_code(prefs, eur, Default::default()).unwrap();
        check(&code, "1234.5", "EUR 1,234.50");

        // Names have a pattern for names, so they don't use it.
        let name = CurrencyFormatter::try_new_name(prefs, eur).unwrap();
        check(&name, "1234.5", "1,234.50 euros");

        // It replaces the accounting pattern too, which has parentheses in `ca`.
        let ca = locale!("ca").into();
        let esp = CurrencyFormatter::try_new_symbol(ca, currency!("ESP"), accounting()).unwrap();
        check(&esp, "1234.5", "₧ 1.235");
        check(&esp, "-1234.5", "-₧ 1.235");
        let eur_in_ca = CurrencyFormatter::try_new_symbol(ca, eur, accounting()).unwrap();
        check(&eur_in_ca, "-1234.5", "(1.234,50 €)");

        // `TRY` has its own pattern in `tr`, but it is the same as the standard one, so the
        // accounting pattern stays.
        let tr = locale!("tr").into();
        let lira = CurrencyFormatter::try_new_symbol(tr, currency!("TRY"), accounting()).unwrap();
        check(&lira, "-1234.5", "(₺1.234,50)");

        // The children of `en-150` inherit it. In `en-AT`, it is `¤ #,##0.00`, which is also
        // the standard pattern.
        check(&symbol(locale!("en-DE").into(), eur), "1234.5", "€1.234,50");
        check(
            &symbol(locale!("en-AT").into(), eur),
            "1234.5",
            "€ 1.234,50",
        );

        // It is the same for all numbering systems.
        let arab = locale!("en-150-u-nu-arab").into();
        check(&symbol(arab, eur), "1234.5", "€١,٢٣٤.٥٠");
        check(&symbol(arab, usd), "1234.5", "١,٢٣٤.٥٠ US$");
    }

    #[test]
    pub fn test_cash() {
        /// Formats `value` in `en` with the standard and with the cash usage.
        #[track_caller]
        fn check_cash(currency: &str, value: &str, standard: &str, cash: &str) {
            let prefs = locale!("en").into();
            let currency = currency.parse().unwrap();
            let value = value.parse().unwrap();

            let fmt_standard =
                CurrencyFormatter::try_new_symbol(prefs, currency, Default::default()).unwrap();
            assert_writeable_eq!(fmt_standard.format_fixed_decimal(&value), standard);

            let fmt_cash =
                CurrencyFormatter::try_new_symbol(prefs, currency, CurrencyUsage::Cash.into())
                    .unwrap();
            assert_writeable_eq!(fmt_cash.format_fixed_decimal(&value), cash);
        }

        // CHF: cash amounts are multiples of 0.05.
        check_cash("CHF", "0.97", "CHF 0.97", "CHF 0.95");
        check_cash("CHF", "0.98", "CHF 0.98", "CHF 1.00");
        check_cash("CHF", "1234.56", "CHF 1,234.56", "CHF 1,234.55");

        // DKK and MRU: cash amounts are multiples of 0.50 and of 0.20, with both
        // fraction digits.
        check_cash("DKK", "12.34", "DKK 12.34", "DKK 12.50");
        check_cash("MRU", "12.34", "MRU 12.34", "MRU 12.40");

        // HUF has no fraction digits: cash amounts are multiples of 5.
        check_cash("HUF", "123", "HUF 123", "HUF 125");

        // SEK: cash amounts have no fraction digits.
        check_cash("SEK", "12.34", "SEK 12.34", "SEK 12");

        // USD has no cash values in CLDR, so the standard ones apply.
        check_cash("USD", "0.97", "$0.97", "$0.97");

        // The cash usage and the accounting sign are independent options.
        let options = CurrencyFormatterOptions {
            sign: CurrencySign::Accounting,
            usage: CurrencyUsage::Cash,
        };
        let fmt =
            CurrencyFormatter::try_new_symbol(locale!("en").into(), currency!("CHF"), options)
                .unwrap();
        check(&fmt, "-0.97", "(CHF 0.95)");
    }
}
