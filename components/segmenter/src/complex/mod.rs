// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[cfg(feature = "unstable")]
use crate::provider::adaboost::{AdaboostData, SegmenterAdaboostV1};
use crate::provider::*;
use crate::scaffold::{PotentiallyIllFormedUtf8, RuleBreakType, Utf8, Utf16};
use crate::{GraphemeClusterSegmenter, GraphemeClusterSegmenterBorrowed};
use icu_provider::marker::ErasedMarker;
use icu_provider::prelude::*;

mod dictionary;
use dictionary::*;
#[cfg(feature = "lstm")]
mod lstm;
#[cfg(feature = "lstm")]
use lstm::*;
#[cfg(feature = "unstable")]
mod adaboost;
#[cfg(feature = "unstable")]
use adaboost::*;

#[derive(Debug)]
pub struct ComplexIterator<'data, 's, R: RuleBreakType>(ComplexIteratorInner<'data, 's, R>, usize);

#[derive(Debug)]
enum ComplexIteratorInner<'data, 's, R: RuleBreakType> {
    Dictionary(DictionaryBreakIterator<'data, 's, R>),
    #[cfg(feature = "lstm")]
    Lstm(LstmSegmenterIterator<'data, 's, R>),
    #[cfg(feature = "unstable")]
    Adaboost(AdaboostSegmenterIterator<'data, 's, R>),
}

impl<R: RuleBreakType> Iterator for ComplexIterator<'_, '_, R> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        match self.0 {
            ComplexIteratorInner::Dictionary(ref mut iter) => iter.next(),
            #[cfg(feature = "lstm")]
            ComplexIteratorInner::Lstm(ref mut iter) => iter.next(),
            #[cfg(feature = "unstable")]
            ComplexIteratorInner::Adaboost(ref mut iter) => iter.next(),
        }
        .map(|n| n + self.1)
    }
}

#[derive(Debug, Clone)]
#[cfg_attr(
    any(feature = "lstm", feature = "unstable"),
    expect(clippy::large_enum_variant)
)]
enum ComplexPayload {
    Dict(DataPayload<ErasedMarker<DictionaryBreakData<'static>>>),
    #[cfg(feature = "lstm")]
    Lstm(DataPayload<ErasedMarker<LstmData<'static>>>),
    #[cfg(feature = "unstable")]
    Adaboost {
        model: DataPayload<SegmenterAdaboostV1>,
        /// Only for a model with radical features
        radicals: Option<DataPayload<SegmenterUnihanRadicalV1>>,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum ComplexPayloadBorrowed<'data> {
    Dict(&'data DictionaryBreakData<'data>),
    #[cfg(feature = "lstm")]
    Lstm(&'data LstmData<'data>),
    #[cfg(feature = "unstable")]
    Adaboost {
        model: &'data AdaboostData<'data>,
        radicals: Option<&'data UnihanRadicalsData<'data>>,
    },
}

impl<'data> ComplexPayloadBorrowed<'data> {
    pub(crate) fn segment_str<'s>(
        self,
        input: &'s str,
        grapheme: GraphemeClusterSegmenterBorrowed<'data>,
        offset: usize,
    ) -> ComplexIterator<'data, 's, Utf8> {
        ComplexIterator(
            match self {
                Self::Dict(dict) => ComplexIteratorInner::Dictionary(
                    DictionarySegmenter::new(dict, grapheme).segment_str(input),
                ),
                #[cfg(feature = "lstm")]
                Self::Lstm(lstm) => ComplexIteratorInner::Lstm(
                    LstmSegmenter::new(lstm, grapheme).segment_str(input),
                ),
                #[cfg(feature = "unstable")]
                Self::Adaboost { model, radicals } => ComplexIteratorInner::Adaboost(
                    AdaboostSegmenter::new(model, radicals).segment_str(input),
                ),
            },
            offset,
        )
    }

    pub(crate) fn segment_utf8<'s>(
        self,
        input: &'s [u8],
        grapheme: GraphemeClusterSegmenterBorrowed<'data>,
        offset: usize,
    ) -> ComplexIterator<'data, 's, PotentiallyIllFormedUtf8> {
        ComplexIterator(
            match self {
                Self::Dict(dict) => ComplexIteratorInner::Dictionary(
                    DictionarySegmenter::new(dict, grapheme).segment_utf8(input),
                ),
                #[cfg(feature = "lstm")]
                Self::Lstm(lstm) => ComplexIteratorInner::Lstm(
                    LstmSegmenter::new(lstm, grapheme).segment_utf8(input),
                ),
                #[cfg(feature = "unstable")]
                Self::Adaboost { model, radicals } => ComplexIteratorInner::Adaboost(
                    AdaboostSegmenter::new(model, radicals).segment_utf8(input),
                ),
            },
            offset,
        )
    }

    pub(crate) fn segment_utf16<'s>(
        self,
        input: &'s [u16],
        grapheme: GraphemeClusterSegmenterBorrowed<'data>,
        offset: usize,
    ) -> ComplexIterator<'data, 's, Utf16> {
        ComplexIterator(
            match self {
                Self::Dict(dict) => ComplexIteratorInner::Dictionary(
                    DictionarySegmenter::new(dict, grapheme).segment_utf16(input),
                ),
                #[cfg(feature = "lstm")]
                Self::Lstm(lstm) => ComplexIteratorInner::Lstm(
                    LstmSegmenter::new(lstm, grapheme).segment_utf16(input),
                ),
                #[cfg(feature = "unstable")]
                Self::Adaboost { model, radicals } => ComplexIteratorInner::Adaboost(
                    AdaboostSegmenter::new(model, radicals).segment_utf16(input),
                ),
            },
            offset,
        )
    }
}

