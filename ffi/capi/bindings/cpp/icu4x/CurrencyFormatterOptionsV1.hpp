#ifndef ICU4X_CurrencyFormatterOptionsV1_HPP
#define ICU4X_CurrencyFormatterOptionsV1_HPP

#include "CurrencyFormatterOptionsV1.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "CurrencyUsage.hpp"
#include "diplomat_runtime.hpp"


namespace icu4x {
namespace capi {

} // namespace capi
} // namespace


inline icu4x::capi::CurrencyFormatterOptionsV1 icu4x::CurrencyFormatterOptionsV1::AsFFI() const {
    return icu4x::capi::CurrencyFormatterOptionsV1 {
        /* .usage = */ usage.has_value() ? (icu4x::capi::CurrencyUsage_option{ { usage.value().AsFFI() }, true }) : (icu4x::capi::CurrencyUsage_option{ {}, false }),
    };
}

inline icu4x::CurrencyFormatterOptionsV1 icu4x::CurrencyFormatterOptionsV1::FromFFI(icu4x::capi::CurrencyFormatterOptionsV1 c_struct) {
    return icu4x::CurrencyFormatterOptionsV1 {
        /* .usage = */ c_struct.usage.is_ok ? std::optional(icu4x::CurrencyUsage::FromFFI(c_struct.usage.ok)) : std::nullopt,
    };
}


#endif // ICU4X_CurrencyFormatterOptionsV1_HPP
