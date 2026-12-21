#ifndef ICU4X_CompactDecimalFormatterOptionsV1_HPP
#define ICU4X_CompactDecimalFormatterOptionsV1_HPP

#include "CompactDecimalFormatterOptionsV1.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "DecimalGroupingStrategy.hpp"
#include "diplomat_runtime.hpp"


namespace icu4x {
namespace capi {

} // namespace capi
} // namespace


inline icu4x::capi::CompactDecimalFormatterOptionsV1 icu4x::CompactDecimalFormatterOptionsV1::AsFFI() const {
    return icu4x::capi::CompactDecimalFormatterOptionsV1 {
        /* .grouping_strategy = */ grouping_strategy.has_value() ? (icu4x::capi::DecimalGroupingStrategy_option{ { grouping_strategy.value().AsFFI() }, true }) : (icu4x::capi::DecimalGroupingStrategy_option{ {}, false }),
    };
}

inline icu4x::CompactDecimalFormatterOptionsV1 icu4x::CompactDecimalFormatterOptionsV1::FromFFI(icu4x::capi::CompactDecimalFormatterOptionsV1 c_struct) {
    return icu4x::CompactDecimalFormatterOptionsV1 {
        /* .grouping_strategy = */ c_struct.grouping_strategy.is_ok ? std::optional(icu4x::DecimalGroupingStrategy::FromFFI(c_struct.grouping_strategy.ok)) : std::nullopt,
    };
}


#endif // ICU4X_CompactDecimalFormatterOptionsV1_HPP
