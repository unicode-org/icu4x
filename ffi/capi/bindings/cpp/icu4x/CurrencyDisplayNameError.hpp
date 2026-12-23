#ifndef ICU4X_CurrencyDisplayNameError_HPP
#define ICU4X_CurrencyDisplayNameError_HPP

#include "CurrencyDisplayNameError.d.hpp"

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

inline icu4x::capi::CurrencyDisplayNameError icu4x::CurrencyDisplayNameError::AsFFI() const {
    return static_cast<icu4x::capi::CurrencyDisplayNameError>(value);
}

inline icu4x::CurrencyDisplayNameError icu4x::CurrencyDisplayNameError::FromFFI(icu4x::capi::CurrencyDisplayNameError c_enum) {
    switch (c_enum) {
        case icu4x::capi::CurrencyDisplayNameError_Unknown:
        case icu4x::capi::CurrencyDisplayNameError_InvalidCurrencyCode:
        case icu4x::capi::CurrencyDisplayNameError_DataMarkerNotFound:
        case icu4x::capi::CurrencyDisplayNameError_DataIdentifierNotFound:
        case icu4x::capi::CurrencyDisplayNameError_DataInvalidRequest:
        case icu4x::capi::CurrencyDisplayNameError_DataInconsistentData:
        case icu4x::capi::CurrencyDisplayNameError_DataDowncast:
        case icu4x::capi::CurrencyDisplayNameError_DataDeserialize:
        case icu4x::capi::CurrencyDisplayNameError_DataCustom:
        case icu4x::capi::CurrencyDisplayNameError_DataIo:
            return static_cast<icu4x::CurrencyDisplayNameError::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // ICU4X_CurrencyDisplayNameError_HPP
