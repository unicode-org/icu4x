// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

mod fixtures;

use icu_locale::{LocaleCanonicalizer, LocaleExpander, TransformResult};
use icu_locale_core::{LanguageIdentifier, Locale};
use writeable::assert_writeable_eq;

#[test]
fn test_maximize() {
    let lc = LocaleExpander::new_extended();

    let testcases: Vec<fixtures::CanonicalizationTest> =
        serde_json::from_str(include_str!("fixtures/maximize.json"))
            .expect("Failed to read a fixture");

    for case in testcases {
        if let Some(true) = case.disabled {
            continue;
        }
        let mut locale: Locale = case.input.parse().unwrap();
        let unmodified = locale.clone();
        let result = lc.maximize(&mut locale.id);
        assert_writeable_eq!(locale, case.output, "{:?}", case);
        if result == TransformResult::Modified {
            assert_ne!(locale, unmodified, "{case:?}");
        } else {
            assert_eq!(locale, unmodified, "{case:?}");
        }
    }
}

#[test]
fn test_minimize() {
    let lc = LocaleExpander::new_extended();

    let testcases: Vec<fixtures::CanonicalizationTest> =
        serde_json::from_str(include_str!("fixtures/minimize.json"))
            .expect("Failed to read a fixture");

    for case in testcases {
        if let Some(true) = case.disabled {
            continue;
        }
        let mut locale: Locale = case.input.parse().unwrap();
        let unmodified = locale.clone();
        let result = lc.minimize(&mut locale.id);
        assert_writeable_eq!(locale, case.output, "{:?}", case);
        if result == TransformResult::Modified {
            assert_ne!(locale, unmodified, "{case:?}");
        } else {
            assert_eq!(locale, unmodified, "{case:?}");
        }
    }
}

#[test]
fn test_canonicalize() {
    let lc = LocaleCanonicalizer::new_extended();

    let testcases: Vec<fixtures::CanonicalizationTest> =
        serde_json::from_str(include_str!("fixtures/canonicalize.json"))
            .expect("Failed to read a fixture");

    for case in testcases {
        if let Some(true) = case.disabled {
            continue;
        }
        let mut locale: Locale = case.input.parse().expect("Unable to parse input");
        let unmodified = locale.clone();
        let result = lc.canonicalize(&mut locale);
        assert_writeable_eq!(locale, case.output, "{:?}", case);
        if result == TransformResult::Modified {
            assert_ne!(locale, unmodified, "{case:?}");
        } else {
            assert_eq!(locale, unmodified, "{case:?}");
        }
    }
}

