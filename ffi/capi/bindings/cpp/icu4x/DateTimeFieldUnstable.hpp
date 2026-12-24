#ifndef ICU4X_DateTimeFieldUnstable_HPP
#define ICU4X_DateTimeFieldUnstable_HPP

#include "DateTimeFieldUnstable.d.hpp"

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

} // namespace capi
} // namespace

inline icu4x::capi::DateTimeFieldUnstable icu4x::DateTimeFieldUnstable::AsFFI() const {
    return static_cast<icu4x::capi::DateTimeFieldUnstable>(value);
}

inline icu4x::DateTimeFieldUnstable icu4x::DateTimeFieldUnstable::FromFFI(icu4x::capi::DateTimeFieldUnstable c_enum) {
    switch (c_enum) {
        case icu4x::capi::DateTimeFieldUnstable_Era:
        case icu4x::capi::DateTimeFieldUnstable_Year:
        case icu4x::capi::DateTimeFieldUnstable_Quarter:
        case icu4x::capi::DateTimeFieldUnstable_Month:
        case icu4x::capi::DateTimeFieldUnstable_WeekOfYear:
        case icu4x::capi::DateTimeFieldUnstable_Weekday:
        case icu4x::capi::DateTimeFieldUnstable_Day:
        case icu4x::capi::DateTimeFieldUnstable_DayPeriod:
        case icu4x::capi::DateTimeFieldUnstable_Hour:
        case icu4x::capi::DateTimeFieldUnstable_Minute:
        case icu4x::capi::DateTimeFieldUnstable_Second:
        case icu4x::capi::DateTimeFieldUnstable_TimeZoneName:
            return static_cast<icu4x::DateTimeFieldUnstable::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // ICU4X_DateTimeFieldUnstable_HPP
