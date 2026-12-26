#ifndef ICU4X_PercentDisplay_HPP
#define ICU4X_PercentDisplay_HPP

#include "PercentDisplay.d.hpp"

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

inline icu4x::capi::PercentDisplay icu4x::PercentDisplay::AsFFI() const {
    return static_cast<icu4x::capi::PercentDisplay>(value);
}

inline icu4x::PercentDisplay icu4x::PercentDisplay::FromFFI(icu4x::capi::PercentDisplay c_enum) {
    switch (c_enum) {
        case icu4x::capi::PercentDisplay_Standard:
        case icu4x::capi::PercentDisplay_Approximate:
        case icu4x::capi::PercentDisplay_ExplicitSign:
            return static_cast<icu4x::PercentDisplay::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // ICU4X_PercentDisplay_HPP