impl ComplexPayload {
    fn as_borrowed(&self) -> ComplexPayloadBorrowed<'_> {
        match self {
            ComplexPayload::Dict(dict) => ComplexPayloadBorrowed::Dict(dict.get()),
            #[cfg(feature = "lstm")]
            ComplexPayload::Lstm(lstm) => ComplexPayloadBorrowed::Lstm(lstm.get()),
            #[cfg(feature = "unstable")]
            ComplexPayload::Adaboost { model, radicals } => ComplexPayloadBorrowed::Adaboost {
                model: model.get(),
                radicals: radicals.as_ref().map(DataPayload::get),
            },
        }
    }
}

impl ComplexPayloadBorrowed<'static> {
    fn static_to_owned(self) -> ComplexPayload {
        match self {
            ComplexPayloadBorrowed::Dict(dict) => {
                ComplexPayload::Dict(DataPayload::from_static_ref(dict))
            }
            #[cfg(feature = "lstm")]
            ComplexPayloadBorrowed::Lstm(lstm) => {
                ComplexPayload::Lstm(DataPayload::from_static_ref(lstm))
            }
            #[cfg(feature = "unstable")]
            ComplexPayloadBorrowed::Adaboost { model, radicals } => ComplexPayload::Adaboost {
                model: DataPayload::from_static_ref(model),
                radicals: radicals.map(DataPayload::from_static_ref),
            },
        }
    }
}

#[derive(Debug)]
pub(crate) struct ComplexPayloads {
    grapheme: GraphemeClusterSegmenter,
    my: Option<ComplexPayload>,
    km: Option<ComplexPayload>,
    lo: Option<ComplexPayload>,
    th: Option<ComplexPayload>,
    ja: Option<ComplexPayload>,
}

#[derive(Debug, Clone, Copy)]
#[doc(hidden)]
pub struct ComplexPayloadsBorrowed<'data> {
    pub(crate) grapheme: GraphemeClusterSegmenterBorrowed<'data>,
    my: Option<ComplexPayloadBorrowed<'data>>,
    km: Option<ComplexPayloadBorrowed<'data>>,
    lo: Option<ComplexPayloadBorrowed<'data>>,
    th: Option<ComplexPayloadBorrowed<'data>>,
    ja: Option<ComplexPayloadBorrowed<'data>>,
}

