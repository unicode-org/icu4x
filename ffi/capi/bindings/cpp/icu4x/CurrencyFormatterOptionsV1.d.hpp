#ifndef ICU4X_CurrencyFormatterOptionsV1_D_HPP
#define ICU4X_CurrencyFormatterOptionsV1_D_HPP

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "CurrencySign.d.hpp"
#include "CurrencyUsage.d.hpp"
#include "diplomat_runtime.hpp"
namespace icu4x {
class CurrencySign;
class CurrencyUsage;
} // namespace icu4x



namespace icu4x {
namespace capi {
    struct CurrencyFormatterOptionsV1 {
      icu4x::capi::CurrencySign_option sign;
      icu4x::capi::CurrencyUsage_option usage;
    };

    typedef struct CurrencyFormatterOptionsV1_option {union { CurrencyFormatterOptionsV1 ok; }; bool is_ok; } CurrencyFormatterOptionsV1_option;
} // namespace capi
} // namespace


namespace icu4x {
/**
 * A bag of options defining how monetary amounts will be formatted by {@link CurrencyFormatter}.
 *
 * See the [Rust documentation for `CurrencyFormatterOptions`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/currency/options/struct.CurrencyFormatterOptions.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
struct CurrencyFormatterOptionsV1 {
    std::optional<icu4x::CurrencySign> sign;
    std::optional<icu4x::CurrencyUsage> usage;

    inline icu4x::capi::CurrencyFormatterOptionsV1 AsFFI() const;
    inline static icu4x::CurrencyFormatterOptionsV1 FromFFI(icu4x::capi::CurrencyFormatterOptionsV1 c_struct);
};

} // namespace
#endif // ICU4X_CurrencyFormatterOptionsV1_D_HPP
