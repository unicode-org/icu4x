#ifndef ICU4X_CurrencyNamesUnstable_HPP
#define ICU4X_CurrencyNamesUnstable_HPP

#include "CurrencyNamesUnstable.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "DataError.hpp"
#include "DataProvider.hpp"
#include "Locale.hpp"
#include "diplomat_runtime.hpp"


namespace icu4x {
namespace capi {
    extern "C" {

    typedef struct icu4x_CurrencyNamesUnstable_for_currency_mv1_result { bool is_ok;} icu4x_CurrencyNamesUnstable_for_currency_mv1_result;
    icu4x_CurrencyNamesUnstable_for_currency_mv1_result icu4x_CurrencyNamesUnstable_for_currency_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_CurrencyNamesUnstable_for_currency_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_CurrencyNamesUnstable_for_currency_with_provider_mv1_result;
    icu4x_CurrencyNamesUnstable_for_currency_with_provider_mv1_result icu4x_CurrencyNamesUnstable_for_currency_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency, icu4x::diplomat::capi::DiplomatWrite* write);

    void icu4x_CurrencyNamesUnstable_destroy_mv1(CurrencyNamesUnstable* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::optional<std::string> icu4x::CurrencyNamesUnstable::for_currency(const icu4x::Locale& locale, std::string_view currency) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_CurrencyNamesUnstable_for_currency_mv1(locale.AsFFI(),
        {currency.data(), currency.size()},
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::CurrencyNamesUnstable::for_currency_write(const icu4x::Locale& locale, std::string_view currency, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_CurrencyNamesUnstable_for_currency_mv1(locale.AsFFI(),
        {currency.data(), currency.size()},
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::CurrencyNamesUnstable::for_currency_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_CurrencyNamesUnstable_for_currency_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency.data(), currency.size()},
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::CurrencyNamesUnstable::for_currency_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_CurrencyNamesUnstable_for_currency_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency.data(), currency.size()},
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline const icu4x::capi::CurrencyNamesUnstable* icu4x::CurrencyNamesUnstable::AsFFI() const {
    return reinterpret_cast<const icu4x::capi::CurrencyNamesUnstable*>(this);
}

inline icu4x::capi::CurrencyNamesUnstable* icu4x::CurrencyNamesUnstable::AsFFI() {
    return reinterpret_cast<icu4x::capi::CurrencyNamesUnstable*>(this);
}

inline const icu4x::CurrencyNamesUnstable* icu4x::CurrencyNamesUnstable::FromFFI(const icu4x::capi::CurrencyNamesUnstable* ptr) {
    return reinterpret_cast<const icu4x::CurrencyNamesUnstable*>(ptr);
}

inline icu4x::CurrencyNamesUnstable* icu4x::CurrencyNamesUnstable::FromFFI(icu4x::capi::CurrencyNamesUnstable* ptr) {
    return reinterpret_cast<icu4x::CurrencyNamesUnstable*>(ptr);
}

inline void icu4x::CurrencyNamesUnstable::operator delete(void* ptr) {
    icu4x::capi::icu4x_CurrencyNamesUnstable_destroy_mv1(reinterpret_cast<icu4x::capi::CurrencyNamesUnstable*>(ptr));
}


#endif // ICU4X_CurrencyNamesUnstable_HPP
