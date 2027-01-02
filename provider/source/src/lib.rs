// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

// https://github.com/unicode-org/icu4x/blob/main/documents/process/boilerplate.md#library-annotations
// #![cfg_attr(not(any(test, doc)), no_std)]
// #![cfg_attr(
//     not(test),
//     deny(
//         clippy::indexing_slicing,
//         clippy::unwrap_used,
//         clippy::expect_used,
//         clippy::panic,
//     )
// )]
#![warn(missing_docs)]

//! `icu_provider_source` defines [`SourceDataProvider`], the authorative ICU4X [`DataProvider`] that produces data from
//! CLDR and ICU sources.
//!
//! [`SourceDataProvider`] is mainly intended as a source for the `icu_provider_export` crate,
//! which can be used to transform the data into a more efficient format.
//!
//! # Cargo features
//!
//! * `networking`
//!   * enables networking support to download CLDR and ICU source data from GitHub
//! * `unstable`
//!   * enables unstable data markers

use cldr_cache::CldrCache;
use elsa::sync::FrozenMap;
use icu::calendar::{Date, Iso};
use icu::time::Time;
use icu::time::zone::UtcOffset;
use icu_provider::prelude::*;
use source::{AbstractFs, RscdCache, SerdeCache, TzdbCache};
use std::collections::{BTreeSet, HashSet};
use std::fmt::Debug;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

mod calendar;
mod casemap;
mod characters;
mod cldr_serde;
mod collator;
#[cfg(feature = "unstable")]
mod currency;
mod datetime;
mod debug_provider;
mod decimal;
#[cfg(feature = "unstable")]
mod displaynames;
mod duration;
mod helpers;
mod list;
mod locale;
mod normalizer;
#[cfg(feature = "unstable")]
mod percent;
#[cfg(feature = "unstable")]
mod personnames;
mod plurals;
mod properties;
#[cfg(feature = "unstable")]
mod relativetime;
mod segmenter;
mod time_zones;
#[cfg(feature = "unstable")]
mod transforms;
#[cfg(feature = "unstable")]
mod units;

mod cldr_cache;
mod source;

#[cfg(test)]
mod tests;

/// An [`ExportableProvider`](icu_provider::export::ExportableProvider) backed by raw CLDR and ICU data.
///
/// This provider covers all markers that are used by ICU4X. It is intended as the canonical
/// provider for `ExportDriver::export`.
///
/// If a required data source has not been set, `DataProvider::load` will
/// fail with the appropriate error:
/// * [`is_missing_cldr_error`](Self::is_missing_cldr_error)
/// * [`is_missing_icuexport_error`](Self::is_missing_icuexport_error)
/// * [`is_missing_segmenter_lstm_error`](Self::is_missing_segmenter_lstm_error)
/// * [`is_missing_rscd_error`](Self::is_missing_rscd_error)
/// * [`is_missing_tzdb_error`](Self::is_missing_tzdb_error)
#[allow(clippy::exhaustive_structs)] // any information will be added to SourceData
#[derive(Debug, Clone)]
pub struct SourceDataProvider {
    cldr_paths: Option<Arc<CldrCache>>,
    icuexport_paths: Option<Arc<SerdeCache>>,
    segmenter_lstm_paths: Option<Arc<SerdeCache>>,
    tzdb_paths: Option<Arc<TzdbCache>>,
    rscd_paths: Option<Arc<RscdCache>>,
    trie_type: TrieType,
    collation_root_han: CollationRootHan,
    alt_variants: HashSet<AltVariantKind>,
    pub(crate) timezone_horizon: time_zones::Timestamp,
    #[expect(clippy::type_complexity)] // not as complex as it appears
    requests_cache: Arc<
        FrozenMap<
            DataMarkerInfo,
            Box<OnceLock<Result<HashSet<DataIdentifierCow<'static>>, DataError>>>,
        >,
    >,
}

