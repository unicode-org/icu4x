#ifndef ICU4X_CurrencyDisplayNameFallback_D_HPP
#define ICU4X_CurrencyDisplayNameFallback_D_HPP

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
    enum CurrencyDisplayNameFallback {
      CurrencyDisplayNameFallback_Code = 0,
      CurrencyDisplayNameFallback_None = 1,
    };

    typedef struct CurrencyDisplayNameFallback_option {union { CurrencyDisplayNameFallback ok; }; bool is_ok; } CurrencyDisplayNameFallback_option;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * Strategy for handling missing currency display names in {@link CurrencyDisplayName}.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CurrencyDisplayNameFallback {
public:
    enum Value {
        /**
         * Fall back to the normalized uppercase ISO 4217 currency code.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Code = 0,
        /**
         * Do not fall back; return {@link CurrencyDisplayNameError::DataIdentifierNotFound} when no
         * localized display name exists for the currency code.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        None = 1,
    };

    CurrencyDisplayNameFallback(): value(Value::Code) {}

    // Implicit conversions between enum and ::Value
    constexpr CurrencyDisplayNameFallback(Value v) : value(v) {}
    constexpr operator Value() const { return value; }
    // Prevent usage as boolean value
    explicit operator bool() const = delete;

    inline icu4x::capi::CurrencyDisplayNameFallback AsFFI() const;
    inline static icu4x::CurrencyDisplayNameFallback FromFFI(icu4x::capi::CurrencyDisplayNameFallback c_enum);
private:
    Value value;
};

} // namespace
#endif // ICU4X_CurrencyDisplayNameFallback_D_HPP