#[cfg(feature = "lstm")]
const MY_LSTM: &DataMarkerAttributes = DataMarkerAttributes::from_str_or_panic("Burmese_");
#[cfg(feature = "lstm")]
const KM_LSTM: &DataMarkerAttributes = DataMarkerAttributes::from_str_or_panic("Khmer_");
#[cfg(feature = "lstm")]
const LO_LSTM: &DataMarkerAttributes = DataMarkerAttributes::from_str_or_panic("Lao_");
#[cfg(feature = "lstm")]
const TH_LSTM: &DataMarkerAttributes = DataMarkerAttributes::from_str_or_panic("Thai_");

const MY_DICT: &DataMarkerAttributes = DataMarkerAttributes::from_str_or_panic("burmesedict");
const KM_DICT: &DataMarkerAttributes = DataMarkerAttributes::from_str_or_panic("khmerdict");
const LO_DICT: &DataMarkerAttributes = DataMarkerAttributes::from_str_or_panic("laodict");
const TH_DICT: &DataMarkerAttributes = DataMarkerAttributes::from_str_or_panic("thaidict");
const CJ_DICT: &DataMarkerAttributes = DataMarkerAttributes::from_str_or_panic("cjdict");

impl<'data> ComplexPayloadsBorrowed<'data> {
    pub(crate) fn select(
        &self,
        complex_script: ComplexScript,
    ) -> Option<ComplexPayloadBorrowed<'data>> {
        const ERR: DataError = DataError::custom("No segmentation model for complex script");
        match complex_script {
            ComplexScript::Myanmar => self.my.or_else(|| {
                ERR.with_display_context("Myanmar");
                None
            }),
            ComplexScript::Khmer => self.km.or_else(|| {
                ERR.with_display_context("Khmer");
                None
            }),
            ComplexScript::Lao => self.lo.or_else(|| {
                ERR.with_display_context("Lao");
                None
            }),
            ComplexScript::Thai => self.th.or_else(|| {
                ERR.with_display_context("Thai");
                None
            }),
            ComplexScript::ChineseOrJapanese => self.ja.or_else(|| {
                ERR.with_display_context("Chinese/Japanese");
                None
            }),
            ComplexScript::None => None,
        }
    }
}

