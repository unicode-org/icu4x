#ifndef ICU4X_CurrencyUsage_D_HPP
#define ICU4X_CurrencyUsage_D_HPP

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
    enum CurrencyUsage {
      CurrencyUsage_Standard = 0,
      CurrencyUsage_Accounting = 1,
    };

    typedef struct CurrencyUsage_option {union { CurrencyUsage ok; }; bool is_ok; } CurrencyUsage_option;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * Controls whether currency formatting uses standard or accounting patterns.
 *
 * Corresponds to ECMA-402 `currencySign`.
 *
 * See the [Rust documentation for `CurrencyUsage`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/options/enum.CurrencyUsage.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CurrencyUsage {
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

    CurrencyUsage(): value(Value::Standard) {}

    // Implicit conversions between enum and ::Value
    constexpr CurrencyUsage(Value v) : value(v) {}
    constexpr operator Value() const { return value; }
    // Prevent usage as boolean value
    explicit operator bool() const = delete;

    inline icu4x::capi::CurrencyUsage AsFFI() const;
    inline static icu4x::CurrencyUsage FromFFI(icu4x::capi::CurrencyUsage c_enum);
private:
    Value value;
};

} // namespace
#endif // ICU4X_CurrencyUsage_D_HPP
