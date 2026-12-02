// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#![cfg(all(feature = "unstable", feature = "compiled_data"))]

use core::ops::Range;
use icu_collator::options::{AlternateHandling, CaseLevel, CollatorOptions, Strength};
use icu_collator::preferences::{CollationCaseFirst, CollationNumericOrdering};
use icu_collator::search::{
    CollatorSearch, CollatorSearchBorrowed, ElementComparison, SearchOptions,
};
use icu_collator::{Collator, CollatorBorrowed, CollatorPreferences};
use icu_locale_core::{Locale, locale};
use icu_properties::provider::PropertyEnumGraphemeClusterBreakV1;
use icu_provider::prelude::*;

struct ParityCase<'a> {
    name: &'a str,
    locale: &'a str,
    strength: Strength,
    asymmetric: bool,
    needle: &'a str,
    haystack: &'a str,
    expected_utf16: &'a [(usize, usize)],
}

fn parity_cases() -> &'static [ParityCase<'static>] {
    &[
        // 1. Blink \0 bridging & exterior \0 trimming
        ParityCase {
            name: "\"substr\" in \" sub\\0\\0string \" -> (1, 8)",
            locale: "und",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "substr",
            haystack: " sub\0\0string ",
            expected_utf16: &[(1, 8)],
        },
        ParityCase {
            name: "Exterior \\0 trimmed in \"foo \\0\\0foo\" -> [(0,3), (6,3)]",
            locale: "und",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "foo",
            haystack: "foo \0\0foo",
            expected_utf16: &[(0, 3), (6, 3)],
        },
        ParityCase {
            name: "Trailing \\0 trimmed in \"\\0\\0foo\\0\\0\" -> [(2,3)]",
            locale: "und",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "foo",
            haystack: "\0\0foo\0\0",
            expected_utf16: &[(2, 3)],
        },
        // 2. German ß <-> ss & expansion boundary guards
        ParityCase {
            name: "\"Strasse\" in \"xStraße\" -> (1, 6)",
            locale: "und",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "Strasse",
            haystack: "xStraße",
            expected_utf16: &[(1, 6)],
        },
        ParityCase {
            name: "\"Straße\" in \"Strasse\" -> (0, 7)",
            locale: "und",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "Straße",
            haystack: "Strasse",
            expected_utf16: &[(0, 7)],
        },
        ParityCase {
            name: "Prefix \"STRASS\" on \"Straße\" -> (0, 5)",
            locale: "und",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "STRASS",
            haystack: "Straße",
            expected_utf16: &[(0, 5)],
        },
        ParityCase {
            name: "Expansion guard: \"s\" in \"Straße\" matches ONLY 'S' (0,1), rejects 'ß'",
            locale: "und",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "s",
            haystack: "Straße",
            expected_utf16: &[(0, 1)],
        },
        ParityCase {
            name: "Expansion guard: \"s\" in \"traße\" -> None",
            locale: "und",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "s",
            haystack: "traße",
            expected_utf16: &[],
        },
        ParityCase {
            name: "Expansion guard: \"STRAS\" in \"Straße\" -> None",
            locale: "und",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "STRAS",
            haystack: "Straße",
            expected_utf16: &[],
        },
        ParityCase {
            name: "Expansion guard: \"ma\" in de \"Männer\" -> None",
            locale: "de",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "ma",
            haystack: "Männer",
            expected_utf16: &[],
        },
        ParityCase {
            name: "German umlaut expansion: \"mae\" in de \"Männer\" -> (0, 2)",
            locale: "de",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "mae",
            haystack: "Männer",
            expected_utf16: &[(0, 2)],
        },
        // 3. NFC <-> NFD & trailing combining marks
        ParityCase {
            name: "Primary: \"e\" in \"e\\u{0301}x\" -> (0, 2)",
            locale: "und",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "e",
            haystack: "e\u{0301}x",
            expected_utf16: &[(0, 2)],
        },
        ParityCase {
            name: "Tertiary: \"e\\u{0301}\" in \"\\u{00e9}\" -> (0, 1)",
            locale: "und",
            strength: Strength::Tertiary,
            asymmetric: false,
            needle: "e\u{0301}",
            haystack: "\u{00e9}",
            expected_utf16: &[(0, 1)],
        },
        ParityCase {
            name: "Tertiary: \"\\u{00e9}\" in \"e\\u{0301}\" -> (0, 2)",
            locale: "und",
            strength: Strength::Tertiary,
            asymmetric: false,
            needle: "\u{00e9}",
            haystack: "e\u{0301}",
            expected_utf16: &[(0, 2)],
        },
        ParityCase {
            name: "Tertiary: \"e\" in \"e\\u{0301}\" -> None",
            locale: "und",
            strength: Strength::Tertiary,
            asymmetric: false,
            needle: "e",
            haystack: "e\u{0301}",
            expected_utf16: &[],
        },
        ParityCase {
            name: "Tertiary: \"e\" in \"\\u{00e9}\" -> None",
            locale: "und",
            strength: Strength::Tertiary,
            asymmetric: false,
            needle: "e",
            haystack: "\u{00e9}",
            expected_utf16: &[],
        },
        // 4. Locale tailoring (da, sv)
        ParityCase {
            name: "da: \"a\" in \"å\" -> None",
            locale: "da",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "a",
            haystack: "å",
            expected_utf16: &[],
        },
        ParityCase {
            name: "da: \"aa\" in \"å\" -> (0, 1)",
            locale: "da",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "aa",
            haystack: "å",
            expected_utf16: &[(0, 1)],
        },
        ParityCase {
            name: "da: \"a\" in \"aa\" -> None",
            locale: "da",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "a",
            haystack: "aa",
            expected_utf16: &[],
        },
        ParityCase {
            name: "da: \"a\" in \"aaa\" -> (2, 1)",
            locale: "da",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "a",
            haystack: "aaa",
            expected_utf16: &[(2, 1)],
        },
        ParityCase {
            name: "sv: \"ö\" in stacked \"o\\u{0323}\\u{0308}\" -> (0, 3)",
            locale: "sv",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "ö",
            haystack: "o\u{0323}\u{0308}",
            expected_utf16: &[(0, 3)],
        },
        ParityCase {
            name: "sv: \"ö\" in NFC stacked \"ọ\\u{0308}\" -> (0, 2)",
            locale: "sv",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "ö",
            haystack: "\u{1ECD}\u{0308}",
            expected_utf16: &[(0, 2)],
        },
        ParityCase {
            name: "sv: \"o\" in stacked \"o\\u{0323}\\u{0308}\" -> None",
            locale: "sv",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "o",
            haystack: "o\u{0323}\u{0308}",
            expected_utf16: &[],
        },
        ParityCase {
            name: "sv: \"o\" in NFC stacked \"ọ\\u{0308}\" -> None",
            locale: "sv",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "o",
            haystack: "\u{1ECD}\u{0308}",
            expected_utf16: &[],
        },
        // 5. Russian е == ё while и != й
        ParityCase {
            name: "\"мумие\" in \"мумиё\" -> (0, 5)",
            locale: "ru",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "мумие",
            haystack: "мумиё",
            expected_utf16: &[(0, 5)],
        },
        ParityCase {
            name: "\"зайка\" in \"заика\" -> None",
            locale: "ru",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "зайка",
            haystack: "заика",
            expected_utf16: &[],
        },
        ParityCase {
            name: "\"заика\" in decomposed \"заи\\u{0306}ка\" -> None",
            locale: "ru",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "заика",
            haystack: "заи\u{0306}ка",
            expected_utf16: &[],
        },
        ParityCase {
            name: "\"зайка\" in decomposed \"заи\\u{0306}ка\" -> (0, 6)",
            locale: "ru",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "зайка",
            haystack: "заи\u{0306}ка",
            expected_utf16: &[(0, 6)],
        },
        // 6. Zero-length ignorable pattern rejection
        ParityCase {
            name: "Empty pattern \"\" -> None",
            locale: "und",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "",
            haystack: "hello",
            expected_utf16: &[],
        },
        ParityCase {
            name: "Control \"\\u{0080}\" -> None",
            locale: "und",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "\u{0080}",
            haystack: "hello",
            expected_utf16: &[],
        },
        ParityCase {
            name: "Arabic Fatha \"\\u{064E}\" at Primary -> None",
            locale: "und",
            strength: Strength::Primary,
            asymmetric: false,
            needle: "\u{064E}",
            haystack: "مرحبا",
            expected_utf16: &[],
        },
        // 7. Asymmetric wildcard search (UTS #10 §8.2)
        ParityCase {
            name: "\"resume\" in \"résumé\" -> (0, 6)",
            locale: "und",
            strength: Strength::Tertiary,
            asymmetric: true,
            needle: "resume",
            haystack: "résumé",
            expected_utf16: &[(0, 6)],
        },
        ParityCase {
            name: "\"résumé\" in \"resume\" -> None",
            locale: "und",
            strength: Strength::Tertiary,
            asymmetric: true,
            needle: "résumé",
            haystack: "resume",
            expected_utf16: &[],
        },
        ParityCase {
            name: "\"résumé\" in \"rèsümé\" -> None",
            locale: "und",
            strength: Strength::Tertiary,
            asymmetric: true,
            needle: "résumé",
            haystack: "rèsümé",
            expected_utf16: &[],
        },
        ParityCase {
            name: "\"Resume\" in \"Résumé\" -> (0, 6)",
            locale: "und",
            strength: Strength::Tertiary,
            asymmetric: true,
            needle: "Resume",
            haystack: "Résumé",
            expected_utf16: &[(0, 6)],
        },
        ParityCase {
            name: "\"Resume\" in \"resume\" -> None",
            locale: "und",
            strength: Strength::Tertiary,
            asymmetric: true,
            needle: "Resume",
            haystack: "resume",
            expected_utf16: &[],
        },
    ]
}

