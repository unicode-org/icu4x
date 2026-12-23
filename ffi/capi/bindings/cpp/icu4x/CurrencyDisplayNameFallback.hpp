#ifndef ICU4X_CurrencyDisplayNameFallback_HPP
#define ICU4X_CurrencyDisplayNameFallback_HPP

#include "CurrencyDisplayNameFallback.d.hpp"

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

inline icu4x::capi::CurrencyDisplayNameFallback icu4x::CurrencyDisplayNameFallback::AsFFI() const {
    return static_cast<icu4x::capi::CurrencyDisplayNameFallback>(value);
}

inline icu4x::CurrencyDisplayNameFallback icu4x::CurrencyDisplayNameFallback::FromFFI(icu4x::capi::CurrencyDisplayNameFallback c_enum) {
    switch (c_enum) {
        case icu4x::capi::CurrencyDisplayNameFallback_Code:
        case icu4x::capi::CurrencyDisplayNameFallback_None:
            return static_cast<icu4x::CurrencyDisplayNameFallback::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // ICU4X_CurrencyDisplayNameFallback_HPP
