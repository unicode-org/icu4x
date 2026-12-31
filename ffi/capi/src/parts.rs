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
        /// An unknown part category.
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
        Relativetime = 0x7,
        /// The `"duration"` category (`icu_experimental::duration::parts`).
        #[diplomat::rust_link(icu::experimental::duration::parts, Mod)]
        Duration = 0x8,
        /// The `"percent"` category (`icu_experimental::dimension::percent::parts`).
        #[diplomat::rust_link(icu::experimental::dimension::percent::format::parts, Mod)]
        Percent = 0x9,
        /// The `"decimalCompact"` category (`icu_decimal::parts`).
        #[diplomat::rust_link(icu::decimal::parts, Mod)]
        DecimalCompact = 0xA,
    }

    impl PartCategory {
        /// Returns the string name of this [`PartCategory`], corresponding to
        /// [`writeable::Part::category`] (for example `"list"`, `"decimalDigits"`, `"datetime"`).
        ///
        /// Returns `None` for [`PartCategory::Unknown`] or if the corresponding component feature
        /// is not enabled in this build.
        #[diplomat::rust_link(writeable::Part::category, StructField)]
        pub fn as_str(self) -> Option<&'static str> {
            match self {
                PartCategory::Unknown => None,
                PartCategory::Writeable => Some(writeable::Part::ERROR.category),
                #[cfg(feature = "list")]
                PartCategory::List => Some(icu_list::parts::ELEMENT.category),
                // In ICU4X 2.x, `icu_decimal::parts` emits category `"decimal"`; FFI adopts the
                // planned 3.0 split into `"decimalDigits"` / `"decimalSymbols"` early
                // (https://github.com/unicode-org/icu4x/issues/8811). In 3.0, reference
                // `icu_decimal::parts::INTEGER.category` and `PLUS_SIGN.category` here.
                #[cfg(feature = "decimal")]
                PartCategory::DecimalDigits => Some("decimalDigits"),
                #[cfg(feature = "decimal")]
                PartCategory::DecimalSymbols => Some("decimalSymbols"),
                #[cfg(feature = "datetime")]
                PartCategory::Datetime => Some(icu_datetime::parts::ERA.category),
                #[cfg(feature = "datetime")]
                PartCategory::DatetimeRange => Some(icu_datetime::parts::RANGE_START.category),
                #[cfg(feature = "experimental")]
                PartCategory::Relativetime => {
                    Some(icu_experimental::relativetime::parts::LITERAL.category)
                }
                #[cfg(feature = "experimental")]
                PartCategory::Duration => Some(icu_experimental::duration::parts::LITERAL.category),
                #[cfg(feature = "experimental")]
                PartCategory::Percent => {
                    Some(icu_experimental::dimension::percent::parts::PERCENT_SIGN.category)
                }
                #[cfg(feature = "decimal")]
                PartCategory::DecimalCompact => Some(icu_decimal::parts::COMPACT_LITERAL.category),
                #[cfg(not(all(
                    feature = "list",
                    feature = "decimal",
                    feature = "datetime",
                    feature = "experimental"
                )))]
                _ => None,
            }
        }
    }

    /// The kind of a [`PartSpan`], corresponding to `writeable::Part`.
    ///
    /// Discriminants are grouped by [`PartCategory`] using `(category << 8) | element`
    /// (a 256-slot block per category, leaving gaps for future additions within each category).
    #[diplomat::rust_link(writeable::Part, Struct)]
    #[non_exhaustive]
    #[derive(PartialEq, Eq, Debug)]
    pub enum PartKind {
        /// An unknown part.
        #[diplomat::attr(auto, default)]
        Unknown = 0x0_00,

        // Category: "writeable" (`writeable::Part::ERROR`)
        /// The `"error"` part in category `"writeable"`.
        #[diplomat::rust_link(writeable::Part::ERROR, AssociatedConstantInStruct)]
        WriteableError = 0x1_00,

        // Category: "list" (`icu_list::parts`)
        /// The `"element"` part in category `"list"`.
        #[diplomat::rust_link(icu::list::parts::ELEMENT, Constant)]
        ListElement = 0x2_00,
        /// The `"literal"` part in category `"list"`.
        #[diplomat::rust_link(icu::list::parts::LITERAL, Constant)]
        ListLiteral = 0x2_01,

        // Category: "decimalDigits" (`icu_decimal::parts`, see #8811)
        /// The `"integer"` part in category `"decimalDigits"` (category `"decimal"` in Rust 2.x).
        #[diplomat::rust_link(icu::decimal::parts::INTEGER, Constant)]
        DecimalDigitsInteger = 0x3_00,
        /// The `"fraction"` part in category `"decimalDigits"` (category `"decimal"` in Rust 2.x).
        #[diplomat::rust_link(icu::decimal::parts::FRACTION, Constant)]
        DecimalDigitsFraction = 0x3_01,

        // Category: "decimalSymbols" (`icu_decimal::parts`, see #8811)
        /// The `"plusSign"` part in category `"decimalSymbols"` (category `"decimal"` in Rust 2.x).
        #[diplomat::rust_link(icu::decimal::parts::PLUS_SIGN, Constant)]
        DecimalSymbolsPlusSign = 0x4_00,
        /// The `"minusSign"` part in category `"decimalSymbols"` (category `"decimal"` in Rust 2.x).
        #[diplomat::rust_link(icu::decimal::parts::MINUS_SIGN, Constant)]
        DecimalSymbolsMinusSign = 0x4_01,
        /// The `"group"` part in category `"decimalSymbols"` (category `"decimal"` in Rust 2.x).
        #[diplomat::rust_link(icu::decimal::parts::GROUP, Constant)]
        DecimalSymbolsGroup = 0x4_02,
        /// The `"decimal"` part in category `"decimalSymbols"` (category `"decimal"` in Rust 2.x).
        #[diplomat::rust_link(icu::decimal::parts::DECIMAL, Constant)]
        DecimalSymbolsDecimal = 0x4_03,

        // Category: "datetime" (`icu_datetime::parts`)
        /// The `"era"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::ERA, Constant)]
        DatetimeEra = 0x5_00,
        /// The `"year"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::YEAR, Constant)]
        DatetimeYear = 0x5_01,
        /// The `"relatedYear"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::RELATED_YEAR, Constant)]
        DatetimeRelatedYear = 0x5_02,
        /// The `"yearName"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::YEAR_NAME, Constant)]
        DatetimeYearName = 0x5_03,
        /// The `"month"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::MONTH, Constant)]
        DatetimeMonth = 0x5_04,
        /// The `"day"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::DAY, Constant)]
        DatetimeDay = 0x5_05,
        /// The `"extendedYear"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::EXTENDED_YEAR, Constant)]
        DatetimeExtendedYear = 0x5_06,
        /// The `"julianDay"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::JULIAN_DAY, Constant)]
        DatetimeJulianDay = 0x5_07,
        /// The `"weekday"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::WEEKDAY, Constant)]
        DatetimeWeekday = 0x5_08,
        /// The `"dayPeriod"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::DAY_PERIOD, Constant)]
        DatetimeDayPeriod = 0x5_09,
        /// The `"hour"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::HOUR, Constant)]
        DatetimeHour = 0x5_0A,
        /// The `"minute"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::MINUTE, Constant)]
        DatetimeMinute = 0x5_0B,
        /// The `"second"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::SECOND, Constant)]
        DatetimeSecond = 0x5_0C,
        /// The `"timeZoneName"` part in category `"datetime"`.
        #[diplomat::rust_link(icu::datetime::parts::TIME_ZONE_NAME, Constant)]
        DatetimeTimeZoneName = 0x5_0D,

        // NOTE: The variants below correspond to unstable Rust/FFI APIs. Do not stabilize
        // `PartCategory` / `PartKind` / `Parts` over FFI without either removing these variants
        // or stabilizing their corresponding FFI APIs too.

        // Category: "datetimeRange" (`icu_datetime::parts`, unstable)
        /// The `"start"` part in category `"datetimeRange"`.
        #[diplomat::rust_link(icu::datetime::parts::RANGE_START, Constant)]
        DatetimeRangeStart = 0x6_00,
        /// The `"end"` part in category `"datetimeRange"`.
        #[diplomat::rust_link(icu::datetime::parts::RANGE_END, Constant)]
        DatetimeRangeEnd = 0x6_01,

        // Category: "datetimeRelative" (`icu_experimental::relativetime::parts`)
        /// The `"literal"` part in category `"datetimeRelative"`.
        #[diplomat::rust_link(icu::experimental::relativetime::parts::LITERAL, Constant)]
        RelativetimeLiteral = 0x7_00,
        /// The `"number"` part in category `"datetimeRelative"`.
        #[diplomat::rust_link(icu::experimental::relativetime::parts::NUMBER, Constant)]
        RelativetimeNumber = 0x7_01,

        // Category: "duration" (`icu_experimental::duration::parts`)
        /// The `"literal"` part in category `"duration"`.
        #[diplomat::rust_link(icu::experimental::duration::parts::LITERAL, Constant)]
        DurationLiteral = 0x8_00,
        /// The `"year"` part in category `"duration"`.
        #[diplomat::rust_link(icu::experimental::duration::parts::YEAR, Constant)]
        DurationYear = 0x8_01,
        /// The `"month"` part in category `"duration"`.
        #[diplomat::rust_link(icu::experimental::duration::parts::MONTH, Constant)]
        DurationMonth = 0x8_02,
        /// The `"week"` part in category `"duration"`.
        #[diplomat::rust_link(icu::experimental::duration::parts::WEEK, Constant)]
        DurationWeek = 0x8_03,
        /// The `"day"` part in category `"duration"`.
        #[diplomat::rust_link(icu::experimental::duration::parts::DAY, Constant)]
        DurationDay = 0x8_04,
        /// The `"hour"` part in category `"duration"`.
        #[diplomat::rust_link(icu::experimental::duration::parts::HOUR, Constant)]
        DurationHour = 0x8_05,
        /// The `"minute"` part in category `"duration"`.
        #[diplomat::rust_link(icu::experimental::duration::parts::MINUTE, Constant)]
        DurationMinute = 0x8_06,
        /// The `"second"` part in category `"duration"`.
        #[diplomat::rust_link(icu::experimental::duration::parts::SECOND, Constant)]
        DurationSecond = 0x8_07,
        /// The `"millisecond"` part in category `"duration"`.
        #[diplomat::rust_link(icu::experimental::duration::parts::MILLISECOND, Constant)]
        DurationMillisecond = 0x8_08,
        /// The `"microsecond"` part in category `"duration"`.
        #[diplomat::rust_link(icu::experimental::duration::parts::MICROSECOND, Constant)]
        DurationMicrosecond = 0x8_09,
        /// The `"nanosecond"` part in category `"duration"`.
        #[diplomat::rust_link(icu::experimental::duration::parts::NANOSECOND, Constant)]
        DurationNanosecond = 0x8_0A,

        // Category: "percent" (`icu_experimental::dimension::percent::parts`)
        /// The `"percentSign"` part in category `"percent"`.
        #[diplomat::rust_link(
            icu::experimental::dimension::percent::format::parts::PERCENT_SIGN,
            Constant
        )]
        PercentPercentSign = 0x9_00,
        /// The `"approximatelySign"` part in category `"percent"`.
        #[diplomat::rust_link(
            icu::experimental::dimension::percent::format::parts::APPROXIMATELY_SIGN,
            Constant
        )]
        PercentApproximatelySign = 0x9_01,

        // Category: "decimalCompact" (`icu_decimal::parts`, unstable)
        /// The `"literal"` part in category `"decimalCompact"`.
        #[diplomat::rust_link(icu::decimal::parts::COMPACT_LITERAL, Constant)]
        DecimalCompactLiteral = 0xA_00,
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
                PartKind::RelativetimeLiteral | PartKind::RelativetimeNumber => {
                    PartCategory::Relativetime
                }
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
                PartKind::PercentPercentSign | PartKind::PercentApproximatelySign => {
                    PartCategory::Percent
                }
                PartKind::DecimalCompactLiteral => PartCategory::DecimalCompact,
            }
        }

        /// Returns the string value of this [`PartKind`], corresponding to
        /// [`writeable::Part::value`] (for example `"element"`, `"literal"`, `"integer"`).
        ///
        /// Returns `None` for [`PartKind::Unknown`] or if the corresponding component feature
        /// is not enabled in this build.
        #[diplomat::rust_link(writeable::Part::value, StructField)]
        pub fn as_str(self) -> Option<&'static str> {
            match self {
                PartKind::Unknown => None,
                PartKind::WriteableError => Some(writeable::Part::ERROR.value),

                #[cfg(feature = "list")]
                PartKind::ListElement => Some(icu_list::parts::ELEMENT.value),
                #[cfg(feature = "list")]
                PartKind::ListLiteral => Some(icu_list::parts::LITERAL.value),

                #[cfg(feature = "decimal")]
                PartKind::DecimalDigitsInteger => Some(icu_decimal::parts::INTEGER.value),
                #[cfg(feature = "decimal")]
                PartKind::DecimalDigitsFraction => Some(icu_decimal::parts::FRACTION.value),
                #[cfg(feature = "decimal")]
                PartKind::DecimalSymbolsPlusSign => Some(icu_decimal::parts::PLUS_SIGN.value),
                #[cfg(feature = "decimal")]
                PartKind::DecimalSymbolsMinusSign => Some(icu_decimal::parts::MINUS_SIGN.value),
                #[cfg(feature = "decimal")]
                PartKind::DecimalSymbolsGroup => Some(icu_decimal::parts::GROUP.value),
                #[cfg(feature = "decimal")]
                PartKind::DecimalSymbolsDecimal => Some(icu_decimal::parts::DECIMAL.value),

                #[cfg(feature = "datetime")]
                PartKind::DatetimeEra => Some(icu_datetime::parts::ERA.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeYear => Some(icu_datetime::parts::YEAR.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeRelatedYear => Some(icu_datetime::parts::RELATED_YEAR.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeYearName => Some(icu_datetime::parts::YEAR_NAME.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeMonth => Some(icu_datetime::parts::MONTH.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeDay => Some(icu_datetime::parts::DAY.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeExtendedYear => Some(icu_datetime::parts::EXTENDED_YEAR.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeJulianDay => Some(icu_datetime::parts::JULIAN_DAY.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeWeekday => Some(icu_datetime::parts::WEEKDAY.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeDayPeriod => Some(icu_datetime::parts::DAY_PERIOD.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeHour => Some(icu_datetime::parts::HOUR.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeMinute => Some(icu_datetime::parts::MINUTE.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeSecond => Some(icu_datetime::parts::SECOND.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeTimeZoneName => Some(icu_datetime::parts::TIME_ZONE_NAME.value),

                #[cfg(feature = "datetime")]
                PartKind::DatetimeRangeStart => Some(icu_datetime::parts::RANGE_START.value),
                #[cfg(feature = "datetime")]
                PartKind::DatetimeRangeEnd => Some(icu_datetime::parts::RANGE_END.value),

                #[cfg(feature = "experimental")]
                PartKind::RelativetimeLiteral => {
                    Some(icu_experimental::relativetime::parts::LITERAL.value)
                }
                #[cfg(feature = "experimental")]
                PartKind::RelativetimeNumber => {
                    Some(icu_experimental::relativetime::parts::NUMBER.value)
                }

                #[cfg(feature = "experimental")]
                PartKind::DurationLiteral => Some(icu_experimental::duration::parts::LITERAL.value),
                #[cfg(feature = "experimental")]
                PartKind::DurationYear => Some(icu_experimental::duration::parts::YEAR.value),
                #[cfg(feature = "experimental")]
                PartKind::DurationMonth => Some(icu_experimental::duration::parts::MONTH.value),
                #[cfg(feature = "experimental")]
                PartKind::DurationWeek => Some(icu_experimental::duration::parts::WEEK.value),
                #[cfg(feature = "experimental")]
                PartKind::DurationDay => Some(icu_experimental::duration::parts::DAY.value),
                #[cfg(feature = "experimental")]
                PartKind::DurationHour => Some(icu_experimental::duration::parts::HOUR.value),
                #[cfg(feature = "experimental")]
                PartKind::DurationMinute => Some(icu_experimental::duration::parts::MINUTE.value),
                #[cfg(feature = "experimental")]
                PartKind::DurationSecond => Some(icu_experimental::duration::parts::SECOND.value),
                #[cfg(feature = "experimental")]
                PartKind::DurationMillisecond => {
                    Some(icu_experimental::duration::parts::MILLISECOND.value)
                }
                #[cfg(feature = "experimental")]
                PartKind::DurationMicrosecond => {
                    Some(icu_experimental::duration::parts::MICROSECOND.value)
                }
                #[cfg(feature = "experimental")]
                PartKind::DurationNanosecond => {
                    Some(icu_experimental::duration::parts::NANOSECOND.value)
                }

                #[cfg(feature = "experimental")]
                PartKind::PercentPercentSign => {
                    Some(icu_experimental::dimension::percent::parts::PERCENT_SIGN.value)
                }
                #[cfg(feature = "experimental")]
                PartKind::PercentApproximatelySign => {
                    Some(icu_experimental::dimension::percent::parts::APPROXIMATELY_SIGN.value)
                }

                #[cfg(feature = "decimal")]
                PartKind::DecimalCompactLiteral => Some(icu_decimal::parts::COMPACT_LITERAL.value),

                #[cfg(not(all(
                    feature = "list",
                    feature = "decimal",
                    feature = "datetime",
                    feature = "experimental"
                )))]
                _ => None,
            }
        }
    }

    /// A span within a formatted string annotated with a [`PartKind`].
    ///
    /// `start` and `end` are code-unit offsets into the output buffer written by the corresponding
    /// `*_to_parts` method (UTF-8 byte offsets for UTF-8 methods, or UTF-16 code-unit offsets
    /// for UTF-16 methods). If writing into a non-empty buffer via a `*_write` method, offsets
    /// start from the buffer's prior length so they index directly into that buffer.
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
    /// [`Parts`] is designed to be reused across formatting calls to avoid reallocating:
    /// every call to a `*_to_parts` method automatically clears any previously recorded spans
    /// (preserving the underlying allocation) before recording the new spans in pre-order.
    /// When appending to a pre-populated buffer via a `*_write` method, the recorded spans
    /// cover only that formatting call, with offsets starting from the buffer's prior length.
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

#[cfg(any(
    feature = "list",
    feature = "decimal",
    feature = "datetime",
    feature = "experimental"
))]
impl ffi::PartSpan {
    pub(crate) const fn new(start: usize, end: usize, kind: ffi::PartKind) -> Self {
        Self { start, end, kind }
    }

    pub(crate) const fn placeholder() -> Self {
        Self::new(0, 0, ffi::PartKind::Unknown)
    }
}

#[cfg(any(
    feature = "list",
    feature = "decimal",
    feature = "datetime",
    feature = "experimental"
))]
pub(crate) fn writeable_part_to_ffi(part: writeable::Part) -> (ffi::PartCategory, ffi::PartKind) {
    let kind = match part {
        p if p == writeable::Part::ERROR => ffi::PartKind::WriteableError,

        #[cfg(feature = "list")]
        p if p == icu_list::parts::ELEMENT => ffi::PartKind::ListElement,
        #[cfg(feature = "list")]
        p if p == icu_list::parts::LITERAL => ffi::PartKind::ListLiteral,

        // In ICU4X 2.x, `icu_decimal::parts` emits category `"decimal"` for all decimal parts
        // (so `GROUP` nests inside `INTEGER` under the same category). Because FFI parts are
        // unstable, we adopt the planned 3.0 split into `decimalDigits` / `decimalSymbols` early:
        // https://github.com/unicode-org/icu4x/issues/8811
        #[cfg(feature = "decimal")]
        p if p == icu_decimal::parts::INTEGER => ffi::PartKind::DecimalDigitsInteger,
        #[cfg(feature = "decimal")]
        p if p == icu_decimal::parts::FRACTION => ffi::PartKind::DecimalDigitsFraction,
        #[cfg(feature = "decimal")]
        p if p == icu_decimal::parts::PLUS_SIGN => ffi::PartKind::DecimalSymbolsPlusSign,
        #[cfg(feature = "decimal")]
        p if p == icu_decimal::parts::MINUS_SIGN => ffi::PartKind::DecimalSymbolsMinusSign,
        #[cfg(feature = "decimal")]
        p if p == icu_decimal::parts::GROUP => ffi::PartKind::DecimalSymbolsGroup,
        #[cfg(feature = "decimal")]
        p if p == icu_decimal::parts::DECIMAL => ffi::PartKind::DecimalSymbolsDecimal,

        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::ERA => ffi::PartKind::DatetimeEra,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::YEAR => ffi::PartKind::DatetimeYear,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::RELATED_YEAR => ffi::PartKind::DatetimeRelatedYear,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::YEAR_NAME => ffi::PartKind::DatetimeYearName,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::MONTH => ffi::PartKind::DatetimeMonth,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::DAY => ffi::PartKind::DatetimeDay,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::EXTENDED_YEAR => ffi::PartKind::DatetimeExtendedYear,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::JULIAN_DAY => ffi::PartKind::DatetimeJulianDay,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::WEEKDAY => ffi::PartKind::DatetimeWeekday,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::DAY_PERIOD => ffi::PartKind::DatetimeDayPeriod,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::HOUR => ffi::PartKind::DatetimeHour,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::MINUTE => ffi::PartKind::DatetimeMinute,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::SECOND => ffi::PartKind::DatetimeSecond,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::TIME_ZONE_NAME => ffi::PartKind::DatetimeTimeZoneName,

        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::RANGE_START => ffi::PartKind::DatetimeRangeStart,
        #[cfg(feature = "datetime")]
        p if p == icu_datetime::parts::RANGE_END => ffi::PartKind::DatetimeRangeEnd,

        #[cfg(feature = "experimental")]
        p if p == icu_experimental::relativetime::parts::LITERAL => {
            ffi::PartKind::RelativetimeLiteral
        }
        #[cfg(feature = "experimental")]
        p if p == icu_experimental::relativetime::parts::NUMBER => {
            ffi::PartKind::RelativetimeNumber
        }

        #[cfg(feature = "experimental")]
        p if p == icu_experimental::duration::parts::LITERAL => ffi::PartKind::DurationLiteral,
        #[cfg(feature = "experimental")]
        p if p == icu_experimental::duration::parts::YEAR => ffi::PartKind::DurationYear,
        #[cfg(feature = "experimental")]
        p if p == icu_experimental::duration::parts::MONTH => ffi::PartKind::DurationMonth,
        #[cfg(feature = "experimental")]
        p if p == icu_experimental::duration::parts::WEEK => ffi::PartKind::DurationWeek,
        #[cfg(feature = "experimental")]
        p if p == icu_experimental::duration::parts::DAY => ffi::PartKind::DurationDay,
        #[cfg(feature = "experimental")]
        p if p == icu_experimental::duration::parts::HOUR => ffi::PartKind::DurationHour,
        #[cfg(feature = "experimental")]
        p if p == icu_experimental::duration::parts::MINUTE => ffi::PartKind::DurationMinute,
        #[cfg(feature = "experimental")]
        p if p == icu_experimental::duration::parts::SECOND => ffi::PartKind::DurationSecond,
        #[cfg(feature = "experimental")]
        p if p == icu_experimental::duration::parts::MILLISECOND => {
            ffi::PartKind::DurationMillisecond
        }
        #[cfg(feature = "experimental")]
        p if p == icu_experimental::duration::parts::MICROSECOND => {
            ffi::PartKind::DurationMicrosecond
        }
        #[cfg(feature = "experimental")]
        p if p == icu_experimental::duration::parts::NANOSECOND => {
            ffi::PartKind::DurationNanosecond
        }

        #[cfg(feature = "experimental")]
        p if p == icu_experimental::dimension::percent::parts::PERCENT_SIGN => {
            ffi::PartKind::PercentPercentSign
        }
        #[cfg(feature = "experimental")]
        p if p == icu_experimental::dimension::percent::parts::APPROXIMATELY_SIGN => {
            ffi::PartKind::PercentApproximatelySign
        }

        #[cfg(feature = "decimal")]
        p if p == icu_decimal::parts::COMPACT_LITERAL => ffi::PartKind::DecimalCompactLiteral,

        _ => ffi::PartKind::Unknown,
    };
    (kind.category(), kind)
}

#[cfg(any(
    feature = "list",
    feature = "decimal",
    feature = "datetime",
    feature = "experimental"
))]
trait OffsetWrite {
    fn write_str_counted(&mut self, s: &str) -> Result<usize, core::fmt::Error>;
    fn write_char_counted(&mut self, c: char) -> Result<usize, core::fmt::Error>;
}

