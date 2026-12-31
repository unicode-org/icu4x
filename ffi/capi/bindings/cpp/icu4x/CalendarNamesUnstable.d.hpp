#ifndef ICU4X_CalendarNamesUnstable_D_HPP
#define ICU4X_CalendarNamesUnstable_D_HPP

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
namespace capi { struct DataProvider; }
class DataProvider;
namespace capi { struct Locale; }
class Locale;
class DataError;
} // namespace icu4x



namespace icu4x {
namespace capi {
    struct CalendarNamesUnstable;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * An ICU4X object for looking up localized display names for Unicode `-u-ca` calendar
 * identifiers (such as `"gregory"`, `"buddhist"`, or `"islamic-umalqura"`).
 *
 * See the [Rust documentation for `CalendarDisplayName`](https://docs.rs/icu/2.4.0/icu/calendar/struct.CalendarDisplayName.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CalendarNamesUnstable {
public:

  /**
   * Looks up the localized display name for a Unicode `-u-ca` calendar identifier using
   * compiled data.
   *
   * Returns `None` if `calendar` is not a supported Unicode calendar identifier or if the
   * locale has no display name for the calendar.
   *
   * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/calendar/struct.CalendarDisplayName.html#method.try_new) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> for_calendar(const icu4x::Locale& locale, std::string_view calendar);
  template<typename W>
  inline static std::optional<std::monostate> for_calendar_write(const icu4x::Locale& locale, std::string_view calendar, W& writeable_output);

  /**
   * Looks up the localized display name for a Unicode `-u-ca` calendar identifier using a
   * particular data source.
   *
   * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/calendar/struct.CalendarDisplayName.html#method.try_new) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> for_calendar_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view calendar);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> for_calendar_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view calendar, W& writeable_output);

    inline const icu4x::capi::CalendarNamesUnstable* AsFFI() const;
    inline icu4x::capi::CalendarNamesUnstable* AsFFI();
    inline static const icu4x::CalendarNamesUnstable* FromFFI(const icu4x::capi::CalendarNamesUnstable* ptr);
    inline static icu4x::CalendarNamesUnstable* FromFFI(icu4x::capi::CalendarNamesUnstable* ptr);
    inline static void operator delete(void* ptr);
private:
    CalendarNamesUnstable() = delete;
    CalendarNamesUnstable(const icu4x::CalendarNamesUnstable&) = delete;
    CalendarNamesUnstable(icu4x::CalendarNamesUnstable&&) noexcept = delete;
    CalendarNamesUnstable operator=(const icu4x::CalendarNamesUnstable&) = delete;
    CalendarNamesUnstable operator=(icu4x::CalendarNamesUnstable&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // ICU4X_CalendarNamesUnstable_D_HPP
