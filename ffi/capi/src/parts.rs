// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

#[diplomat::bridge]
#[diplomat::abi_rename = "icu4x_{0}_mv1"]
pub mod ffi {
    use alloc::boxed::Box;
    use alloc::vec::Vec;

    /// The category of a [`PartKind`], corresponding to [`writeable::Part::category`].
    ///
    /// Discriminants match the high bits (`kind >> 8`) of the corresponding [`PartKind`] values.
    #[diplomat::rust_link(writeable::Part::category, StructField)]
    #[non_exhaustive]
    #[derive(PartialEq, Eq, Debug)]
    pub enum PartCategory {
        #[diplomat::attr(auto, default)]
        Unknown = 0x0,
        /// The `"writeable"` category (used for [`PartKind::WriteableError`]).
        #[diplomat::rust_link(writeable::Part::ERROR, AssociatedConstantInStruct, compact)]
        Writeable = 0x1,
        /// The `"list"` category (`icu_list::parts`).
        #[diplomat::rust_link(icu::list::parts, Mod)]
        List = 0x2,
        /// The `"decimalDigits"` category (`icu_decimal::parts`; split from `"decimal"` in FFI early,
        /// see <https://github.com/unicode-org/icu4x/issues/8811>).
        #[diplomat::rust_link(icu::decimal::parts, Mod)]
        DecimalDigits = 0x3,
        /// The `"decimalSymbols"` category (`icu_decimal::parts`; split from `"decimal"` in FFI early,
        /// see <https://github.com/unicode-org/icu4x/issues/8811>).
        #[diplomat::rust_link(icu::decimal::parts, Mod)]
        DecimalSymbols = 0x4,
        /// The `"datetime"` category (`icu_datetime::parts`).
        #[diplomat::rust_link(icu::datetime::parts, Mod)]
        Datetime = 0x5,
        // NOTE: The variants below correspond to unstable Rust/FFI APIs. Do not stabilize
        // `PartCategory` / `PartKind` / `Parts` over FFI without either removing these variants
        // or stabilizing their corresponding FFI APIs too.
        /// The `"datetimeRange"` category (`icu_datetime::parts`).
        DatetimeRange = 0x6,
        /// The `"datetimeRelative"` category (`icu_experimental::relativetime::parts`).
        #[diplomat::rust_link(icu::experimental::relativetime::parts, Mod)]
        DatetimeRelative = 0x7,
        /// The `"duration"` category (`icu_experimental::duration::parts`).
        #[diplomat::rust_link(icu::experimental::duration::parts, Mod)]
        Duration = 0x8,
    }

    /// The kind of a [`PartSpan`], corresponding to `writeable::Part`.
    ///
    /// Discriminants are grouped by [`PartCategory`] using `(category << 8) | element`
    /// (a 256-slot block per category, leaving gaps for future additions within each category).
    #[diplomat::rust_link(writeable::Part, Struct)]
    #[diplomat::rust_link(writeable::Part::value, StructField, hidden)]
    #[non_exhaustive]
    #[derive(PartialEq, Eq, Debug)]
    pub enum PartKind {
        #[diplomat::attr(auto, default)]
        Unknown = 0x0_00,

        // Category: "writeable" (`writeable::Part::ERROR`)
        #[diplomat::rust_link(writeable::Part::ERROR, AssociatedConstantInStruct)]
        WriteableError = 0x1_00,

        // Category: "list" (`icu_list::parts`)
        #[diplomat::rust_link(icu::list::parts::ELEMENT, Constant)]
        ListElement = 0x2_00,
        #[diplomat::rust_link(icu::list::parts::LITERAL, Constant)]
        ListLiteral = 0x2_01,

        // Category: "decimalDigits" (`icu_decimal::parts`, see #8811)
        #[diplomat::rust_link(icu::decimal::parts::INTEGER, Constant)]
        DecimalDigitsInteger = 0x3_00,
        #[diplomat::rust_link(icu::decimal::parts::FRACTION, Constant)]
        DecimalDigitsFraction = 0x3_01,

