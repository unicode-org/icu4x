#ifndef ICU4X_CurrencyUsage_HPP
#define ICU4X_CurrencyUsage_HPP

#include "CurrencyUsage.d.hpp"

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

inline icu4x::capi::CurrencyUsage icu4x::CurrencyUsage::AsFFI() const {
    return static_cast<icu4x::capi::CurrencyUsage>(value);
}

inline icu4x::CurrencyUsage icu4x::CurrencyUsage::FromFFI(icu4x::capi::CurrencyUsage c_enum) {
    switch (c_enum) {
        case icu4x::capi::CurrencyUsage_Standard:
        case icu4x::capi::CurrencyUsage_Accounting:
            return static_cast<icu4x::CurrencyUsage::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // ICU4X_CurrencyUsage_HPP
