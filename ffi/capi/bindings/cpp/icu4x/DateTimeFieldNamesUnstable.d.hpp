#ifndef ICU4X_DateTimeFieldNamesUnstable_D_HPP
#define ICU4X_DateTimeFieldNamesUnstable_D_HPP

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
class DateTimeFieldUnstable;
} // namespace icu4x



namespace icu4x {
namespace capi {
    struct DateTimeFieldNamesUnstable;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * An ICU4X object for looking up localized date and time field display names.
 *
 * See the [Rust documentation for `DateTimeFieldDisplayName`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class DateTimeFieldNamesUnstable {
public:

  /**
   * Looks up the long localized display name for a date/time field using compiled data.
   *
   * See the [Rust documentation for `try_new_long`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> for_field_long(const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field);
  template<typename W>
  inline static std::optional<std::monostate> for_field_long_write(const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field, W& writeable_output);

  /**
   * Looks up the long localized display name for a date/time field using a data provider.
   *
   * See the [Rust documentation for `try_new_long`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> for_field_long_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> for_field_long_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field, W& writeable_output);

  /**
   * Looks up the short localized display name for a date/time field using compiled data.
   *
   * See the [Rust documentation for `try_new_short`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> for_field_short(const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field);
  template<typename W>
  inline static std::optional<std::monostate> for_field_short_write(const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field, W& writeable_output);

  /**
   * Looks up the short localized display name for a date/time field using a data provider.
   *
   * See the [Rust documentation for `try_new_short`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> for_field_short_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> for_field_short_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field, W& writeable_output);

  /**
   * Looks up the narrow localized display name for a date/time field using compiled data.
   *
   * See the [Rust documentation for `try_new_narrow`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> for_field_narrow(const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field);
  template<typename W>
  inline static std::optional<std::monostate> for_field_narrow_write(const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field, W& writeable_output);

  /**
   * Looks up the narrow localized display name for a date/time field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> for_field_narrow_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> for_field_narrow_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeFieldUnstable field, W& writeable_output);

    inline const icu4x::capi::DateTimeFieldNamesUnstable* AsFFI() const;
    inline icu4x::capi::DateTimeFieldNamesUnstable* AsFFI();
    inline static const icu4x::DateTimeFieldNamesUnstable* FromFFI(const icu4x::capi::DateTimeFieldNamesUnstable* ptr);
    inline static icu4x::DateTimeFieldNamesUnstable* FromFFI(icu4x::capi::DateTimeFieldNamesUnstable* ptr);
    inline static void operator delete(void* ptr);
private:
    DateTimeFieldNamesUnstable() = delete;
    DateTimeFieldNamesUnstable(const icu4x::DateTimeFieldNamesUnstable&) = delete;
    DateTimeFieldNamesUnstable(icu4x::DateTimeFieldNamesUnstable&&) noexcept = delete;
    DateTimeFieldNamesUnstable operator=(const icu4x::DateTimeFieldNamesUnstable&) = delete;
    DateTimeFieldNamesUnstable operator=(icu4x::DateTimeFieldNamesUnstable&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // ICU4X_DateTimeFieldNamesUnstable_D_HPP
