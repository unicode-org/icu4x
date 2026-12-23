#ifndef ICU4X_DateTimeFieldDisplayNameFallback_D_HPP
#define ICU4X_DateTimeFieldDisplayNameFallback_D_HPP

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
    enum DateTimeFieldDisplayNameFallback {
      DateTimeFieldDisplayNameFallback_Code = 0,
      DateTimeFieldDisplayNameFallback_None = 1,
    };

    typedef struct DateTimeFieldDisplayNameFallback_option {union { DateTimeFieldDisplayNameFallback ok; }; bool is_ok; } DateTimeFieldDisplayNameFallback_option;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * Strategy for handling missing display names in {@link DateTimeFieldDisplayName}.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class DateTimeFieldDisplayNameFallback {
public:
    enum Value {
        /**
         * Fall back to the ECMA-402 field identifier string (e.g., `"year"`, `"weekOfYear"`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Code = 0,
        /**
         * Do not fall back; return {@link DataError::IdentifierNotFound} when no localized
         * display name exists.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        None = 1,
    };

    DateTimeFieldDisplayNameFallback(): value(Value::Code) {}

    // Implicit conversions between enum and ::Value
    constexpr DateTimeFieldDisplayNameFallback(Value v) : value(v) {}
    constexpr operator Value() const { return value; }
    // Prevent usage as boolean value
    explicit operator bool() const = delete;

    inline icu4x::capi::DateTimeFieldDisplayNameFallback AsFFI() const;
    inline static icu4x::DateTimeFieldDisplayNameFallback FromFFI(icu4x::capi::DateTimeFieldDisplayNameFallback c_enum);
private:
    Value value;
};

} // namespace
#endif // ICU4X_DateTimeFieldDisplayNameFallback_D_HPP
