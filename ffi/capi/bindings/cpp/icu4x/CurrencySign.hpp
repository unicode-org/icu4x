#ifndef ICU4X_CurrencySign_HPP
#define ICU4X_CurrencySign_HPP

#include "CurrencySign.d.hpp"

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

inline icu4x::capi::CurrencySign icu4x::CurrencySign::AsFFI() const {
    return static_cast<icu4x::capi::CurrencySign>(value);
}

inline icu4x::CurrencySign icu4x::CurrencySign::FromFFI(icu4x::capi::CurrencySign c_enum) {
    switch (c_enum) {
        case icu4x::capi::CurrencySign_Standard:
        case icu4x::capi::CurrencySign_Accounting:
            return static_cast<icu4x::CurrencySign::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // ICU4X_CurrencySign_HPP
