#ifndef ICU4X_CurrencySign_D_HPP
#define ICU4X_CurrencySign_D_HPP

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
    enum CurrencySign {
      CurrencySign_Standard = 0,
      CurrencySign_Accounting = 1,
    };

    typedef struct CurrencySign_option {union { CurrencySign ok; }; bool is_ok; } CurrencySign_option;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * Controls whether currency formatting uses standard or accounting patterns.
 *
 * Corresponds to ECMA-402 `currencySign`.
 *
 * See the [Rust documentation for `CurrencySign`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/options/enum.CurrencySign.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CurrencySign {
public:
    enum Value {
        /**
         * Standard currency formatting (e.g. `-$1,234.56`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Standard = 0,
        /**
         * Accounting currency formatting (e.g. `($1,234.56)` in `en-US`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Accounting = 1,
    };

    CurrencySign(): value(Value::Standard) {}

    // Implicit conversions between enum and ::Value
    constexpr CurrencySign(Value v) : value(v) {}
    constexpr operator Value() const { return value; }
    // Prevent usage as boolean value
    explicit operator bool() const = delete;

    inline icu4x::capi::CurrencySign AsFFI() const;
    inline static icu4x::CurrencySign FromFFI(icu4x::capi::CurrencySign c_enum);
private:
    Value value;
};

} // namespace
#endif // ICU4X_CurrencySign_D_HPP
