// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use super::ComplexScript;
use icu_collections::codepointtrie::FastCodePointTrie;
use icu_locale_core::LanguageIdentifier;
use icu_locale_core::preferences::extensions::unicode::keywords::{
    LineBreakStyle, LineBreakWordHandling,
};
use icu_provider::prelude::*;
use zerovec::ZeroVec;

icu_provider::data_marker!(
    /// `SegmenterBreakLineV2`
    SegmenterBreakLineV2,
    "segmenter/break/line/v2",
    SegmenterStateMachine<'static>,
    is_singleton = true,
    #[cfg(feature = "datagen")]
    has_checksum = true,
);

icu_provider::data_marker!(
    /// `SegmenterBreakWordV2`
    SegmenterBreakWordV2,
    "segmenter/break/word/v2",
    SegmenterStateMachine<'static>,
    is_singleton = true,
    #[cfg(feature = "datagen")]
    has_checksum = true,
);

icu_provider::data_marker!(
    /// `SegmenterBreakGraphemeClusterV2`
    SegmenterBreakGraphemeClusterV2,
    "segmenter/break/grapheme/cluster/v2",
    SegmenterStateMachine<'static>,
    is_singleton = true,
    #[cfg(feature = "datagen")]
    has_checksum = true,
);

icu_provider::data_marker!(
    /// `SegmenterBreakSentenceV2`
    SegmenterBreakSentenceV2,
    "segmenter/break/sentence/v2",
    SegmenterStateMachine<'static>,
    is_singleton = true,
    #[cfg(feature = "datagen")]
    has_checksum = true,
);

icu_provider::data_marker!(
    /// `SegmenterBreakLineOverrideV2`
    SegmenterBreakLineOverrideV2,
    "segmenter/break/line/override/v2",
    SegmenterStateMachineOverride<'static>,
    fallback_config = {
        let mut c = icu_provider::fallback::LocaleFallbackConfig::default();
        c.priority = icu_provider::fallback::LocaleFallbackPriority::Script;
        c
    },
    #[cfg(feature = "datagen")]
    has_checksum = true,
);

impl SegmenterBreakLineOverrideV2 {
    /// Creates a data identifier for this marker from parts, or `None` if no override is needed
    /// (the default `und` / `strict` / `normal` rules).
    #[rustfmt::skip]
    pub fn make_id(
        content_locale: &LanguageIdentifier,
        strictness: LineBreakStyle,
        word_option: LineBreakWordHandling,
    ) -> Option<DataIdentifierCow<'static>> {
        use LineBreakStyle as S;
        use LineBreakWordHandling as W;
        use data_marker_attributes as dma;
        let attributes = match (strictness, word_option) {
            (S::Strict, W::Normal) if content_locale.is_unknown() => return None,
            (S::Strict, W::Normal) => dma!(S::Strict.as_str(), "/", W::Normal.as_str()),
            (S::Strict, W::BreakAll) => dma!(S::Strict.as_str(), "/", W::BreakAll.as_str()),
            (S::Strict, W::KeepAll) => dma!(S::Strict.as_str(), "/", W::KeepAll.as_str()),
            (S::Normal, W::Normal) => dma!(S::Normal.as_str(), "/", W::Normal.as_str()),
            (S::Normal, W::BreakAll) => dma!(S::Normal.as_str(), "/", W::BreakAll.as_str()),
            (S::Normal, W::KeepAll) => dma!(S::Normal.as_str(), "/", W::KeepAll.as_str()),
            (S::Loose, W::Normal) => dma!(S::Loose.as_str(), "/", W::Normal.as_str()),
            (S::Loose, W::BreakAll) => dma!(S::Loose.as_str(), "/", W::BreakAll.as_str()),
            (S::Loose, W::KeepAll) => dma!(S::Loose.as_str(), "/", W::KeepAll.as_str()),
            _ => unreachable!(),
        };

        Some(DataIdentifierCow::from_borrowed_and_owned(
            attributes,
            content_locale.into(),
        ))
    }

    /// Parses attributes for this marker into `(strictness, word_option)`.
    pub fn parse_attributes(
        attrs: &DataMarkerAttributes,
    ) -> Option<(LineBreakStyle, LineBreakWordHandling)> {
        let mut parts = attrs.as_str().split('/');
        let strictness = LineBreakStyle::try_from_str(parts.next()?).ok()?;
        let word_option = LineBreakWordHandling::try_from_str(parts.next()?).ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some((strictness, word_option))
    }
}

