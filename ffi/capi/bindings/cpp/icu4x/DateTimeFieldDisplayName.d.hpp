#ifndef ICU4X_DateTimeFieldDisplayName_D_HPP
#define ICU4X_DateTimeFieldDisplayName_D_HPP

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
class DateTimeField;
class DateTimeFieldDisplayNameFallback;
} // namespace icu4x



namespace icu4x {
namespace capi {
    struct DateTimeFieldDisplayName;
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
class DateTimeFieldDisplayName {
public:

  /**
   * Looks up the long localized display name for a date/time field using compiled data.
   *
   * See the [Rust documentation for `new_long_with_fallback`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.new_long_with_fallback) for more information.
   *
   * See the [Rust documentation for `try_new_long`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> for_field_long(const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> for_field_long_write(const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback, W& writeable_output);

  /**
   * Looks up the long localized display name for a date/time field using a data provider.
   *
   * See the [Rust documentation for `try_new_long`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> for_field_long_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> for_field_long_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback, W& writeable_output);

  /**
   * Looks up the short localized display name for a date/time field using compiled data.
   *
   * See the [Rust documentation for `new_short_with_fallback`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.new_short_with_fallback) for more information.
   *
   * See the [Rust documentation for `try_new_short`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> for_field_short(const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> for_field_short_write(const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback, W& writeable_output);

  /**
   * Looks up the short localized display name for a date/time field using a data provider.
   *
   * See the [Rust documentation for `try_new_short`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> for_field_short_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> for_field_short_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback, W& writeable_output);

  /**
   * Looks up the narrow localized display name for a date/time field using compiled data.
   *
   * See the [Rust documentation for `new_narrow_with_fallback`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.new_narrow_with_fallback) for more information.
   *
   * See the [Rust documentation for `try_new_narrow`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> for_field_narrow(const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> for_field_narrow_write(const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback, W& writeable_output);

  /**
   * Looks up the narrow localized display name for a date/time field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> for_field_narrow_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> for_field_narrow_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::DateTimeField field, icu4x::DateTimeFieldDisplayNameFallback fallback, W& writeable_output);

    inline const icu4x::capi::DateTimeFieldDisplayName* AsFFI() const;
    inline icu4x::capi::DateTimeFieldDisplayName* AsFFI();
    inline static const icu4x::DateTimeFieldDisplayName* FromFFI(const icu4x::capi::DateTimeFieldDisplayName* ptr);
    inline static icu4x::DateTimeFieldDisplayName* FromFFI(icu4x::capi::DateTimeFieldDisplayName* ptr);
    inline static void operator delete(void* ptr);
private:
    DateTimeFieldDisplayName() = delete;
    DateTimeFieldDisplayName(const icu4x::DateTimeFieldDisplayName&) = delete;
    DateTimeFieldDisplayName(icu4x::DateTimeFieldDisplayName&&) noexcept = delete;
    DateTimeFieldDisplayName operator=(const icu4x::DateTimeFieldDisplayName&) = delete;
    DateTimeFieldDisplayName operator=(icu4x::DateTimeFieldDisplayName&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // ICU4X_DateTimeFieldDisplayName_D_HPP
