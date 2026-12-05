#ifndef ICU4X_PartKind_HPP
#define ICU4X_PartKind_HPP

#include "PartKind.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "PartCategory.hpp"
#include "diplomat_runtime.hpp"


namespace icu4x {
namespace capi {
    extern "C" {

    icu4x::capi::PartCategory icu4x_PartKind_category_mv1(icu4x::capi::PartKind self);

    } // extern "C"
} // namespace capi
} // namespace

inline icu4x::capi::PartKind icu4x::PartKind::AsFFI() const {
    return static_cast<icu4x::capi::PartKind>(value);
}

inline icu4x::PartKind icu4x::PartKind::FromFFI(icu4x::capi::PartKind c_enum) {
    switch (c_enum) {
        case icu4x::capi::PartKind_Unknown:
        case icu4x::capi::PartKind_WriteableError:
        case icu4x::capi::PartKind_ListElement:
        case icu4x::capi::PartKind_ListLiteral:
        case icu4x::capi::PartKind_DecimalDigitsInteger:
        case icu4x::capi::PartKind_DecimalDigitsFraction:
        case icu4x::capi::PartKind_DecimalSymbolsPlusSign:
        case icu4x::capi::PartKind_DecimalSymbolsMinusSign:
        case icu4x::capi::PartKind_DecimalSymbolsGroup:
        case icu4x::capi::PartKind_DecimalSymbolsDecimal:
        case icu4x::capi::PartKind_DatetimeEra:
        case icu4x::capi::PartKind_DatetimeYear:
        case icu4x::capi::PartKind_DatetimeRelatedYear:
        case icu4x::capi::PartKind_DatetimeYearName:
        case icu4x::capi::PartKind_DatetimeMonth:
        case icu4x::capi::PartKind_DatetimeDay:
        case icu4x::capi::PartKind_DatetimeExtendedYear:
        case icu4x::capi::PartKind_DatetimeJulianDay:
        case icu4x::capi::PartKind_DatetimeWeekday:
        case icu4x::capi::PartKind_DatetimeDayPeriod:
        case icu4x::capi::PartKind_DatetimeHour:
        case icu4x::capi::PartKind_DatetimeMinute:
        case icu4x::capi::PartKind_DatetimeSecond:
        case icu4x::capi::PartKind_DatetimeTimeZoneName:
        case icu4x::capi::PartKind_DatetimeRangeStart:
        case icu4x::capi::PartKind_DatetimeRangeEnd:
        case icu4x::capi::PartKind_DatetimeRelativeLiteral:
        case icu4x::capi::PartKind_DurationLiteral:
        case icu4x::capi::PartKind_DurationYear:
        case icu4x::capi::PartKind_DurationMonth:
        case icu4x::capi::PartKind_DurationWeek:
        case icu4x::capi::PartKind_DurationDay:
        case icu4x::capi::PartKind_DurationHour:
        case icu4x::capi::PartKind_DurationMinute:
        case icu4x::capi::PartKind_DurationSecond:
        case icu4x::capi::PartKind_DurationMillisecond:
        case icu4x::capi::PartKind_DurationMicrosecond:
        case icu4x::capi::PartKind_DurationNanosecond:
            return static_cast<icu4x::PartKind::Value>(c_enum);
        default:
            std::abort();
    }
}

inline icu4x::PartCategory icu4x::PartKind::category() const {
    auto result = icu4x::capi::icu4x_PartKind_category_mv1(this->AsFFI());
    return icu4x::PartCategory::FromFFI(result);
}
#endif // ICU4X_PartKind_HPP
