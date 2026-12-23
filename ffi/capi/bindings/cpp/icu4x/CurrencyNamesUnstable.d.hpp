#ifndef ICU4X_CurrencyNamesUnstable_D_HPP
#define ICU4X_CurrencyNamesUnstable_D_HPP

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
    struct CurrencyNamesUnstable;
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
class CurrencyNamesUnstable {
public:

  /**
   * Looks up the localized display name for an ISO 4217 currency code using compiled data.
   *
   * Returns `None` if the currency code is not valid 3-letter ASCII alphabetic or if the
   * locale has no display name for the currency.
   *
   * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/display_name/struct.CurrencyDisplayName.html#method.try_new) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> for_currency(const icu4x::Locale& locale, std::string_view currency);
  template<typename W>
  inline static std::optional<std::monostate> for_currency_write(const icu4x::Locale& locale, std::string_view currency, W& writeable_output);

  /**
   * Looks up the localized display name for an ISO 4217 currency code using a particular
   * data source.
   *
   * See the [Rust documentation for `try_new`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/display_name/struct.CurrencyDisplayName.html#method.try_new) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> for_currency_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> for_currency_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, std::string_view currency, W& writeable_output);

    inline const icu4x::capi::CurrencyNamesUnstable* AsFFI() const;
    inline icu4x::capi::CurrencyNamesUnstable* AsFFI();
    inline static const icu4x::CurrencyNamesUnstable* FromFFI(const icu4x::capi::CurrencyNamesUnstable* ptr);
    inline static icu4x::CurrencyNamesUnstable* FromFFI(icu4x::capi::CurrencyNamesUnstable* ptr);
    inline static void operator delete(void* ptr);
private:
    CurrencyNamesUnstable() = delete;
    CurrencyNamesUnstable(const icu4x::CurrencyNamesUnstable&) = delete;
    CurrencyNamesUnstable(icu4x::CurrencyNamesUnstable&&) noexcept = delete;
    CurrencyNamesUnstable operator=(const icu4x::CurrencyNamesUnstable&) = delete;
    CurrencyNamesUnstable operator=(icu4x::CurrencyNamesUnstable&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // ICU4X_CurrencyNamesUnstable_D_HPP
