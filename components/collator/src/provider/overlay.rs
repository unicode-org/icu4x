// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use super::CollationData;
use crate::elements::{CollationElement32, SPECIAL_CE32_LOW_BYTE, Tag};
use alloc::{collections::BTreeMap, vec::Vec};
use icu_collections::char16trie::{Char16Trie, Char16TrieBuilder};
use icu_collections::codepointtrie::{
    CodePointTrieBuilder, SmallCodePointTrie, TrieType, TypedCodePointTrie,
};
use icu_provider::DataError;
use zerovec::ZeroVec;

impl CollationData<'_> {
    /// Materializes a compiled tailoring delta over this base tailoring.
    ///
    /// A fallback CE32 (`0xC0`) in `delta.trie` selects the base's mapping for
    /// that code point. A fallback in the base remains a fallback to root.
    /// Other delta mappings replace the entire base mapping, including all
    /// prefixes and contractions for that code point. Inherited context
    /// mappings must therefore be included in the delta's replacement context.
    ///
    /// Each input's CE32 indices refer to its own arrays. This method relocates
    /// reachable array references into an owned result, without interpreting
    /// rules or changing collation weights. The result can itself be a base
    /// for another delta and can be returned by a provider as ordinary tailoring
    /// data. Its serialized bytes need not equal a separately compiled tailoring.
    ///
    /// Both inputs must use the same collation data version and compatible
    /// root, diacritics, Jamo, metadata, and reordering data. These ancillary
    /// data are not overlaid here. In particular, v1 inputs must be upgraded
    /// before the result is used as v2 data.
    ///
    /// Returns an error for unsupported CE32 tags, invalid array references,
    /// excessive context nesting, or indices exceeding the CE32 format's limit.
    /// As with other provider data APIs, inputs must contain well-formed
    /// serialized context tries; this is not a validator for untrusted data.
    ///
    /// This API is unstable and may change in a minor release.
    pub fn try_overlay_unstable(&self, delta: &Self) -> Result<CollationData<'static>, DataError> {
        let mut arrays = Arrays::default();
        let mut base_import = Importer::new(self);
        let mut delta_import = Importer::new(delta);
        let fallback = u32::from(SPECIAL_CE32_LOW_BYTE);
        let error = delta.trie.as_untyped_ref().error_value();
        let error = if error == fallback {
            base_import.import(self.trie.as_untyped_ref().error_value(), &mut arrays, 0)?
        } else {
            delta_import.import(error, &mut arrays, 0)?
        };
        let mut trie = CodePointTrieBuilder::new(fallback, error, TrieType::Small);
        for range in delta.trie.as_untyped_ref().iter_ranges() {
            if range.value != fallback {
                let value = delta_import.import(range.value, &mut arrays, 0)?;
                trie.set_range_value(range.range, value);
            } else {
                let mut start = *range.range.start();
                let limit = *range.range.end();
                while start <= limit {
                    let base = self
                        .trie
                        .as_untyped_ref()
                        .get_range(start)
                        .ok_or(INVALID_OVERLAY)?;
                    let end = limit.min(*base.range.end());
                    let value = base_import.import(base.value, &mut arrays, 0)?;
                    trie.set_range_value(start..=end, value);
                    start = end + 1;
                }
            }
        }
        Ok(CollationData::new_unstable(
            SmallCodePointTrie::try_from(trie.build())
                .map_err(|_| DataError::custom("Built trie is not a small trie"))?,
            ZeroVec::alloc_from_slice(&arrays.ces),
            ZeroVec::alloc_from_slice(&arrays.ce32s),
            ZeroVec::alloc_from_slice(&arrays.contexts),
        ))
    }
}

const INVALID_OVERLAY: DataError = DataError::custom("Invalid collation overlay");
const MAX_INDEX: usize = 0x7FFFF;

#[derive(Default)]
struct Arrays {
    ces: Vec<u64>,
    ce32s: Vec<u32>,
    contexts: Vec<u16>,
}

struct Importer<'a> {
    source: &'a CollationData<'a>,
    relocated: BTreeMap<u32, u32>,
}

impl<'a> Importer<'a> {
    fn new(source: &'a CollationData<'a>) -> Self {
        Self {
            source,
            relocated: BTreeMap::new(),
        }
    }

