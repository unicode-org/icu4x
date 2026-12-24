#ifndef ICU4X_CurrencyFormatter_HPP
#define ICU4X_CurrencyFormatter_HPP

#include "CurrencyFormatter.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "CurrencyFormatterError.hpp"
#include "CurrencyFormatterOptionsV1.hpp"
#include "DataProvider.hpp"
#include "Decimal.hpp"
#include "Locale.hpp"
#include "diplomat_runtime.hpp"


namespace icu4x {
namespace capi {
    extern "C" {

    typedef struct icu4x_CurrencyFormatter_create_symbol_v1_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_symbol_v1_mv1_result;
    icu4x_CurrencyFormatter_create_symbol_v1_mv1_result icu4x_CurrencyFormatter_create_symbol_v1_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_symbol_v1_with_provider_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_symbol_v1_with_provider_mv1_result;
    icu4x_CurrencyFormatter_create_symbol_v1_with_provider_mv1_result icu4x_CurrencyFormatter_create_symbol_v1_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_symbol_narrow_v1_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_symbol_narrow_v1_mv1_result;
    icu4x_CurrencyFormatter_create_symbol_narrow_v1_mv1_result icu4x_CurrencyFormatter_create_symbol_narrow_v1_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_symbol_narrow_v1_with_provider_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_symbol_narrow_v1_with_provider_mv1_result;
    icu4x_CurrencyFormatter_create_symbol_narrow_v1_with_provider_mv1_result icu4x_CurrencyFormatter_create_symbol_narrow_v1_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_code_v1_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_code_v1_mv1_result;
    icu4x_CurrencyFormatter_create_code_v1_mv1_result icu4x_CurrencyFormatter_create_code_v1_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_code_v1_with_provider_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_code_v1_with_provider_mv1_result;
    icu4x_CurrencyFormatter_create_code_v1_with_provider_mv1_result icu4x_CurrencyFormatter_create_code_v1_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_name_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_name_mv1_result;
    icu4x_CurrencyFormatter_create_name_mv1_result icu4x_CurrencyFormatter_create_name_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code);

    typedef struct icu4x_CurrencyFormatter_create_name_with_provider_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_name_with_provider_mv1_result;
    icu4x_CurrencyFormatter_create_name_with_provider_mv1_result icu4x_CurrencyFormatter_create_name_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code);