fn byte_range_to_utf16(haystack: &str, r: Range<usize>) -> (usize, usize) {
    let start = haystack[..r.start].encode_utf16().count();
    let len = haystack[r].encode_utf16().count();
    (start, len)
}

#[test]
fn test_browser_uca_parity_suite() {
    for tc in parity_cases() {
        let loc: Locale = tc.locale.parse().unwrap();
        let mut collator_opts = CollatorOptions::default();
        collator_opts.strength = Some(tc.strength);
        let mut search_opts = SearchOptions::default();
        search_opts.comparison = if tc.asymmetric {
            ElementComparison::PatternBaseWeightIsWildcard
        } else {
            ElementComparison::Standard
        };

        let searcher = CollatorSearch::try_new(loc.into(), collator_opts, search_opts).unwrap();

        let needle_u16: Vec<u16> = tc.needle.encode_utf16().collect();
        let haystack_u16: Vec<u16> = tc.haystack.encode_utf16().collect();

        let m_str = searcher.matcher(tc.needle);
        let m_utf8 = searcher.matcher_utf8(tc.needle.as_bytes());
        let m_u16 = searcher.matcher_utf16(&needle_u16);

        let hits_str: Vec<_> = m_str
            .find_iter(tc.haystack)
            .map(|r| byte_range_to_utf16(tc.haystack, r))
            .collect();
        let hits_utf8: Vec<_> = m_utf8
            .find_utf8_iter(tc.haystack.as_bytes())
            .map(|r| byte_range_to_utf16(tc.haystack, r))
            .collect();
        let hits_u16: Vec<_> = m_u16
            .find_utf16_iter(&haystack_u16)
            .map(|r| (r.start, r.end - r.start))
            .collect();
        // Cross-encoding: matcher compiled from UTF-16 searching &str, and vice versa
        let hits_cross: Vec<_> = m_u16
            .find_iter(tc.haystack)
            .map(|r| byte_range_to_utf16(tc.haystack, r))
            .collect();

        assert_eq!(hits_str, tc.expected_utf16, "str: {}", tc.name);
        assert_eq!(hits_utf8, tc.expected_utf16, "utf8: {}", tc.name);
        assert_eq!(hits_u16, tc.expected_utf16, "utf16: {}", tc.name);
        assert_eq!(hits_cross, tc.expected_utf16, "cross: {}", tc.name);

        let first_str = m_str
            .find(tc.haystack)
            .map(|r| byte_range_to_utf16(tc.haystack, r));
        let first_u16 = m_u16
            .find_utf16(&haystack_u16)
            .map(|r| (r.start, r.end - r.start));
        assert_eq!(
            first_str,
            tc.expected_utf16.first().copied(),
            "find str: {}",
            tc.name
        );
        assert_eq!(
            first_u16,
            tc.expected_utf16.first().copied(),
            "find u16: {}",
            tc.name
        );
    }
}

