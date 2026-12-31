#ifndef ICU4X_PartCategory_HPP
#define ICU4X_PartCategory_HPP

#include "PartCategory.d.hpp"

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
    extern "C" {

    typedef struct icu4x_PartCategory_as_str_mv1_result {union {icu4x::diplomat::capi::DiplomatStringView ok; }; bool is_ok;} icu4x_PartCategory_as_str_mv1_result;
    icu4x_PartCategory_as_str_mv1_result icu4x_PartCategory_as_str_mv1(icu4x::capi::PartCategory self);

    } // extern "C"
} // namespace capi
} // namespace

inline icu4x::capi::PartCategory icu4x::PartCategory::AsFFI() const {
    return static_cast<icu4x::capi::PartCategory>(value);
}

inline icu4x::PartCategory icu4x::PartCategory::FromFFI(icu4x::capi::PartCategory c_enum) {
    switch (c_enum) {
        case icu4x::capi::PartCategory_Unknown:
        case icu4x::capi::PartCategory_Writeable:
        case icu4x::capi::PartCategory_List:
        case icu4x::capi::PartCategory_DecimalDigits:
        case icu4x::capi::PartCategory_DecimalSymbols:
        case icu4x::capi::PartCategory_Datetime:
        case icu4x::capi::PartCategory_DatetimeRange:
        case icu4x::capi::PartCategory_Relativetime:
        case icu4x::capi::PartCategory_Duration:
        case icu4x::capi::PartCategory_Percent:
        case icu4x::capi::PartCategory_DecimalCompact:
            return static_cast<icu4x::PartCategory::Value>(c_enum);
        default:
            std::abort();
    }
}

inline std::optional<std::string_view> icu4x::PartCategory::as_str() const {
    auto result = icu4x::capi::icu4x_PartCategory_as_str_mv1(this->AsFFI());
    return result.is_ok ? std::optional<std::string_view>(std::string_view(result.ok.data, result.ok.len)) : std::nullopt;
}
#endif // ICU4X_PartCategory_HPP
