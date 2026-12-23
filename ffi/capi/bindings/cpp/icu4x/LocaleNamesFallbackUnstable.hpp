#ifndef ICU4X_LocaleNamesFallbackUnstable_HPP
#define ICU4X_LocaleNamesFallbackUnstable_HPP

#include "LocaleNamesFallbackUnstable.d.hpp"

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

inline icu4x::capi::LocaleNamesFallbackUnstable icu4x::LocaleNamesFallbackUnstable::AsFFI() const {
    return static_cast<icu4x::capi::LocaleNamesFallbackUnstable>(value);
}

inline icu4x::LocaleNamesFallbackUnstable icu4x::LocaleNamesFallbackUnstable::FromFFI(icu4x::capi::LocaleNamesFallbackUnstable c_enum) {
    switch (c_enum) {
        case icu4x::capi::LocaleNamesFallbackUnstable_Code:
        case icu4x::capi::LocaleNamesFallbackUnstable_None:
            return static_cast<icu4x::LocaleNamesFallbackUnstable::Value>(c_enum);
        default:
            std::abort();
    }
}
#endif // ICU4X_LocaleNamesFallbackUnstable_HPP