impl ComplexPayloadsBorrowed<'static> {
    #[cfg(feature = "lstm")]
    #[cfg(feature = "compiled_data")]
    pub(crate) fn with_southeast_asian_lstms(&mut self) {
        #![expect(clippy::unwrap_used)]
        // try_load is infallible if the provider only returns `MissingLocale`.
        if self.my.is_none() {
            self.my = try_load_static::<SegmenterLstmAutoV1, _>(&Baked, MY_LSTM)
                .unwrap()
                .map(ComplexPayloadBorrowed::Lstm);
        }
        if self.km.is_none() {
            self.km = try_load_static::<SegmenterLstmAutoV1, _>(&Baked, KM_LSTM)
                .unwrap()
                .map(ComplexPayloadBorrowed::Lstm);
        }
        if self.lo.is_none() {
            self.lo = try_load_static::<SegmenterLstmAutoV1, _>(&Baked, LO_LSTM)
                .unwrap()
                .map(ComplexPayloadBorrowed::Lstm);
        }
        if self.th.is_none() {
            self.th = try_load_static::<SegmenterLstmAutoV1, _>(&Baked, TH_LSTM)
                .unwrap()
                .map(ComplexPayloadBorrowed::Lstm);
        }
    }

    #[cfg(feature = "compiled_data")]
    pub(crate) fn with_japanese_dictionary(&mut self) {
        #![expect(clippy::unwrap_used)]
        // try_load is infallible if the provider only returns `MissingLocale`.
        if self.ja.is_none() {
            self.ja = try_load_static::<SegmenterDictionaryAutoV2, _>(&Baked, CJ_DICT)
                .unwrap()
                .map(ComplexPayloadBorrowed::Dict);
        }
    }

    #[cfg(feature = "compiled_data")]
    pub(crate) fn with_southeast_asian_dictionaries(&mut self) {
        #![expect(clippy::unwrap_used)]
        // try_load is infallible if the provider only returns `MissingLocale`.
        if self.my.is_none() {
            self.my = try_load_static::<SegmenterDictionaryExtendedV2, _>(&Baked, MY_DICT)
                .unwrap()
                .map(ComplexPayloadBorrowed::Dict);
        }
        if self.km.is_none() {
            self.km = try_load_static::<SegmenterDictionaryExtendedV2, _>(&Baked, KM_DICT)
                .unwrap()
                .map(ComplexPayloadBorrowed::Dict);
        }
        if self.lo.is_none() {
            self.lo = try_load_static::<SegmenterDictionaryExtendedV2, _>(&Baked, LO_DICT)
                .unwrap()
                .map(ComplexPayloadBorrowed::Dict);
        }
        if self.th.is_none() {
            self.th = try_load_static::<SegmenterDictionaryExtendedV2, _>(&Baked, TH_DICT)
                .unwrap()
                .map(ComplexPayloadBorrowed::Dict);
        }
    }

    #[cfg(feature = "compiled_data")]
    pub(crate) const fn new() -> Self {
        Self {
            grapheme: GraphemeClusterSegmenter::new(),
            my: None,
            km: None,
            lo: None,
            th: None,
            ja: None,
        }
    }

    #[cfg(feature = "compiled_data")]
    #[cfg(feature = "unstable")]
    pub(crate) const fn new_neo() -> Self {
        Self {
            grapheme: GraphemeClusterSegmenter::new_neo(),
            my: None,
            km: None,
            lo: None,
            th: None,
            ja: None,
        }
    }

    pub(crate) fn static_to_owned(self) -> ComplexPayloads {
        ComplexPayloads {
            grapheme: self.grapheme.static_to_owned(),
            my: self.my.map(ComplexPayloadBorrowed::static_to_owned),
            km: self.km.map(ComplexPayloadBorrowed::static_to_owned),
            lo: self.lo.map(ComplexPayloadBorrowed::static_to_owned),
            th: self.th.map(ComplexPayloadBorrowed::static_to_owned),
            ja: self.ja.map(ComplexPayloadBorrowed::static_to_owned),
        }
    }
}

