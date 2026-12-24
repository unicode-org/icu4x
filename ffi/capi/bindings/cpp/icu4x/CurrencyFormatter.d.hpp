#ifndef ICU4X_CurrencyFormatter_D_HPP
#define ICU4X_CurrencyFormatter_D_HPP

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
namespace capi { struct CurrencyFormatter; }
class CurrencyFormatter;
namespace capi { struct DataProvider; }
class DataProvider;
namespace capi { struct Decimal; }
class Decimal;
namespace capi { struct Locale; }
class Locale;
struct CurrencyFormatterOptionsV1;
class CurrencyFormatterError;
} // namespace icu4x



namespace icu4x {
namespace capi {
    struct CurrencyFormatter;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * An ICU4X `CurrencyFormatter` object capable of formatting a {@link Decimal} as a
 * locale-sensitive monetary amount (either standard decimal or compact).
 *
 * See the [Rust documentation for `CurrencyFormatter`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CurrencyFormatter {
public:

  /**
   * Creates a new {@link CurrencyFormatter} for standard decimal formatting with short currency symbols from compiled locale data.
   *
   * See the [Rust documentation for `try_new_symbol`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_symbol) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_symbol_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for standard decimal formatting with short currency symbols using a particular data source.
   *
   * See the [Rust documentation for `try_new_symbol`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_symbol) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_symbol_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for standard decimal formatting with narrow currency symbols from compiled locale data.
   *
   * See the [Rust documentation for `try_new_symbol_narrow`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_symbol_narrow) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_symbol_narrow_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for standard decimal formatting with narrow currency symbols using a particular data source.
   *
   * See the [Rust documentation for `try_new_symbol_narrow`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_symbol_narrow) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_symbol_narrow_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for standard decimal formatting using the 3-letter ISO currency code from compiled locale data.
   *
   * See the [Rust documentation for `try_new_code`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_code) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_code_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for standard decimal formatting using the 3-letter ISO currency code using a particular data source.
   *
   * See the [Rust documentation for `try_new_code`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_code) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_code_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for standard decimal formatting with full currency display names from compiled locale data.
   *
   * See the [Rust documentation for `try_new_name`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_name) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_name(const icu4x::Locale& locale, std::string_view currency_code);

  /**
   * Creates a new {@link CurrencyFormatter} for standard decimal formatting with full currency display names using a particular data source.
   *
   * See the [Rust documentation for `try_new_name`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_name) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_name_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code);

  /**
   * Creates a new {@link CurrencyFormatter} for standard decimal formatting without a currency symbol, code, or name from compiled locale data.
   *
   * See the [Rust documentation for `try_new_no_currency`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_no_currency) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_no_currency_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for standard decimal formatting without a currency symbol, code, or name using a particular data source.
   *
   * See the [Rust documentation for `try_new_no_currency`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_no_currency) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_no_currency_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for compact short formatting with short currency symbols from compiled locale data.
   *
   * See the [Rust documentation for `try_new_compact_symbol`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_symbol) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_symbol_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for compact short formatting with short currency symbols using a particular data source.
   *
   * See the [Rust documentation for `try_new_compact_symbol`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_symbol) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_symbol_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for compact short formatting with narrow currency symbols from compiled locale data.
   *
   * See the [Rust documentation for `try_new_compact_symbol_narrow`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_symbol_narrow) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_symbol_narrow_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for compact short formatting with narrow currency symbols using a particular data source.
   *
   * See the [Rust documentation for `try_new_compact_symbol_narrow`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_symbol_narrow) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_symbol_narrow_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for compact short formatting using the 3-letter ISO currency code from compiled locale data.
   *
   * See the [Rust documentation for `try_new_compact_code`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_code) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_code_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for compact short formatting using the 3-letter ISO currency code using a particular data source.
   *
   * See the [Rust documentation for `try_new_compact_code`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_code) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_code_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for compact short formatting with full currency display names from compiled locale data.
   *
   * See the [Rust documentation for `try_new_compact_name`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_name) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_name(const icu4x::Locale& locale, std::string_view currency_code);

  /**
   * Creates a new {@link CurrencyFormatter} for compact short formatting with full currency display names using a particular data source.
   *
   * See the [Rust documentation for `try_new_compact_name`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_name) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_name_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code);

  /**
   * Creates a new {@link CurrencyFormatter} for compact long formatting with short currency symbols from compiled locale data.
   *
   * See the [Rust documentation for `try_new_compact_long_symbol`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_symbol) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_long_symbol_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for compact long formatting with short currency symbols using a particular data source.
   *
   * See the [Rust documentation for `try_new_compact_long_symbol`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_symbol) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_long_symbol_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for compact long formatting with narrow currency symbols from compiled locale data.
   *
   * See the [Rust documentation for `try_new_compact_long_symbol_narrow`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_symbol_narrow) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_long_symbol_narrow_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for compact long formatting with narrow currency symbols using a particular data source.
   *
   * See the [Rust documentation for `try_new_compact_long_symbol_narrow`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_symbol_narrow) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_long_symbol_narrow_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for compact long formatting using the 3-letter ISO currency code from compiled locale data.
   *
   * See the [Rust documentation for `try_new_compact_long_code`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_code) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_long_code_v1(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for compact long formatting using the 3-letter ISO currency code using a particular data source.
   *
   * See the [Rust documentation for `try_new_compact_long_code`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_code) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_long_code_v1_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyFormatterOptionsV1 options);

  /**
   * Creates a new {@link CurrencyFormatter} for compact long formatting with full currency display names from compiled locale data.
   *
   * See the [Rust documentation for `try_new_compact_long_name`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_name) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_long_name(const icu4x::Locale& locale, std::string_view currency_code);

  /**
   * Creates a new {@link CurrencyFormatter} for compact long formatting with full currency display names using a particular data source.
   *
   * See the [Rust documentation for `try_new_compact_long_name`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.try_new_compact_long_name) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::unique_ptr<icu4x::CurrencyFormatter>, icu4x::CurrencyFormatterError> create_compact_long_name_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code);

  /**
   * Formats a {@link Decimal} monetary amount to a string.
   *
   * See the [Rust documentation for `format_fixed_decimal`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/formatter/struct.CurrencyFormatter.html#method.format_fixed_decimal) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline std::string format(const icu4x::Decimal& value) const;
  template<typename W>
  inline void format_write(const icu4x::Decimal& value, W& writeable_output) const;

    inline const icu4x::capi::CurrencyFormatter* AsFFI() const;
    inline icu4x::capi::CurrencyFormatter* AsFFI();
    inline static const icu4x::CurrencyFormatter* FromFFI(const icu4x::capi::CurrencyFormatter* ptr);
    inline static icu4x::CurrencyFormatter* FromFFI(icu4x::capi::CurrencyFormatter* ptr);
    inline static void operator delete(void* ptr);
private:
    CurrencyFormatter() = delete;
    CurrencyFormatter(const icu4x::CurrencyFormatter&) = delete;
    CurrencyFormatter(icu4x::CurrencyFormatter&&) noexcept = delete;
    CurrencyFormatter operator=(const icu4x::CurrencyFormatter&) = delete;
    CurrencyFormatter operator=(icu4x::CurrencyFormatter&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // ICU4X_CurrencyFormatter_D_HPP