#[test]
fn test_overlap_modes() {
    let mut collator_opts = CollatorOptions::default();
    collator_opts.strength = Some(Strength::Primary);

    let mut no_overlap = SearchOptions::default();
    no_overlap.overlap = false;
    let mut with_overlap = SearchOptions::default();
    with_overlap.overlap = true;

    let s_no = CollatorSearch::try_new(locale!("en").into(), collator_opts, no_overlap).unwrap();
    let s_yes = CollatorSearch::try_new(locale!("en").into(), collator_opts, with_overlap).unwrap();

    assert_eq!(
        s_no.matcher("aba").find_iter("ababa").collect::<Vec<_>>(),
        vec![0..3]
    );
    assert_eq!(
        s_yes.matcher("aba").find_iter("ababa").collect::<Vec<_>>(),
        vec![0..3, 2..5]
    );

    assert_eq!(
        s_yes.matcher("s").find_iter("Straße").collect::<Vec<_>>(),
        vec![0..1]
    );
    assert_eq!(
        s_no.matcher("ss").find_iter("ssstraße").collect::<Vec<_>>(),
        vec![0..2, 6..8]
    );
    assert_eq!(
        s_yes
            .matcher("ss")
            .find_iter("ssstraße")
            .collect::<Vec<_>>(),
        vec![0..2, 1..3, 6..8]
    );
}