impl ComplexPayloads {
    pub(crate) fn as_borrowed(&self) -> ComplexPayloadsBorrowed<'_> {
        ComplexPayloadsBorrowed {
            grapheme: self.grapheme.as_borrowed(),
            my: self.my.as_ref().map(ComplexPayload::as_borrowed),
            km: self.km.as_ref().map(ComplexPayload::as_borrowed),
            lo: self.lo.as_ref().map(ComplexPayload::as_borrowed),
            th: self.th.as_ref().map(ComplexPayload::as_borrowed),
            ja: self.ja.as_ref().map(ComplexPayload::as_borrowed),
        }
    }

    #[cfg(feature = "lstm")]
    pub(crate) fn with_southeast_asian_lstms<D>(&mut self, provider: &D) -> Result<(), DataError>
    where
        D: DataProvider<SegmenterLstmAutoV1> + ?Sized,
    {
        if self.my.is_none() {
            self.my = try_load::<SegmenterLstmAutoV1, D>(provider, MY_LSTM)?
                .map(DataPayload::cast)
                .map(ComplexPayload::Lstm);
        }
        if self.km.is_none() {
            self.km = try_load::<SegmenterLstmAutoV1, D>(provider, KM_LSTM)?
                .map(DataPayload::cast)
                .map(ComplexPayload::Lstm);
        }
        if self.lo.is_none() {
            self.lo = try_load::<SegmenterLstmAutoV1, D>(provider, LO_LSTM)?
                .map(DataPayload::cast)
                .map(ComplexPayload::Lstm);
        }
        if self.th.is_none() {
            self.th = try_load::<SegmenterLstmAutoV1, D>(provider, TH_LSTM)?
                .map(DataPayload::cast)
                .map(ComplexPayload::Lstm);
        }
        Ok(())
    }

    pub(crate) fn with_japanese_dictionary<D>(&mut self, provider: &D) -> Result<(), DataError>
    where
        D: DataProvider<SegmenterDictionaryAutoV2> + ?Sized,
    {
        self.ja = try_load::<SegmenterDictionaryAutoV2, D>(provider, CJ_DICT)?
            .map(DataPayload::cast)
            .map(ComplexPayload::Dict);
        Ok(())
    }

    #[cfg(feature = "serde")]
    pub(crate) fn with_japanese_dictionary_buffer<D>(
        &mut self,
        provider: &D,
    ) -> Result<(), DataError>
    where
        D: DataProvider<SegmenterDictionaryAutoV1>
            + DataProvider<SegmenterDictionaryAutoV2>
            + ?Sized,
    {
        if let Ok(()) = self.with_japanese_dictionary(provider) {
            return Ok(());
        }
        self.ja = try_load::<SegmenterDictionaryAutoV1, D>(provider, CJ_DICT)?
            .map(|p| p.map_project(|a, _| DictionaryBreakData::Char16Trie(a.clone())))
            .map(ComplexPayload::Dict);
        Ok(())
    }

    pub(crate) fn with_southeast_asian_dictionaries<D>(
        &mut self,
        provider: &D,
    ) -> Result<(), DataError>
    where
        D: DataProvider<SegmenterDictionaryExtendedV2> + ?Sized,
    {
        if self.my.is_none() {
            self.my = try_load::<SegmenterDictionaryExtendedV2, _>(provider, MY_DICT)?
                .map(DataPayload::cast)
                .map(ComplexPayload::Dict);
        }
        if self.km.is_none() {
            self.km = try_load::<SegmenterDictionaryExtendedV2, _>(provider, KM_DICT)?
                .map(DataPayload::cast)
                .map(ComplexPayload::Dict);
        }
        if self.lo.is_none() {
            self.lo = try_load::<SegmenterDictionaryExtendedV2, _>(provider, LO_DICT)?
                .map(DataPayload::cast)
                .map(ComplexPayload::Dict);
        }
        if self.th.is_none() {
            self.th = try_load::<SegmenterDictionaryExtendedV2, _>(provider, TH_DICT)?
                .map(DataPayload::cast)
                .map(ComplexPayload::Dict);
        }
        Ok(())
    }

    #[cfg(feature = "serde")]
    pub(crate) fn with_southeast_asian_dictionaries_buffer<D>(
        &mut self,
        provider: &D,
    ) -> Result<(), DataError>
    where
        D: DataProvider<SegmenterDictionaryExtendedV1>
            + DataProvider<SegmenterDictionaryExtendedV2>
            + ?Sized,
    {
        if let Ok(()) = self.with_southeast_asian_dictionaries(provider) {
            return Ok(());
        }
        if self.my.is_none() {
            self.my = try_load::<SegmenterDictionaryExtendedV1, _>(provider, MY_DICT)?
                .map(|p| p.map_project(|a, _| DictionaryBreakData::Char16Trie(a.clone())))
                .map(ComplexPayload::Dict);
        }
        if self.km.is_none() {
            self.km = try_load::<SegmenterDictionaryExtendedV1, _>(provider, KM_DICT)?
                .map(|p| p.map_project(|a, _| DictionaryBreakData::Char16Trie(a.clone())))
                .map(ComplexPayload::Dict);
        }
        if self.lo.is_none() {
            self.lo = try_load::<SegmenterDictionaryExtendedV1, _>(provider, LO_DICT)?
                .map(|p| p.map_project(|a, _| DictionaryBreakData::Char16Trie(a.clone())))
                .map(ComplexPayload::Dict);
        }
        if self.th.is_none() {
            self.th = try_load::<SegmenterDictionaryExtendedV1, _>(provider, TH_DICT)?
                .map(|p| p.map_project(|a, _| DictionaryBreakData::Char16Trie(a.clone())))
                .map(ComplexPayload::Dict);
        }
        Ok(())
    }

    pub(crate) fn try_new<D>(provider: &D) -> Result<Self, DataError>
    where
        D: DataProvider<SegmenterBreakGraphemeClusterV1> + ?Sized,
    {
        Ok(Self {
            grapheme: GraphemeClusterSegmenter::try_new_unstable(provider)?,
            my: None,
            km: None,
            lo: None,
            th: None,
            ja: None,
        })
    }

    #[cfg(feature = "unstable")]
    pub(crate) fn try_new_neo<D>(provider: &D) -> Result<Self, DataError>
    where
        D: DataProvider<SegmenterBreakGraphemeClusterV2> + ?Sized,
    {
        Ok(Self {
            grapheme: GraphemeClusterSegmenter::try_new_neo_unstable(provider)?,
            my: None,
            km: None,
            lo: None,
            th: None,
            ja: None,
        })
    }
}