#[cfg(any(
    feature = "list",
    feature = "decimal",
    feature = "datetime",
    feature = "experimental"
))]
struct Utf8OffsetWrite<'a, W: core::fmt::Write + ?Sized>(&'a mut W);

#[cfg(any(
    feature = "list",
    feature = "decimal",
    feature = "datetime",
    feature = "experimental"
))]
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

#[cfg(any(
    feature = "list",
    feature = "decimal",
    feature = "datetime",
    feature = "experimental"
))]
struct Utf16OffsetWrite<'a>(&'a mut diplomat_runtime::DiplomatWrite16);

#[cfg(any(
    feature = "list",
    feature = "decimal",
    feature = "datetime",
    feature = "experimental"
))]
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

#[cfg(any(
    feature = "list",
    feature = "decimal",
    feature = "datetime",
    feature = "experimental"
))]
struct PartsWriteAdapter<'a, W: OffsetWrite> {
    write: W,
    parts: &'a mut alloc::vec::Vec<ffi::PartSpan>,
    offset: usize,
}

#[cfg(any(
    feature = "list",
    feature = "decimal",
    feature = "datetime",
    feature = "experimental"
))]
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

#[cfg(any(
    feature = "list",
    feature = "decimal",
    feature = "datetime",
    feature = "experimental"
))]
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
                let (_category, kind) = writeable_part_to_ffi(part);
                *slot = ffi::PartSpan::new(start, end, kind);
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
///
/// Clears any previously recorded spans in `parts` and starts offsets from `write.as_bytes().len()`.
#[cfg(any(
    feature = "list",
    feature = "decimal",
    feature = "datetime",
    feature = "experimental"
))]
pub(crate) fn write_to_parts<T: writeable::Writeable + ?Sized>(
    writeable: &T,
    parts: &mut ffi::Parts,
    write: &mut diplomat_runtime::DiplomatWrite,
) -> core::fmt::Result {
    parts.0.clear();
    let offset = write.as_bytes().len();
    let mut adapter = PartsWriteAdapter {
        write: Utf8OffsetWrite(write),
        parts: &mut parts.0,
        offset,
    };
    writeable.write_to_parts(&mut adapter)
}