        // Category: "decimalSymbols" (`icu_decimal::parts`, see #8811)
        #[diplomat::rust_link(icu::decimal::parts::PLUS_SIGN, Constant)]
        DecimalSymbolsPlusSign = 0x4_00,
        #[diplomat::rust_link(icu::decimal::parts::MINUS_SIGN, Constant)]
        DecimalSymbolsMinusSign = 0x4_01,
        #[diplomat::rust_link(icu::decimal::parts::GROUP, Constant)]
        DecimalSymbolsGroup = 0x4_02,
        #[diplomat::rust_link(icu::decimal::parts::DECIMAL, Constant)]
        DecimalSymbolsDecimal = 0x4_03,

        // Category: "datetime" (`icu_datetime::parts`)
        #[diplomat::rust_link(icu::datetime::parts::ERA, Constant)]
        DatetimeEra = 0x5_00,
        #[diplomat::rust_link(icu::datetime::parts::YEAR, Constant)]
        DatetimeYear = 0x5_01,
        #[diplomat::rust_link(icu::datetime::parts::RELATED_YEAR, Constant)]
        DatetimeRelatedYear = 0x5_02,
        #[diplomat::rust_link(icu::datetime::parts::YEAR_NAME, Constant)]
        DatetimeYearName = 0x5_03,
        #[diplomat::rust_link(icu::datetime::parts::MONTH, Constant)]
        DatetimeMonth = 0x5_04,
        #[diplomat::rust_link(icu::datetime::parts::DAY, Constant)]
        DatetimeDay = 0x5_05,
        #[diplomat::rust_link(icu::datetime::parts::EXTENDED_YEAR, Constant)]
        DatetimeExtendedYear = 0x5_06,
        #[diplomat::rust_link(icu::datetime::parts::JULIAN_DAY, Constant)]
        DatetimeJulianDay = 0x5_07,
        #[diplomat::rust_link(icu::datetime::parts::WEEKDAY, Constant)]
        DatetimeWeekday = 0x5_08,
        #[diplomat::rust_link(icu::datetime::parts::DAY_PERIOD, Constant)]
        DatetimeDayPeriod = 0x5_09,
        #[diplomat::rust_link(icu::datetime::parts::HOUR, Constant)]
        DatetimeHour = 0x5_0A,
        #[diplomat::rust_link(icu::datetime::parts::MINUTE, Constant)]
        DatetimeMinute = 0x5_0B,
        #[diplomat::rust_link(icu::datetime::parts::SECOND, Constant)]
        DatetimeSecond = 0x5_0C,
        #[diplomat::rust_link(icu::datetime::parts::TIME_ZONE_NAME, Constant)]
        DatetimeTimeZoneName = 0x5_0D,

        // NOTE: The variants below correspond to unstable Rust/FFI APIs. Do not stabilize
        // `PartCategory` / `PartKind` / `Parts` over FFI without either removing these variants
        // or stabilizing their corresponding FFI APIs too.

        // Category: "datetimeRange" (`icu_datetime::parts`, unstable)
        #[diplomat::rust_link(icu::datetime::parts::RANGE_START, Constant)]
        DatetimeRangeStart = 0x6_00,
        #[diplomat::rust_link(icu::datetime::parts::RANGE_END, Constant)]
        DatetimeRangeEnd = 0x6_01,

        // Category: "datetimeRelative" (`icu_experimental::relativetime::parts`)
        #[diplomat::rust_link(icu::experimental::relativetime::parts::LITERAL, Constant)]
        DatetimeRelativeLiteral = 0x7_00,

        // Category: "duration" (`icu_experimental::duration::parts`)
        #[diplomat::rust_link(icu::experimental::duration::parts::LITERAL, Constant)]
        DurationLiteral = 0x8_00,
        #[diplomat::rust_link(icu::experimental::duration::parts::YEAR, Constant)]
        DurationYear = 0x8_01,
        #[diplomat::rust_link(icu::experimental::duration::parts::MONTH, Constant)]
        DurationMonth = 0x8_02,
        #[diplomat::rust_link(icu::experimental::duration::parts::WEEK, Constant)]
        DurationWeek = 0x8_03,
        #[diplomat::rust_link(icu::experimental::duration::parts::DAY, Constant)]
        DurationDay = 0x8_04,
        #[diplomat::rust_link(icu::experimental::duration::parts::HOUR, Constant)]
        DurationHour = 0x8_05,
        #[diplomat::rust_link(icu::experimental::duration::parts::MINUTE, Constant)]
        DurationMinute = 0x8_06,
        #[diplomat::rust_link(icu::experimental::duration::parts::SECOND, Constant)]
        DurationSecond = 0x8_07,
        #[diplomat::rust_link(icu::experimental::duration::parts::MILLISECOND, Constant)]
        DurationMillisecond = 0x8_08,
        #[diplomat::rust_link(icu::experimental::duration::parts::MICROSECOND, Constant)]
        DurationMicrosecond = 0x8_09,
        #[diplomat::rust_link(icu::experimental::duration::parts::NANOSECOND, Constant)]
        DurationNanosecond = 0x8_0A,
    }

