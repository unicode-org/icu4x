#ifndef ICU4X_CurrencyFormatterError_D_HPP
#define ICU4X_CurrencyFormatterError_D_HPP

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
    enum CurrencyFormatterError {
      CurrencyFormatterError_Unknown = 0,
      CurrencyFormatterError_InvalidCurrencyCode = 2049,
      CurrencyFormatterError_DataMarkerNotFound = 1,
      CurrencyFormatterError_DataIdentifierNotFound = 2,
      CurrencyFormatterError_DataInvalidRequest = 3,
      CurrencyFormatterError_DataInconsistentData = 4,
      CurrencyFormatterError_DataDowncast = 5,
      CurrencyFormatterError_DataDeserialize = 6,
      CurrencyFormatterError_DataCustom = 7,
      CurrencyFormatterError_DataIo = 8,
    };

    typedef struct CurrencyFormatterError_option {union { CurrencyFormatterError ok; }; bool is_ok; } CurrencyFormatterError_option;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * Errors returned when constructing a {@link CurrencyFormatter}.
 *
 * Additional information: [1](https://docs.rs/icu_provider/2.4.0/icu_provider/struct.DataError.html), [2](https://docs.rs/icu_provider/2.4.0/icu_provider/enum.DataErrorKind.html)
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CurrencyFormatterError {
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

    CurrencyFormatterError(): value(Value::Unknown) {}

    // Implicit conversions between enum and ::Value
    constexpr CurrencyFormatterError(Value v) : value(v) {}
    constexpr operator Value() const { return value; }
    // Prevent usage as boolean value
    explicit operator bool() const = delete;

    inline icu4x::capi::CurrencyFormatterError AsFFI() const;
    inline static icu4x::CurrencyFormatterError FromFFI(icu4x::capi::CurrencyFormatterError c_enum);
private:
    Value value;
};

} // namespace
#endif // ICU4X_CurrencyFormatterError_D_HPP