#[test]
fn test_case_level_and_case_first() {
    // Primary + CaseLevel::Off vs CaseLevel::On
    let mut opts_off = CollatorOptions::default();
    opts_off.strength = Some(Strength::Primary);
    opts_off.case_level = Some(CaseLevel::Off);
    let s_off =
        CollatorSearch::try_new(locale!("en").into(), opts_off, SearchOptions::default()).unwrap();
    assert_eq!(
        s_off.matcher("e").find_iter("e E é É").collect::<Vec<_>>(),
        vec![0..1, 2..3, 4..6, 7..9]
    );

    let mut opts_on = CollatorOptions::default();
    opts_on.strength = Some(Strength::Primary);
    opts_on.case_level = Some(CaseLevel::On);
    let s_on =
        CollatorSearch::try_new(locale!("en").into(), opts_on, SearchOptions::default()).unwrap();
    assert_eq!(
        s_on.matcher("e").find_iter("e E é É").collect::<Vec<_>>(),
        vec![0..1, 4..6]
    );
    assert_eq!(
        s_on.matcher("E").find_iter("e E é É").collect::<Vec<_>>(),
        vec![2..3, 7..9]
    );

    // Secondary + CaseLevel::On distinguishes case while keeping base+accent separate
    let mut opts_sec_case = CollatorOptions::default();
    opts_sec_case.strength = Some(Strength::Secondary);
    opts_sec_case.case_level = Some(CaseLevel::On);
    let s_sec = CollatorSearch::try_new(
        locale!("en").into(),
        opts_sec_case,
        SearchOptions::default(),
    )
    .unwrap();
    assert_eq!(
        s_sec.matcher("e").find_iter("e E é É").collect::<Vec<_>>(),
        vec![0..1]
    );
    assert_eq!(
        s_sec.matcher("E").find_iter("e E é É").collect::<Vec<_>>(),
        vec![2..3]
    );

    // CaseFirst::Upper + Tertiary + PatternBaseWeightIsWildcard
    let mut prefs: CollatorPreferences = locale!("en").into();
    prefs.case_first = Some(CollationCaseFirst::Upper);
    let mut opts_tert = CollatorOptions::default();
    opts_tert.strength = Some(Strength::Tertiary);
    let mut asym = SearchOptions::default();
    asym.comparison = ElementComparison::PatternBaseWeightIsWildcard;
    let s_upper = CollatorSearch::try_new(prefs, opts_tert, asym).unwrap();
    assert_eq!(s_upper.matcher("Resume").find("Résumé"), Some(0..8));
    assert_eq!(s_upper.matcher("Resume").find("resume"), None);
}

