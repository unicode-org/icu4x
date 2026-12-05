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
      PartKind_DatetimeRelativeLiteral = 1792,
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
        Unknown = 0,
        /**
         * See the [Rust documentation for `ERROR`](https://docs.rs/writeable/0.6.4/writeable/struct.Part.html#associatedconstant.ERROR) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        WriteableError = 256,
        /**
         * See the [Rust documentation for `ELEMENT`](https://docs.rs/icu/2.4.0/icu/list/parts/constant.ELEMENT.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        ListElement = 512,
        /**
         * See the [Rust documentation for `LITERAL`](https://docs.rs/icu/2.4.0/icu/list/parts/constant.LITERAL.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        ListLiteral = 513,
        /**
         * See the [Rust documentation for `INTEGER`](https://docs.rs/icu/2.4.0/icu/decimal/parts/constant.INTEGER.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalDigitsInteger = 768,
        /**
         * See the [Rust documentation for `FRACTION`](https://docs.rs/icu/2.4.0/icu/decimal/parts/constant.FRACTION.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalDigitsFraction = 769,
        /**
         * See the [Rust documentation for `PLUS_SIGN`](https://docs.rs/icu/2.4.0/icu/decimal/parts/constant.PLUS_SIGN.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalSymbolsPlusSign = 1024,
        /**
         * See the [Rust documentation for `MINUS_SIGN`](https://docs.rs/icu/2.4.0/icu/decimal/parts/constant.MINUS_SIGN.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalSymbolsMinusSign = 1025,
        /**
         * See the [Rust documentation for `GROUP`](https://docs.rs/icu/2.4.0/icu/decimal/parts/constant.GROUP.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalSymbolsGroup = 1026,
        /**
         * See the [Rust documentation for `DECIMAL`](https://docs.rs/icu/2.4.0/icu/decimal/parts/constant.DECIMAL.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalSymbolsDecimal = 1027,
        /**
         * See the [Rust documentation for `ERA`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.ERA.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeEra = 1280,
        /**
         * See the [Rust documentation for `YEAR`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.YEAR.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeYear = 1281,
        /**
         * See the [Rust documentation for `RELATED_YEAR`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.RELATED_YEAR.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeRelatedYear = 1282,
        /**
         * See the [Rust documentation for `YEAR_NAME`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.YEAR_NAME.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeYearName = 1283,
        /**
         * See the [Rust documentation for `MONTH`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.MONTH.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeMonth = 1284,
        /**
         * See the [Rust documentation for `DAY`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.DAY.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeDay = 1285,
        /**
         * See the [Rust documentation for `EXTENDED_YEAR`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.EXTENDED_YEAR.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeExtendedYear = 1286,
        /**
         * See the [Rust documentation for `JULIAN_DAY`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.JULIAN_DAY.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeJulianDay = 1287,
        /**
         * See the [Rust documentation for `WEEKDAY`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.WEEKDAY.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeWeekday = 1288,
        /**
         * See the [Rust documentation for `DAY_PERIOD`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.DAY_PERIOD.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeDayPeriod = 1289,
        /**
         * See the [Rust documentation for `HOUR`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.HOUR.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeHour = 1290,
        /**
         * See the [Rust documentation for `MINUTE`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.MINUTE.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeMinute = 1291,
        /**
         * See the [Rust documentation for `SECOND`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.SECOND.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeSecond = 1292,
        /**
         * See the [Rust documentation for `TIME_ZONE_NAME`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.TIME_ZONE_NAME.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeTimeZoneName = 1293,
        /**
         * See the [Rust documentation for `RANGE_START`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.RANGE_START.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeRangeStart = 1536,
        /**
         * See the [Rust documentation for `RANGE_END`](https://docs.rs/icu/2.4.0/icu/datetime/parts/constant.RANGE_END.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeRangeEnd = 1537,
        /**
         * See the [Rust documentation for `LITERAL`](https://docs.rs/icu/2.4.0/icu/experimental/relativetime/parts/constant.LITERAL.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeRelativeLiteral = 1792,
        /**
         * See the [Rust documentation for `LITERAL`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.LITERAL.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationLiteral = 2048,
        /**
         * See the [Rust documentation for `YEAR`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.YEAR.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationYear = 2049,
        /**
         * See the [Rust documentation for `MONTH`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.MONTH.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationMonth = 2050,
        /**
         * See the [Rust documentation for `WEEK`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.WEEK.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationWeek = 2051,
        /**
         * See the [Rust documentation for `DAY`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.DAY.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationDay = 2052,
        /**
         * See the [Rust documentation for `HOUR`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.HOUR.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationHour = 2053,
        /**
         * See the [Rust documentation for `MINUTE`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.MINUTE.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationMinute = 2054,
        /**
         * See the [Rust documentation for `SECOND`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.SECOND.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationSecond = 2055,
        /**
         * See the [Rust documentation for `MILLISECOND`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.MILLISECOND.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationMillisecond = 2056,
        /**
         * See the [Rust documentation for `MICROSECOND`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.MICROSECOND.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationMicrosecond = 2057,
        /**
         * See the [Rust documentation for `NANOSECOND`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/constant.NANOSECOND.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DurationNanosecond = 2058,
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

    inline icu4x::capi::PartKind AsFFI() const;
    inline static icu4x::PartKind FromFFI(icu4x::capi::PartKind c_enum);
private:
    Value value;
};

} // namespace
#endif // ICU4X_PartKind_D_HPP
