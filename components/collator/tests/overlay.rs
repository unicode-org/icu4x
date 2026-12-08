// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#![cfg(all(feature = "unstable", feature = "compiled_data"))]

use icu_collator::Collator;
use icu_collator::options::{CollatorOptions, Strength};
use icu_collator::provider::*;
use icu_collections::char16trie::Char16TrieBuilder;
use icu_collections::codepointtrie::{
    CodePointTrie, CodePointTrieBuilder, SmallCodePointTrie, TrieType, TypedCodePointTrie,
};
use icu_locale_core::locale;
use icu_normalizer::provider::{NormalizerNfdDataV1, NormalizerNfdTablesV1};
use icu_provider::prelude::*;
use zerovec::ZeroVec;

const FALLBACK: u32 = 0xC0;
const A: u32 = 0x20000505;
const B: u32 = 0x30000505;
const C: u32 = 0x40000505;
const CE_A: u64 = 0x2000000005000500;
const CE_B: u64 = 0x3000000005000500;

fn data(
    mappings: &[(char, u32)],
    ces: &[u64],
    ce32s: &[u32],
    contexts: &[u16],
) -> CollationData<'static> {
    let mut trie = CodePointTrieBuilder::new(FALLBACK, FALLBACK, TrieType::Small);
    for &(c, value) in mappings {
        trie.set_value(c as u32, value);
    }
    CollationData::new_unstable(
        SmallCodePointTrie::try_from(trie.build()).unwrap(),
        ZeroVec::alloc_from_slice(ces),
        ZeroVec::alloc_from_slice(ce32s),
        ZeroVec::alloc_from_slice(contexts),
    )
}

fn context(default: u32, entries: &[(&[u16], u32)]) -> Vec<u16> {
    let mut builder = Char16TrieBuilder::new();
    for &(key, value) in entries {
        builder.insert(key, value as i32);
    }
    let mut result = vec![(default >> 16) as u16, default as u16];
    result.extend(builder.build().data.iter());
    result
}

struct Provider(DataPayload<CollationTailoringV2>);

macro_rules! baked_impl {
    ($baked:path, $($marker:ty),+) => {
        $(
            impl DataProvider<$marker> for Provider {
                fn load(&self, req: DataRequest) -> Result<DataResponse<$marker>, DataError> {
                    $baked.load(req)
                }
            }
        )+
    };
}

baked_impl!(
    Baked,
    CollationRootV2,
    CollationDiacriticsV1,
    CollationJamoV1,
    CollationMetadataV1,
    CollationReorderingV1,
    CollationSpecialPrimariesV1
);
baked_impl!(
    icu_normalizer::provider::Baked,
    NormalizerNfdDataV1,
    NormalizerNfdTablesV1
);

impl DataProvider<CollationTailoringV2> for Provider {
    fn load(&self, _: DataRequest) -> Result<DataResponse<CollationTailoringV2>, DataError> {
        Ok(DataResponse {
            metadata: Default::default(),
            payload: self.0.clone(),
        })
    }
}

fn collator(
    data: CollationData<'static>,
    strength: Strength,
    mut prefs: icu_collator::CollatorPreferences,
    numeric: bool,
) -> Collator {
    let mut options = CollatorOptions::default();
    options.strength = Some(strength);
    if numeric {
        prefs.numeric_ordering = Some(icu_collator::preferences::CollationNumericOrdering::True);
    }
    Collator::try_new_unstable(&Provider(DataPayload::from_owned(data)), prefs, options).unwrap()
}

