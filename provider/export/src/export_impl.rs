// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::{
    DataLocaleFamilyAnnotations, DeduplicationStrategy, ExportDriver, ExportMetadata,
    OverlayDeduplicationStrategy,
};
use icu_locale_fallback::{LocaleFallbackIterator, LocaleFallbacker, LocaleFallbackerWithConfig};
use icu_provider::export::*;
use icu_provider::prelude::*;
use std::borrow::Borrow;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;
use writeable::Writeable;

#[cfg(not(feature = "rayon"))]
trait IntoParallelIterator: IntoIterator + Sized {
    fn into_par_iter(self) -> <Self as IntoIterator>::IntoIter {
        self.into_iter()
    }
}
#[cfg(not(feature = "rayon"))]
impl<T: IntoIterator> IntoParallelIterator for T {}
#[cfg(feature = "rayon")]
use rayon::prelude::*;

type PayloadMap<'a> = HashMap<DataIdentifierCow<'a>, DataPayload<ExportMarker>>;

impl ExportDriver {
    pub(crate) fn export_dyn(
        mut self,
        provider: &dyn ExportableProvider,
        sink: &mut dyn DataExporter,
    ) -> Result<ExportMetadata, DataError> {
        if !self.attributes_filters.contains_key("segmenter") {
            self = self.with_segmenter_models([
                "cjdict".into(),
                "burmesedict".into(),
                "khmerdict".into(),
                "laodict".into(),
                "thaidict".into(),
                "Burmese_codepoints_exclusive_model4_heavy".into(),
                "Khmer_codepoints_exclusive_model4_heavy".into(),
                "Lao_codepoints_exclusive_model4_heavy".into(),
                "Thai_codepoints_exclusive_model4_heavy".into(),
            ]);
        }
        if !self.attributes_filters.contains_key("collator") {
            self = self.with_additional_collations([]);
        }

        let markers = self
            .markers
            .take()
            .unwrap_or_else(|| provider.supported_markers());

        if markers.is_empty() {
            log::warn!("No markers selected");
        }

        log::info!(
            "Datagen configured with {}, and these locales: {:?}",
            match self.deduplication_strategy {
                DeduplicationStrategy::Maximal => "maximal deduplication",
                DeduplicationStrategy::RetainBaseLanguages =>
                    "deduplication retaining base languages",
                DeduplicationStrategy::None => "no deduplication",
            },
            if self.include_full {
                vec!["<all>".to_string()]
            } else {
                let mut sorted_locale_strs = self
                    .requested_families
                    .iter()
                    .map(|(l, a)| {
                        let mut s = String::new();
                        let _infallible = a.write_to(&mut s);
                        let _infallible = l.write_to(&mut s);
                        s
                    })
                    .collect::<Vec<_>>();
                sorted_locale_strs.sort_unstable();
                sorted_locale_strs
            }
        );

        let active_overlays = resolve_active_overlays(
            &markers,
            self.overlay_deduplication_strategy,
            sink.is_exact_version_only(),
        );
        let referenced_bases: HashSet<DataMarkerInfo> = active_overlays.values().copied().collect();
        let waves = topological_export_waves(markers, &active_overlays)?;

        let sink_ref = &*sink;
        let mut base_payloads: HashMap<DataMarkerInfo, PayloadMap<'_>> = HashMap::new();
        for wave in waves {
            let wave_bases: Vec<(DataMarkerInfo, Option<PayloadMap<'_>>)> = wave
                .into_par_iter()
                .map(|marker| {
                    let overlay_base = active_overlays
                        .get(&marker)
                        .map(|&base_marker| (base_marker, &base_payloads[&base_marker]));
                    let capture_payloads = referenced_bases.contains(&marker);
                    let captured = self.export_marker(
                        marker,
                        provider,
                        sink_ref,
                        overlay_base,
                        capture_payloads,
                    )?;
                    Ok((marker, captured))
                })
                .collect::<Result<_, DataError>>()?;

            for (marker, captured) in wave_bases {
                if let Some(payloads) = captured {
                    base_payloads.insert(marker, payloads);
                }
            }
        }

        let exporter = sink.close()?;

        Ok(ExportMetadata { exporter })
    }

    fn load_with_fallback(
        &self,
        provider: &dyn ExportableProvider,
        marker: DataMarkerInfo,
        id: DataIdentifierBorrowed<'_>,
    ) -> Option<Result<DataResponse<ExportMarker>, DataError>> {
        log::trace!("Generating marker/locale: {marker:?}/{id}");
        let mut metadata = DataRequestMetadata::default();
        metadata.silent = true;
        // Lazy-compute the fallback iterator so that we don't always require CLDR data
        let mut locale_iter: Option<LocaleFallbackIterator> = None;
        loop {
            let req = DataRequest {
                id: DataIdentifierBorrowed::for_marker_attributes_and_locale(
                    id.marker_attributes,
                    locale_iter.as_ref().map(|i| i.get()).unwrap_or(id.locale),
                ),
                metadata,
            };
            match provider.load_data(marker, req).allow_identifier_not_found() {
                Ok(Some(data_response)) => {
                    if let Some(iter) = locale_iter.as_ref()
                        && iter.get().is_unknown()
                        && !id.locale.is_unknown()
                    {
                        log::debug!("Falling back to und: {marker:?}/{id}");
                    }
                    return Some(Ok(data_response));
                }
                Ok(None) => {
                    if let Some(iter) = locale_iter.as_mut() {
                        if iter.get().is_unknown() {
                            log::debug!("Could not find data for: {marker:?}/{id}");
                            return None;
                        }
                        iter.step();
                    } else {
                        locale_iter = Some(
                            self.fallbacker
                                .for_config(marker.fallback_config)
                                .fallback_for(*id.locale),
                        )
                    }
                }
                Err(e) => return Some(Err(e.with_req(marker, req))),
            }
        }
    }

    fn export_singleton_marker(
        &self,
        marker: DataMarkerInfo,
        provider: &dyn ExportableProvider,
        sink: &dyn DataExporter,
        instant1: Instant,
        mut flush_metadata: FlushMetadata,
    ) -> Result<(), DataError> {
        let supported = provider.iter_ids_for_marker(marker)?;
        if supported.len() != 1 || !supported.first().unwrap().is_unknown() {
            return Err(
                DataError::custom("Invalid supported locales for singleton marker")
                    .with_marker(marker),
            );
        }

        let response = provider
            .load_data(marker, Default::default())
            .map_err(|e| e.with_req(marker, Default::default()))?;

        let transform_duration = instant1.elapsed();

        if marker.has_checksum {
            flush_metadata.checksum = response.metadata.checksum;
        } else if response.metadata.checksum.is_some() {
            log::warn!("{marker:?} returns a checksum, but it's not configured to");
        }

        sink.flush_singleton(marker, &response.payload, flush_metadata)
            .map_err(|e| e.with_req(marker, Default::default()))?;

        let final_duration = instant1.elapsed();
        let flush_duration = final_duration - transform_duration;

        if final_duration > Duration::new(0, 500_000_000) {
            // Print durations if the marker took longer than 500 ms
            log::info!(
                "Generated marker {marker:?} ({}, flushed in {})",
                DisplayDuration(final_duration),
                DisplayDuration(flush_duration)
            );
        } else {
            log::info!("Generated marker {marker:?}");
        }
        Ok(())
    }

    fn export_marker<'a>(
        &self,
        marker: DataMarkerInfo,
        provider: &'a dyn ExportableProvider,
        sink: &dyn DataExporter,
        overlay_base: Option<(DataMarkerInfo, &PayloadMap<'a>)>,
        capture_payloads: bool,
    ) -> Result<Option<PayloadMap<'a>>, DataError> {
        log::trace!("Generating marker {marker:?}");
        let instant1 = Instant::now();

        let mut flush_metadata = FlushMetadata::default();
        flush_metadata.supports_dry_provider = matches!(
            self.deduplication_strategy,
            DeduplicationStrategy::RetainBaseLanguages | DeduplicationStrategy::None
        );

        if marker.is_singleton {
            self.export_singleton_marker(marker, provider, sink, instant1, flush_metadata)?;
            return Ok(None);
        }

        let locales_to_export = select_locales_for_marker(
            provider,
            marker,
            &self.requested_families,
            &self.attributes_filters,
            self.include_full,
            &self.fallbacker,
        )?;

        let responses = locales_to_export
            .into_par_iter()
            .filter_map(|id| {
                let instant2 = Instant::now();
                self.load_with_fallback(provider, marker, id.as_borrowed())
                    .map(|r| r.map(move |payload| (id, (payload, instant2.elapsed()))))
            })
            .collect::<Result<HashMap<_, _>, _>>()?;

        if marker.has_checksum {
            flush_metadata.checksum =
                responses
                    .iter()
                    .try_fold(None, |acc, (id, (response, _))| {
                        match (acc, response.metadata.checksum) {
                            (Some(a), Some(b)) if a != b => {
                                Err(DataError::custom("Mismatched checksums").with_req(
                                    marker,
                                    DataRequest {
                                        id: id.as_borrowed(),
                                        ..Default::default()
                                    },
                                ))
                            }
                            (a, b) => Ok(a.or(b)),
                        }
                    })?;
        } else if responses.iter().any(|r| r.1.0.metadata.checksum.is_some()) {
            log::warn!("{marker:?} returns a checksum, but it's not configured to");
        }

        let mut slowest: Option<(Duration, DataIdentifierCow<'_>)> = None;
        let payloads: PayloadMap<'_> = responses
            .into_iter()
            .map(|(id, (response, duration))| {
                let entry = (duration, id.clone());
                if slowest.as_ref().is_none_or(|cur| entry > *cur) {
                    slowest = Some(entry);
                }
                (id, response.payload)
            })
            .collect();
        let (slowest_duration, slowest_id) = slowest.unwrap_or_default();

        if let Some((base_marker, base_map)) = overlay_base {
            deduplicate_overlay_responses(
                self.deduplication_strategy,
                marker,
                base_marker,
                &payloads,
                base_map,
                &self.fallbacker,
                sink,
            )?;
        } else {
            match self.deduplication_strategy {
                DeduplicationStrategy::Maximal | DeduplicationStrategy::RetainBaseLanguages => {
                    deduplicate_responses(
                        self.deduplication_strategy == DeduplicationStrategy::Maximal,
                        marker,
                        &payloads,
                        &self.fallbacker,
                        sink,
                    )?;
                }
                DeduplicationStrategy::None => {
                    for (id, payload) in &payloads {
                        put_payload_with_req(sink, marker, id.as_borrowed(), payload)?;
                    }
                }
            }
        }

        let transform_duration = instant1.elapsed();

        sink.flush(marker, flush_metadata)
            .map_err(|e| e.with_marker(marker))?;

        let final_duration = instant1.elapsed();
        let flush_duration = final_duration - transform_duration;

        if final_duration > Duration::new(0, 500_000_000) {
            // Print durations if the marker took longer than 500 ms
            log::info!(
                "Generated marker {marker:?} ({}, '{}/{}' in {}, flushed in {})",
                DisplayDuration(final_duration),
                slowest_id.locale,
                slowest_id.marker_attributes.as_str(),
                DisplayDuration(slowest_duration),
                DisplayDuration(flush_duration)
            );
        } else {
            log::info!("Generated marker {marker:?}");
        }
        Ok(capture_payloads.then_some(payloads))
    }
}

/// Selects the maximal set of locales to export based on a [`DataMarkerInfo`] and this datagen
/// provider's options bag. The locales may be later optionally deduplicated for fallback.
#[expect(clippy::type_complexity)] // sigh
fn select_locales_for_marker<'a>(
    provider: &'a dyn ExportableProvider,
    marker: DataMarkerInfo,
    requested_families: &HashMap<DataLocale, DataLocaleFamilyAnnotations>,
    attributes_filters: &HashMap<
        String,
        Arc<Box<dyn Fn(&DataMarkerAttributes) -> bool + Send + Sync + 'static>>,
    >,
    include_full: bool,
    fallbacker: &LocaleFallbacker,
) -> Result<HashSet<DataIdentifierCow<'a>>, DataError> {
    // Map from all supported DataLocales to their corresponding supported DataIdentifiers.
    let mut supported_map = HashMap::<DataLocale, HashSet<DataIdentifierCow<'a>>>::new();
    for id in provider
        .iter_ids_for_marker(marker)
        .map_err(|e| e.with_marker(marker))?
    {
        supported_map.entry(id.locale).or_default().insert(id);
    }

    if !marker.attributes_domain.is_empty()
        && let Some(filter) = attributes_filters.get(marker.attributes_domain)
    {
        supported_map.retain(|_, ids| {
            ids.retain(|id| filter(&id.marker_attributes));
            !ids.is_empty()
        });
    }

    if include_full && requested_families.is_empty() {
        // Special case: return now so we don't need the fallbacker (and its requisite CLDR data)
        let selected_locales = supported_map.into_values().flatten().collect();
        return Ok(selected_locales);
    }

    // The "candidate" locales that could be exported is the union of requested and supported.
    let all_candidate_locales = supported_map
        .keys()
        .chain(requested_families.keys())
        .collect::<HashSet<_>>();

    // Compute a map from LanguageIdentifiers to DataLocales, including inherited auxiliary keys
    // and extensions. Also resolve the ancestors and descendants while building this map.
    let mut selected_locales = requested_families.keys().cloned().collect::<HashSet<_>>();
    let expansion_map: HashMap<&DataLocale, HashSet<DataIdentifierCow>> = all_candidate_locales
        .into_iter()
        .map(|current_locale| {
            let mut expansion = supported_map
                .get(current_locale)
                .cloned()
                .unwrap_or_default();
            if include_full && !selected_locales.contains(current_locale) {
                log::trace!("Including {current_locale}: full locale family: {marker:?}");
                selected_locales.insert(*current_locale);
            }
            if current_locale.language.is_unknown() && !current_locale.is_unknown() {
                log::trace!("Including {current_locale}: und variant: {marker:?}");
                selected_locales.insert(*current_locale);
            }
            let include_ancestors = requested_families
                .get(current_locale)
                .map(|family| family.include_ancestors)
                // default to `false` if the locale was not requested
                .unwrap_or(false);
            let mut iter = fallbacker
                .for_config(marker.fallback_config)
                .fallback_for(*current_locale);
            loop {
                // Inherit aux keys and extension keywords from parent locales
                let parent_locale = iter.get();
                let maybe_parent_ids = supported_map.get(parent_locale);
                let include_descendants = requested_families
                    .get(parent_locale)
                    .map(|family| family.include_descendants)
                    // default to `false` if the locale was not requested
                    .unwrap_or(false);
                if include_descendants && !selected_locales.contains(current_locale) {
                    log::trace!(
                        "Including {current_locale}: descendant of {parent_locale}: {marker:?}"
                    );
                    selected_locales.insert(*current_locale);
                }
                if include_ancestors && !selected_locales.contains(parent_locale) {
                    log::trace!(
                        "Including {parent_locale}: ancestor of {current_locale}: {marker:?}"
                    );
                    selected_locales.insert(*parent_locale);
                }
                if let Some(parent_ids) = maybe_parent_ids {
                    for morphed_id in parent_ids.iter() {
                        // Special case: don't pull extensions or aux keys up from the root.
                        if morphed_id.locale.is_unknown() && !morphed_id.is_unknown() {
                            continue;
                        }
                        let mut morphed_id = morphed_id.clone();
                        morphed_id.locale = *current_locale;
                        expansion.insert(morphed_id);
                    }
                }
                if iter.get().is_unknown() {
                    break;
                }
                iter.step();
            }
            (current_locale, expansion)
        })
        .collect();

    let selected_locales = expansion_map
        .into_iter()
        .filter(|(locale, _)| selected_locales.contains(locale))
        .flat_map(|(_, data_locales)| data_locales)
        .collect();
    Ok(selected_locales)
}

