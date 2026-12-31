// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

extern crate alloc;

use core::fmt::Debug;
use icu_codepointtrie_builder::CodePointTrieBuilder;
use icu_collections::codepointtrie::{
    CodePointTrie, TrieType, TrieValue, Typed, TypedCodePointTrie,
};
use icu_provider::prelude::*;

struct IterBaked;
const _: () = {
    use icu_collator_data::{
        __impl_collation_tailoring_v2, impl_collation_tailoring_v2, make_provider,
    };
    use icu_segmenter_data::{
        __impl_segmenter_break_sentence_override_v1, impl_segmenter_break_sentence_override_v1,
    };
    make_provider!(IterBaked);
    impl_collation_tailoring_v2!(IterBaked, ITER);
    impl_segmenter_break_sentence_override_v1!(IterBaked, ITER);
};

fn check_trie<T: TrieValue + Debug>(name: &str, trie: &CodePointTrie<T>) {
    let trie_type = match trie.as_typed_ref() {
        Typed::Fast(..) => TrieType::Fast,
        Typed::Small(..) => TrieType::Small,
    };

    let mut builder = CodePointTrieBuilder::new(trie.null_value(), trie.error_value(), trie_type);

    for range in trie.iter_ranges() {
        builder.set_range_value(range.range, range.value);
    }

    assert_eq!(&builder.build(), trie, "builder mismatch for {name}");
}

macro_rules! check_singleton {
    ($provider:expr, $marker:ty, |$d:ident| $get:expr) => {{
        let payload = DataProvider::<$marker>::load($provider, Default::default())
            .unwrap()
            .payload;
        let $d = payload.get();
        check_trie(stringify!($marker), $get);
    }};
}

#[test]
fn casemap() {
    use icu::casemap::provider::*;
    check_singleton!(&Baked, CaseMapV1, |d| &d.trie);
}

#[test]
fn collator() {
    use icu::collator::provider::*;
    check_singleton!(&Baked, CollationRootV2, |d| d.trie.as_untyped_ref());

    for id in IterableDataProvider::<CollationTailoringV2>::iter_ids(&IterBaked).unwrap() {
        let payload = DataProvider::<CollationTailoringV2>::load(
            &Baked,
            DataRequest {
                id: id.as_borrowed(),
                ..Default::default()
            },
        )
        .unwrap()
        .payload;
        check_trie(
            &format!("CollationTailoringV2/{id}"),
            payload.get().trie.as_untyped_ref(),
        );
    }
}

#[test]
fn normalizer() {
    use icu::normalizer::provider::*;
    check_singleton!(&Baked, NormalizerNfcV2, |d| d.trie.as_untyped_ref());
    check_singleton!(&Baked, NormalizerNfdDataV1, |d| &d.trie);
    check_singleton!(&Baked, NormalizerNfdSupplementV1, |d| &d.trie);
    check_singleton!(&Baked, NormalizerNfkdDataV1, |d| &d.trie);
    check_singleton!(&Baked, NormalizerUts46DataV1, |d| &d.trie);
}

#[test]
fn properties() {
    use icu::properties::provider::*;
    macro_rules! check_prop {
        ($($marker:ty),* $(,)?) => {
            $(
                let payload = DataProvider::<$marker>::load(&Baked, Default::default())
                    .unwrap()
                    .payload;
                match payload.get() {
                    PropertyCodePointMap::CodePointTrie(trie) => {
                        check_trie(stringify!($marker), trie);
                    }
                    other => panic!("unexpected variant for {}: {other:?}", stringify!($marker)),
                }
            )*
        };
    }

    check_prop!(
        PropertyEnumBidiClassV1,
        PropertyEnumBidiMirroringGlyphV1,
        PropertyEnumBlockV1,
        PropertyEnumCanonicalCombiningClassV1,
        PropertyEnumEastAsianWidthV1,
        PropertyEnumGeneralCategoryV1,
        PropertyEnumGraphemeClusterBreakV1,
        PropertyEnumHangulSyllableTypeV1,
        PropertyEnumIndicConjunctBreakV1,
        PropertyEnumIndicSyllabicCategoryV1,
        PropertyEnumJoiningGroupV1,
        PropertyEnumJoiningTypeV1,
        PropertyEnumLineBreakV1,
        PropertyEnumNumericTypeV1,
        PropertyEnumScriptV1,
        PropertyEnumSentenceBreakV1,
        PropertyEnumVerticalOrientationV1,
        PropertyEnumWordBreakV1,
    );

    check_singleton!(&Baked, PropertyScriptWithExtensionsV1, |d| &d.trie);
}

#[test]
fn segmenter() {
    use icu::segmenter::provider::*;
    check_singleton!(&Baked, SegmenterBreakGraphemeClusterV1, |d| &d
        .property_table);
    check_singleton!(&Baked, SegmenterBreakLineV1, |d| &d.property_table);
    check_singleton!(&Baked, SegmenterBreakLineV3, |d| &d.property_table);
    check_singleton!(&Baked, SegmenterBreakSentenceV1, |d| &d.property_table);
    check_singleton!(&Baked, SegmenterBreakWordV1, |d| &d.property_table);
    check_singleton!(&Baked, SegmenterBreakGraphemeClusterV2, |d| d
        .symbols
        .as_untyped_ref());
    check_singleton!(&Baked, SegmenterBreakLineV2, |d| d.symbols.as_untyped_ref());
    check_singleton!(&Baked, SegmenterBreakSentenceV2, |d| d
        .symbols
        .as_untyped_ref());
    check_singleton!(&Baked, SegmenterBreakWordV2, |d| d.symbols.as_untyped_ref());
    check_singleton!(&Baked, SegmenterUnihanRadicalV1, |d| &d.trie);

    for id in
        IterableDataProvider::<SegmenterBreakSentenceOverrideV1>::iter_ids(&IterBaked).unwrap()
    {
        let payload = DataProvider::<SegmenterBreakSentenceOverrideV1>::load(
            &Baked,
            DataRequest {
                id: id.as_borrowed(),
                ..Default::default()
            },
        )
        .unwrap()
        .payload;
        check_trie(
            &format!("SegmenterBreakSentenceOverrideV1/{id}"),
            &payload.get().property_table_override,
        );
    }
}