/// Runs CLDR's likely subtags test data (`common/testData/localeIdentifiers/likelySubtags.txt`).
#[test]
fn test_cldr_likely_subtags() {
    // Inputs for which ICU4X deviates from CLDR:
    // * ICU4X does not maximize `und` (https://unicode-org.atlassian.net/browse/CLDR-14524)
    // * TODO(#8800): CLDR maximizes the und-R inputs through its `und` -> `en-Latn-US` mapping
    // * TODO(#8800): ICU4X maximizes the und-Latn-R inputs to en-Latn-R
    const KNOWN_DEVIATIONS: &[&str] = &[
        "und",
        "und-001",
        "und-150",
        "und-AG",
        "und-AI",
        "und-AQ",
        "und-AU",
        "und-BB",
        "und-BM",
        "und-BS",
        "und-BW",
        "und-BZ",
        "und-CA",
        "und-CK",
        "und-CX",
        "und-DG",
        "und-DM",
        "und-FJ",
        "und-FK",
        "und-FM",
        "und-GB",
        "und-GD",
        "und-GG",
        "und-GI",
        "und-GM",
        "und-GS",
        "und-GU",
        "und-GY",
        "und-IE",
        "und-IM",
        "und-IO",
        "und-JE",
        "und-JM",
        "und-KI",
        "und-KN",
        "und-KY",
        "und-LC",
        "und-LR",
        "und-MH",
        "und-MP",
        "und-MS",
        "und-MW",
        "und-NF",
        "und-NG",
        "und-NR",
        "und-NU",
        "und-NZ",
        "und-PN",
        "und-SB",
        "und-SG",
        "und-SH",
        "und-SL",
        "und-SX",
        "und-SZ",
        "und-TC",
        "und-TT",
        "und-UM",
        "und-VC",
        "und-VG",
        "und-VI",
        "und-ZA",
        "und-ZM",
        "und-Latn-419",
        "und-Latn-AD",
        "und-Latn-AL",
        "und-Latn-AO",
        "und-Latn-AR",
        "und-Latn-AS",
        "und-Latn-AT",
        "und-Latn-AW",
        "und-Latn-AX",
        "und-Latn-AZ",
        "und-Latn-BA",
        "und-Latn-BE",
        "und-Latn-BF",
        "und-Latn-BI",
        "und-Latn-BJ",
        "und-Latn-BL",
        "und-Latn-BN",
        "und-Latn-BO",
        "und-Latn-BQ",
        "und-Latn-BR",
        "und-Latn-CD",
        "und-Latn-CF",
        "und-Latn-CG",
        "und-Latn-CH",
        "und-Latn-CI",
        "und-Latn-CL",
        "und-Latn-CM",
        "und-Latn-CO",
        "und-Latn-CR",
        "und-Latn-CU",
        "und-Latn-CV",
        "und-Latn-CW",
        "und-Latn-CZ",
        "und-Latn-DE",
        "und-Latn-DJ",
        "und-Latn-DK",
        "und-Latn-DO",
        "und-Latn-EA",
        "und-Latn-EC",
        "und-Latn-EE",
        "und-Latn-ES",
        "und-Latn-FI",
        "und-Latn-FO",
        "und-Latn-FR",
        "und-Latn-GA",
        "und-Latn-GE",
        "und-Latn-GF",
        "und-Latn-GH",
        "und-Latn-GL",
        "und-Latn-GN",
        "und-Latn-GP",
        "und-Latn-GQ",
        "und-Latn-GT",
        "und-Latn-GW",
        "und-Latn-HN",
        "und-Latn-HR",
        "und-Latn-HT",
        "und-Latn-HU",
        "und-Latn-IC",
        "und-Latn-ID",
        "und-Latn-IS",
        "und-Latn-IT",
        "und-Latn-JP",
        "und-Latn-KE",
        "und-Latn-LI",
        "und-Latn-LS",
        "und-Latn-LT",
        "und-Latn-LU",
        "und-Latn-LV",
        "und-Latn-MC",
        "und-Latn-MD",
        "und-Latn-ME",
        "und-Latn-MF",
        "und-Latn-MG",
        "und-Latn-ML",
        "und-Latn-MQ",
        "und-Latn-MT",
        "und-Latn-MU",
        "und-Latn-MX",
        "und-Latn-MY",
        "und-Latn-MZ",
        "und-Latn-NA",
        "und-Latn-NC",
        "und-Latn-NE",
        "und-Latn-NI",
        "und-Latn-NL",
        "und-Latn-NO",
        "und-Latn-PA",
        "und-Latn-PE",
        "und-Latn-PF",
        "und-Latn-PG",
        "und-Latn-PH",
        "und-Latn-PL",
        "und-Latn-PM",
        "und-Latn-PR",
        "und-Latn-PT",
        "und-Latn-PW",
        "und-Latn-PY",
        "und-Latn-RE",
        "und-Latn-RO",
        "und-Latn-RS",
        "und-Latn-RW",
        "und-Latn-SC",
        "und-Latn-SE",
        "und-Latn-SI",
        "und-Latn-SK",
        "und-Latn-SM",
        "und-Latn-SN",
        "und-Latn-SO",
        "und-Latn-SR",
        "und-Latn-ST",
        "und-Latn-SV",
        "und-Latn-TG",
        "und-Latn-TK",
        "und-Latn-TL",
        "und-Latn-TM",
        "und-Latn-TO",
        "und-Latn-TR",
        "und-Latn-TV",
        "und-Latn-TZ",
        "und-Latn-UG",
        "und-Latn-UY",
        "und-Latn-UZ",
        "und-Latn-VA",
        "und-Latn-VE",
        "und-Latn-VN",
        "und-Latn-VU",
        "und-Latn-WF",
        "und-Latn-WS",
        "und-Latn-XK",
        "und-Latn-YT",
        "und-Latn-ZW",
    ];

    let lc = LocaleExpander::new_extended();

    let mut failures = Vec::new();

    for line in include_str!("data/likelySubtags.txt").lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        // Source ; AddLikely ; RemoveFavorScript ; RemoveFavorRegion
        // Empty fields are the same as the previous field.
        let mut fields = line.split(';').map(str::trim);
        let source = fields.next().unwrap();
        let add_likely = fields.next().filter(|f| !f.is_empty()).unwrap_or(source);
        let remove_favor_script = fields
            .next()
            .filter(|f| !f.is_empty())
            .unwrap_or(add_likely);
        let remove_favor_region = fields
            .next()
            .filter(|f| !f.is_empty())
            .unwrap_or(remove_favor_script);

        let is_known_deviation = KNOWN_DEVIATIONS.contains(&source);
        let source: LanguageIdentifier = source.parse().unwrap();

        for (op, expected, f) in [
            (
                "maximize",
                add_likely,
                LocaleExpander::maximize as fn(&LocaleExpander, &mut LanguageIdentifier) -> _,
            ),
            (
                "minimize_favor_script",
                remove_favor_script,
                LocaleExpander::minimize_favor_script,
            ),
            ("minimize", remove_favor_region, LocaleExpander::minimize),
        ] {
            // If the algorithm fails, ICU4X returns the input unmodified.
            let expected: LanguageIdentifier = if expected == "FAIL" {
                source.clone()
            } else {
                expected.parse().unwrap()
            };
            let mut actual = source.clone();
            let result = f(&lc, &mut actual);
            if (result == TransformResult::Modified) != (actual != source) {
                failures.push(format!("{op}({source}): wrong TransformResult {result:?}"));
            }
            if is_known_deviation {
                if actual == expected && op == "maximize" {
                    failures.push(format!("{source} is not a known deviation anymore"));
                }
            } else if actual != expected {
                failures.push(format!("{op}({source}): expected {expected}, got {actual}"));
            }
        }
    }

    assert!(
        failures.is_empty(),
        "{} failures:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
