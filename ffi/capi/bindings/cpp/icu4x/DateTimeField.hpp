#ifndef ICU4X_DateTimeField_HPP
#define ICU4X_DateTimeField_HPP

#include "DateTimeField.d.hpp"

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

inline icu4x::capi::DateTimeField icu4x::DateTimeField::AsFFI() const {
    return static_cast<icu4x::capi::DateTimeField>(value);
}

inline icu4x::DateTimeField icu4x::DateTimeField::FromFFI(icu4x::capi::DateTimeField c_enum) {
    switch (c_enum) {
        case icu4x::capi::DateTimeField_Era:
        case icu4x::capi::DateTimeField_Year:
        case icu4x::capi::DateTimeField_Quarter:
        case icu4x::capi::DateTimeField_Month:
        case icu4x::capi::DateTimeField_WeekOfYear:
        case icu4x::capi::DateTimeField_Weekday:
        case icu4x::capi::DateTimeField_Day:
        case icu4x::capi::DateTimeField_DayPeriod:
        case icu4x::capi::DateTimeField_Hour:
        case icu4x::capi::DateTimeField_Minute:
        case icu4x::capi::DateTimeField_Second:
        case icu4x::capi::DateTimeField_TimeZoneName:
            return static_cast<icu4x::DateTimeField::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // ICU4X_DateTimeField_HPP
