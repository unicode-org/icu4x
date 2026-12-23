#ifndef ICU4X_DateTimeFieldDisplayName_HPP
#define ICU4X_DateTimeFieldDisplayName_HPP

#include "DateTimeFieldDisplayName.d.hpp"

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
#include "DateTimeField.hpp"
#include "DateTimeFieldDisplayNameFallback.hpp"
#include "Locale.hpp"
#include "diplomat_runtime.hpp"


namespace icu4x {
namespace capi {
    extern "C" {

    typedef struct icu4x_DateTimeFieldDisplayName_for_field_long_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldDisplayName_for_field_long_mv1_result;
    icu4x_DateTimeFieldDisplayName_for_field_long_mv1_result icu4x_DateTimeFieldDisplayName_for_field_long_mv1(const icu4x::capi::Locale* locale, icu4x::capi::DateTimeField field, icu4x::capi::DateTimeFieldDisplayNameFallback fallback, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldDisplayName_for_field_long_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldDisplayName_for_field_long_with_provider_mv1_result;
    icu4x_DateTimeFieldDisplayName_for_field_long_with_provider_mv1_result icu4x_DateTimeFieldDisplayName_for_field_long_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::capi::DateTimeField field, icu4x::capi::DateTimeFieldDisplayNameFallback fallback, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldDisplayName_for_field_short_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldDisplayName_for_field_short_mv1_result;
    icu4x_DateTimeFieldDisplayName_for_field_short_mv1_result icu4x_DateTimeFieldDisplayName_for_field_short_mv1(const icu4x::capi::Locale* locale, icu4x::capi::DateTimeField field, icu4x::capi::DateTimeFieldDisplayNameFallback fallback, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldDisplayName_for_field_short_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldDisplayName_for_field_short_with_provider_mv1_result;
    icu4x_DateTimeFieldDisplayName_for_field_short_with_provider_mv1_result icu4x_DateTimeFieldDisplayName_for_field_short_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::capi::DateTimeField field, icu4x::capi::DateTimeFieldDisplayNameFallback fallback, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldDisplayName_for_field_narrow_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldDisplayName_for_field_narrow_mv1_result;
    icu4x_DateTimeFieldDisplayName_for_field_narrow_mv1_result icu4x_DateTimeFieldDisplayName_for_field_narrow_mv1(const icu4x::capi::Locale* locale, icu4x::capi::DateTimeField field, icu4x::capi::DateTimeFieldDisplayNameFallback fallback, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldDisplayName_for_field_narrow_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldDisplayName_for_field_narrow_with_provider_mv1_result;
    icu4x_DateTimeFieldDisplayName_for_field_narrow_with_provider_mv1_result icu4x_DateTimeFieldDisplayName_for_field_narrow_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::capi::DateTimeField field, icu4x::capi::DateTimeFieldDisplayNameFallback fallback, icu4x::diplomat::capi::DiplomatWrite* write);

    void icu4x_DateTimeFieldDisplayName_destroy_mv1(DateTimeFieldDisplayName* self);

    } // extern "C"
} // namespace capi
} // namespace

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldDisplayName::for_field_long(const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldDisplayName_for_field_long_mv1(locale.AsFFI(),
        field.AsFFI(),
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldDisplayName::for_field_long_write(const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldDisplayName_for_field_long_mv1(locale.AsFFI(),
        field.AsFFI(),
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldDisplayName::for_field_long_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldDisplayName_for_field_long_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        field.AsFFI(),
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldDisplayName::for_field_long_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldDisplayName_for_field_long_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        field.AsFFI(),
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldDisplayName::for_field_short(const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldDisplayName_for_field_short_mv1(locale.AsFFI(),
        field.AsFFI(),
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldDisplayName::for_field_short_write(const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldDisplayName_for_field_short_mv1(locale.AsFFI(),
        field.AsFFI(),
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldDisplayName::for_field_short_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldDisplayName_for_field_short_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        field.AsFFI(),
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldDisplayName::for_field_short_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldDisplayName_for_field_short_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        field.AsFFI(),
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldDisplayName::for_field_narrow(const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldDisplayName_for_field_narrow_mv1(locale.AsFFI(),
        field.AsFFI(),
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldDisplayName::for_field_narrow_write(const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldDisplayName_for_field_narrow_mv1(locale.AsFFI(),
        field.AsFFI(),
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldDisplayName::for_field_narrow_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldDisplayName_for_field_narrow_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        field.AsFFI(),
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldDisplayName::for_field_narrow_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldDisplayName_for_field_narrow_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        field.AsFFI(),
        fallback.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline const icu4x::capi::DateTimeFieldDisplayName* icu4x::DateTimeFieldDisplayName::AsFFI() const {
    return reinterpret_cast<const icu4x::capi::DateTimeFieldDisplayName*>(this);
}

inline icu4x::capi::DateTimeFieldDisplayName* icu4x::DateTimeFieldDisplayName::AsFFI() {
    return reinterpret_cast<icu4x::capi::DateTimeFieldDisplayName*>(this);
}

inline const icu4x::DateTimeFieldDisplayName* icu4x::DateTimeFieldDisplayName::FromFFI(const icu4x::capi::DateTimeFieldDisplayName* ptr) {
    return reinterpret_cast<const icu4x::DateTimeFieldDisplayName*>(ptr);
}

inline icu4x::DateTimeFieldDisplayName* icu4x::DateTimeFieldDisplayName::FromFFI(icu4x::capi::DateTimeFieldDisplayName* ptr) {
    return reinterpret_cast<icu4x::DateTimeFieldDisplayName*>(ptr);
}

inline void icu4x::DateTimeFieldDisplayName::operator delete(void* ptr) {
    icu4x::capi::icu4x_DateTimeFieldDisplayName_destroy_mv1(reinterpret_cast<icu4x::capi::DateTimeFieldDisplayName*>(ptr));
}


#endif // ICU4X_DateTimeFieldDisplayName_HPP