#[test]
fn test_shifted_quaternary_and_identical() {
    // Primary + Shifted ignores punctuation; Quaternary + Shifted distinguishes it.
    let mut opts_pri_shifted = CollatorOptions::default();
    opts_pri_shifted.strength = Some(Strength::Primary);
    opts_pri_shifted.alternate_handling = Some(AlternateHandling::Shifted);
    let s_pri = CollatorSearch::try_new(
        locale!("en").into(),
        opts_pri_shifted,
        SearchOptions::default(),
    )
    .unwrap();
    assert_eq!(s_pri.matcher("foobar").find("x foo, bar y"), Some(2..10));
    assert_eq!(s_pri.matcher(",").find("foo, bar"), None);

    let mut opts_quat_shifted = opts_pri_shifted;
    opts_quat_shifted.strength = Some(Strength::Quaternary);
    let s_quat = CollatorSearch::try_new(
        locale!("en").into(),
        opts_quat_shifted,
        SearchOptions::default(),
    )
    .unwrap();
    assert_eq!(s_quat.matcher("foobar").find("x foo, bar y"), None);
    assert_eq!(s_quat.matcher("foo, bar").find("x foo, bar y"), Some(2..10));
    assert_eq!(s_quat.matcher(",").find("foo, bar"), Some(3..4));

    // Quaternary distinguishes Hiragana vs Katakana in `ja`; Tertiary does not.
    let mut opts_ja_tert = CollatorOptions::default();
    opts_ja_tert.strength = Some(Strength::Tertiary);
    let ja_tert = Collator::try_new(locale!("ja").into(), opts_ja_tert).unwrap();
    let s_ja_tert = CollatorSearchBorrowed::from_collator(ja_tert, SearchOptions::default());
    assert_eq!(s_ja_tert.matcher("あ").find("ア"), Some(0..3));
    assert_eq!(s_ja_tert.matcher("ア").find("ｱ"), Some(0..3));

    let mut opts_ja_quat = CollatorOptions::default();
    opts_ja_quat.strength = Some(Strength::Quaternary);
    let ja_quat = Collator::try_new(locale!("ja").into(), opts_ja_quat).unwrap();
    let s_ja_quat = CollatorSearchBorrowed::from_collator(ja_quat, SearchOptions::default());
    assert_eq!(s_ja_quat.matcher("あ").find("ア"), None);
    assert_eq!(s_ja_quat.matcher("ア").find("ｱ"), Some(0..3));

    // Identical distinguishes full-width vs half-width Katakana while preserving NFD equivalence.
    let mut opts_ident = CollatorOptions::default();
    opts_ident.strength = Some(Strength::Identical);
    let ja_ident = Collator::try_new(locale!("ja").into(), opts_ident).unwrap();
    let s_ident = CollatorSearchBorrowed::from_collator(ja_ident, SearchOptions::default());
    assert_eq!(s_ident.matcher("ア").find("ｱア"), Some(3..6));
    assert_eq!(s_ident.matcher("\u{00e9}").find("xe\u{0301}y"), Some(1..4));
    assert_eq!(s_ident.matcher("foo").find("\0\0foo\0\0"), Some(2..5));
    assert_eq!(s_ident.matcher("foo\0").find("\0\0foo\0\0"), None);
}

