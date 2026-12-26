#ifndef ICU4X_PercentFormatterOptionsV1_D_HPP
#define ICU4X_PercentFormatterOptionsV1_D_HPP

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "DecimalGroupingStrategy.d.hpp"
#include "PercentDisplay.d.hpp"
#include "diplomat_runtime.hpp"
namespace icu4x {
class DecimalGroupingStrategy;
class PercentDisplay;
} // namespace icu4x



namespace icu4x {
namespace capi {
    struct PercentFormatterOptionsV1 {
      icu4x::capi::PercentDisplay_option display;
      icu4x::capi::DecimalGroupingStrategy_option grouping_strategy;
    };

    typedef struct PercentFormatterOptionsV1_option {union { PercentFormatterOptionsV1 ok; }; bool is_ok; } PercentFormatterOptionsV1_option;
} // namespace capi
} // namespace


namespace icu4x {
/**
 * A bag of options defining how percentages will be formatted by {@link PercentFormatter}.
 *
 * See the [Rust documentation for `PercentFormatterOptions`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/options/struct.PercentFormatterOptions.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
struct PercentFormatterOptionsV1 {
    std::optional<icu4x::PercentDisplay> display;
    std::optional<icu4x::DecimalGroupingStrategy> grouping_strategy;

    inline icu4x::capi::PercentFormatterOptionsV1 AsFFI() const;
    inline static icu4x::PercentFormatterOptionsV1 FromFFI(icu4x::capi::PercentFormatterOptionsV1 c_struct);
};

} // namespace
#endif // ICU4X_PercentFormatterOptionsV1_D_HPP