macro_rules! cb {
    ($($marker_ty:ty:$marker:ident,)+ #[unstable] $($emarker_ty:ty:$emarker:ident,)+) => {
        icu_provider::export::make_exportable_provider!(SourceDataProvider, [
            $($marker_ty,)+
            $(#[cfg(feature = "unstable")] $emarker_ty,)+
        ]);
    }
}
extern crate alloc;
icu_provider_registry::registry!(cb);

icu_provider::marker::impl_data_provider_never_marker!(SourceDataProvider);

impl SourceDataProvider {
    /// The CLDR JSON tag that has been verified to work with this version of `SourceDataProvider`.
    pub const TESTED_CLDR_TAG: &'static str = "49.0.0";

    /// The ICU export tag that has been verified to work with this version of `SourceDataProvider`.
    pub const TESTED_ICUEXPORT_TAG: &'static str = "release-79.1";

    /// The segmentation LSTM model tag that has been verified to work with this version of `SourceDataProvider`.
    pub const TESTED_SEGMENTER_LSTM_TAG: &'static str = "v0.1.0";

    /// The Unicode version tag that has been verified to work with this version of `SourceDataProvider`.
    pub const TESTED_UNICODE_TAG: &'static str = "18.0.0";

    /// Deprecated, see [`Self::TESTED_UNICODE_TAG`].
    #[deprecated(since = "2.3.0", note = "use `TESTED_UNICODE_TAG`")]
    pub const TESTED_UCD_TAG: &'static str = Self::TESTED_UNICODE_TAG;

    /// The TZDB tag that has been verified to work with this version of `SourceDataProvider`.
    pub const TESTED_TZDB_TAG: &'static str = "2026f";

    /// A provider using the data that has been verified to work with this version of `SourceDataProvider`.
    ///
    /// See [`TESTED_CLDR_TAG`](Self::TESTED_CLDR_TAG),
    /// [`TESTED_ICUEXPORT_TAG`](Self::TESTED_ICUEXPORT_TAG),
    /// [`TESTED_SEGMENTER_LSTM_TAG`](Self::TESTED_SEGMENTER_LSTM_TAG),
    /// [`TESTED_UNICODE_TAG`](Self::TESTED_UNICODE_TAG),
    /// [`TESTED_TZDB_TAG`](Self::TESTED_TZDB_TAG).
    ///
    /// ✨ *Enabled with the `networking` Cargo feature.*
    #[cfg(feature = "networking")]
    #[expect(clippy::new_without_default)]
    pub fn new() -> Self {
        // Singleton so that all instantiations share the same cache.
        static SINGLETON: OnceLock<SourceDataProvider> = OnceLock::new();
        SINGLETON
            .get_or_init(|| {
                Self::new_custom()
                    .with_cldr_for_tag(Self::TESTED_CLDR_TAG)
                    .with_icuexport_for_tag(Self::TESTED_ICUEXPORT_TAG)
                    .with_segmenter_lstm_for_tag(Self::TESTED_SEGMENTER_LSTM_TAG)
                    .with_tzdb_for_tag(Self::TESTED_TZDB_TAG)
                    .with_unicode_rscd_for_tag(Self::TESTED_UNICODE_TAG)
            })
            .clone()
    }

    /// A provider with no source data. Without adding more sources, most `load` methods
    /// will return errors.
    ///
    /// Use [`with_cldr`](Self::with_cldr), [`with_icuexport`](Self::with_icuexport),
    /// [`with_segmenter_lstm`](Self::with_segmenter_lstm) to set data sources.
    pub fn new_custom() -> Self {
        Self {
            cldr_paths: None,
            icuexport_paths: None,
            segmenter_lstm_paths: None,
            tzdb_paths: None,
            rscd_paths: None,
            trie_type: Default::default(),
            timezone_horizon: time_zones::Timestamp::try_offset_only_from_str(
                "2015-01-01T00:00:00Z",
                Default::default(),
            )
            .unwrap(),
            collation_root_han: Default::default(),
            alt_variants: Default::default(),
            requests_cache: Default::default(),
        }
    }

    /// Adds CLDR source data to the provider. The root should point to a local
    /// `cldr-{tag}-json-full` directory or ZIP file (see
    /// [GitHub releases](https://github.com/unicode-org/cldr-json/releases)).
    pub fn with_cldr(self, root: &Path) -> Result<Self, DataError> {
        Ok(Self {
            cldr_paths: Some(Arc::new(CldrCache::new(AbstractFs::new(root)?))),
            ..self
        })
    }

    /// Adds ICU export source data to the provider. The path should point to a local
    /// `icuexportdata_{tag}` directory or ZIP file (see [GitHub releases](
    /// https://github.com/unicode-org/icu/releases)).
    pub fn with_icuexport(self, root: &Path) -> Result<Self, DataError> {
        Ok(Self {
            icuexport_paths: Some(Arc::new(SerdeCache::new(AbstractFs::new(root)?))),
            ..self
        })
    }

    /// Adds segmenter LSTM source data to the provider. The path should point to a local
    /// `models` directory or ZIP file (see [GitHub releases](
    /// https://github.com/unicode-org/lstm_word_segmentation/releases)).
    pub fn with_segmenter_lstm(self, root: &Path) -> Result<Self, DataError> {
        Ok(Self {
            segmenter_lstm_paths: Some(Arc::new(SerdeCache::new(AbstractFs::new(root)?))),
            ..self
        })
    }

    /// Deprecated, see [`Self::with_unicode_rscd`].
    #[deprecated(since = "2.3.0", note = "use .with_unicode_rscd")]
    pub fn with_unihan(self, _root: &Path) -> Result<Self, DataError> {
        panic!(
            "Use `.with_unicode_rscd` to set Repertoire-synchronized Character Data, which includes Unihan data."
        );
    }

    /// Deprecated
    #[deprecated(since = "2.3.0", note = "use .with_unicode_rscd")]
    pub fn with_ucd(self, _root: &Path) -> Result<Self, DataError> {
        panic!(
            "Use `.with_unicode_rscd` to set Repertoire-synchronized Character Data, which includes UCD data."
        );
    }

    /// Adds a Unicode Repertoire-synchronized Character Data source data to the provider. The path should
    /// point to a directory structure matching as described in <https://www.unicode.org/reports/tr44/tr44-37.html#Directory_Structure>.
    pub fn with_unicode_rscd(self, root: &Path) -> Result<Self, DataError> {
        Ok(Self {
            rscd_paths: Some(Arc::new(RscdCache::new(AbstractFs::new(root)?))),
            ..self
        })
    }

    /// Adds timezone database source data to the provider. The path should point to a local
    /// `tz` directory or ZIP file (see [GitHub](https://github.com/eggert/tz)).
    pub fn with_tzdb(self, root: &Path) -> Result<Self, DataError> {
        Ok(Self {
            tzdb_paths: Some(Arc::new(TzdbCache::new(AbstractFs::new(root)?))),
            ..self
        })
    }

    /// Adds CLDR source data to the provider. The data will be downloaded from GitHub
    /// using the given tag (see [GitHub releases](https://github.com/unicode-org/cldr-json/releases)).
    ///
    /// Also see: [`TESTED_CLDR_TAG`](Self::TESTED_CLDR_TAG)
    ///
    /// ✨ *Enabled with the `networking` Cargo feature.*
    #[cfg(feature = "networking")]
    pub fn with_cldr_for_tag(self, tag: &str) -> Self {
        Self {
            cldr_paths: Some(Arc::new(CldrCache::new(AbstractFs::new_zip_from_url(
                format!(
                    "https://github.com/unicode-org/cldr-json/releases/download/{tag}/cldr-{tag}-json-full.zip",
                ),
            )))),
            ..self
        }
    }

    /// Adds ICU export source data to the provider. The data will be downloaded from GitHub
    /// using the given tag (see [GitHub releases](https://github.com/unicode-org/icu/releases)).
    ///
    /// Also see: [`TESTED_ICUEXPORT_TAG`](Self::TESTED_ICUEXPORT_TAG)
    ///
    /// ✨ *Enabled with the `networking` Cargo feature.*
    #[cfg(feature = "networking")]
    pub fn with_icuexport_for_tag(self, tag: &str) -> Self {
        let url = if (tag.starts_with("release") && tag < "release-78.1")
            || (tag.starts_with("icu4x/") && tag < "icu4x/2026-01-01")
        {
            // Legacy naming scheme
            format!(
                "https://github.com/unicode-org/icu/releases/download/{tag}/icuexportdata_{}.zip",
                tag.replace('/', "-")
            )
        } else {
            format!(
                "https://github.com/unicode-org/icu/releases/download/{tag}/icu4x-icuexportdata-{}.zip",
                tag.replace("release-", "")
                    .replace("icu4x/", "")
                    .replace('/', "-")
            )
        };
        Self {
            icuexport_paths: Some(Arc::new(SerdeCache::new(AbstractFs::new_zip_from_url(url)))),
            ..self
        }
    }

    /// Adds segmenter LSTM source data to the provider. The data will be downloaded from GitHub
    /// using the given tag (see [GitHub releases](https://github.com/unicode-org/lstm_word_segmentation/releases)).
    ///
    /// Also see: [`TESTED_SEGMENTER_LSTM_TAG`](Self::TESTED_SEGMENTER_LSTM_TAG)
    ///
    /// ✨ *Enabled with the `networking` Cargo feature.*
    #[cfg(feature = "networking")]
    pub fn with_segmenter_lstm_for_tag(self, tag: &str) -> Self {
        Self {
            segmenter_lstm_paths: Some(Arc::new(SerdeCache::new(AbstractFs::new_zip_from_url(
                format!(
                    "https://github.com/unicode-org/lstm_word_segmentation/releases/download/{tag}/models.zip"
                ),
            )))),
            ..self
        }
    }

    /// Deprecated, see [`Self::with_unicode_rscd_for_tag`].
    ///
    /// ✨ *Enabled with the `networking` Cargo feature.*
    #[cfg(feature = "networking")]
    #[deprecated(since = "2.3.0", note = "use .with_unicode_rscd_for_tag")]
    pub fn with_unihan_for_tag(self, _tag: &str) -> Self {
        panic!("Use `.with_unicode_rscd_for_tag` to set UCD data, which includes Unihan data.");
    }

    /// Deprecated, see [`Self::with_unicode_rscd_for_tag`].
    ///
    /// ✨ *Enabled with the `networking` Cargo feature.*
    #[cfg(feature = "networking")]
    #[deprecated(since = "2.3.0", note = "use .with_unicode_rscd_for_tag")]
    pub fn with_ucd_for_tag(self, tag: &str) -> Self {
        self.with_unicode_rscd_for_tag(tag)
    }

    /// Adds Unicode source data to the provider. The data will be downloaded from
    /// <https://unicode.org/Public> using the given version tag.
    ///
    /// Also see: [`TESTED_UNICODE_TAG`](Self::TESTED_UNICODE_TAG)
    ///
    /// ✨ *Enabled with the `networking` Cargo feature.*
    #[cfg(feature = "networking")]
    pub fn with_unicode_rscd_for_tag(self, tag: &str) -> Self {
        Self {
            rscd_paths: Some(Arc::new(RscdCache::new(AbstractFs::new_from_url(format!(
                "https://www.unicode.org/Public/{tag}/"
            ))))),
            ..self
        }
    }

    /// Adds timezone database source data to the provider. The data will be downloaded from GitHub
    /// using the given tag (see [GitHub](https://github.com/eggert/tz)).
    ///
    /// Also see: [`TESTED_SEGMENTER_LSTM_TAG`](Self::TESTED_SEGMENTER_LSTM_TAG)
    ///
    /// ✨ *Enabled with the `networking` Cargo feature.*
    #[cfg(feature = "networking")]
    pub fn with_tzdb_for_tag(self, tag: &str) -> Self {
        Self {
            tzdb_paths: Some(Arc::new(TzdbCache::new(AbstractFs::new_tar_from_url(
                format!("https://www.iana.org/time-zones/repository/releases/tzdata{tag}.tar.gz",),
            )))),
            ..self
        }
    }

    const MISSING_CLDR_ERROR: DataError =
        DataError::custom("Missing CLDR data. Use `.with_cldr[_for_tag]` to set CLDR data.");

    const MISSING_ICUEXPORT_ERROR: DataError =
        DataError::custom("Missing ICU data. Use `.with_icuexport[_for_tag]` to set ICU data.");

    const MISSING_SEGMENTER_LSTM_ERROR: DataError = DataError::custom(
        "Missing segmenter data. Use `.with_segmenter_lstm[_for_tag]` to set segmenter data.",
    );

    const MISSING_RSCD_ERROR: DataError = DataError::custom(
        "Missing Unicode RSCD data. Use `.with_unicode_rscd[_for_tag]` to set Unicode RSCD data.",
    );

    const MISSING_TZDB_ERROR: DataError =
        DataError::custom("Missing tzdb data. Use `.with_tzdb[_for_tag]` to set tzdb data.");

    /// Identifies errors that are due to missing CLDR data.
    pub fn is_missing_cldr_error(mut e: DataError) -> bool {
        e.marker = None;
        e == Self::MISSING_CLDR_ERROR
    }

    /// Identifies errors that are due to missing ICU export data.
    pub fn is_missing_icuexport_error(mut e: DataError) -> bool {
        e.marker = None;
        e == Self::MISSING_ICUEXPORT_ERROR
    }

    /// Identifies errors that are due to missing segmenter LSTM data.
    pub fn is_missing_segmenter_lstm_error(mut e: DataError) -> bool {
        e.marker = None;
        e == Self::MISSING_SEGMENTER_LSTM_ERROR
    }

    /// Identifies errors that are due to missing TZDB data.
    pub fn is_missing_tzdb_error(mut e: DataError) -> bool {
        e.marker = None;
        e == Self::MISSING_TZDB_ERROR
    }

    /// Identifies errors that are due to missing Unicode RSCD data.
    #[deprecated]
    pub fn is_missing_unihan_error(e: DataError) -> bool {
        Self::is_missing_rscd_error(e)
    }

    /// Identifies errors that are due to missing Unicode RSCD data.
    #[deprecated]
    pub fn is_missing_ucd_error(e: DataError) -> bool {
        Self::is_missing_rscd_error(e)
    }

    /// Identifies errors that are due to missing Unicode RSCD data.
    pub fn is_missing_rscd_error(mut e: DataError) -> bool {
        e.marker = None;
        e == Self::MISSING_RSCD_ERROR
    }

    fn cldr(&self) -> Result<&CldrCache, DataError> {
        self.cldr_paths.as_deref().ok_or(Self::MISSING_CLDR_ERROR)
    }

    fn icuexport(&self) -> Result<&SerdeCache, DataError> {
        self.icuexport_paths
            .as_deref()
            .ok_or(Self::MISSING_ICUEXPORT_ERROR)
    }

    fn segmenter_lstm(&self) -> Result<&SerdeCache, DataError> {
        self.segmenter_lstm_paths
            .as_deref()
            .ok_or(Self::MISSING_SEGMENTER_LSTM_ERROR)
    }

    fn rscd(&self) -> Result<&RscdCache, DataError> {
        self.rscd_paths.as_deref().ok_or(Self::MISSING_RSCD_ERROR)
    }

    fn tzdb(&self) -> Result<&TzdbCache, DataError> {
        self.tzdb_paths.as_deref().ok_or(Self::MISSING_TZDB_ERROR)
    }

    /// Set this to use tries optimized for speed instead of data size.
    ///
    /// The tries for the core (UAX #15 but not UAX #46) normalization
    /// forms use the fast trie type regardless of this setting.
    pub fn with_fast_tries(self) -> Self {
        Self {
            trie_type: TrieType::Fast,
            ..self
        }
    }

    /// Set the [`CollationRootHan`] version.
    pub fn with_collation_root_han(self, collation_root_han: CollationRootHan) -> Self {
        Self {
            collation_root_han,
            // Mint a new cache in case a pre-existing one has entries depending
            // on `collation_root_han`.
            requests_cache: Default::default(),
            ..self
        }
    }

    /// Set the [`AltVariantKind`]s to enable when generating data.
    ///
    /// This allows enabling alternative data variants, such as `alt="ascii"` for datetime patterns.
    pub fn with_alt_variants(self, variants: impl IntoIterator<Item = AltVariantKind>) -> Self {
        Self {
            alt_variants: variants.into_iter().collect(),
            requests_cache: Default::default(),
            ..self
        }
    }

    /// Set the timezone horizon from a UTC date.
    ///
    /// Timezone names that have not been in use since before this date are not included,
    /// formatting will fall back to formats like "Germany Time" or "GMT+1".
    ///
    /// Defaults to 2015-01-01, which is a reasonable time frame where people remember
    /// time zone changes.
    pub fn with_timezone_horizon(self, date: Date<Iso>) -> Self {
        Self {
            timezone_horizon: time_zones::Timestamp {
                date,
                time: Time::start_of_day(),
                zone: UtcOffset::zero(),
            },
            ..self
        }
    }

    fn trie_type(&self) -> TrieType {
        self.trie_type
    }

    fn collation_root_han(&self) -> CollationRootHan {
        self.collation_root_han
    }

    /// List the locales for the given CLDR coverage levels
    pub fn locales_for_coverage_levels(
        &self,
        levels: impl IntoIterator<Item = CoverageLevel>,
    ) -> Result<impl IntoIterator<Item = DataLocale>, DataError> {
        self.cldr()?.locales(levels)
    }
}

#[test]
#[cfg(feature = "networking")]
fn test_icu_tags() {
    SourceDataProvider::new()
        .with_icuexport_for_tag("release-78.1")
        .icuexport()
        .unwrap()
        .file_exists("foo")
        .unwrap();
    SourceDataProvider::new()
        .with_icuexport_for_tag("icu4x/2026-07-01/79.x")
        .icuexport()
        .unwrap()
        .file_exists("foo")
        .unwrap();

    // Legacy naming scheme, still supported for older tags
    SourceDataProvider::new()
        .with_icuexport_for_tag("release-77-1")
        .icuexport()
        .unwrap()
        .file_exists("foo")
        .unwrap();
    SourceDataProvider::new()
        .with_icuexport_for_tag("icu4x/2025-05-21/77.x")
        .icuexport()
        .unwrap()
        .file_exists("foo")
        .unwrap();
}

impl SourceDataProvider {
    fn check_req<M: DataMarker>(&self, req: DataRequest) -> Result<(), DataError>
    where
        SourceDataProvider: IterableDataProviderCached<M>,
    {
        if <M as DataMarker>::INFO.is_singleton {
            if !req.id.locale.is_unknown() {
                Err(DataErrorKind::InvalidRequest)
            } else {
                Ok(())
            }
        } else if !self.populate_requests_cache()?.contains(&req.id.as_cow()) {
            Err(DataErrorKind::IdentifierNotFound)
        } else {
            Ok(())
        }
        .map_err(|e| e.with_req(<M as DataMarker>::INFO, req))
    }
}

#[test]
fn test_check_req() {
    use icu::locale::data_locale;
    use icu_provider::hello_world::*;

    #[allow(non_local_definitions)] // test-scoped, only place that uses it
    impl DataProvider<HelloWorldV1> for SourceDataProvider {
        fn load(&self, req: DataRequest) -> Result<DataResponse<HelloWorldV1>, DataError> {
            HelloWorldProvider.load(req)
        }
    }

    #[allow(non_local_definitions)] // test-scoped, only place that uses it
    impl IterableDataProviderCached<HelloWorldV1> for SourceDataProvider {
        fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError> {
            Ok(HelloWorldProvider.iter_ids()?.into_iter().collect())
        }
    }

    let provider = SourceDataProvider::new_testing();
    assert!(
        provider
            .check_req::<HelloWorldV1>(DataRequest {
                id: DataIdentifierBorrowed::for_locale(&data_locale!("fi")),
                ..Default::default()
            })
            .is_ok()
    );
    assert!(
        provider
            .check_req::<HelloWorldV1>(DataRequest {
                id: DataIdentifierBorrowed::for_locale(&data_locale!("arc")),
                ..Default::default()
            })
            .is_err()
    );
}

impl SourceDataProvider {
    /// Returns whether the primary and fallback values loaded by `load_pair` differ
    /// for `locale` or any of its fallback ancestors under `fallbacker`.
    ///
    /// Used for CLDR JSON files (such as `dateFields.json` and `units.json`) whose
    /// width aliases in `root` are resolved into every locale. A locale whose value
    /// equals its fallback still needs an entry whenever an ancestor differs, so
    /// runtime lookup does not fall back to the ancestor's distinct entry instead of
    /// the fallback width/marker.
    #[cfg(any(feature = "unstable", test))]
    pub(crate) fn differs_in_fallback_chain<T: PartialEq>(
        fallbacker: &icu::locale::fallback::LocaleFallbackerWithConfig<'_>,
        locale: DataLocale,
        mut load_pair: impl FnMut(&DataLocale) -> Result<(Option<T>, Option<T>), DataError>,
    ) -> Result<bool, DataError> {
        let mut iter = fallbacker.fallback_for(locale);
        loop {
            let loc = iter.get();
            let (primary, fallback) = load_pair(loc)?;
            if primary.is_some() && primary != fallback {
                return Ok(true);
            }
            if loc.is_unknown() {
                return Ok(false);
            }
            iter.step();
        }
    }
}

#[test]
fn test_differs_in_fallback_chain() {
    use icu::locale::{LocaleFallbacker, data_locale};

    let provider = SourceDataProvider::new_testing();
    let fallbacker = LocaleFallbacker::try_new_unstable(&provider).unwrap();
    let fallbacker = fallbacker.for_config(Default::default());

    type Pair = (Option<i32>, Option<i32>);
    let differs = |locale: DataLocale, map: &dyn Fn(&DataLocale) -> Pair| {
        SourceDataProvider::differs_in_fallback_chain(&fallbacker, locale, |loc| Ok(map(loc)))
            .unwrap()
    };

    // `und` where primary == fallback -> false.
    assert!(!differs(data_locale!("und"), &|_| (Some(1), Some(1))));

    // Leaf locale differing from fallback -> true.
    assert!(differs(data_locale!("en"), &|loc| {
        if *loc == data_locale!("en") {
            (Some(2), Some(1))
        } else {
            (Some(1), Some(1))
        }
    }));

    // Child (`en-001`) matches fallback while parent (`en`) differs -> true.
    assert!(differs(data_locale!("en-001"), &|loc| {
        if *loc == data_locale!("en") {
            (Some(2), Some(1))
        } else {
            (Some(1), Some(1))
        }
    }));

    // Child (`en-001`), parent (`en`), and `und` all equal -> false.
    assert!(!differs(data_locale!("en-001"), &|_| (Some(1), Some(1))));

    // Missing intermediate locale `(None, None)` skips cleanly to parent.
    assert!(differs(data_locale!("en-001"), &|loc| {
        if *loc == data_locale!("en-001") {
            (None, None)
        } else if *loc == data_locale!("en") {
            (Some(2), Some(1))
        } else {
            (Some(1), Some(1))
        }
    }));
}

trait IterableDataProviderCached<M: DataMarker>: DataProvider<M> {
    fn iter_ids_cached(&self) -> Result<HashSet<DataIdentifierCow<'static>>, DataError>;
}

impl SourceDataProvider {
    fn populate_requests_cache<M: DataMarker>(
        &self,
    ) -> Result<&HashSet<DataIdentifierCow<'_>>, DataError>
    where
        SourceDataProvider: IterableDataProviderCached<M>,
    {
        self.requests_cache
            .insert_with(M::INFO, || Box::new(OnceLock::new()))
            // write lock gets dropped here, `iter_ids_cached` might be expensive
            .get_or_init(|| self.iter_ids_cached())
            .as_ref()
            .map_err(|&e| e)
    }
}

impl<M: DataMarker> IterableDataProvider<M> for SourceDataProvider
where
    SourceDataProvider: IterableDataProviderCached<M>,
{
    fn iter_ids(&self) -> Result<BTreeSet<DataIdentifierCow<'_>>, DataError> {
        Ok(if <M as DataMarker>::INFO.is_singleton {
            [Default::default()].into_iter().collect()
        } else {
            self.populate_requests_cache()?
                .iter()
                .map(|id| id.as_borrowed().as_cow())
                .collect()
        })
    }
}