#[test]
fn test_long_pattern_beyond_150_ces() {
    let mut opts = CollatorOptions::default();
    opts.strength = Some(Strength::Primary);
    let searcher =
        CollatorSearch::try_new(locale!("en").into(), opts, SearchOptions::default()).unwrap();

    // >200 characters / CEs, exceeding the old 128-element fixed ring buffer.
    let pattern = "e\u{0301}a".repeat(90); // 180 code points, 270 UTF-8 bytes
    let expected_hay = "éa".repeat(90);
    let haystack = format!("prefix {} suffix", expected_hay);
    let start = "prefix ".len();
    let end = start + expected_hay.len();
    assert_eq!(searcher.matcher(&pattern).find(&haystack), Some(start..end));
}

#[test]
fn test_ill_formed_utf8_and_utf16() {
    let mut opts = CollatorOptions::default();
    opts.strength = Some(Strength::Primary);
    let searcher =
        CollatorSearch::try_new(locale!("en").into(), opts, SearchOptions::default()).unwrap();

    // Unpaired UTF-8 sequences bridged/skipped cleanly around valid text.
    let hay_utf8 = b"\xF0\x9Ffoo\x80\x80bar";
    assert_eq!(searcher.matcher("FOO").find_utf8(hay_utf8), Some(2..5));
    assert_eq!(searcher.matcher("BAR").find_utf8(hay_utf8), Some(7..10));
    assert_eq!(
        searcher
            .matcher("\u{FFFD}")
            .find_utf8_iter(hay_utf8)
            .collect::<Vec<_>>(),
        vec![0..2, 5..6, 6..7]
    );

    // Unpaired UTF-16 surrogate (0xD800) maps to U+FFFD cleanly and does not merge into neighbor.
    let hay_utf16: &[u16] = &[0x0041, 0xD800, b'f' as u16, b'o' as u16, b'o' as u16];
    assert_eq!(searcher.matcher("FOO").find_utf16(hay_utf16), Some(2..5));
    assert_eq!(
        searcher.matcher("\u{FFFD}").find_utf16(hay_utf16),
        Some(1..2)
    );

    let pat_utf16: &[u16] = &[0xD800];
    assert_eq!(
        searcher.matcher_utf16(pat_utf16).find("\u{FFFD}x"),
        Some(0..3)
    );
}

#[cfg(feature = "latin1")]
#[test]
fn test_latin1_search() {
    let mut opts = CollatorOptions::default();
    opts.strength = Some(Strength::Primary);
    let searcher =
        CollatorSearch::try_new(locale!("de").into(), opts, SearchOptions::default()).unwrap();

    // "Männer" in Latin-1: 'ä' = 0xE4
    let latin1 = b"Die M\xE4nner";
    assert_eq!(searcher.matcher("maenner").find_latin1(latin1), Some(4..10));
    assert_eq!(searcher.matcher_latin1(b"m\xE4").find("Männer"), Some(0..3));
    assert_eq!(searcher.matcher_latin1(b"m\xE4").find("Ma"), None);
    assert_eq!(
        searcher.matcher_latin1(b"m\xE4").find("Maenner"),
        Some(0..3)
    );
}

