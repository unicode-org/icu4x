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
      CurrencyUsage_Cash = 1,
    };

    typedef struct CurrencyUsage_option {union { CurrencyUsage ok; }; bool is_ok; } CurrencyUsage_option;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * Controls the number of fraction digits and the rounding increment of the amount.
 *
 * Corresponds to `CurrencyUsage` in ICU.
 *
 * See the [Rust documentation for `CurrencyUsage`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/options/enum.CurrencyUsage.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CurrencyUsage {
public:
    enum Value {
        /**
         * The fraction digits and the rounding increment of the currency (e.g. `CHF 0.97`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Standard = 0,
        /**
         * The fraction digits and the rounding increment of the currency for cash
         * payments, where they differ (e.g. `CHF 0.95` for 0.97 Swiss francs).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Cash = 1,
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
