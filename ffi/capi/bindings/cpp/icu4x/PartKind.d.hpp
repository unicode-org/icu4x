#ifndef ICU4X_PartKind_D_HPP
#define ICU4X_PartKind_D_HPP

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "diplomat_runtime.hpp"
namespace icu4x {
class PartCategory;
} // namespace icu4x



namespace icu4x {
namespace capi {
    enum PartKind {
      PartKind_Unknown = 0,
      PartKind_WriteableError = 256,
      PartKind_ListElement = 512,
      PartKind_ListLiteral = 513,
      PartKind_DecimalDigitsInteger = 768,
      PartKind_DecimalDigitsFraction = 769,
      PartKind_DecimalSymbolsPlusSign = 1024,
      PartKind_DecimalSymbolsMinusSign = 1025,
      PartKind_DecimalSymbolsGroup = 1026,
      PartKind_DecimalSymbolsDecimal = 1027,
      PartKind_DatetimeEra = 1280,
      PartKind_DatetimeYear = 1281,
      PartKind_DatetimeRelatedYear = 1282,
      PartKind_DatetimeYearName = 1283,
      PartKind_DatetimeMonth = 1284,
      PartKind_DatetimeDay = 1285,
      PartKind_DatetimeExtendedYear = 1286,
      PartKind_DatetimeJulianDay = 1287,
      PartKind_DatetimeWeekday = 1288,
      PartKind_DatetimeDayPeriod = 1289,
      PartKind_DatetimeHour = 1290,
      PartKind_DatetimeMinute = 1291,
      PartKind_DatetimeSecond = 1292,
      PartKind_DatetimeTimeZoneName = 1293,
      PartKind_DatetimeRangeStart = 1536,
      PartKind_DatetimeRangeEnd = 1537,
      PartKind_RelativetimeLiteral = 1792,
      PartKind_RelativetimeNumber = 1793,
      PartKind_DurationLiteral = 2048,
      PartKind_DurationYear = 2049,
      PartKind_DurationMonth = 2050,
      PartKind_DurationWeek = 2051,
      PartKind_DurationDay = 2052,
      PartKind_DurationHour = 2053,
      PartKind_DurationMinute = 2054,
      PartKind_DurationSecond = 2055,
      PartKind_DurationMillisecond = 2056,
      PartKind_DurationMicrosecond = 2057,
      PartKind_DurationNanosecond = 2058,
      PartKind_PercentPercentSign = 2304,
      PartKind_PercentApproximatelySign = 2305,
      PartKind_DecimalCompactLiteral = 2560,
    };