    impl PartKind {
        /// Returns the [`PartCategory`] of this [`PartKind`].
        #[diplomat::rust_link(writeable::Part::category, StructField)]
        #[diplomat::attr(auto, getter)]
        pub fn category(self) -> PartCategory {
            match self {
                PartKind::Unknown => PartCategory::Unknown,
                PartKind::WriteableError => PartCategory::Writeable,
                PartKind::ListElement | PartKind::ListLiteral => PartCategory::List,
                PartKind::DecimalDigitsInteger | PartKind::DecimalDigitsFraction => {
                    PartCategory::DecimalDigits
                }
                PartKind::DecimalSymbolsPlusSign
                | PartKind::DecimalSymbolsMinusSign
                | PartKind::DecimalSymbolsGroup
                | PartKind::DecimalSymbolsDecimal => PartCategory::DecimalSymbols,
                PartKind::DatetimeEra
                | PartKind::DatetimeYear
                | PartKind::DatetimeRelatedYear
                | PartKind::DatetimeYearName
                | PartKind::DatetimeMonth
                | PartKind::DatetimeDay
                | PartKind::DatetimeExtendedYear
                | PartKind::DatetimeJulianDay
                | PartKind::DatetimeWeekday
                | PartKind::DatetimeDayPeriod
                | PartKind::DatetimeHour
                | PartKind::DatetimeMinute
                | PartKind::DatetimeSecond
                | PartKind::DatetimeTimeZoneName => PartCategory::Datetime,
                PartKind::DatetimeRangeStart | PartKind::DatetimeRangeEnd => {
                    PartCategory::DatetimeRange
                }
                PartKind::DatetimeRelativeLiteral => PartCategory::DatetimeRelative,
                PartKind::DurationLiteral
                | PartKind::DurationYear
                | PartKind::DurationMonth
                | PartKind::DurationWeek
                | PartKind::DurationDay
                | PartKind::DurationHour
                | PartKind::DurationMinute
                | PartKind::DurationSecond
                | PartKind::DurationMillisecond
                | PartKind::DurationMicrosecond
                | PartKind::DurationNanosecond => PartCategory::Duration,
            }
        }
    }

    /// A span within a formatted string annotated with a [`PartKind`].
    ///
    /// `start` and `end` are code-unit offsets into the string written by the corresponding
    /// `*_to_parts` method (UTF-8 byte offsets for UTF-8 methods, or UTF-16 code-unit offsets
    /// for UTF-16 methods).
    /// Spans are recorded in pre-order: ordered by `start` ascending, then `end` descending,
    /// with outer spans preceding inner nested spans.
    #[diplomat::rust_link(writeable::Part, Struct)]
    #[diplomat::attr(demo_gen, disable)]
    #[derive(Copy, Clone, PartialEq, Eq, Debug)]
    pub struct PartSpan {
        pub start: usize,
        pub end: usize,
        pub kind: PartKind,
    }

    /// A mutable collection of [`PartSpan`]s populated by `*_to_parts` formatting methods.
    ///
    /// Calling a `*_to_parts` method clears any previously recorded spans in [`Parts`]
    /// and records the new spans in pre-order, reusing the underlying allocation.
    #[diplomat::opaque_mut]
    #[diplomat::rust_link(writeable::PartsWrite, Trait)]
    #[diplomat::rust_link(writeable::PartsWrite::SubPartsWrite, AssociatedTypeInTrait, hidden)]
    #[diplomat::rust_link(writeable::PartsWrite::with_part, FnInTrait, hidden)]
    #[diplomat::attr(demo_gen, disable)]
    pub struct Parts(pub(crate) Vec<PartSpan>);