fn deduplicate_responses(
    maximal: bool,
    marker: DataMarkerInfo,
    payloads: &PayloadMap<'_>,
    fallbacker: &LocaleFallbacker,
    sink: &dyn DataExporter,
) -> Result<(), DataError> {
    let fallbacker_with_config = fallbacker.for_config(marker.fallback_config);
    payloads.iter().try_for_each(|(id, payload)| {
        // Always export `und`. This prevents calling `step` on an empty locale.
        if id.locale.is_unknown() {
            return put_payload_with_req(sink, marker, id.as_borrowed(), payload);
        }
        let mut iter = fallbacker_with_config.fallback_for(id.locale);
        loop {
            if !maximal {
                // To retain base languages, preemptively step to the
                // parent locale. This should retain the locale if
                // the next parent is `und`.
                iter.step();
            }
            if iter.get().is_unknown() {
                break;
            }
            if maximal {
                iter.step();
            }

            if let Some(inherited_payload) = payloads.get(
                &DataIdentifierBorrowed::for_marker_attributes_and_locale(
                    &id.marker_attributes,
                    iter.get(),
                )
                .as_cow(),
            ) {
                if inherited_payload == payload {
                    // Found a match: don't need to write anything
                    log::trace!("Deduplicating {id} (inherits from {})", iter.get());
                    return Ok(());
                } else {
                    // Not a match: we must include this
                    break;
                }
            }
        }
        // Did not find a match: export this payload
        put_payload_with_req(sink, marker, id.as_borrowed(), payload)
    })
}