fn try_load<M: DataMarker, P: DataProvider<M> + ?Sized>(
    provider: &P,
    model: &'static DataMarkerAttributes,
) -> Result<Option<DataPayload<M>>, DataError> {
    provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes(model),
            metadata: {
                let mut m = DataRequestMetadata::default();
                m.silent = true;
                m.attributes_prefix_match = true;
                m
            },
        })
        .allow_identifier_not_found()
        .map(|r| r.map(|r| r.payload))
}

#[cfg(feature = "compiled_data")]
fn try_load_static<M: DataMarker, P: DataProvider<M> + ?Sized>(
    provider: &P,
    model: &'static DataMarkerAttributes,
) -> Result<Option<&'static <M::DataStruct as yoke::Yokeable<'static>>::Output>, DataError> {
    provider
        .load(DataRequest {
            id: DataIdentifierBorrowed::for_marker_attributes(model),
            metadata: {
                let mut m = DataRequestMetadata::default();
                m.silent = true;
                m.attributes_prefix_match = true;
                m
            },
        })
        .allow_identifier_not_found()
        .map(|r| r.and_then(|r| r.payload.get_static()))
}

#[cfg(test)]
#[track_caller]
fn check_complex(s: &str, expected: &[&str], segmenter: ComplexPayloadBorrowed<'_>) {
    use itertools::Itertools;

    let segments = [0]
        .into_iter()
        .chain(segmenter.segment_str(s, GraphemeClusterSegmenter::new(), 0))
        .tuple_windows()
        .map(|(a, b)| &s[a..b])
        .collect::<Vec<_>>();
    assert_eq!(segments, expected, "{s}");

    let segments = [0]
        .into_iter()
        .chain(segmenter.segment_utf8(s.as_bytes(), GraphemeClusterSegmenter::new(), 0))
        .tuple_windows()
        .map(|(a, b)| &s[a..b])
        .collect::<Vec<_>>();
    assert_eq!(segments, expected, "{s}");

    let utf16: Vec<u16> = s.encode_utf16().collect();
    let expected = expected
        .iter()
        .copied()
        .map(|s| s.encode_utf16().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let iter = [0]
        .into_iter()
        .chain(segmenter.segment_utf16(&utf16, GraphemeClusterSegmenter::new(), 0))
        .tuple_windows()
        .map(|(a, b)| &utf16[a..b])
        .collect::<Vec<_>>();
    assert_eq!(iter, expected, "{s}");
}

#[cfg(test)]
#[cfg(feature = "serde")]
mod tests {
    use super::*;

    #[test]
    fn thai() {
        let mut lstm = ComplexPayloadsBorrowed::new();
        lstm.with_southeast_asian_lstms();
        let mut dict = ComplexPayloadsBorrowed::new();
        dict.with_southeast_asian_dictionaries();

        check_complex(
            "ภาษาไทยภาษาไทย",
            &["ภาษา", "ไทย", "ภาษา", "ไทย"],
            lstm.select(ComplexScript::Thai).unwrap(),
        );
        check_complex(
            "ภาษาไทยภาษาไทย",
            &["ภาษา", "ไทย", "ภาษา", "ไทย"],
            dict.select(ComplexScript::Thai).unwrap(),
        );
    }
}