/// Formats `writeable` into UTF-16 `write` while recording UTF-16 code-unit [`ffi::PartSpan`]s into `parts` in pre-order.
///
/// Clears any previously recorded spans in `parts` and starts offsets from `write.len()`.
#[cfg(any(
    feature = "list",
    feature = "decimal",
    feature = "datetime",
    feature = "experimental"
))]
pub(crate) fn write_to_parts_utf16<T: writeable::Writeable + ?Sized>(
    writeable: &T,
    parts: &mut ffi::Parts,
    write: &mut diplomat_runtime::DiplomatWrite16,
) -> core::fmt::Result {
    parts.0.clear();
    let offset = write.len();
    let mut adapter = PartsWriteAdapter {
        write: Utf16OffsetWrite(write),
        parts: &mut parts.0,
        offset,
    };
    writeable.write_to_parts(&mut adapter)
}

/// Formats `writeable` into UTF-8 `write` while recording UTF-8 byte-offset [`ffi::PartSpan`]s into `parts` in pre-order.
///
/// Clears any previously recorded spans in `parts` and starts offsets from `write.as_bytes().len()`.
#[cfg(feature = "datetime")]
pub(crate) fn try_write_to_parts<T: writeable::TryWriteable + ?Sized>(
    writeable: &T,
    parts: &mut ffi::Parts,
    write: &mut diplomat_runtime::DiplomatWrite,
) -> Result<Result<(), T::Error>, core::fmt::Error> {
    parts.0.clear();
    let offset = write.as_bytes().len();
    let mut adapter = PartsWriteAdapter {
        write: Utf8OffsetWrite(write),
        parts: &mut parts.0,
        offset,
    };
    writeable.try_write_to_parts(&mut adapter)
}