fn put_payload_with_req(
    sink: &dyn DataExporter,
    marker: DataMarkerInfo,
    id: DataIdentifierBorrowed,
    payload: &DataPayload<ExportMarker>,
) -> Result<(), DataError> {
    sink.put_payload(marker, id, payload).map_err(|e| {
        e.with_req(
            marker,
            DataRequest {
                id,
                ..Default::default()
            },
        )
    })
}

/// Determines which exported markers actively deduplicate against an [`OverlayBase`](icu_provider::marker::OverlayBase).
///
/// An overlay relationship `(marker, base)` is active only when all of the following hold:
/// 1. `strategy` is [`OverlayDeduplicationStrategy::Auto`];
/// 2. neither `marker` nor `base` is a singleton;
/// 3. `base` is also present in `markers`;
/// 4. `overlay.exact_version_only` does not exceed `exact_version_only`; and
/// 5. both markers use the same `fallback_config`.
fn resolve_active_overlays(
    markers: &BTreeSet<DataMarkerInfo>,
    strategy: OverlayDeduplicationStrategy,
    exact_version_only: bool,
) -> HashMap<DataMarkerInfo, DataMarkerInfo> {
    if strategy != OverlayDeduplicationStrategy::Auto {
        return HashMap::new();
    }
    markers
        .iter()
        .filter_map(|&marker| {
            let overlay = marker.overlay_base?;
            if marker.is_singleton || overlay.base.is_singleton {
                return None;
            }
            if !markers.contains(overlay.base) {
                return None;
            }
            if overlay.exact_version_only && !exact_version_only {
                return None;
            }
            if marker.fallback_config != overlay.base.fallback_config {
                log::warn!(
                    "Skipping overlay deduplication for {marker:?} -> {:?}: mismatched fallback_config",
                    overlay.base
                );
                return None;
            }
            Some((marker, *overlay.base))
        })
        .collect()
}

