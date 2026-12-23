#ifndef ICU4X_DateTimeField_D_HPP
#define ICU4X_DateTimeField_D_HPP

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
namespace capi {
    enum DateTimeField {
      DateTimeField_Era = 0,
      DateTimeField_Year = 1,
      DateTimeField_Quarter = 2,
      DateTimeField_Month = 3,
      DateTimeField_WeekOfYear = 4,
      DateTimeField_Weekday = 5,
      DateTimeField_Day = 6,
      DateTimeField_DayPeriod = 7,
      DateTimeField_Hour = 8,
      DateTimeField_Minute = 9,
      DateTimeField_Second = 10,
      DateTimeField_TimeZoneName = 11,
    };

    typedef struct DateTimeField_option {union { DateTimeField ok; }; bool is_ok; } DateTimeField_option;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * Date or time fields whose display names can be localized via {@link DateTimeFieldDisplayName}.
 *
 * Matches the 12 ECMA-402 `Intl.DisplayNames` `type: "dateTimeField"` field codes.
 *
 * See the [Rust documentation for `DateTimeField`](https://docs.rs/icu/2.4.0/icu/datetime/enum.DateTimeField.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class DateTimeField {
public:
    enum Value {
        /**
         * The era field (`"era"`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Era = 0,
        /**
         * The year field (`"year"`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Year = 1,
        /**
         * The quarter field (`"quarter"`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Quarter = 2,
        /**
         * The month field (`"month"`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Month = 3,
        /**
         * The week of year field (`"weekOfYear"`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        WeekOfYear = 4,
        /**
         * The day of the week field (`"weekday"`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Weekday = 5,
        /**
         * The day field (`"day"`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Day = 6,
        /**
         * The day period field (`"dayPeriod"`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DayPeriod = 7,
        /**
         * The hour field (`"hour"`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Hour = 8,
        /**
         * The minute field (`"minute"`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Minute = 9,
        /**
         * The second field (`"second"`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Second = 10,
        /**
         * The time zone name field (`"timeZoneName"`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        TimeZoneName = 11,
    };

    DateTimeField(): value(Value::Era) {}

    // Implicit conversions between enum and ::Value
    constexpr DateTimeField(Value v) : value(v) {}
    constexpr operator Value() const { return value; }
    // Prevent usage as boolean value
    explicit operator bool() const = delete;

    inline icu4x::capi::DateTimeField AsFFI() const;
    inline static icu4x::DateTimeField FromFFI(icu4x::capi::DateTimeField c_enum);
private:
    Value value;
};

} // namespace
#endif // ICU4X_DateTimeField_D_HPP
