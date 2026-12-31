#ifndef ICU4X_CompactDecimalFormatter_D_HPP
#define ICU4X_CompactDecimalFormatter_D_HPP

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
namespace capi { struct CompactDecimalFormatter; }
class CompactDecimalFormatter;
namespace capi { struct DataProvider; }
class DataProvider;
namespace capi { struct Decimal; }
class Decimal;
namespace capi { struct Locale; }
class Locale;
namespace capi { struct Parts; }
class Parts;
struct CompactDecimalFormatterOptionsV1;
struct CompactExponentError;
class DataError;
} // namespace icu4x



namespace icu4x {
namespace capi {
    struct CompactDecimalFormatter;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * An ICU4X `CompactDecimalFormatter` object capable of formatting a {@link Decimal} as a
 * locale-sensitive compact number string (e.g. `1.2K` or `1.2 thousand`).
 *
 * See the [Rust documentation for `CompactDecimalFormatter`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CompactDecimalFormatter {
public:

  /**
   * Creates a new short {@link CompactDecimalFormatter} from compiled locale data and an options bag.
   *
   * See the [Rust documentation for `try_new_short`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.try_new_short) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CompactDecimalFormatter>, icu4x::DataError> create_short_v1(const icu4x::Locale& locale, icu4x::CompactDecimalFormatterOptionsV1 options);

  /**
   * Creates a new short {@link CompactDecimalFormatter} using a particular data source.
   *
   * See the [Rust documentation for `try_new_short`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.try_new_short) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CompactDecimalFormatter>, icu4x::DataError> create_short_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::CompactDecimalFormatterOptionsV1 options);

  /**
   * Creates a new long {@link CompactDecimalFormatter} from compiled locale data and an options bag.
   *
   * See the [Rust documentation for `try_new_long`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.try_new_long) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CompactDecimalFormatter>, icu4x::DataError> create_long_v1(const icu4x::Locale& locale, icu4x::CompactDecimalFormatterOptionsV1 options);

  /**
   * Creates a new long {@link CompactDecimalFormatter} using a particular data source.
   *
   * See the [Rust documentation for `try_new_long`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.try_new_long) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CompactDecimalFormatter>, icu4x::DataError> create_long_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::CompactDecimalFormatterOptionsV1 options);

  /**
   * Formats a {@link Decimal} by automatically scaling and rounding it.
   *
   * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.format) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline std::string format(const icu4x::Decimal& value) const;
  template<typename W>
  inline void format_write(const icu4x::Decimal& value, W& writeable_output) const;

  /**
   * Formats a {@link Decimal} by automatically scaling and rounding it, recording part spans into {@link Parts}.
   *
   * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.format) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline std::string format_to_parts(const icu4x::Decimal& value, icu4x::Parts& parts) const;
  template<typename W>
  inline void format_to_parts_write(const icu4x::Decimal& value, icu4x::Parts& parts, W& writeable_output) const;

  /**
   * Formats a {@link Decimal} by automatically scaling and rounding it as UTF-16, recording part spans into {@link Parts}.
   *
   * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.format) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline std::u16string format_to_parts16(const icu4x::Decimal& value, icu4x::Parts& parts) const;
  template<typename W>
  inline void format_to_parts16_write(const icu4x::Decimal& value, icu4x::Parts& parts, W& writeable_output) const;

  /**
   * Formats a pre-scaled {@link Decimal} significand together with its compact `exponent`
   * using the locale's compact pattern for that magnitude.
   *
   * `exponent` must match the value returned by {@link Self::compact_exponent_for_magnitude}
   * for the unscaled number's base-10 magnitude; otherwise this returns
   * {@link CompactExponentError}.
   *
   * See the [Rust documentation for `format_with_exponent`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.format_with_exponent) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline icu4x::diplomat::result<std::string, icu4x::CompactExponentError> format_with_exponent(const icu4x::Decimal& significand, uint8_t exponent) const;
  template<typename W>
  inline icu4x::diplomat::result<std::monostate, icu4x::CompactExponentError> format_with_exponent_write(const icu4x::Decimal& significand, uint8_t exponent, W& writeable_output) const;

  /**
   * Formats a pre-scaled {@link Decimal} significand together with its compact `exponent`,
   * recording part spans into {@link Parts}.
   *
   * `exponent` must match the value returned by {@link Self::compact_exponent_for_magnitude}
   * for the unscaled number's base-10 magnitude; otherwise this returns
   * {@link CompactExponentError}.
   *
   * See the [Rust documentation for `format_with_exponent`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.format_with_exponent) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline icu4x::diplomat::result<std::string, icu4x::CompactExponentError> format_with_exponent_to_parts(const icu4x::Decimal& significand, uint8_t exponent, icu4x::Parts& parts) const;
  template<typename W>
  inline icu4x::diplomat::result<std::monostate, icu4x::CompactExponentError> format_with_exponent_to_parts_write(const icu4x::Decimal& significand, uint8_t exponent, icu4x::Parts& parts, W& writeable_output) const;

  /**
   * Formats a pre-scaled {@link Decimal} significand together with its compact `exponent`
   * as UTF-16, recording part spans into {@link Parts}.
   *
   * `exponent` must match the value returned by {@link Self::compact_exponent_for_magnitude}
   * for the unscaled number's base-10 magnitude; otherwise this returns
   * {@link CompactExponentError}.
   *
   * See the [Rust documentation for `format_with_exponent`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.format_with_exponent) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline icu4x::diplomat::result<std::u16string, icu4x::CompactExponentError> format_with_exponent_to_parts16(const icu4x::Decimal& significand, uint8_t exponent, icu4x::Parts& parts) const;
  template<typename W>
  inline icu4x::diplomat::result<std::monostate, icu4x::CompactExponentError> format_with_exponent_to_parts16_write(const icu4x::Decimal& significand, uint8_t exponent, icu4x::Parts& parts, W& writeable_output) const;

  /**
   * Returns the compact decimal exponent that should be used for a number of
   * the given magnitude when using this formatter.
   *
   * See the [Rust documentation for `compact_exponent_for_magnitude`](https://docs.rs/icu/2.4.0/icu/decimal/struct.CompactDecimalFormatter.html#method.compact_exponent_for_magnitude) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline uint8_t compact_exponent_for_magnitude(int16_t magnitude) const;

    inline const icu4x::capi::CompactDecimalFormatter* AsFFI() const;
    inline icu4x::capi::CompactDecimalFormatter* AsFFI();
    inline static const icu4x::CompactDecimalFormatter* FromFFI(const icu4x::capi::CompactDecimalFormatter* ptr);
    inline static icu4x::CompactDecimalFormatter* FromFFI(icu4x::capi::CompactDecimalFormatter* ptr);
    inline static void operator delete(void* ptr);
private:
    CompactDecimalFormatter() = delete;
    CompactDecimalFormatter(const icu4x::CompactDecimalFormatter&) = delete;
    CompactDecimalFormatter(icu4x::CompactDecimalFormatter&&) noexcept = delete;
    CompactDecimalFormatter operator=(const icu4x::CompactDecimalFormatter&) = delete;
    CompactDecimalFormatter operator=(icu4x::CompactDecimalFormatter&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // ICU4X_CompactDecimalFormatter_D_HPP