/// Partitions `remaining` markers into parallel export waves so every active overlay's
/// base marker completes in an earlier wave than its dependents.
///
/// Returns an error if `active_overlays` contains a dependency cycle.
fn topological_export_waves(
    mut remaining: BTreeSet<DataMarkerInfo>,
    active_overlays: &HashMap<DataMarkerInfo, DataMarkerInfo>,
) -> Result<Vec<Vec<DataMarkerInfo>>, DataError> {
    let mut waves = Vec::new();
    while !remaining.is_empty() {
        let ready: Vec<DataMarkerInfo> = remaining
            .iter()
            .copied()
            .filter(|marker| {
                active_overlays
                    .get(marker)
                    .is_none_or(|base| !remaining.contains(base))
            })
            .collect();

        if ready.is_empty() {
            return Err(DataError::custom(
                "Circular overlay_base dependency detected during export",
            ));
        }

        for marker in &ready {
            remaining.remove(marker);
        }
        waves.push(ready);
    }
    Ok(waves)
}

/// Returns the number of fallback steps from `locale` to `und` (`0` for `und`).
fn fallback_chain_depth(locale: DataLocale, fallbacker: LocaleFallbackerWithConfig<'_>) -> usize {
    let mut depth = 0;
    if !locale.is_unknown() {
        let mut iter = fallbacker.fallback_for(locale);
        while !iter.get().is_unknown() {
            iter.step();
            depth += 1;
        }
    }
    depth
}

