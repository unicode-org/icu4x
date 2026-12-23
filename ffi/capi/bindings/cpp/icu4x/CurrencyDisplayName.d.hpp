#ifndef ICU4X_CurrencyDisplayName_D_HPP
#define ICU4X_CurrencyDisplayName_D_HPP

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
class CurrencyDisplayNameError;
class CurrencyDisplayNameFallback;
} // namespace icu4x



namespace icu4x {
namespace capi {
    struct CurrencyDisplayName;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * An ICU4X object for looking up localized currency display names.
 *
 * CLDR provides a single standalone `displayName` per currency (used for ECMA-402
 * `Intl.DisplayNames` `long`, `short`, and `narrow` styles alike; symbols are handled by
 * `CurrencyFormatter`).
 *
 * See the [Rust documentation for `CurrencyDisplayName`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/display_name/struct.CurrencyDisplayName.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class CurrencyDisplayName {
public:

  /**
   * Looks up the localized display name for an ISO 4217 currency code using compiled data.
   *
   * See the [Rust documentation for `new_with_fallback`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/display_name/struct.CurrencyDisplayName.html#method.new_with_fallback) for more information.
   *
   * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/display_name/struct.CurrencyDisplayName.html#method.try_new) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::CurrencyDisplayNameError> for_code(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyDisplayNameFallback fallback);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::CurrencyDisplayNameError> for_code_write(const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyDisplayNameFallback fallback, W& writeable_output);

  /**
   * Looks up the localized display name for an ISO 4217 currency code using a particular
   * data source.
   *
   * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/display_name/struct.CurrencyDisplayName.html#method.try_new) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::CurrencyDisplayNameError> for_code_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyDisplayNameFallback fallback);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::CurrencyDisplayNameError> for_code_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency_code, icu4x::CurrencyDisplayNameFallback fallback, W& writeable_output);

    inline const icu4x::capi::CurrencyDisplayName* AsFFI() const;
    inline icu4x::capi::CurrencyDisplayName* AsFFI();
    inline static const icu4x::CurrencyDisplayName* FromFFI(const icu4x::capi::CurrencyDisplayName* ptr);
    inline static icu4x::CurrencyDisplayName* FromFFI(icu4x::capi::CurrencyDisplayName* ptr);
    inline static void operator delete(void* ptr);
private:
    CurrencyDisplayName() = delete;
    CurrencyDisplayName(const icu4x::CurrencyDisplayName&) = delete;
    CurrencyDisplayName(icu4x::CurrencyDisplayName&&) noexcept = delete;
    CurrencyDisplayName operator=(const icu4x::CurrencyDisplayName&) = delete;
    CurrencyDisplayName operator=(icu4x::CurrencyDisplayName&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // ICU4X_CurrencyDisplayName_D_HPP
