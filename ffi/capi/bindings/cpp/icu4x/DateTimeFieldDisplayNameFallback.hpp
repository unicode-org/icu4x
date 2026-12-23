#ifndef ICU4X_DateTimeFieldDisplayNameFallback_HPP
#define ICU4X_DateTimeFieldDisplayNameFallback_HPP

#include "DateTimeFieldDisplayNameFallback.d.hpp"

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

inline icu4x::capi::DateTimeFieldDisplayNameFallback icu4x::DateTimeFieldDisplayNameFallback::AsFFI() const {
    return static_cast<icu4x::capi::DateTimeFieldDisplayNameFallback>(value);
}

inline icu4x::DateTimeFieldDisplayNameFallback icu4x::DateTimeFieldDisplayNameFallback::FromFFI(icu4x::capi::DateTimeFieldDisplayNameFallback c_enum) {
    switch (c_enum) {
        case icu4x::capi::DateTimeFieldDisplayNameFallback_Code:
        case icu4x::capi::DateTimeFieldDisplayNameFallback_None:
            return static_cast<icu4x::DateTimeFieldDisplayNameFallback::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // ICU4X_DateTimeFieldDisplayNameFallback_HPP
