// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use super::ucd_helpers;
use crate::SourceDataProvider;
use icu::collections::codepointinvlist::CodePointInversionListBuilder;
use icu::collections::codepointinvliststringlist::CodePointInversionListAndStringList;
use icu::properties::props::EmojiSet;
use icu::properties::provider::*;
use icu_provider::prelude::*;
use std::collections::{BTreeSet, HashSet};
use zerovec::VarZeroVec;

impl SourceDataProvider {
    fn get_unicodeset_property(
        &self,
        name: &str,
        short_name: &str,
    ) -> Result<CodePointInversionListAndStringList<'static>, DataError> {
        self.validate_property_name(name, short_name)?;

        let mut inv_list = CodePointInversionListBuilder::new();
        let mut strings = BTreeSet::new();

        for line in self
            .rscd()?
            .read_to_string("emoji/emoji-sequences.txt")?
            .lines()
        {
            let line = line.split('#').next().unwrap().trim();
            if line.is_empty() {
                continue;
            }

            let mut parts = line.split(';').map(str::trim);
            let seq = parts.next().unwrap();
            if parts.next().unwrap() != short_name {
                continue;
            }
            if let Some((a, b)) = seq.split_once("..") {
                inv_list.add_range32(ucd_helpers::parse_cp(a)..=ucd_helpers::parse_cp(b));
            } else if seq.contains(' ') {
                strings.insert(
                    seq.split(' ')
                        .map(|cp| char::from_u32(ucd_helpers::parse_cp(cp)).unwrap())
                        .collect::<String>(),
                );
            } else {
                inv_list.add32(ucd_helpers::parse_cp(seq));
            }
        }

        let inv_list = inv_list.build();

        Ok(CodePointInversionListAndStringList::try_from(
            inv_list,
            VarZeroVec::from(&strings.into_iter().collect::<Vec<_>>()),
        )
        .expect("invariants upheld"))
    }

    fn get_emoji_variation_bases(
        &self,
        name: &str,
        short_name: &str,
    ) -> Result<CodePointInversionListAndStringList<'static>, DataError> {
        self.validate_property_name(name, short_name)?;

        let mut inv_list = CodePointInversionListBuilder::new();

        // Each base is listed twice, once with U+FE0E and once with U+FE0F.
        for line in self
            .rscd()?
            .parse_ucd_lines("ucd/emoji/emoji-variation-sequences.txt")?
            .filter_map(|line| line.skip_missing_rule())
        {
            let seq = line.fields().next().unwrap();
            let base = seq.split_whitespace().next().unwrap();
            inv_list.add32(ucd_helpers::parse_cp(base));
        }

        Ok(
            CodePointInversionListAndStringList::try_from(inv_list.build(), VarZeroVec::new())
                .expect("invariants upheld"),
        )
    }
}

macro_rules! expand {
    ($(($prop:ty, $marker:ident, $getter:ident)),+) => {
        $(
            impl DataProvider<$marker> for SourceDataProvider {
                fn load(
                    &self,
                    req: DataRequest,
                ) -> Result<DataResponse<$marker>, DataError> {
                    self.check_req::<$marker>(req)?;
                    let data = self.$getter(
                        str::from_utf8(<$prop as EmojiSet>::NAME).unwrap(),
                        str::from_utf8(<$prop as EmojiSet>::SHORT_NAME).unwrap(),
                    )?;

                    Ok(DataResponse {
                        metadata: Default::default(),
                        payload: DataPayload::from_owned(PropertyUnicodeSet::CPInversionListStrList(data)),
                    })
                }
            }

            impl crate::IterableDataProviderCached<$marker> for SourceDataProvider {
                fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
                    Ok(HashSet::from_iter([Default::default()]))
                }
            }
        )+
    };
}

expand!(
    (
        icu::properties::props::BasicEmoji,
        PropertyBinaryBasicEmojiV1,
        get_unicodeset_property
    ),
    (
        icu::properties::props::EmojiVariations,
        PropertyBinaryEmojiVariationsV1,
        get_emoji_variation_bases
    )
);

#[test]
fn test_basic() {
    use icu::properties::{EmojiSetData, props::BasicEmoji};

    let provider = SourceDataProvider::new_testing();

    let basic_emoji = EmojiSetData::try_new_unstable::<BasicEmoji>(&provider).unwrap();
    let basic_emoji = basic_emoji
        .as_code_point_inversion_list_string_list()
        .unwrap();

    assert!(!basic_emoji.contains32(0x0020));
    assert!(!basic_emoji.contains('\n'));
    assert!(basic_emoji.contains('🦃')); // U+1F983 TURKEY
    assert!(basic_emoji.contains_str("\u{1F983}"));
    assert!(basic_emoji.contains_str("\u{1F6E4}\u{FE0F}")); // railway track
    assert!(!basic_emoji.contains_str("\u{0033}\u{FE0F}\u{20E3}")); // Emoji_Keycap_Sequence, keycap 3
}

#[test]
fn test_emoji_variations() {
    use icu::properties::{EmojiSetData, props::EmojiVariations};

    let provider = SourceDataProvider::new_testing();

    let emoji_variations = EmojiSetData::try_new_unstable::<EmojiVariations>(&provider).unwrap();
    let emoji_variations = emoji_variations
        .as_code_point_inversion_list_string_list()
        .unwrap();

    assert_eq!(emoji_variations.size(), 371);
    assert!(!emoji_variations.has_strings());
    assert!(emoji_variations.contains('#'));
    assert!(emoji_variations.contains('\u{231A}')); // WATCH
    assert!(!emoji_variations.contains('\u{1F600}')); // GRINNING FACE
    assert!(!emoji_variations.contains('\u{FE0F}'));
}