    typedef struct icu4x_CurrencyFormatter_create_no_currency_v1_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_no_currency_v1_mv1_result;
    icu4x_CurrencyFormatter_create_no_currency_v1_mv1_result icu4x_CurrencyFormatter_create_no_currency_v1_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_no_currency_v1_with_provider_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_no_currency_v1_with_provider_mv1_result;
    icu4x_CurrencyFormatter_create_no_currency_v1_with_provider_mv1_result icu4x_CurrencyFormatter_create_no_currency_v1_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_compact_symbol_v1_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_symbol_v1_mv1_result;
    icu4x_CurrencyFormatter_create_compact_symbol_v1_mv1_result icu4x_CurrencyFormatter_create_compact_symbol_v1_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_compact_symbol_v1_with_provider_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_symbol_v1_with_provider_mv1_result;
    icu4x_CurrencyFormatter_create_compact_symbol_v1_with_provider_mv1_result icu4x_CurrencyFormatter_create_compact_symbol_v1_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_mv1_result;
    icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_mv1_result icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_with_provider_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_with_provider_mv1_result;
    icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_with_provider_mv1_result icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_compact_code_v1_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_code_v1_mv1_result;
    icu4x_CurrencyFormatter_create_compact_code_v1_mv1_result icu4x_CurrencyFormatter_create_compact_code_v1_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_compact_code_v1_with_provider_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_code_v1_with_provider_mv1_result;
    icu4x_CurrencyFormatter_create_compact_code_v1_with_provider_mv1_result icu4x_CurrencyFormatter_create_compact_code_v1_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_compact_name_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_name_mv1_result;
    icu4x_CurrencyFormatter_create_compact_name_mv1_result icu4x_CurrencyFormatter_create_compact_name_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code);

    typedef struct icu4x_CurrencyFormatter_create_compact_name_with_provider_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_name_with_provider_mv1_result;
    icu4x_CurrencyFormatter_create_compact_name_with_provider_mv1_result icu4x_CurrencyFormatter_create_compact_name_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code);

    typedef struct icu4x_CurrencyFormatter_create_compact_long_symbol_v1_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_long_symbol_v1_mv1_result;
    icu4x_CurrencyFormatter_create_compact_long_symbol_v1_mv1_result icu4x_CurrencyFormatter_create_compact_long_symbol_v1_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_compact_long_symbol_v1_with_provider_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_long_symbol_v1_with_provider_mv1_result;
    icu4x_CurrencyFormatter_create_compact_long_symbol_v1_with_provider_mv1_result icu4x_CurrencyFormatter_create_compact_long_symbol_v1_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_mv1_result;
    icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_mv1_result icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_with_provider_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_with_provider_mv1_result;
    icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_with_provider_mv1_result icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_compact_long_code_v1_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_long_code_v1_mv1_result;
    icu4x_CurrencyFormatter_create_compact_long_code_v1_mv1_result icu4x_CurrencyFormatter_create_compact_long_code_v1_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_compact_long_code_v1_with_provider_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_long_code_v1_with_provider_mv1_result;
    icu4x_CurrencyFormatter_create_compact_long_code_v1_with_provider_mv1_result icu4x_CurrencyFormatter_create_compact_long_code_v1_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code, icu4x::capi::CurrencyFormatterOptionsV1 options);

    typedef struct icu4x_CurrencyFormatter_create_compact_long_name_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_long_name_mv1_result;
    icu4x_CurrencyFormatter_create_compact_long_name_mv1_result icu4x_CurrencyFormatter_create_compact_long_name_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code);

    typedef struct icu4x_CurrencyFormatter_create_compact_long_name_with_provider_mv1_result {union {icu4x::capi::CurrencyFormatter* ok; icu4x::capi::CurrencyFormatterError err;}; bool is_ok;} icu4x_CurrencyFormatter_create_compact_long_name_with_provider_mv1_result;
    icu4x_CurrencyFormatter_create_compact_long_name_with_provider_mv1_result icu4x_CurrencyFormatter_create_compact_long_name_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView currency_code);

    void icu4x_CurrencyFormatter_format_mv1(const icu4x::capi::CurrencyFormatter* self, const icu4x::capi::Decimal* value, icu4x::diplomat::capi::DiplomatWrite* write);

    void icu4x_CurrencyFormatter_destroy_mv1(CurrencyFormatter* self);

    } // extern "C"
} // namespace capi
} // namespace

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_symbol_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_symbol_v1_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_symbol_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_symbol_v1_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_symbol_narrow_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_symbol_narrow_v1_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_symbol_narrow_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_symbol_narrow_v1_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_code_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_code_v1_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_code_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_code_v1_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_name(const icu4x::Locale& locale, std::string_view currency_code) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_name_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()});
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_name_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_name_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()});
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_no_currency_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_no_currency_v1_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_no_currency_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_no_currency_v1_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_symbol_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_symbol_v1_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_symbol_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_symbol_v1_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_symbol_narrow_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_symbol_narrow_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_symbol_narrow_v1_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_code_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_code_v1_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_code_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_code_v1_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_name(const icu4x::Locale& locale, std::string_view currency_code) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_name_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()});
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_name_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_name_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()});
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_long_symbol_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_long_symbol_v1_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_long_symbol_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_long_symbol_v1_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_long_symbol_narrow_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_long_symbol_narrow_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_long_symbol_narrow_v1_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_long_code_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_long_code_v1_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_long_code_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_long_code_v1_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()},
        options.AsFFI());
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_long_name(const icu4x::Locale& locale, std::string_view currency_code) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_long_name_mv1(locale.AsFFI(),
        {currency_code.data(), currency_code.size()});
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> icu4x::CurrencyFormatter::create_compact_long_name_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code) {
    auto result = icu4x::capi::icu4x_CurrencyFormatter_create_compact_long_name_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {currency_code.data(), currency_code.size()});
    return result.is_ok ? icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Ok<std::unique_ptr<icu4x::CurrencyFormatter>>(std::unique_ptr<icu4x::CurrencyFormatter>(icu4x::CurrencyFormatter::FromFFI(result.ok)))) : icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError>(icu4x::diplomat::Err<icu4x::CurrencyFormatterError>(icu4x::CurrencyFormatterError::FromFFI(result.err)));
}

inline std::string icu4x::CurrencyFormatter::format(const icu4x::Decimal& value) const {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    icu4x::capi::icu4x_CurrencyFormatter_format_mv1(this->AsFFI(),
        value.AsFFI(),
        &write);
    return output;
}
template<typename W>
inline void icu4x::CurrencyFormatter::format_write(const icu4x::Decimal& value, W& writeable) const {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    icu4x::capi::icu4x_CurrencyFormatter_format_mv1(this->AsFFI(),
        value.AsFFI(),
        &write);
}

inline const icu4x::capi::CurrencyFormatter* icu4x::CurrencyFormatter::AsFFI() const {
    return reinterpret_cast<const icu4x::capi::CurrencyFormatter*>(this);
}

inline icu4x::capi::CurrencyFormatter* icu4x::CurrencyFormatter::AsFFI() {
    return reinterpret_cast<icu4x::capi::CurrencyFormatter*>(this);
}

inline const icu4x::CurrencyFormatter* icu4x::CurrencyFormatter::FromFFI(const icu4x::capi::CurrencyFormatter* ptr) {
    return reinterpret_cast<const icu4x::CurrencyFormatter*>(ptr);
}

inline icu4x::CurrencyFormatter* icu4x::CurrencyFormatter::FromFFI(icu4x::capi::CurrencyFormatter* ptr) {
    return reinterpret_cast<icu4x::CurrencyFormatter*>(ptr);
}

inline void icu4x::CurrencyFormatter::operator delete(void* ptr) {
    icu4x::capi::icu4x_CurrencyFormatter_destroy_mv1(reinterpret_cast<icu4x::capi::CurrencyFormatter*>(ptr));
}


#endif // ICU4X_CurrencyFormatter_HPP
