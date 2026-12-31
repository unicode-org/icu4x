// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use icu_collections::char16trie::Char16Trie;
use icu_collections::codepointinvlist::CodePointInversionList;
use icu_provider::prelude::*;
use zerotrie::ZeroTrieSimpleAscii;
use zerovec::ZeroVec;

/// `char16trie` data for dictionary break
///
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. While the serde representation of data structs is guaranteed
/// to be stable, their Rust representation might not be. Use with caution.
/// </div>
#[derive(Debug, PartialEq, Clone, yoke::Yokeable, zerofrom::ZeroFrom)]
#[cfg_attr(feature = "datagen", derive(serde::Serialize, databake::Bake))]
#[cfg_attr(feature = "datagen", databake(path = icu_segmenter::provider))]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
pub enum DictionaryBreakData<'data> {
    /// A dictionary encoded as a [`Char16Trie`]. Used for data where the majority
    /// of code points are in the Basic Multilingual Plane, and thus encode as
    /// a single UTF-16 code unit.
    Char16Trie(#[cfg_attr(feature = "serde", serde(borrow))] Char16Trie<'data>),

    /// A dictionary encoded as a [`ZeroTrieSimpleAscii`] and a sorted alphabet
    /// mapping up to 128 characters to 7-bit ASCII bytes.
    ZeroTrie {
        /// The alphabet of characters in the trie (at most 128).
        ///
        /// The trie is indexed by `alphabet.position(c) as u8` instead of `c`.
        #[cfg_attr(feature = "serde", serde(borrow))]
        alphabet: CodePointInversionList<'data>,
        /// The trie, with each character mapped to its index in `alphabet`.
        #[cfg_attr(feature = "serde", serde(borrow))]
        trie: ZeroTrieSimpleAscii<ZeroVec<'data, u8>>,
    },
}

icu_provider::data_struct!(
    DictionaryBreakData<'_>,
    #[cfg(feature = "datagen")]
);