/// Specifies the collation Han database to use.
///
/// Unihan is more precise but significantly increases data size. See
/// <https://github.com/unicode-org/icu/blob/main/docs/userguide/icu::data/buildtool.md#collation-ucadata>
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CollationRootHan {
    /// Implicit
    #[serde(rename = "implicit")]
    #[default]
    Implicit,
    /// Unihan
    #[serde(rename = "unihan")]
    Unihan,
}

impl std::fmt::Display for CollationRootHan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        match self {
            CollationRootHan::Implicit => write!(f, "implicithan"),
            CollationRootHan::Unihan => write!(f, "unihan"),
        }
    }
}

/// Specifies an alt variant to enable when generating data.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum AltVariantKind {
    /// `alt="ascii"` on certain datetime patterns.
    ///
    /// Intended for compatibility with older websites.
    DatetimeAscii,
    /// Use `alt="short"` for `//ldml/localeDisplayNames/territories/territory[@type="HK"]`.
    LocaleNamesRegionHkShort,
    /// Use `alt="short"` for `//ldml/localeDisplayNames/territories/territory[@type="MO"]`.
    LocaleNamesRegionMoShort,
    /// Use `alt="variant"` for `//ldml/localeDisplayNames/territories/territory[@type="FK"]`.
    LocaleNamesRegionFkVariant,
    /// Use `alt="short"` for `//ldml/localeDisplayNames/territories/territory[@type="PS"]`.
    LocaleNamesRegionPsShort,
}