fn assert_equivalent(
    actual: &CollationData<'static>,
    expected: &CollationData<'static>,
    inputs: &[&str],
    locale: icu_locale_core::Locale,
) {
    for numeric in [false, true] {
        for strength in [
            Strength::Primary,
            Strength::Secondary,
            Strength::Tertiary,
            Strength::Quaternary,
            Strength::Identical,
        ] {
            let actual = collator(actual.clone(), strength, (&locale).into(), numeric);
            let expected = collator(expected.clone(), strength, (&locale).into(), numeric);
            let actual = actual.as_borrowed();
            let expected = expected.as_borrowed();
            for &left in inputs {
                let mut actual_key = Vec::new();
                let mut expected_key = Vec::new();
                actual.write_sort_key_to(left, &mut actual_key).unwrap();
                expected.write_sort_key_to(left, &mut expected_key).unwrap();
                assert_eq!(actual_key, expected_key, "{left:?}");
                let left16: Vec<_> = left.encode_utf16().collect();
                actual_key.clear();
                expected_key.clear();
                actual
                    .write_sort_key_utf16_to(&left16, &mut actual_key)
                    .unwrap();
                expected
                    .write_sort_key_utf16_to(&left16, &mut expected_key)
                    .unwrap();
                assert_eq!(actual_key, expected_key, "{left:?}");
                for &right in inputs {
                    assert_eq!(
                        actual.compare(left, right),
                        expected.compare(left, right),
                        "{left:?} / {right:?}"
                    );
                    let left16: Vec<_> = left.encode_utf16().collect();
                    let right16: Vec<_> = right.encode_utf16().collect();
                    assert_eq!(
                        actual.compare_utf16(&left16, &right16),
                        expected.compare_utf16(&left16, &right16),
                        "{left:?} / {right:?}"
                    );
                }
            }
            for input in [&[0xD800][..], &[0xDC00], &[0xD800, 0x61]] {
                let mut actual_key = Vec::new();
                let mut expected_key = Vec::new();
                actual
                    .write_sort_key_utf16_to(input, &mut actual_key)
                    .unwrap();
                expected
                    .write_sort_key_utf16_to(input, &mut expected_key)
                    .unwrap();
                assert_eq!(actual_key, expected_key);
            }
        }
    }
}

#[test]
fn independently_indexed_arrays_and_chained_deltas() {
    // Both layers use index zero, but it refers to different arrays.
    let base_contexts = context(A, &[(&[b'h' as u16], 0x1C6)]);
    let base = data(
        &[
            ('a', A),
            ('b', B),
            ('c', C),
            ('x', 0xC9),
            ('e', 0x2C5),
            ('1', 0x41CA),
            ('o', 0x40CE),
        ],
        &[CE_B, CE_A, 0x5000000000000064],
        &[A, B, A],
        &base_contexts,
    );
    let delta_contexts = context(B, &[(&[0xDE00, 0xD83D], 0x1C6)]);
    let delta = data(
        &[('a', 0x1C6), ('p', 0xC8), ('d', 0x1C5)],
        &[CE_A],
        &[C],
        &delta_contexts,
    );
    let overlay = base.try_overlay_unstable(&delta).unwrap();
    let mut expected_contexts = base_contexts.clone();
    let prefix_index = expected_contexts.len() as u32;
    // In the independently assembled expected data, the delta CE is at index 3.
    expected_contexts.extend(context(B, &[(&[0xDE00, 0xD83D], 0x61C6)]));
    let expected = data(
        &[
            ('a', 0x61C6),
            ('b', B),
            ('c', C),
            ('x', 0xC9),
            ('e', 0x2C5),
            ('1', 0x41CA),
            ('o', 0x40CE),
            ('p', (prefix_index << 13) | 0xC8),
            ('d', 0x61C5),
        ],
        &[CE_B, CE_A, 0x5000000000000064, CE_A],
        &[A, B, A, C],
        &expected_contexts,
    );
    assert_equivalent(
        &overlay,
        &expected,
        &[
            "",
            "a",
            "b",
            "c",
            "d",
            "e",
            "x",
            "xh",
            "xxh",
            "p",
            "\u{1F600}p",
            "o",
            "oo",
            "1",
            "11",
            "2",
            "12",
            "a\u{0308}",
            "\u{FFFD}",
            "\u{10000}",
        ],
        locale!("sv"),
    );

    let next = data(&[('b', C)], &[], &[], &[]);
    let chained = overlay.try_overlay_unstable(&next).unwrap();
    let mut expected = expected;
    let mut trie = CodePointTrieBuilder::new(FALLBACK, FALLBACK, TrieType::Small);
    for range in expected.trie.as_untyped_ref().iter_ranges() {
        if range.value != FALLBACK {
            trie.set_range_value(range.range, range.value);
        }
    }
    trie.set_value('b' as u32, C);
    expected.trie = SmallCodePointTrie::try_from(trie.build()).unwrap();
    assert_equivalent(
        &chained,
        &expected,
        &["a", "b", "c", "d", "xh", "1", "\u{1F600}p"],
        locale!("sv"),
    );
}

