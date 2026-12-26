#ifndef ICU4X_PercentDisplay_D_HPP
#define ICU4X_PercentDisplay_D_HPP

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
    enum PercentDisplay {
      PercentDisplay_Standard = 0,
      PercentDisplay_Approximate = 1,
      PercentDisplay_ExplicitSign = 2,
    };

    typedef struct PercentDisplay_option {union { PercentDisplay ok; }; bool is_ok; } PercentDisplay_option;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * Configuration for how a percentage is displayed by {@link PercentFormatter}.
 *
 * See the [Rust documentation for `Display`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/options/enum.Display.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class PercentDisplay {
public:
    enum Value {
        /**
         * Format the percent with the standard formatting for the locale (e.g. `123%`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Standard = 0,
        /**
         * Format the percent as an approximate value (e.g. `~123%`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Approximate = 1,
        /**
         * Format the percent with an explicit sign (e.g. `+123%`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        ExplicitSign = 2,
    };

    PercentDisplay(): value(Value::Standard) {}

    // Implicit conversions between enum and ::Value
    constexpr PercentDisplay(Value v) : value(v) {}
    constexpr operator Value() const { return value; }
    // Prevent usage as boolean value
    explicit operator bool() const = delete;

    inline icu4x::capi::PercentDisplay AsFFI() const;
    inline static icu4x::PercentDisplay FromFFI(icu4x::capi::PercentDisplay c_enum);
private:
    Value value;
};

} // namespace
#endif // ICU4X_PercentDisplay_D_HPP