/// A language's CLDR coverage level.
///
/// In ICU4X, these are disjoint sets: a language belongs to a single coverage level. This
/// contrasts with CLDR usage, where these levels are understood to be additive (i.e., "basic"
/// includes all language with "basic", or better coverage). The ICU4X semantics allow
/// generating different data files for different coverage levels without duplicating data.
/// However, the data itself is still additive (e.g. for fallback to work correctly), so data
/// for moderate (basic) languages should only be loaded if modern (modern and moderate) data
/// is already present.
#[derive(Debug, Copy, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize, Hash)]
#[non_exhaustive]
#[serde(rename_all = "camelCase")]
pub enum CoverageLevel {
    /// Locales listed as modern coverage targets by the CLDR subcomittee.
    ///
    /// This is the highest level of coverage.
    Modern,
    /// Locales listed as moderate, but not modern, coverage targets by the CLDR subcomittee.
    ///
    /// This is a medium level of coverage.
    Moderate,
    /// Locales listed as basic, but not moderate or modern, coverage targets by the CLDR subcomittee.
    ///
    /// This is the lowest level of coverage.
    Basic,
}

/// Specifies the trie type to use.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
enum TrieType {
    /// Fast tries are optimized for speed
    #[serde(rename = "fast")]
    Fast,
    /// Small tries are optimized for size
    #[serde(rename = "small")]
    #[default]
    Small,
}

