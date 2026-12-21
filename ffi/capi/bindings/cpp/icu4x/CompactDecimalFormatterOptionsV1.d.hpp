#ifndef ICU4X_CompactDecimalFormatterOptionsV1_D_HPP
#define ICU4X_CompactDecimalFormatterOptionsV1_D_HPP

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "DecimalGroupingStrategy.d.hpp"
#include "diplomat_runtime.hpp"
namespace icu4x {
class DecimalGroupingStrategy;
} // namespace icu4x



namespace icu4x {
namespace capi {
    struct CompactDecimalFormatterOptionsV1 {
      icu4x::capi::DecimalGroupingStrategy_option grouping_strategy;
    };

    typedef struct CompactDecimalFormatterOptionsV1_option {union { CompactDecimalFormatterOptionsV1 ok; }; bool is_ok; } CompactDecimalFormatterOptionsV1_option;
} // namespace capi
} // namespace


namespace icu4x {
/**
 * A bag of options defining how numbers will be formatted by {@link CompactDecimalFormatter}.
 *
 * See the [Rust documentation for `CompactDecimalFormatterOptions`](https://docs.rs/icu/2.4.0/icu/decimal/options/struct.CompactDecimalFormatterOptions.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
struct CompactDecimalFormatterOptionsV1 {
    std::optional<icu4x::DecimalGroupingStrategy> grouping_strategy;

    inline icu4x::capi::CompactDecimalFormatterOptionsV1 AsFFI() const;
    inline static icu4x::CompactDecimalFormatterOptionsV1 FromFFI(icu4x::capi::CompactDecimalFormatterOptionsV1 c_struct);
};

} // namespace
#endif // ICU4X_CompactDecimalFormatterOptionsV1_D_HPP