    typedef struct PartKind_option {union { PartKind ok; }; bool is_ok; } PartKind_option;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * The kind of a {@link PartSpan}, corresponding to `writeable::Part`.
 *
 * Discriminants are grouped by {@link PartCategory} using `(category << 8) | element`
 * (a 256-slot block per category, leaving gaps for future additions within each category).
 *
 * See the [Rust documentation for `Part`](https://docs.rs/writeable/0.6.4/writeable/struct.Part.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class PartKind {
public:
    enum Value {
        /**
         * An unknown part.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Unknown = 0,
        /**
         * The `"error"` part in category `"writeable"`.
         *
         * See the [Rust documentation for `ERROR`](https://docs.rs/writeable/0.6.4/writeable/struct.Part.html#associatedconstant.ERROR) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        WriteableError = 256,
        /**
         * The `"element"` part in category `"list"`.
         *
         * See the [Rust documentation for `ELEMENT`](https://docs.rs/icu/2.4.0/icu/list/parts/constant.ELEMENT.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        ListElement = 512,
        /**
         * The `"literal"` part in category `"list"`.
         *
         * See the [Rust documentation for `LITERAL`](https://docs.rs/icu/2.4.0/icu/list/parts/constant.LITERAL.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        ListLiteral = 513,
        /**
         * The `"integer"` part in category `"decimalDigits"` (category `"decimal"` in Rust 2.x).
         *
         * See the [Rust documentation for `INTEGER`](https://docs.rs/icu/2.4.0/icu/decimal/parts/constant.INTEGER.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalDigitsInteger = 768,
        /**
         * The `"fraction"` part in category `"decimalDigits"` (category `"decimal"` in Rust 2.x).
         *
         * See the [Rust documentation for `FRACTION`](https://docs.rs/icu/2.4.0/icu/decimal/parts/constant.FRACTION.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalDigitsFraction = 769,
        /**
         * The `"plusSign"` part in category `"decimalSymbols"` (category `"decimal"` in Rust 2.x).
         *
         * See the [Rust documentation for `PLUS_SIGN`](https://docs.rs/icu/2.4.0/icu/decimal/parts/constant.PLUS_SIGN.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalSymbolsPlusSign = 1024,
        /**
         * The `"minusSign"` part in category `"decimalSymbols"` (category `"decimal"` in Rust 2.x).
         *
         * See the [Rust documentation for `MINUS_SIGN`](https://docs.rs/icu/2.4.0/icu/decimal/parts/constant.MINUS_SIGN.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalSymbolsMinusSign = 1025,
        /**
         * The `"group"` part in category `"decimalSymbols"` (category `"decimal"` in Rust 2.x).
         *
         * See the [Rust documentation for `GROUP`](https://docs.rs/icu/2.4.0/icu/decimal/parts/constant.GROUP.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalSymbolsGroup = 1026,
        /**
         * The `"decimal"` part in category `"decimalSymbols"` (category `"decimal"` in Rust 2.x).
         *
         * See the [Rust documentation for `DECIMAL`](https://docs.rs/icu/2.4.0/icu/decimal/parts/constant.DECIMAL.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalSymbolsDecimal = 1027,
        /**
         * The `"era"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `ERA`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.ERA.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeEra = 1280,
        /**
         * The `"year"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `YEAR`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.YEAR.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeYear = 1281,
        /**
         * The `"relatedYear"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `RELATED_YEAR`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.RELATED_YEAR.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeRelatedYear = 1282,
        /**
         * The `"yearName"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `YEAR_NAME`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.YEAR_NAME.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeYearName = 1283,
        /**
         * The `"month"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `MONTH`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.MONTH.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeMonth = 1284,
        /**
         * The `"day"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `DAY`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.DAY.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeDay = 1285,
        /**
         * The `"extendedYear"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `EXTENDED_YEAR`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.EXTENDED_YEAR.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeExtendedYear = 1286,
        /**
         * The `"julianDay"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `JULIAN_DAY`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.JULIAN_DAY.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeJulianDay = 1287,
        /**
         * The `"weekday"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `WEEKDAY`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.WEEKDAY.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeWeekday = 1288,
        /**
         * The `"dayPeriod"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `DAY_PERIOD`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.DAY_PERIOD.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeDayPeriod = 1289,
        /**
         * The `"hour"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `HOUR`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.HOUR.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeHour = 1290,
        /**
         * The `"minute"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `MINUTE`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.MINUTE.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeMinute = 1291,
        /**
         * The `"second"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `SECOND`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.SECOND.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeSecond = 1292,
        /**
         * The `"timeZoneName"` part in category `"datetime"`.
         *
         * See the [Rust documentation for `TIME_ZONE_NAME`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.TIME_ZONE_NAME.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeTimeZoneName = 1293,
        /**
         * The `"start"` part in category `"datetimeRange"`.
         *
         * See the [Rust documentation for `RANGE_START`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.RANGE_START.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeRangeStart = 1536,
        /**
         * The `"end"` part in category `"datetimeRange"`.
         *
         * See the [Rust documentation for `RANGE_END`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.RANGE_END.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeRangeEnd = 1537,
        /**
         * The `"literal"` part in category `"datetimeRelative"`.
         *
         * See the [Rust documentation for `LITERAL`](https://docs.rs/icu/2.4.0/icu/experimental/relativetime/parts/constant.LITERAL.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        RelativetimeLiteral = 1792,
        /**
         * The `"number"` part in category `"datetimeRelative"`.
         *
         * See the [Rust documentation for `NUMBER`](https://docs.rs/icu/2.4.0/icu/experimental/relativetime/parts/constant.NUMBER.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        RelativetimeNumber = 1793,
        /**
         * The `"literal"` part in category `"duration"`.
         *
         * See the [Rust documentation for `LITERAL`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.LITERAL.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationLiteral = 2048,
        /**
         * The `"year"` part in category `"duration"`.
         *
         * See the [Rust documentation for `YEAR`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.YEAR.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationYear = 2049,
        /**
         * The `"month"` part in category `"duration"`.
         *
         * See the [Rust documentation for `MONTH`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.MONTH.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationMonth = 2050,
        /**
         * The `"week"` part in category `"duration"`.
         *
         * See the [Rust documentation for `WEEK`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.WEEK.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationWeek = 2051,
        /**
         * The `"day"` part in category `"duration"`.
         *
         * See the [Rust documentation for `DAY`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.DAY.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationDay = 2052,
        /**
         * The `"hour"` part in category `"duration"`.
         *
         * See the [Rust documentation for `HOUR`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.HOUR.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationHour = 2053,
        /**
         * The `"minute"` part in category `"duration"`.
         *
         * See the [Rust documentation for `MINUTE`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.MINUTE.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationMinute = 2054,
        /**
         * The `"second"` part in category `"duration"`.
         *
         * See the [Rust documentation for `SECOND`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.SECOND.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationSecond = 2055,
        /**
         * The `"millisecond"` part in category `"duration"`.
         *
         * See the [Rust documentation for `MILLISECOND`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.MILLISECOND.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationMillisecond = 2056,
        /**
         * The `"microsecond"` part in category `"duration"`.
         *
         * See the [Rust documentation for `MICROSECOND`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.MICROSECOND.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationMicrosecond = 2057,
        /**
         * The `"nanosecond"` part in category `"duration"`.
         *
         * See the [Rust documentation for `NANOSECOND`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.NANOSECOND.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationNanosecond = 2058,
        /**
         * The `"percentSign"` part in category `"percent"`.
         *
         * See the [Rust documentation for `PERCENT_SIGN`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/format/parts/constant.PERCENT_SIGN.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        PercentPercentSign = 2304,
        /**
         * The `"approximatelySign"` part in category `"percent"`.
         *
         * See the [Rust documentation for `APPROXIMATELY_SIGN`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/format/parts/constant.APPROXIMATELY_SIGN.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        PercentApproximatelySign = 2305,
        /**
         * The `"literal"` part in category `"decimalCompact"`.
         *
         * See the [Rust documentation for `COMPACT_LITERAL`](https://docs.rs/icu/2.4.0/icu/decimal/parts/constant.COMPACT_LITERAL.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalCompactLiteral = 2560,
    };

    PartKind(): value(Value::Unknown) {}

    // Implicit conversions between enum and ::Value
    constexpr PartKind(Value v) : value(v) {}
    constexpr operator Value() const { return value; }
    // Prevent usage as boolean value
    explicit operator bool() const = delete;

  /**
   * Returns the {@link PartCategory} of this {@link PartKind}.
   *
   * See the [Rust documentation for `category`](https://docs.rs/writeable/0.6.4/writeable/struct.Part.html#structfield.category) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline icu4x::PartCategory category() const;

  /**
   * Returns the string value of this {@link PartKind}, corresponding to
   * {@link writeable::Part::value} (for example `"element"`, `"literal"`, `"integer"`).
   *
   * Returns `None` for {@link PartKind::Unknown} or if the corresponding component feature
   * is not enabled in this build.
   *
   * See the [Rust documentation for `value`](https://docs.rs/writeable/0.6.4/writeable/struct.Part.html#structfield.value) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline std::optional<std::string_view> as_str() const;

    inline icu4x::capi::PartKind AsFFI() const;
    inline static icu4x::PartKind FromFFI(icu4x::capi::PartKind c_enum);
private:
    Value value;
};

} // namespace
#endif // ICU4X_PartKind_D_HPP