#[test]
fn delta_replaces_the_whole_contraction_mapping() {
    let base = data(
        &[('a', A), ('x', 0xC9)],
        &[],
        &[],
        &context(A, &[(&[b'h' as u16], B)]),
    );
    let delta = data(
        &[('x', 0xC9)],
        &[],
        &[],
        &context(C, &[(&[b'k' as u16], A)]),
    );
    let expected = data(
        &[('a', A), ('x', 0xC9)],
        &[],
        &[],
        &context(C, &[(&[b'k' as u16], A)]),
    );
    assert_equivalent(
        &base.try_overlay_unstable(&delta).unwrap(),
        &expected,
        &["a", "x", "xh", "xk", "xha", "xka"],
        locale!("sv"),
    );
}

#[test]
fn real_tailoring_layers_preserve_collation_and_typed_parts() {
    for locale in [locale!("sv"), locale!("ja"), locale!("cs"), locale!("zh")] {
        let data_locale = (&locale).into();
        let response: DataResponse<CollationTailoringV2> = Baked
            .load(DataRequest {
                id: DataIdentifierBorrowed::for_locale(&data_locale),
                ..Default::default()
            })
            .unwrap();
        let original = response.payload.get();
        let (header, index, values) = original.trie.as_untyped_ref().as_parts_unstable();
        let reconstructed = CollationData::new_unstable(
            SmallCodePointTrie::try_from(
                CodePointTrie::try_new(
                    header,
                    index.clone().into_owned(),
                    values.clone().into_owned(),
                )
                .unwrap(),
            )
            .unwrap(),
            original.ces.clone().into_owned(),
            original.ce32s.clone().into_owned(),
            original.contexts.clone().into_owned(),
        );
        assert_eq!(&reconstructed, original);
        let materialized = reconstructed
            .try_overlay_unstable(&data(&[], &[], &[], &[]))
            .unwrap();
        let inputs = [
            "",
            "a",
            "A",
            "z",
            "ch",
            "cH",
            "Ch",
            "h",
            "aa",
            "\u{00E4}",
            "a\u{0308}",
            "\u{00E5}",
            "\u{30AB}",
            "\u{304B}",
            "\u{FF76}",
            "\u{4E00}",
            "\u{4E01}",
            "\u{1F600}",
            "\u{AC00}",
            "\u{FFFD}",
            "12",
            "2",
        ];
        assert_equivalent(&materialized, &reconstructed, &inputs, locale.clone());

        let mut base_trie = CodePointTrieBuilder::new(FALLBACK, FALLBACK, TrieType::Small);
        let mut delta_trie = CodePointTrieBuilder::new(FALLBACK, FALLBACK, TrieType::Small);
        for (i, range) in reconstructed
            .trie
            .as_untyped_ref()
            .iter_ranges()
            .enumerate()
        {
            if i % 2 == 0 {
                base_trie.set_range_value(range.range, range.value);
            } else {
                delta_trie.set_range_value(range.range, range.value);
            }
        }
        let mut base = reconstructed.clone();
        base.trie = SmallCodePointTrie::try_from(base_trie.build()).unwrap();
        let mut delta = reconstructed.clone();
        delta.trie = SmallCodePointTrie::try_from(delta_trie.build()).unwrap();
        let materialized = base.try_overlay_unstable(&delta).unwrap();
        assert_equivalent(&materialized, &reconstructed, &inputs, locale);
    }
}

#[test]
fn rejects_invalid_array_references_and_context_cycles() {
    let empty = data(&[], &[], &[], &[]);
    for invalid in [
        data(&[('a', 0x1C6)], &[], &[], &[]),
        data(&[('a', 0xC6)], &[CE_A], &[], &[]),
        data(&[('a', 0x1C5)], &[], &[0x1C6], &[]),
        data(&[('a', 0xC8)], &[], &[], &[0, 0xC8]),
        data(&[('a', 0xCC)], &[], &[], &[]),
    ] {
        assert!(empty.try_overlay_unstable(&invalid).is_err());
    }
}
