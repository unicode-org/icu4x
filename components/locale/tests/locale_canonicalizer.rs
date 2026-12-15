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
    const KNOWN_DEVIATIONS: &[&str] = &[
        "und", "und-001", "und-150", "und-AG", "und-AI", "und-AQ", "und-AU", "und-BB", "und-BM",
        "und-BS", "und-BW", "und-BZ", "und-CA", "und-CK", "und-CX", "und-DG", "und-DM", "und-FJ",
        "und-FK", "und-FM", "und-GB", "und-GD", "und-GG", "und-GI", "und-GM", "und-GS", "und-GU",
        "und-GY", "und-IE", "und-IM", "und-IO", "und-JE", "und-JM", "und-KI", "und-KN", "und-KY",
        "und-LC", "und-LR", "und-MH", "und-MP", "und-MS", "und-MW", "und-NF", "und-NG", "und-NR",
        "und-NU", "und-NZ", "und-PN", "und-SB", "und-SG", "und-SH", "und-SL", "und-SX", "und-SZ",
        "und-TC", "und-TT", "und-UM", "und-VC", "und-VG", "und-VI", "und-ZA", "und-ZM",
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
