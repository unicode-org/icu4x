#ifndef ICU4X_TimeFormatter_D_HPP
#define ICU4X_TimeFormatter_D_HPP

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
namespace capi { struct Parts; }
class Parts;
namespace capi { struct Time; }
class Time;
namespace capi { struct TimeFormatter; }
class TimeFormatter;
class DateTimeAlignment;
class DateTimeFormatterLoadError;
class DateTimeLength;
class TimePrecision;
} // namespace icu4x



namespace icu4x {
namespace capi {
    struct TimeFormatter;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * See the [Rust documentation for `NoCalendarFormatter`](https://docs.rs/icu/2.4.0/icu/datetime/type.NoCalendarFormatter.html) for more information.
 */
class TimeFormatter {
public:

  /**
   * Creates a formatter from a UTS #35 skeleton string.
   *
   * See the [Rust documentation for `from_skeleton`](https://docs.rs/icu/2.4.0/icu/datetime/fieldbag/struct.DateTimeFieldBag.html#method.from_skeleton) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::TimeFormatter>, icu4x::DateTimeFormatterLoadError> create_from_skeleton(const icu4x::Locale& locale, std::string_view skeleton);

  /**
   * Creates a formatter from a UTS #35 skeleton string.
   *
   * See the [Rust documentation for `from_skeleton`](https://docs.rs/icu/2.4.0/icu/datetime/fieldbag/struct.DateTimeFieldBag.html#method.from_skeleton) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::TimeFormatter>, icu4x::DateTimeFormatterLoadError> create_from_skeleton_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view skeleton);

  /**
   * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/type.NoCalendarFormatter.html#method.try_new) for more information.
   *
   * See the [Rust documentation for `T`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.T.html) for more information.
   *
   * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.T.html#method.with_time_precision), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.T.html#method.with_alignment), [3](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.T.html#method.for_length)
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::TimeFormatter>, icu4x::DateTimeFormatterLoadError> create(const icu4x::Locale& locale, std::optional<icu4x::DateTimeLength> length, std::optional<icu4x::TimePrecision> time_precision, std::optional<icu4x::DateTimeAlignment> alignment);

  /**
   * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/datetime/type.NoCalendarFormatter.html#method.try_new) for more information.
   *
   * See the [Rust documentation for `T`](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.T.html) for more information.
   *
   * Additional information: [1](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.T.html#method.with_time_precision), [2](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.T.html#method.with_alignment), [3](https://docs.rs/icu/2.4.0/icu/datetime/fieldsets/struct.T.html#method.for_length)
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::TimeFormatter>, icu4x::DateTimeFormatterLoadError> create_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::optional<icu4x::DateTimeLength> length, std::optional<icu4x::TimePrecision> time_precision, std::optional<icu4x::DateTimeAlignment> alignment);

  /**
   * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/datetime/type.NoCalendarFormatter.html#method.format) for more information.
   */
  inline std::string format(const icu4x::Time& time) const;
  template<typename W>
  inline void format_write(const icu4x::Time& time, W& writeable_output) const;

  /**
   * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/datetime/type.NoCalendarFormatter.html#method.format) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline std::string format_to_parts(const icu4x::Time& time, icu4x::Parts& parts) const;
  template<typename W>
  inline void format_to_parts_write(const icu4x::Time& time, icu4x::Parts& parts, W& writeable_output) const;

  /**
   * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/datetime/type.NoCalendarFormatter.html#method.format) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline std::u16string format_to_parts16(const icu4x::Time& time, icu4x::Parts& parts) const;
  template<typename W>
  inline void format_to_parts16_write(const icu4x::Time& time, icu4x::Parts& parts, W& writeable_output) const;

    inline const icu4x::capi::TimeFormatter* AsFFI() const;
    inline icu4x::capi::TimeFormatter* AsFFI();
    inline static const icu4x::TimeFormatter* FromFFI(const icu4x::capi::TimeFormatter* ptr);
    inline static icu4x::TimeFormatter* FromFFI(icu4x::capi::TimeFormatter* ptr);
    inline static void operator delete(void* ptr);
private:
    TimeFormatter() = delete;
    TimeFormatter(const icu4x::TimeFormatter&) = delete;
    TimeFormatter(icu4x::TimeFormatter&&) noexcept = delete;
    TimeFormatter operator=(const icu4x::TimeFormatter&) = delete;
    TimeFormatter operator=(icu4x::TimeFormatter&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // ICU4X_TimeFormatter_D_HPP