/// Walks `id`'s locale fallback chain in `map`, returning the first matching locale and payload.
///
/// When `include_self` is `false`, starts from `id`'s parent instead of checking `id` itself.
fn lookup_along_fallback_chain<'a, 'b, V: Borrow<DataPayload<ExportMarker>>>(
    map: &'b HashMap<DataIdentifierCow<'a>, V>,
    id: DataIdentifierBorrowed<'_>,
    fallbacker: LocaleFallbackerWithConfig<'_>,
    include_self: bool,
) -> Option<(DataLocale, &'b DataPayload<ExportMarker>)> {
    if !include_self && id.locale.is_unknown() {
        return None;
    }
    let mut iter = fallbacker.fallback_for(*id.locale);
    if !include_self {
        iter.step();
    }
    loop {
        let candidate = DataIdentifierBorrowed::for_marker_attributes_and_locale(
            id.marker_attributes,
            iter.get(),
        )
        .into_owned();
        if let Some(payload) = map.get(&candidate) {
            return Some((*iter.get(), payload.borrow()));
        }
        if iter.get().is_unknown() {
            return None;
        }
        iter.step();
    }
}

/// Deduplicates `marker`'s resolved payloads against `base_map` and previously kept ancestors.
///
/// Processing entries shallowest-first prevents an overridden ancestor in the overlay from
/// shadowing a child locale inherited from `base_marker`.
fn deduplicate_overlay_responses<'a>(
    deduplication_strategy: DeduplicationStrategy,
    marker: DataMarkerInfo,
    base_marker: DataMarkerInfo,
    payloads: &PayloadMap<'a>,
    base_map: &PayloadMap<'a>,
    fallbacker: &LocaleFallbacker,
    sink: &dyn DataExporter,
) -> Result<(), DataError> {
    if deduplication_strategy == DeduplicationStrategy::None {
        for (id, payload) in payloads {
            if base_map.get(id) == Some(payload) {
                log::trace!("Omitting overlay {marker:?}/{id} (matches {base_marker:?})");
            } else {
                put_payload_with_req(sink, marker, id.as_borrowed(), payload)?;
            }
        }
        return Ok(());
    }

    let retain_base_languages =
        deduplication_strategy == DeduplicationStrategy::RetainBaseLanguages;
    let fallbacker_with_config = fallbacker.for_config(marker.fallback_config);

    let mut entries: Vec<(usize, &DataIdentifierCow<'a>, &DataPayload<ExportMarker>)> = payloads
        .iter()
        .map(|(id, payload)| {
            (
                fallback_chain_depth(id.locale, fallbacker_with_config),
                id,
                payload,
            )
        })
        .collect();

    // Process shallowest locales first so every kept ancestor precedes all descendants.
    entries.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));

    let mut kept: HashMap<DataIdentifierCow<'a>, &DataPayload<ExportMarker>> = HashMap::new();

    for (_depth, id, payload) in entries {
        let fallback_target =
            lookup_along_fallback_chain(&kept, id.as_borrowed(), fallbacker_with_config, false)
                .or_else(|| {
                    lookup_along_fallback_chain(
                        base_map,
                        id.as_borrowed(),
                        fallbacker_with_config,
                        true,
                    )
                });

        let can_omit = match fallback_target {
            Some((resolved_loc, resolved_payload)) => {
                let crosses_to_und =
                    retain_base_languages && resolved_loc.is_unknown() && !id.locale.is_unknown();
                !crosses_to_und && resolved_payload == payload
            }
            None => false,
        };

        if can_omit {
            log::trace!(
                "Omitting overlay {marker:?}/{id} (resolved identically via ancestor or {base_marker:?})"
            );
        } else {
            put_payload_with_req(sink, marker, id.as_borrowed(), payload)?;
            kept.insert(id.clone(), payload);
        }
    }

    Ok(())
}

