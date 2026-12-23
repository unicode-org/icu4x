#ifndef ICU4X_LocaleNamesFallbackUnstable_D_HPP
#define ICU4X_LocaleNamesFallbackUnstable_D_HPP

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
    enum LocaleNamesFallbackUnstable {
      LocaleNamesFallbackUnstable_Code = 0,
      LocaleNamesFallbackUnstable_None = 1,
    };

    typedef struct LocaleNamesFallbackUnstable_option {union { LocaleNamesFallbackUnstable ok; }; bool is_ok; } LocaleNamesFallbackUnstable_option;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * Strategy for handling missing display names in {@link LocaleNamesUnstable}.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class LocaleNamesFallbackUnstable {
public:
    enum Value {
        /**
         * Fall back to the raw BCP-47 subtag or partially formatted identifier.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Code = 0,
        /**
         * Do not fall back; return `None` or {@link DataError::IdentifierNotFound} when any subtag
         * lacks a localized display name.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        None = 1,
    };

    LocaleNamesFallbackUnstable(): value(Value::Code) {}

    // Implicit conversions between enum and ::Value
    constexpr LocaleNamesFallbackUnstable(Value v) : value(v) {}
    constexpr operator Value() const { return value; }
    // Prevent usage as boolean value
    explicit operator bool() const = delete;

    inline icu4x::capi::LocaleNamesFallbackUnstable AsFFI() const;
    inline static icu4x::LocaleNamesFallbackUnstable FromFFI(icu4x::capi::LocaleNamesFallbackUnstable c_enum);
private:
    Value value;
};

} // namespace
#endif // ICU4X_LocaleNamesFallbackUnstable_D_HPP
