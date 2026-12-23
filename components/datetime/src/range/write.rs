// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

use crate::FormattedDateTime;
use crate::parts;
use crate::provider::pattern::PatternItem;
use crate::provider::pattern::runtime;
use crate::provider::range_patterns::RangePatternInfoBorrowed;
use crate::provider::semantic_skeletons::GluePattern;
use crate::raw::neo::{ItemsAndOptions, RangePatternDataBorrowed};
use core::fmt;
use writeable::adapters::WithPart;
use writeable::{PartsWrite, Writeable};
use zerovec::ule::AsULE;

/// The formatting result of a date/time range.
#[derive(Debug)]
pub struct FormattedDateRange<'l>(pub(crate) FormattedDateRangeInner<'l>);

#[derive(Debug)]
#[allow(clippy::large_enum_variant)] // Short-lived formatting result, avoid heap allocation
pub(crate) enum FormattedDateRangeInner<'l> {
    /// The range resolved to a single date/time (start and end are equal).
    Single(FormattedDateTime<'l>),
    /// The range is formatted using a greatest difference pattern.
    GreatestDifference(FormattedGreatestDifference<'l>),
    /// The range has a single date but a range of times.
    TimeRangeMixed(FormattedTimeRangeMixed<'l>),
    /// The range is formatted using the fallback range pattern.
    Fallback(FormattedRangeFallback<'l>),
}

impl Writeable for FormattedDateRange<'_> {
    fn write_to_parts<S: PartsWrite + ?Sized>(&self, sink: &mut S) -> Result<(), fmt::Error> {
        match &self.0 {
            FormattedDateRangeInner::Single(x) => x.write_to_parts(sink),
            FormattedDateRangeInner::GreatestDifference(x) => x.write_to_parts(sink),
            FormattedDateRangeInner::TimeRangeMixed(x) => x.write_to_parts(sink),
            FormattedDateRangeInner::Fallback(x) => x.write_to_parts(sink),
        }
    }

    fn writeable_length_hint(&self) -> writeable::LengthHint {
        match &self.0 {
            FormattedDateRangeInner::Single(x) => x.writeable_length_hint(),
            FormattedDateRangeInner::GreatestDifference(x) => x.writeable_length_hint(),
            FormattedDateRangeInner::TimeRangeMixed(x) => x.writeable_length_hint(),
            FormattedDateRangeInner::Fallback(x) => x.writeable_length_hint(),
        }
    }
}

writeable::impl_display_with_writeable!(FormattedDateRange<'_>);

/// The formatting result of a date/time range where the start and end dates
/// differ by a specific field (e.g., day, month, year) and are formatted
/// using a greatest-difference pattern.
#[derive(Debug)]
pub(crate) struct FormattedGreatestDifference<'l> {
    pub(crate) start: FormattedDateTime<'l>,
    pub(crate) end: FormattedDateTime<'l>,
    pub(crate) pattern_data: RangePatternDataBorrowed<'l>,
    pub(crate) glue: &'l GluePattern<'l>,
}

impl Writeable for FormattedGreatestDifference<'_> {
    fn write_to_parts<S: PartsWrite + ?Sized>(&self, sink: &mut S) -> Result<(), fmt::Error> {
        match &self.pattern_data.pattern_info {
            RangePatternInfoBorrowed::FullRange(pattern) => {
                let (start_pattern, end_pattern) = pattern.split_on_repeated_field();
                let start_side = WithPart {
                    part: parts::RANGE_START,
                    writeable: FormattedSingleSide {
                        datetime: &self.start,
                        metadata: start_pattern.metadata,
                        items_and_options: self.pattern_data.items_and_options(start_pattern.items),
                    },
                };
                let end_side = WithPart {
                    part: parts::RANGE_END,
                    writeable: FormattedSingleSide {
                        datetime: &self.end,
                        metadata: end_pattern.metadata,
                        items_and_options: self.pattern_data.items_and_options(end_pattern.items),
                    },
                };
                start_side.write_to_parts(sink)?;
                end_side.write_to_parts(sink)
            }
            RangePatternInfoBorrowed::Symmetric(pattern) => {
                let items_and_options = self.pattern_data.items_and_options(pattern.items);
                let start_side = WithPart {
                    part: parts::RANGE_START,
                    writeable: FormattedSingleSide {
                        datetime: &self.start,
                        metadata: pattern.metadata,
                        items_and_options,
                    },
                };
                let end_side = WithPart {
                    part: parts::RANGE_END,
                    writeable: FormattedSingleSide {
                        datetime: &self.end,
                        metadata: pattern.metadata,
                        items_and_options,
                    },
                };
                write_glue_pattern(sink, self.glue, &start_side, &end_side)
            }
        }
    }
}

#[derive(Debug)]
struct FormattedSingleSide<'a, 'l> {
    datetime: &'a FormattedDateTime<'l>,
    metadata: runtime::PatternMetadata,
    items_and_options: ItemsAndOptions<'l>,
}

impl Writeable for FormattedSingleSide<'_, '_> {
    fn write_to_parts<S: PartsWrite + ?Sized>(&self, sink: &mut S) -> Result<(), fmt::Error> {
        let decimal_formatter = self.datetime.names.decimal_formatter;

        for item in self.items_and_options.iter_items() {
            match item {
                PatternItem::Literal(ch) => sink.write_char(ch)?,
                PatternItem::Field(field) => {
                    let r = crate::format::datetime::try_write_field(
                        field,
                        self.metadata,
                        &self.datetime.input,
                        &self.datetime.names,
                        decimal_formatter,
                        sink,
                    );

                    match r {
                        Ok(Ok(())) => {}
                        Err(fmt::Error) => return Err(fmt::Error),
                        Ok(Err(e)) => {
                            debug_assert!(false, "unexpected error in FormattedSingleSide: {e:?}");
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
pub(crate) struct FormattedTimeRangeMixed<'l> {
    pub(crate) date: FormattedDateTime<'l>,
    pub(crate) time_range: FormattedGreatestDifference<'l>,
    pub(crate) glue: &'l GluePattern<'l>,
}

impl Writeable for FormattedTimeRangeMixed<'_> {
    fn write_to_parts<S: PartsWrite + ?Sized>(&self, sink: &mut S) -> Result<(), fmt::Error> {
        write_glue_pattern(sink, self.glue, &self.time_range, &self.date)
    }
}

#[derive(Debug)]
pub(crate) struct FormattedRangeFallback<'l> {
    pub(crate) start: FormattedDateTime<'l>,
    pub(crate) end: FormattedDateTime<'l>,
    pub(crate) glue: &'l GluePattern<'l>,
}

impl Writeable for FormattedRangeFallback<'_> {
    fn write_to_parts<S: PartsWrite + ?Sized>(&self, sink: &mut S) -> Result<(), fmt::Error> {
        write_glue_pattern(
            sink,
            self.glue,
            &WithPart {
                part: parts::RANGE_START,
                writeable: &self.start,
            },
            &WithPart {
                part: parts::RANGE_END,
                writeable: &self.end,
            },
        )
    }
}

pub(crate) fn write_glue_pattern<W, S, E>(
    sink: &mut W,
    glue: &GluePattern<'_>,
    start: &S,
    end: &E,
) -> fmt::Result
where
    W: PartsWrite + ?Sized,
    S: Writeable + ?Sized,
    E: Writeable + ?Sized,
{
    for generic_item_ule in glue.pattern.items.as_ule_slice().iter() {
        match generic_item_ule.as_pattern_item_ule() {
            Ok(pattern_item_ule) => {
                let pattern_item = <PatternItem as AsULE>::from_unaligned(*pattern_item_ule);
                if let PatternItem::Literal(ch) = pattern_item {
                    ch.write_to_parts(sink)?;
                } else {
                    debug_assert!(false, "Expected only literals in glue pattern");
                }
            }
            Err(0) => {
                start.write_to_parts(sink)?;
            }
            Err(1) => {
                end.write_to_parts(sink)?;
            }
            Err(_) => {
                debug_assert!(false, "Unexpected placeholder index in glue pattern");
            }
        }
    }
    Ok(())
}