/// Formats `writeable` into UTF-16 `write` while recording UTF-16 code-unit [`ffi::PartSpan`]s into `parts` in pre-order.
///
/// Clears any previously recorded spans in `parts` and starts offsets from `write.len()`.
#[cfg(feature = "datetime")]
pub(crate) fn try_write_to_parts_utf16<T: writeable::TryWriteable + ?Sized>(
    writeable: &T,
    parts: &mut ffi::Parts,
    write: &mut diplomat_runtime::DiplomatWrite16,
) -> Result<Result<(), T::Error>, core::fmt::Error> {
    parts.0.clear();
    let offset = write.len();
    let mut adapter = PartsWriteAdapter {
        write: Utf16OffsetWrite(write),
        parts: &mut parts.0,
        offset,
    };
    writeable.try_write_to_parts(&mut adapter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(all(
        feature = "list",
        feature = "decimal",
        feature = "datetime",
        feature = "experimental"
    ))]
    #[test]
    fn test_preorder_nested_parts_and_empty_elision() {
        use core::fmt::{self, Write};
        use diplomat_runtime::rust_interop::RustWriteVec;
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
        let mut parts = ffi::Parts::create();
        assert!(parts.is_empty());
        assert_eq!(parts.len(), 0);

        let mut out = RustWriteVec::with_capacity(0);
        // SAFETY: The returned `&mut DiplomatWrite` is never swapped with another instance.
        write_to_parts(&NestedTestWriteable, &mut parts, unsafe {
            out.borrow_mut()
        })
        .unwrap();

        assert_eq!(out.borrow().as_bytes(), b"1,234 years");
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
            ffi::PartKind::RelativetimeLiteral.category(),
            ffi::PartCategory::Relativetime
        );
        assert_eq!(
            ffi::PartKind::RelativetimeNumber.category(),
            ffi::PartCategory::Relativetime
        );
        assert_eq!(
            ffi::PartKind::DurationLiteral.category(),
            ffi::PartCategory::Duration
        );
        // Verify #8810 category strings
        assert_eq!(
            writeable_part_to_ffi(Part {
                category: "datetimeRange",
                value: "start",
            }),
            (
                ffi::PartCategory::DatetimeRange,
                ffi::PartKind::DatetimeRangeStart
            )
        );
        assert_eq!(
            writeable_part_to_ffi(Part {
                category: "datetimeRelative",
                value: "literal",
            }),
            (
                ffi::PartCategory::Relativetime,
                ffi::PartKind::RelativetimeLiteral
            )
        );
        assert_eq!(
            writeable_part_to_ffi(Part {
                category: "datetimeRelative",
                value: "number",
            }),
            (
                ffi::PartCategory::Relativetime,
                ffi::PartKind::RelativetimeNumber
            )
        );
        assert_eq!(
            writeable_part_to_ffi(icu_decimal::parts::COMPACT_LITERAL),
            (
                ffi::PartCategory::DecimalCompact,
                ffi::PartKind::DecimalCompactLiteral
            )
        );
        assert_eq!(
            ffi::PartCategory::DecimalCompact.as_str(),
            Some("decimalCompact")
        );
        assert_eq!(
            ffi::PartKind::DecimalCompactLiteral.as_str(),
            Some("literal")
        );
        assert_eq!(parts.get(4), None);

        // Verify reusing `Parts` clears prior spans
        let mut plain_out = RustWriteVec::with_capacity(0);
        // SAFETY: The returned `&mut DiplomatWrite` is never swapped with another instance.
        write_to_parts(&"plain", &mut parts, unsafe { plain_out.borrow_mut() }).unwrap();
        assert_eq!(plain_out.borrow().as_bytes(), b"plain");
        assert!(parts.is_empty());
        assert_eq!(parts.len(), 0);
        assert_eq!(parts.get(0), None);

        // Verify starting offsets from a pre-populated buffer length
        let mut prefixed = RustWriteVec::with_capacity(0);
        // SAFETY: The returned `&mut DiplomatWrite` is never swapped with another instance.
        let prefixed_write = unsafe { prefixed.borrow_mut() };
        prefixed_write.write_str("Prefix: ").unwrap();
        write_to_parts(&NestedTestWriteable, &mut parts, prefixed_write).unwrap();
        let prefixed_str = core::str::from_utf8(prefixed.borrow().as_bytes()).unwrap();
        assert_eq!(prefixed_str, "Prefix: 1,234 years");
        assert_eq!(
            parts.get(0),
            Some(ffi::PartSpan::new(8, 19, ffi::PartKind::ListElement))
        );
        assert_eq!(
            parts.get(3),
            Some(ffi::PartSpan::new(
                9,
                10,
                ffi::PartKind::DecimalSymbolsGroup
            ))
        );
        assert_eq!(&prefixed_str[8..19], "1,234 years");
        assert_eq!(&prefixed_str[9..10], ",");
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
            PartKind::RelativetimeLiteral,
            PartKind::RelativetimeNumber,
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
            PartKind::DecimalCompactLiteral,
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