struct DisplayDuration(pub Duration);

impl fmt::Display for DisplayDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let nanos = self.0.as_nanos();
        if nanos > 100_000_000 {
            write!(f, "{:.3}s", self.0.as_secs_f64())
        } else if nanos > 1_000_000 {
            write!(f, "{:.3}ms", (nanos as f64) / 1e6)
        } else if nanos > 1_000 {
            write!(f, "{:.3}µs", (nanos as f64) / 1e3)
        } else {
            write!(f, "{nanos}ns")
        }
    }
}

#[test]
fn test_collation_filtering() {
    use crate::DataLocaleFamily;
    use icu::locale::data_locale;
    use std::collections::BTreeSet;

    struct Provider;

    impl DataProvider<icu::collator::provider::CollationTailoringV1> for Provider {
        fn load(
            &self,
            _req: DataRequest,
        ) -> Result<DataResponse<icu::collator::provider::CollationTailoringV1>, DataError>
        {
            unreachable!()
        }
    }

    impl IterableDataProvider<icu::collator::provider::CollationTailoringV1> for Provider {
        fn iter_ids(&self) -> Result<BTreeSet<DataIdentifierCow<'_>>, DataError> {
            Ok(BTreeSet::from_iter(
                [
                    (data_locale!("ko"), "search"),
                    (data_locale!("ko"), "searchjl"),
                    (data_locale!("ko"), "unihan"),
                    (data_locale!("ko"), ""),
                    (data_locale!("und"), "emoji"),
                    (data_locale!("und"), "eor"),
                    (data_locale!("und"), "search"),
                    (data_locale!("und"), ""),
                    (data_locale!("zh"), "stroke"),
                    (data_locale!("zh"), "unihan"),
                    (data_locale!("zh"), "zhuyin"),
                    (data_locale!("zh"), ""),
                ]
                .into_iter()
                .map(|(l, a)| {
                    DataIdentifierCow::from_borrowed_and_owned(
                        DataMarkerAttributes::try_from_str(a).unwrap(),
                        l,
                    )
                }),
            ))
        }
    }

    extern crate alloc;
    icu_provider::export::make_exportable_provider!(
        Provider,
        [icu::collator::provider::CollationTailoringV1,]
    );

    #[derive(Debug)]
    struct TestCase<'a> {
        include_collations: &'a [&'a str],
        language: DataLocale,
        expected: &'a [&'a str],
    }
    let cases = [
        TestCase {
            include_collations: &[],
            language: data_locale!("zh"),
            expected: &["", "stroke", "unihan", "zhuyin"],
        },
        TestCase {
            include_collations: &["search*"],
            language: data_locale!("zh"),
            expected: &["", "stroke", "unihan", "zhuyin"],
        },
        TestCase {
            include_collations: &[],
            language: data_locale!("ko"),
            expected: &["", "unihan"],
        },
        TestCase {
            include_collations: &["search"],
            language: data_locale!("ko"),
            expected: &["", "search", "unihan"],
        },
        TestCase {
            include_collations: &["searchjl"],
            language: data_locale!("ko"),
            expected: &["", "searchjl", "unihan"],
        },
        TestCase {
            include_collations: &["search", "searchjl"],
            language: data_locale!("ko"),
            expected: &["", "search", "searchjl", "unihan"],
        },
        TestCase {
            include_collations: &["search*"],
            language: data_locale!("ko"),
            expected: &["", "search", "searchjl", "unihan"],
        },
        TestCase {
            include_collations: &[],
            language: data_locale!("und"),
            expected: &["", "emoji", "eor"],
        },
    ];
    for cas in cases {
        let driver = ExportDriver::new(
            [DataLocaleFamily::single(cas.language)],
            DeduplicationStrategy::None.into(),
            LocaleFallbacker::new_without_data(),
        )
        .with_additional_collations(cas.include_collations.iter().copied().map(String::from));
        let resolved_locales = select_locales_for_marker(
            &Provider,
            icu::collator::provider::CollationTailoringV1::INFO,
            &driver.requested_families,
            &driver.attributes_filters,
            false,
            &driver.fallbacker,
        )
        .unwrap()
        .into_iter()
        .map(|id| id.marker_attributes.to_string())
        .collect::<BTreeSet<_>>();
        let expected_locales = cas
            .expected
            .iter()
            .copied()
            .map(String::from)
            .collect::<BTreeSet<_>>();
        assert_eq!(resolved_locales, expected_locales, "{cas:?}");
    }
}

