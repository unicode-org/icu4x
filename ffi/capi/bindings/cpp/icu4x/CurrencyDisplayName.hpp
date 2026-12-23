#ifndef ICU4X_CurrencyDisplayName_HPP
#define ICU4X_CurrencyDisplayName_HPP

#include "CurrencyDisplayName.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "CurrencyDisplayNameError.hpp"
#include "CurrencyDisplayNameFallback.hpp"
#include "DataProvider.hpp"
#include "Locale.hpp"
#include "diplomat_runtime.hpp"


namespace icu4x {
namespace capi {
    extern "C" {

    typedef struct icu4x_CurrencyDisplayName_for_code_mv1_result {union { icu4x::capi::CurrencyDisplayNameError err;}; bool is_ok;} icu4x_CurrencyDisplayName_for_code_mv1_result;
    icu4x_CurrencyDisplayName_for_code_mv1_result icu4x_CurrencyDisplayName_for_code_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyDisplayNameFallback fallback, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_CurrencyDisplayName_for_code_with_provider_mv1_result {union { icu4x::capi::CurrencyDisplayNameError err;}; bool is_ok;} icu4x_CurrencyDisplayName_for_code_with_provider_mv1_result;
    icu4x_CurrencyDisplayName_for_code_with_provider_mv1_result icu4x_CurrencyDisplayName_for_code_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyDisplayNameFallback fallback, icu4x::diplomat::capi::DiplomatWrite* write);

    void icu4x_CurrencyDisplayName_destroy_mv1(CurrencyDisplayName* self);

    } // extern "C"
} // namespace capi
} // namespace

inline icu4x::diplomat::result<std::string, icu4x::CurrencyDisplayNameError> icu4x::CurrencyDisplayName::for_code(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyDisplayNameFallback fallback) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_CurrencyDisplayName_for_code_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::CurrencyDisplayNameError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::CurrencyDisplayNameError>(icu4x::diplomat::Err<icu4x::CurrencyDisplayNameError>(icu4x::CurrencyDisplayNameError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::CurrencyDisplayNameError> icu4x::CurrencyDisplayName::for_code_write(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyDisplayNameFallback fallback, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_CurrencyDisplayName_for_code_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::CurrencyDisplayNameError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::CurrencyDisplayNameError>(icu4x::diplomat::Err<icu4x::CurrencyDisplayNameError>(icu4x::CurrencyDisplayNameError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::string, icu4x::CurrencyDisplayNameError> icu4x::CurrencyDisplayName::for_code_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyDisplayNameFallback fallback) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_CurrencyDisplayName_for_code_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::CurrencyDisplayNameError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::CurrencyDisplayNameError>(icu4x::diplomat::Err<icu4x::CurrencyDisplayNameError>(icu4x::CurrencyDisplayNameError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::CurrencyDisplayNameError> icu4x::CurrencyDisplayName::for_code_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyDisplayNameFallback fallback, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_CurrencyDisplayName_for_code_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::CurrencyDisplayNameError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::CurrencyDisplayNameError>(icu4x::diplomat::Err<icu4x::CurrencyDisplayNameError>(icu4x::CurrencyDisplayNameError::FromFFI(result.err)));
}

inline const icu4x::capi::CurrencyDisplayName* icu4x::CurrencyDisplayName::AsFFI() const {
    return reinterpret_cast<const icu4x::capi::CurrencyDisplayName*>(this);
}

inline icu4x::capi::CurrencyDisplayName* icu4x::CurrencyDisplayName::AsFFI() {
    return reinterpret_cast<icu4x::capi::CurrencyDisplayName*>(this);
}

inline const icu4x::CurrencyDisplayName* icu4x::CurrencyDisplayName::FromFFI(const icu4x::capi::CurrencyDisplayName* ptr) {
    return reinterpret_cast<const icu4x::CurrencyDisplayName*>(ptr);
}

inline icu4x::CurrencyDisplayName* icu4x::CurrencyDisplayName::FromFFI(icu4x::capi::CurrencyDisplayName* ptr) {
    return reinterpret_cast<icu4x::CurrencyDisplayName*>(ptr);
}

inline void icu4x::CurrencyDisplayName::operator delete(void* ptr) {
    icu4x::capi::icu4x_CurrencyDisplayName_destroy_mv1(reinterpret_cast<icu4x::capi::CurrencyDisplayName*>(ptr));
}


#endif // ICU4X_CurrencyDisplayName_HPP