#[test]
fn test_indic_midcluster_and_hangul_nfd_parity() {
    let mut opts = CollatorOptions::default();
    opts.strength = Some(Strength::Primary);
    let searcher =
        CollatorSearch::try_new(locale!("und").into(), opts, SearchOptions::default()).unwrap();

    // Devanagari KA + II (`की`): II is SpacingMark with its own primary weight and NFD boundary.
    assert_eq!(searcher.matcher("क").find("की"), Some(0..3));

    // Hangul NFC vs NFD equivalence: "가" == "\u{1100}\u{1161}", neither matches prefix of "각".
    assert_eq!(searcher.matcher("가").find("\u{1100}\u{1161}"), Some(0..6));
    assert_eq!(searcher.matcher("\u{1100}\u{1161}").find("가"), Some(0..3));
    assert_eq!(searcher.matcher("가").find("각"), None);
    assert_eq!(
        searcher.matcher("가").find("\u{1100}\u{1161}\u{11A8}"),
        None
    );
    assert_eq!(searcher.matcher("\u{1100}").find("\u{1100}\u{1161}"), None);
}

#[test]
fn test_minimal_search_provider_isolation_and_custom_collator() {
    struct SearchOnlyTestingProvider;

    #[allow(unused_imports)]
    const _: () = {
        use icu_collator_data::*;
        pub mod icu {
            pub use icu_collator as collator;
            pub use icu_collections as collections;
            pub use icu_normalizer as normalizer;
        }
        make_provider!(SearchOnlyTestingProvider);
        impl_collation_root_v2!(SearchOnlyTestingProvider);
        impl_collation_search_v1!(SearchOnlyTestingProvider);
        impl_collation_diacritics_v1!(SearchOnlyTestingProvider);
        impl_collation_jamo_v1!(SearchOnlyTestingProvider);
        impl_collation_special_primaries_v1!(SearchOnlyTestingProvider);

        icu_normalizer_data::impl_normalizer_nfd_data_v1!(SearchOnlyTestingProvider);
        icu_normalizer_data::impl_normalizer_nfd_tables_v1!(SearchOnlyTestingProvider);
    };

    impl DataProvider<PropertyEnumGraphemeClusterBreakV1> for SearchOnlyTestingProvider {
        fn load(
            &self,
            req: DataRequest,
        ) -> Result<DataResponse<PropertyEnumGraphemeClusterBreakV1>, DataError> {
            DataProvider::<PropertyEnumGraphemeClusterBreakV1>::load(
                &icu_properties::provider::Baked,
                req,
            )
        }
    }

    let mut opts = CollatorOptions::default();
    opts.strength = Some(Strength::Primary);
    let owned = CollatorSearch::try_new_unstable(
        &SearchOnlyTestingProvider,
        locale!("de").into(),
        opts,
        SearchOptions::default(),
    )
    .unwrap();
    let borrowed = owned.as_borrowed();
    assert_eq!(borrowed.matcher("mae").find("Männer"), Some(0..3));

    // Custom collator wrapper (static_to_owned + numeric ordering + es-u-co-trad contraction).
    let mut es_prefs: CollatorPreferences = locale!("es-u-co-trad").into();
    es_prefs.numeric_ordering = Some(CollationNumericOrdering::True);
    let es_col: CollatorBorrowed<'static> = Collator::try_new(es_prefs, opts).unwrap();
    let es_searcher =
        CollatorSearchBorrowed::from_collator(es_col, SearchOptions::default()).static_to_owned();
    assert_eq!(
        es_searcher.as_borrowed().matcher("10").find("item 010"),
        Some(5..8)
    );
    // Spanish traditional "ch" contracts so "c" does not match the prefix of "ch" in "coche".
    assert_eq!(
        es_searcher
            .as_borrowed()
            .matcher("c")
            .find_iter("coche")
            .collect::<Vec<_>>(),
        vec![0..1]
    );
}