    impl Parts {
        /// Construct a new empty [`Parts`].
        #[diplomat::attr(auto, constructor)]
        pub fn create() -> Box<Parts> {
            Box::new(Parts(Vec::new()))
        }

        /// Construct a new empty [`Parts`] with pre-allocated capacity.
        #[diplomat::attr(auto, named_constructor = "with_capacity")]
        pub fn create_with_capacity(capacity: usize) -> Box<Parts> {
            Box::new(Parts(Vec::with_capacity(capacity)))
        }

        /// Returns the number of recorded [`PartSpan`]s.
        #[diplomat::attr(auto, getter = "length")]
        pub fn len(&self) -> usize {
            self.0.len()
        }

        /// Returns whether there are no recorded [`PartSpan`]s.
        #[diplomat::attr(auto, getter)]
        pub fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// Returns the [`PartSpan`] at `index`, or `None` if out of bounds.
        #[diplomat::attr(auto, indexer)]
        pub fn get(&self, index: usize) -> Option<PartSpan> {
            self.0.get(index).copied()
        }
    }
}

impl ffi::PartSpan {
    pub(crate) const fn new(start: usize, end: usize, kind: ffi::PartKind) -> Self {
        Self { start, end, kind }
    }

    pub(crate) const fn placeholder() -> Self {
        Self::new(0, 0, ffi::PartKind::Unknown)
    }

    pub(crate) fn from_part(start: usize, end: usize, part: writeable::Part) -> Self {
        let kind = match (part.category, part.value) {
            ("writeable", "error") => ffi::PartKind::WriteableError,

            ("list", "element") => ffi::PartKind::ListElement,
            ("list", "literal") => ffi::PartKind::ListLiteral,

            // In ICU4X 2.x, `icu_decimal::parts` emits category `"decimal"` for all decimal parts
            // (so `GROUP` nests inside `INTEGER` under the same category). Because FFI parts are
            // unstable, we adopt the planned 3.0 split into `decimalDigits` / `decimalSymbols`
            // early (and accept both 2.x and 3.0 strings):
            // https://github.com/unicode-org/icu4x/issues/8811
            ("decimal" | "decimalDigits", "integer") => ffi::PartKind::DecimalDigitsInteger,
            ("decimal" | "decimalDigits", "fraction") => ffi::PartKind::DecimalDigitsFraction,
            ("decimal" | "decimalSymbols", "plusSign") => ffi::PartKind::DecimalSymbolsPlusSign,
            ("decimal" | "decimalSymbols", "minusSign") => ffi::PartKind::DecimalSymbolsMinusSign,
            ("decimal" | "decimalSymbols", "group") => ffi::PartKind::DecimalSymbolsGroup,
            ("decimal" | "decimalSymbols", "decimal") => ffi::PartKind::DecimalSymbolsDecimal,

            ("datetime", "era") => ffi::PartKind::DatetimeEra,
            ("datetime", "year") => ffi::PartKind::DatetimeYear,
            ("datetime", "relatedYear") => ffi::PartKind::DatetimeRelatedYear,
            ("datetime", "yearName") => ffi::PartKind::DatetimeYearName,
            ("datetime", "month") => ffi::PartKind::DatetimeMonth,
            ("datetime", "day") => ffi::PartKind::DatetimeDay,
            ("datetime", "extendedYear") => ffi::PartKind::DatetimeExtendedYear,
            ("datetime", "julianDay") => ffi::PartKind::DatetimeJulianDay,
            ("datetime", "weekday") => ffi::PartKind::DatetimeWeekday,
            ("datetime", "dayPeriod") => ffi::PartKind::DatetimeDayPeriod,
            ("datetime", "hour") => ffi::PartKind::DatetimeHour,
            ("datetime", "minute") => ffi::PartKind::DatetimeMinute,
            ("datetime", "second") => ffi::PartKind::DatetimeSecond,
            ("datetime", "timeZoneName") => ffi::PartKind::DatetimeTimeZoneName,

            ("datetimeRange", "start") => ffi::PartKind::DatetimeRangeStart,
            ("datetimeRange", "end") => ffi::PartKind::DatetimeRangeEnd,

            ("datetimeRelative", "literal") => ffi::PartKind::DatetimeRelativeLiteral,

            ("duration", "literal") => ffi::PartKind::DurationLiteral,
            ("duration", "year") => ffi::PartKind::DurationYear,
            ("duration", "month") => ffi::PartKind::DurationMonth,
            ("duration", "week") => ffi::PartKind::DurationWeek,
            ("duration", "day") => ffi::PartKind::DurationDay,
            ("duration", "hour") => ffi::PartKind::DurationHour,
            ("duration", "minute") => ffi::PartKind::DurationMinute,
            ("duration", "second") => ffi::PartKind::DurationSecond,
            ("duration", "millisecond") => ffi::PartKind::DurationMillisecond,
            ("duration", "microsecond") => ffi::PartKind::DurationMicrosecond,
            ("duration", "nanosecond") => ffi::PartKind::DurationNanosecond,

            _ => ffi::PartKind::Unknown,
        };
        Self::new(start, end, kind)
    }
}