#[test]
fn test_topological_export_waves() {
    use icu_provider::hello_world::HelloWorld;

    icu_provider::data_marker!(WaveMarkerAV1, HelloWorld<'static>);
    icu_provider::data_marker!(WaveMarkerBV1, HelloWorld<'static>);
    icu_provider::data_marker!(WaveMarkerCV1, HelloWorld<'static>);
    icu_provider::data_marker!(WaveMarkerDV1, HelloWorld<'static>);

    // 3-marker chain (C -> B -> A) plus standalone D produces 3 ordered waves.
    let markers = BTreeSet::from([
        WaveMarkerAV1::INFO,
        WaveMarkerBV1::INFO,
        WaveMarkerCV1::INFO,
        WaveMarkerDV1::INFO,
    ]);
    let overlays = HashMap::from([
        (WaveMarkerBV1::INFO, WaveMarkerAV1::INFO),
        (WaveMarkerCV1::INFO, WaveMarkerBV1::INFO),
    ]);
    let waves: Vec<BTreeSet<DataMarkerInfo>> = topological_export_waves(markers, &overlays)
        .unwrap()
        .into_iter()
        .map(|wave| wave.into_iter().collect())
        .collect();
    assert_eq!(
        waves,
        vec![
            BTreeSet::from([WaveMarkerAV1::INFO, WaveMarkerDV1::INFO]),
            BTreeSet::from([WaveMarkerBV1::INFO]),
            BTreeSet::from([WaveMarkerCV1::INFO]),
        ]
    );

    // 2-marker cycle (A -> B, B -> A) returns an error.
    let cycle_markers = BTreeSet::from([WaveMarkerAV1::INFO, WaveMarkerBV1::INFO]);
    let two_cycle = HashMap::from([
        (WaveMarkerAV1::INFO, WaveMarkerBV1::INFO),
        (WaveMarkerBV1::INFO, WaveMarkerAV1::INFO),
    ]);
    assert!(topological_export_waves(cycle_markers, &two_cycle).is_err());

    // Self-cycle (A -> A) returns an error.
    let self_cycle_markers = BTreeSet::from([WaveMarkerAV1::INFO]);
    let self_cycle = HashMap::from([(WaveMarkerAV1::INFO, WaveMarkerAV1::INFO)]);
    assert!(topological_export_waves(self_cycle_markers, &self_cycle).is_err());
}
