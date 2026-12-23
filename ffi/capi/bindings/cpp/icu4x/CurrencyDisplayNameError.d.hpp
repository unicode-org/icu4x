#ifndef ICU4X_CurrencyDisplayNameError_D_HPP
#define ICU4X_CurrencyDisplayNameError_D_HPP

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
    enum CurrencyDisplayNameError {
      CurrencyDisplayNameError_Unknown = 0,
      CurrencyDisplayNameError_InvalidCurrencyCode = 2049,
      CurrencyDisplayNameError_DataMarkerNotFound = 1,
      CurrencyDisplayNameError_DataIdentifierNotFound = 2,
      CurrencyDisplayNameError_DataInvalidRequest = 3,
      CurrencyDisplayNameError_DataInconsistentData = 4,
      CurrencyDisplayNameError_DataDowncast = 5,
      CurrencyDisplayNameError_DataDeserialize = 6,
      CurrencyDisplayNameError_DataCustom = 7,
      CurrencyDisplayNameError_DataIo = 8,
    };

    typedef struct CurrencyDisplayNameError_option {union { CurrencyDisplayNameError ok; }; bool is_ok; } CurrencyDisplayNameError_option;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * Errors returned when resolving a currency display name with {@link CurrencyDisplayName}.
 *
 * Additional information: [1](https://docs.rs/icu_provider/2.4.0/icu_provider/struct.DataError.html), [2](https://docs.rs/icu_provider/2.4.0/icu_provider/enum.DataErrorKind.html)
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CurrencyDisplayNameError {
public:
    enum Value {
        Unknown = 0,
        /**
         * The currency code is not a valid 3-letter ASCII alphabetic ISO 4217 code.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        InvalidCurrencyCode = 2049,
        DataMarkerNotFound = 1,
        DataIdentifierNotFound = 2,
        DataInvalidRequest = 3,
        DataInconsistentData = 4,
        DataDowncast = 5,
        DataDeserialize = 6,
        DataCustom = 7,
        DataIo = 8,
    };

    CurrencyDisplayNameError(): value(Value::Unknown) {}

    // Implicit conversions between enum and ::Value
    constexpr CurrencyDisplayNameError(Value v) : value(v) {}
    constexpr operator Value() const { return value; }
    // Prevent usage as boolean value
    explicit operator bool() const = delete;

    inline icu4x::capi::CurrencyDisplayNameError AsFFI() const;
    inline static icu4x::CurrencyDisplayNameError FromFFI(icu4x::capi::CurrencyDisplayNameError c_enum);
private:
    Value value;
};

} // namespace
#endif // ICU4X_CurrencyDisplayNameError_D_HPP