trait OffsetWrite {
    fn write_str_counted(&mut self, s: &str) -> Result<usize, core::fmt::Error>;
    fn write_char_counted(&mut self, c: char) -> Result<usize, core::fmt::Error>;
}

struct Utf8OffsetWrite<'a, W: core::fmt::Write + ?Sized>(&'a mut W);

impl<W: core::fmt::Write + ?Sized> OffsetWrite for Utf8OffsetWrite<'_, W> {
    #[inline]
    fn write_str_counted(&mut self, s: &str) -> Result<usize, core::fmt::Error> {
        self.0.write_str(s)?;
        Ok(s.len())
    }

    #[inline]
    fn write_char_counted(&mut self, c: char) -> Result<usize, core::fmt::Error> {
        self.0.write_char(c)?;
        Ok(c.len_utf8())
    }
}

struct Utf16OffsetWrite<'a>(&'a mut diplomat_runtime::DiplomatWrite16);

impl OffsetWrite for Utf16OffsetWrite<'_> {
    #[inline]
    fn write_str_counted(&mut self, s: &str) -> Result<usize, core::fmt::Error> {
        self.0.reserve(s.len());
        let mut units = 0;
        for c in s.chars() {
            self.0.write_char_as_utf16(c);
            units += c.len_utf16();
        }
        Ok(units)
    }

    #[inline]
    fn write_char_counted(&mut self, c: char) -> Result<usize, core::fmt::Error> {
        self.0.write_char_as_utf16(c);
        Ok(c.len_utf16())
    }
}

struct PartsWriteAdapter<'a, W: OffsetWrite> {
    write: W,
    parts: &'a mut alloc::vec::Vec<ffi::PartSpan>,
    offset: usize,
}

impl<W: OffsetWrite> core::fmt::Write for PartsWriteAdapter<'_, W> {
    #[inline]
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.offset += self.write.write_str_counted(s)?;
        Ok(())
    }

    #[inline]
    fn write_char(&mut self, c: char) -> core::fmt::Result {
        self.offset += self.write.write_char_counted(c)?;
        Ok(())
    }
}

impl<W: OffsetWrite> writeable::PartsWrite for PartsWriteAdapter<'_, W> {
    type SubPartsWrite = Self;

    fn with_part(
        &mut self,
        part: writeable::Part,
        mut f: impl FnMut(&mut Self::SubPartsWrite) -> core::fmt::Result,
    ) -> core::fmt::Result {
        let start = self.offset;
        let index = self.parts.len();
        self.parts.push(ffi::PartSpan::placeholder());
        f(self)?;
        let end = self.offset;
        if start < end {
            if let Some(slot) = self.parts.get_mut(index) {
                *slot = ffi::PartSpan::from_part(start, end, part);
            }
        } else {
            // Because `fmt::Write` is append-only (`self.offset` is monotonic),
            // `start == end` means 0 units were written during `f(self)`, so any
            // inner `with_part` calls also wrote 0 units and already popped their
            // placeholders.
            debug_assert_eq!(self.parts.len(), index + 1);
            self.parts.truncate(index);
        }
        Ok(())
    }
}

