#ifndef ICU4X_CalendarNamesUnstable_HPP
#define ICU4X_CalendarNamesUnstable_HPP

#include "CalendarNamesUnstable.d.hpp"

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

    typedef struct icu4x_CalendarNamesUnstable_for_calendar_mv1_result { bool is_ok;} icu4x_CalendarNamesUnstable_for_calendar_mv1_result;
    icu4x_CalendarNamesUnstable_for_calendar_mv1_result icu4x_CalendarNamesUnstable_for_calendar_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView calendar, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_CalendarNamesUnstable_for_calendar_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_CalendarNamesUnstable_for_calendar_with_provider_mv1_result;
    icu4x_CalendarNamesUnstable_for_calendar_with_provider_mv1_result icu4x_CalendarNamesUnstable_for_calendar_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatStringView calendar, icu4x::diplomat::capi::DiplomatWrite* write);

    void icu4x_CalendarNamesUnstable_destroy_mv1(CalendarNamesUnstable* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::optional<std::string> icu4x::CalendarNamesUnstable::for_calendar(const icu4x::Locale& locale, std::string_view calendar) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_CalendarNamesUnstable_for_calendar_mv1(locale.AsFFI(),
        {calendar.data(), calendar.size()},
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::CalendarNamesUnstable::for_calendar_write(const icu4x::Locale& locale, std::string_view calendar, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_CalendarNamesUnstable_for_calendar_mv1(locale.AsFFI(),
        {calendar.data(), calendar.size()},
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::CalendarNamesUnstable::for_calendar_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view calendar) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_CalendarNamesUnstable_for_calendar_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {calendar.data(), calendar.size()},
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::CalendarNamesUnstable::for_calendar_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view calendar, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_CalendarNamesUnstable_for_calendar_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        {calendar.data(), calendar.size()},
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline const icu4x::capi::CalendarNamesUnstable* icu4x::CalendarNamesUnstable::AsFFI() const {
    return reinterpret_cast<const icu4x::capi::CalendarNamesUnstable*>(this);
}

inline icu4x::capi::CalendarNamesUnstable* icu4x::CalendarNamesUnstable::AsFFI() {
    return reinterpret_cast<icu4x::capi::CalendarNamesUnstable*>(this);
}

inline const icu4x::CalendarNamesUnstable* icu4x::CalendarNamesUnstable::FromFFI(const icu4x::capi::CalendarNamesUnstable* ptr) {
    return reinterpret_cast<const icu4x::CalendarNamesUnstable*>(ptr);
}

inline icu4x::CalendarNamesUnstable* icu4x::CalendarNamesUnstable::FromFFI(icu4x::capi::CalendarNamesUnstable* ptr) {
    return reinterpret_cast<icu4x::CalendarNamesUnstable*>(ptr);
}

inline void icu4x::CalendarNamesUnstable::operator delete(void* ptr) {
    icu4x::capi::icu4x_CalendarNamesUnstable_destroy_mv1(reinterpret_cast<icu4x::capi::CalendarNamesUnstable*>(ptr));
}


#endif // ICU4X_CalendarNamesUnstable_HPP
