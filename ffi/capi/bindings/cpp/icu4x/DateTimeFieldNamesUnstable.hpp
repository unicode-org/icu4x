#ifndef ICU4X_DateTimeFieldNamesUnstable_HPP
#define ICU4X_DateTimeFieldNamesUnstable_HPP

#include "DateTimeFieldNamesUnstable.d.hpp"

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
#include "DateTimeFieldUnstable.hpp"
#include "Locale.hpp"
#include "diplomat_runtime.hpp"


namespace icu4x {
namespace capi {
    extern "C" {

    typedef struct icu4x_DateTimeFieldNamesUnstable_for_field_long_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_for_field_long_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_for_field_long_mv1_result icu4x_DateTimeFieldNamesUnstable_for_field_long_mv1(const icu4x::capi::Locale* locale, icu4x::capi::DateTimeFieldUnstable field, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_for_field_long_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_for_field_long_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_for_field_long_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_for_field_long_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::capi::DateTimeFieldUnstable field, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_for_field_short_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_for_field_short_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_for_field_short_mv1_result icu4x_DateTimeFieldNamesUnstable_for_field_short_mv1(const icu4x::capi::Locale* locale, icu4x::capi::DateTimeFieldUnstable field, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_for_field_short_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_for_field_short_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_for_field_short_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_for_field_short_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::capi::DateTimeFieldUnstable field, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_for_field_narrow_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_for_field_narrow_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_for_field_narrow_mv1_result icu4x_DateTimeFieldNamesUnstable_for_field_narrow_mv1(const icu4x::capi::Locale* locale, icu4x::capi::DateTimeFieldUnstable field, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_for_field_narrow_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_for_field_narrow_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_for_field_narrow_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_for_field_narrow_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::capi::DateTimeFieldUnstable field, icu4x::diplomat::capi::DiplomatWrite* write);

    void icu4x_DateTimeFieldNamesUnstable_destroy_mv1(DateTimeFieldNamesUnstable* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::for_field_long(const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_for_field_long_mv1(locale.AsFFI(),
        field.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::for_field_long_write(const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_for_field_long_mv1(locale.AsFFI(),
        field.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::for_field_long_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_for_field_long_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        field.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::for_field_long_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_for_field_long_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        field.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::for_field_short(const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_for_field_short_mv1(locale.AsFFI(),
        field.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::for_field_short_write(const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_for_field_short_mv1(locale.AsFFI(),
        field.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::for_field_short_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_for_field_short_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        field.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::for_field_short_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_for_field_short_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        field.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::for_field_narrow(const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_for_field_narrow_mv1(locale.AsFFI(),
        field.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::for_field_narrow_write(const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_for_field_narrow_mv1(locale.AsFFI(),
        field.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::for_field_narrow_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_for_field_narrow_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        field.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::for_field_narrow_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_for_field_narrow_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        field.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline const icu4x::capi::DateTimeFieldNamesUnstable* icu4x::DateTimeFieldNamesUnstable::AsFFI() const {
    return reinterpret_cast<const icu4x::capi::DateTimeFieldNamesUnstable*>(this);
}

inline icu4x::capi::DateTimeFieldNamesUnstable* icu4x::DateTimeFieldNamesUnstable::AsFFI() {
    return reinterpret_cast<icu4x::capi::DateTimeFieldNamesUnstable*>(this);
}

inline const icu4x::DateTimeFieldNamesUnstable* icu4x::DateTimeFieldNamesUnstable::FromFFI(const icu4x::capi::DateTimeFieldNamesUnstable* ptr) {
    return reinterpret_cast<const icu4x::DateTimeFieldNamesUnstable*>(ptr);
}

inline icu4x::DateTimeFieldNamesUnstable* icu4x::DateTimeFieldNamesUnstable::FromFFI(icu4x::capi::DateTimeFieldNamesUnstable* ptr) {
    return reinterpret_cast<icu4x::DateTimeFieldNamesUnstable*>(ptr);
}

inline void icu4x::DateTimeFieldNamesUnstable::operator delete(void* ptr) {
    icu4x::capi::icu4x_DateTimeFieldNamesUnstable_destroy_mv1(reinterpret_cast<icu4x::capi::DateTimeFieldNamesUnstable*>(ptr));
}


#endif // ICU4X_DateTimeFieldNamesUnstable_HPP