#[test]
fn test_line_override_attributes_roundtrip() {
    use LineBreakStyle as S;
    use LineBreakWordHandling as W;

    let ja = icu_locale_core::langid!("ja");
    for (locale, is_und) in [(&LanguageIdentifier::UNKNOWN, true), (&ja, false)] {
        for strictness in [S::Strict, S::Normal, S::Loose] {
            for word_option in [W::Normal, W::BreakAll, W::KeepAll] {
                let id = SegmenterBreakLineOverrideV2::make_id(locale, strictness, word_option);
                if is_und && strictness == S::Strict && word_option == W::Normal {
                    assert_eq!(id, None);
                } else {
                    let id = id.unwrap();
                    assert_eq!(
                        SegmenterBreakLineOverrideV2::parse_attributes(&id.marker_attributes),
                        Some((strictness, word_option))
                    );
                }
            }
        }
    }

    assert_eq!(
        SegmenterBreakLineOverrideV2::make_id(&LanguageIdentifier::UNKNOWN, S::Strict, W::BreakAll)
            .unwrap()
            .marker_attributes
            .as_str(),
        "strict/breakall"
    );
    assert_eq!(
        SegmenterBreakLineOverrideV2::make_id(&ja, S::Loose, W::KeepAll)
            .unwrap()
            .marker_attributes
            .as_str(),
        "loose/keepall"
    );

    for invalid in [
        "",
        "strict",
        "strict/normal/extra",
        "ja/loose/keepall",
        "loose-keepall",
    ] {
        if let Ok(attrs) = DataMarkerAttributes::try_from_str(invalid) {
            assert_eq!(
                SegmenterBreakLineOverrideV2::parse_attributes(attrs),
                None,
                "{invalid}"
            );
        }
    }
}

icu_provider::data_marker!(
    /// `SegmenterBreakSentenceOverrideV2`
    SegmenterBreakSentenceOverrideV2,
    "segmenter/break/sentence/override/v2",
    SegmenterStateMachineOverride<'static>,
    #[cfg(feature = "datagen")]
    has_checksum = true,
);

pub type State = u8;
pub type Symbol = u8;
pub type Lookahead = u8;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[cfg_attr(feature = "datagen", derive(serde::Serialize, databake::Bake))]
#[cfg_attr(feature = "datagen", databake(path = icu_segmenter::provider))]
pub enum Acceptance {
    Continue,
    Accept(u8),
    Conditional(Lookahead, u8),
}

impl zerovec::ule::AsULE for Acceptance {
    type ULE = u8;

    fn to_unaligned(self) -> Self::ULE {
        match self {
            Self::Continue => 0b11111 << 3 | 0b111,
            Self::Accept(status) => 0b11111 << 3 | (status & 0b111),
            Self::Conditional(n, status) => n << 3 | (status & 0b111),
        }
    }

    fn from_unaligned(unaligned: Self::ULE) -> Self {
        match (unaligned >> 3, unaligned & 0b111) {
            (0b11111, 0b111) => Self::Continue,
            (0b11111, status) => Self::Accept(status),
            (n, status) => Self::Conditional(n, status),
        }
    }
}

#[derive(Debug, yoke::Yokeable, PartialEq, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[cfg_attr(feature = "datagen", derive(serde::Serialize, databake::Bake))]
#[cfg_attr(feature = "datagen", databake(path = icu_segmenter::provider))]
pub struct SegmenterStateMachine<'data> {
    /// A map from Unicode scalar values to their DFA symbol.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub symbols: FastCodePointTrie<'data, Symbol>,
    /// A dense map of DFA states.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub states: ZeroVec<'data, (Acceptance, Option<Lookahead>)>,
    /// A dense map of DFA transitions, indexed by `symbol * states.len() + state`
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub transitions: ZeroVec<'data, State>,
    /// The number of lookaheads, used to size the `lookahead_positions` vector.
    pub num_lookaheads: usize,
    /// The offset for the pseudo symbols. If the `symbols` trie returns a value larger than this,
    /// it is a pseudo symbol and needs to be looked up in `pseudo_symbol_map`.
    pub pseudo_symbol_shift: u8,
    /// The map from pseudo symbols (symbols `c` where `c > pseudo_symbol_shift`) to their
    /// actual symbol values and complex script.
    ///
    /// Dense linear map, indexed by `c - pseudo_symbol_shift`.
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub pseudo_symbol_map: ZeroVec<'data, (Symbol, ComplexScript)>,
}

icu_provider::data_struct!(
    SegmenterStateMachine<'_>,
    #[cfg(feature = "datagen")]
);

impl SegmenterStateMachine<'_> {
    /// The start state
    pub const START_STATE: State = 0;
    /// The trash state. As our transition matrix is dense, we need a state to represent "no transition".
    /// This state is non-accepting and loops to itself on all inputs.
    pub const TRASH_STATE: State = State::MAX;

    /// The end-of-text symbol. This is a dummy symbol that only appears at the end of the input,
    /// and allows the state machine to have special transitions on end-of-text.
    pub const EOT_SYMBOL: Symbol = 0;
}

/// A tailoring for [`SegmenterStateMachine`].
#[derive(Debug, PartialEq, Clone, yoke::Yokeable, zerofrom::ZeroFrom)]
#[cfg_attr(
    feature = "datagen",
    derive(serde::Serialize,databake::Bake),
    databake(path = icu_segmenter::provider),
)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
pub struct SegmenterStateMachineOverride<'data> {
    /// See [`SegmenterStateMachine::pseudo_symbol_map`].
    #[cfg_attr(feature = "serde", serde(borrow))]
    pub pseudo_symbol_map: ZeroVec<'data, (Symbol, ComplexScript)>,
}

icu_provider::data_struct!(
    SegmenterStateMachineOverride<'_>,
    #[cfg(feature = "datagen")]
);
