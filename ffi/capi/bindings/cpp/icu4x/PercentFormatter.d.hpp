#ifndef ICU4X_PercentFormatter_D_HPP
#define ICU4X_PercentFormatter_D_HPP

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
namespace capi { struct Decimal; }
class Decimal;
namespace capi { struct Locale; }
class Locale;
namespace capi { struct Parts; }
class Parts;
namespace capi { struct PercentFormatter; }
class PercentFormatter;
struct PercentFormatterOptionsV1;
class DataError;
} // namespace icu4x



namespace icu4x {
namespace capi {
    struct PercentFormatter;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * An ICU4X `PercentFormatter` object capable of formatting a {@link Decimal} as a
 * locale-sensitive percentage string.
 *
 * See the [Rust documentation for `PercentFormatter`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/formatter/struct.PercentFormatter.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class PercentFormatter {
public:

  /**
   * Creates a new {@link PercentFormatter} from compiled locale data and an options bag.
   *
   * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/formatter/struct.PercentFormatter.html#method.try_new) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::PercentFormatter>, icu4x::DataError> create_v1(const icu4x::Locale& locale, icu4x::PercentFormatterOptionsV1 options);

  /**
   * Creates a new {@link PercentFormatter} using a particular data source.
   *
   * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/formatter/struct.PercentFormatter.html#method.try_new) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::PercentFormatter>, icu4x::DataError> create_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, icu4x::PercentFormatterOptionsV1 options);

  /**
   * Formats a {@link Decimal} as a percentage string.
   *
   * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/formatter/struct.PercentFormatter.html#method.format) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline std::string format(const icu4x::Decimal& value) const;
  template<typename W>
  inline void format_write(const icu4x::Decimal& value, W& writeable_output) const;

  /**
   * Formats a {@link Decimal} as a percentage string, recording part spans into {@link Parts}.
   *
   * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/formatter/struct.PercentFormatter.html#method.format) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline std::string format_to_parts(const icu4x::Decimal& value, icu4x::Parts& parts) const;
  template<typename W>
  inline void format_to_parts_write(const icu4x::Decimal& value, icu4x::Parts& parts, W& writeable_output) const;

  /**
   * Formats a {@link Decimal} as a UTF-16 percentage string, recording part spans into {@link Parts}.
   *
   * See the [Rust documentation for `format`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/formatter/struct.PercentFormatter.html#method.format) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline std::u16string format_to_parts16(const icu4x::Decimal& value, icu4x::Parts& parts) const;
  template<typename W>
  inline void format_to_parts16_write(const icu4x::Decimal& value, icu4x::Parts& parts, W& writeable_output) const;

    inline const icu4x::capi::PercentFormatter* AsFFI() const;
    inline icu4x::capi::PercentFormatter* AsFFI();
    inline static const icu4x::PercentFormatter* FromFFI(const icu4x::capi::PercentFormatter* ptr);
    inline static icu4x::PercentFormatter* FromFFI(icu4x::capi::PercentFormatter* ptr);
    inline static void operator delete(void* ptr);
private:
    PercentFormatter() = delete;
    PercentFormatter(const icu4x::PercentFormatter&) = delete;
    PercentFormatter(icu4x::PercentFormatter&&) noexcept = delete;
    PercentFormatter operator=(const icu4x::PercentFormatter&) = delete;
    PercentFormatter operator=(icu4x::PercentFormatter&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // ICU4X_PercentFormatter_D_HPP