/// Formats `writeable` into UTF-8 `write` while recording UTF-8 byte-offset [`ffi::PartSpan`]s into `parts` in pre-order.
// Unused if `unstable` is enabled without any component features that use `write_to_parts`
#[allow(dead_code)]
pub(crate) fn write_to_parts<T: writeable::Writeable + ?Sized, W: core::fmt::Write + ?Sized>(
    writeable: &T,
    parts: &mut ffi::Parts,
    write: &mut W,
) -> core::fmt::Result {
    parts.0.clear();
    let mut adapter = PartsWriteAdapter {
        write: Utf8OffsetWrite(write),
        parts: &mut parts.0,
        offset: 0,
    };
    writeable.write_to_parts(&mut adapter)
}

/// Formats `writeable` into UTF-16 `write` while recording UTF-16 code-unit [`ffi::PartSpan`]s into `parts` in pre-order.
// Unused if `unstable` is enabled without any component features that use `write_to_parts_utf16`
#[allow(dead_code)]
pub(crate) fn write_to_parts_utf16<T: writeable::Writeable + ?Sized>(
    writeable: &T,
    parts: &mut ffi::Parts,
    write: &mut diplomat_runtime::DiplomatWrite16,
) -> core::fmt::Result {
    parts.0.clear();
    let mut adapter = PartsWriteAdapter {
        write: Utf16OffsetWrite(write),
        parts: &mut parts.0,
        offset: 0,
    };
    writeable.write_to_parts(&mut adapter)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;
    use core::fmt::{self, Write};
    use writeable::{Part, PartsWrite, Writeable};

    struct NestedTestWriteable;

    impl Writeable for NestedTestWriteable {
        fn write_to<W: fmt::Write + ?Sized>(&self, sink: &mut W) -> fmt::Result {
            sink.write_str("1,234 years")
        }

        fn write_to_parts<S: PartsWrite + ?Sized>(&self, sink: &mut S) -> fmt::Result {
            sink.with_part(
                Part {
                    category: "list",
                    value: "element",
                },
                |w| {
                    w.with_part(
                        Part {
                            category: "duration",
                            value: "year",
                        },
                        |w| {
                            // Empty part should be elided without disturbing pre-order
                            w.with_part(
                                Part {
                                    category: "decimal",
                                    value: "plusSign",
                                },
                                |_w| Ok(()),
                            )?;
                            w.with_part(
                                Part {
                                    category: "decimal",
                                    value: "integer",
                                },
                                |w| {
                                    w.write_str("1")?;
                                    w.with_part(
                                        Part {
                                            category: "decimal",
                                            value: "group",
                                        },
                                        |w| w.write_str(","),
                                    )?;
                                    w.write_str("234")
                                },
                            )?;
                            w.write_str(" years")
                        },
                    )
                },
            )
        }
    }

    #[test]
    fn test_preorder_nested_parts_and_empty_elision() {
        let mut parts = ffi::Parts::create();
        assert!(parts.is_empty());
        assert_eq!(parts.len(), 0);

        let mut out = String::new();
        write_to_parts(&NestedTestWriteable, &mut parts, &mut out).unwrap();

        assert_eq!(out, "1,234 years");
        assert!(!parts.is_empty());
        assert_eq!(parts.len(), 4);
        assert_eq!(
            parts.get(0),
            Some(ffi::PartSpan::new(0, 11, ffi::PartKind::ListElement))
        );
        assert_eq!(
            parts.get(1),
            Some(ffi::PartSpan::new(0, 11, ffi::PartKind::DurationYear))
        );
        assert_eq!(
            parts.get(2),
            Some(ffi::PartSpan::new(
                0,
                5,
                ffi::PartKind::DecimalDigitsInteger
            ))
        );
        assert_eq!(
            parts.get(3),
            Some(ffi::PartSpan::new(1, 2, ffi::PartKind::DecimalSymbolsGroup))
        );
        assert_eq!(
            parts.get(0).unwrap().kind.category(),
            ffi::PartCategory::List
        );
        assert_eq!(
            parts.get(1).unwrap().kind.category(),
            ffi::PartCategory::Duration
        );
        assert_eq!(
            parts.get(2).unwrap().kind.category(),
            ffi::PartCategory::DecimalDigits
        );
        assert_eq!(
            parts.get(3).unwrap().kind.category(),
            ffi::PartCategory::DecimalSymbols
        );
        assert_eq!(
            ffi::PartKind::Unknown.category(),
            ffi::PartCategory::Unknown
        );
        assert_eq!(
            ffi::PartKind::WriteableError.category(),
            ffi::PartCategory::Writeable
        );
        assert_eq!(
            ffi::PartKind::DatetimeYear.category(),
            ffi::PartCategory::Datetime
        );
        assert_eq!(
            ffi::PartKind::DatetimeRangeStart.category(),
            ffi::PartCategory::DatetimeRange
        );
        assert_eq!(
            ffi::PartKind::DatetimeRelativeLiteral.category(),
            ffi::PartCategory::DatetimeRelative
        );
        assert_eq!(
            ffi::PartKind::DurationLiteral.category(),
            ffi::PartCategory::Duration
        );
        // Verify forward-compatible 3.0 decimal strings and #8810 category strings
        assert_eq!(
            ffi::PartSpan::from_part(
                0,
                1,
                Part {
                    category: "decimalDigits",
                    value: "fraction",
                }
            )
            .kind,
            ffi::PartKind::DecimalDigitsFraction
        );
        assert_eq!(
            ffi::PartSpan::from_part(
                0,
                1,
                Part {
                    category: "decimalSymbols",
                    value: "decimal",
                }
            )
            .kind,
            ffi::PartKind::DecimalSymbolsDecimal
        );
        assert_eq!(
            ffi::PartSpan::from_part(
                0,
                1,
                Part {
                    category: "datetimeRange",
                    value: "start",
                }
            )
            .kind,
            ffi::PartKind::DatetimeRangeStart
        );
        assert_eq!(
            ffi::PartSpan::from_part(
                0,
                1,
                Part {
                    category: "datetimeRelative",
                    value: "literal",
                }
            )
            .kind,
            ffi::PartKind::DatetimeRelativeLiteral
        );
        assert_eq!(parts.get(4), None);

        // Verify reusing `Parts` clears prior spans
        out.clear();
        write_to_parts(&"plain", &mut parts, &mut out).unwrap();
        assert_eq!(out, "plain");
        assert!(parts.is_empty());
        assert_eq!(parts.len(), 0);
        assert_eq!(parts.get(0), None);
    }

    #[test]
    fn test_part_kind_discriminants_match_category() {
        use ffi::PartKind;
        let all_kinds = [
            PartKind::Unknown,
            PartKind::WriteableError,
            PartKind::ListElement,
            PartKind::ListLiteral,
            PartKind::DecimalDigitsInteger,
            PartKind::DecimalDigitsFraction,
            PartKind::DecimalSymbolsPlusSign,
            PartKind::DecimalSymbolsMinusSign,
            PartKind::DecimalSymbolsGroup,
            PartKind::DecimalSymbolsDecimal,
            PartKind::DatetimeEra,
            PartKind::DatetimeYear,
            PartKind::DatetimeRelatedYear,
            PartKind::DatetimeYearName,
            PartKind::DatetimeMonth,
            PartKind::DatetimeDay,
            PartKind::DatetimeExtendedYear,
            PartKind::DatetimeJulianDay,
            PartKind::DatetimeWeekday,
            PartKind::DatetimeDayPeriod,
            PartKind::DatetimeHour,
            PartKind::DatetimeMinute,
            PartKind::DatetimeSecond,
            PartKind::DatetimeTimeZoneName,
            PartKind::DatetimeRangeStart,
            PartKind::DatetimeRangeEnd,
            PartKind::DatetimeRelativeLiteral,
            PartKind::DurationLiteral,
            PartKind::DurationYear,
            PartKind::DurationMonth,
            PartKind::DurationWeek,
            PartKind::DurationDay,
            PartKind::DurationHour,
            PartKind::DurationMinute,
            PartKind::DurationSecond,
            PartKind::DurationMillisecond,
            PartKind::DurationMicrosecond,
            PartKind::DurationNanosecond,
        ];
        for kind in all_kinds {
            assert_eq!(
                (kind as isize) >> 8,
                kind.category() as isize,
                "discriminant high bits for {kind:?} should match category {:?}",
                kind.category()
            );
        }
    }
}
