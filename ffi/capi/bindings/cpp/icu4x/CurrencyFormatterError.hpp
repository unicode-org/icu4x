#ifndef ICU4X_CurrencyFormatterError_HPP
#define ICU4X_CurrencyFormatterError_HPP

#include "CurrencyFormatterError.d.hpp"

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

inline icu4x::capi::CurrencyFormatterError icu4x::CurrencyFormatterError::AsFFI() const {
    return static_cast<icu4x::capi::CurrencyFormatterError>(value);
}

inline icu4x::CurrencyFormatterError icu4x::CurrencyFormatterError::FromFFI(icu4x::capi::CurrencyFormatterError c_enum) {
    switch (c_enum) {
        case icu4x::capi::CurrencyFormatterError_Unknown:
        case icu4x::capi::CurrencyFormatterError_InvalidCurrencyCode:
        case icu4x::capi::CurrencyFormatterError_DataMarkerNotFound:
        case icu4x::capi::CurrencyFormatterError_DataIdentifierNotFound:
        case icu4x::capi::CurrencyFormatterError_DataInvalidRequest:
        case icu4x::capi::CurrencyFormatterError_DataInconsistentData:
        case icu4x::capi::CurrencyFormatterError_DataDowncast:
        case icu4x::capi::CurrencyFormatterError_DataDeserialize:
        case icu4x::capi::CurrencyFormatterError_DataCustom:
        case icu4x::capi::CurrencyFormatterError_DataIo:
            return static_cast<icu4x::CurrencyFormatterError::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // ICU4X_CurrencyFormatterError_HPP