    fn import(&mut self, bits: u32, out: &mut Arrays, depth: usize) -> Result<u32, DataError> {
        let ce32 = CollationElement32::new(bits);
        let Some(tag) = ce32.tag_checked() else {
            return Ok(bits);
        };
        if depth > 16 {
            return Err(INVALID_OVERLAY);
        }
        if let Some(&value) = self.relocated.get(&bits) {
            return Ok(value);
        }
        let index = (bits >> 13) as usize;
        let relocated_index = match tag {
            Tag::Fallback
            | Tag::LongPrimary
            | Tag::LongPrimaryForReorderable
            | Tag::LongSecondary
            | Tag::Implicit => return Ok(bits),
            Tag::Expansion | Tag::ExpansionForReorderable | Tag::Offset => {
                let len = if tag == Tag::Offset { 1 } else { ce32.len() };
                if len == 0 {
                    return Err(INVALID_OVERLAY);
                }
                let values = self
                    .source
                    .ces
                    .get_subslice(index..index + len)
                    .ok_or(INVALID_OVERLAY)?;
                let relocated_index = out.ces.len();
                out.ces.extend(values.iter());
                relocated_index
            }
            Tag::Expansion32 => {
                let len = ce32.len();
                if len == 0 {
                    return Err(INVALID_OVERLAY);
                }
                let values = self
                    .source
                    .ce32s
                    .get_subslice(index..index + len)
                    .ok_or(INVALID_OVERLAY)?;
                // Expansion32 entries must be self-contained CE32s.
                if values.iter().any(|value| {
                    CollationElement32::new(value)
                        .to_ce_self_contained()
                        .is_none()
                }) {
                    return Err(INVALID_OVERLAY);
                }
                let relocated_index = out.ce32s.len();
                out.ce32s.extend(values.iter());
                relocated_index
            }
            Tag::Digit => {
                let value = self.source.ce32s.get(index).ok_or(INVALID_OVERLAY)?;
                let value = self.import(value, out, depth + 1)?;
                let relocated_index = out.ce32s.len();
                out.ce32s.push(value);
                relocated_index
            }
            Tag::Prefix | Tag::Contraction => {
                let high = self.source.contexts.get(index).ok_or(INVALID_OVERLAY)?;
                let low = self.source.contexts.get(index + 1).ok_or(INVALID_OVERLAY)?;
                let default =
                    self.import((u32::from(high) << 16) | u32::from(low), out, depth + 1)?;
                let data = self
                    .source
                    .contexts
                    .get_subslice(index + 2..self.source.contexts.len())
                    .ok_or(INVALID_OVERLAY)?;
                let context = Char16Trie::new(data.as_zerovec());
                let mut builder = Char16TrieBuilder::new();
                for (key, value) in context.iter16_unstable() {
                    let value = self.import(value as u32, out, depth + 1)?;
                    builder.insert(&key, value as i32);
                }
                let relocated_index = out.contexts.len();
                out.contexts
                    .extend([(default >> 16) as u16, default as u16]);
                out.contexts.extend(builder.build().data.iter());
                relocated_index
            }
            Tag::Reserved3 | Tag::LatinExpansion | Tag::BuilderData | Tag::Hangul => {
                return Err(INVALID_OVERLAY);
            }
        };
        if relocated_index > MAX_INDEX {
            return Err(DataError::custom(
                "Collation overlay exceeds CE32 index limit",
            ));
        }
        let value = ((relocated_index as u32) << 13) | (bits & 0x1FFF);
        self.relocated.insert(bits, value);
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_relocated_index_overflow() {
        let trie = CodePointTrieBuilder::new(0xC0, 0xC0, TrieType::Small).build();
        let source = CollationData::new_unstable(
            SmallCodePointTrie::try_from(trie).unwrap(),
            ZeroVec::alloc_from_slice(&[0x2000000005000500]),
            ZeroVec::new(),
            ZeroVec::new(),
        );
        let mut arrays = Arrays {
            ces: alloc::vec![0; MAX_INDEX + 1],
            ..Default::default()
        };
        assert!(
            Importer::new(&source)
                .import(0x1C6, &mut arrays, 0)
                .is_err()
        );
    }
}