impl From<TrieType> for icu::collections::codepointtrie::TrieType {
    fn from(other: TrieType) -> Self {
        match other {
            TrieType::Fast => Self::Fast,
            TrieType::Small => Self::Small,
        }
    }
}

impl std::fmt::Display for TrieType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        match self {
            TrieType::Fast => write!(f, "fast"),
            TrieType::Small => write!(f, "small"),
        }
    }
}

struct DataHasher(twox_hash::XxHash64);

impl DataHasher {
    pub fn new() -> Self {
        Self(twox_hash::XxHash64::with_seed(0))
    }
}

impl std::hash::Hasher for DataHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0.finish()
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        self.0.write(bytes);
    }

    // Multi-byte integers must use little-endian byte order for portability
    // across endiannesses. See icu4x#8801.
    #[inline]
    fn write_u16(&mut self, i: u16) {
        self.write(&i.to_le_bytes());
    }

    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.write(&i.to_le_bytes());
    }

    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.write(&i.to_le_bytes());
    }

    #[inline]
    fn write_u128(&mut self, i: u128) {
        self.write(&i.to_le_bytes());
    }

    // This override is important for portability, we always need to
    // hash a usize as the same number of bytes. See icu4x#8356.
    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.write_u64(i as u64);
    }

    #[inline]
    fn write_isize(&mut self, i: isize) {
        self.write_i64(i as i64);
    }
}

pub(crate) static WARNING_FILE: OnceLock<Mutex<BufWriter<File>>> = OnceLock::new();

/// Set the warning file to be used for logging warnings.
///
/// If a warning file is set, it will be used to log warnings that occur during
/// data loading.
pub fn set_warning_file(file: File) -> Result<(), File> {
    WARNING_FILE
        .set(Mutex::new(BufWriter::new(file)))
        .map_err(|mutex_buf_writer| mutex_buf_writer.into_inner().unwrap().into_inner().unwrap())
}

/// Flush the warning file if it is set.
pub fn flush_warning_file() -> std::io::Result<()> {
    if let Some(mutex) = WARNING_FILE.get() {
        let mut warning_file = mutex.lock().expect("poison");
        warning_file.flush()
    } else {
        Ok(())
    }
}
