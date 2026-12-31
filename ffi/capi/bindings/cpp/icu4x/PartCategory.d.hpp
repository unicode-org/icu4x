#ifndef ICU4X_PartCategory_D_HPP
#define ICU4X_PartCategory_D_HPP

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
namespace capi {
    enum PartCategory {
      PartCategory_Unknown = 0,
      PartCategory_Writeable = 1,
      PartCategory_List = 2,
      PartCategory_DecimalDigits = 3,
      PartCategory_DecimalSymbols = 4,
      PartCategory_Datetime = 5,
      PartCategory_DatetimeRange = 6,
      PartCategory_Relativetime = 7,
      PartCategory_Duration = 8,
      PartCategory_Percent = 9,
      PartCategory_DecimalCompact = 10,
    };

    typedef struct PartCategory_option {union { PartCategory ok; }; bool is_ok; } PartCategory_option;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * The category of a {@link PartKind}, corresponding to {@link writeable::Part::category}.
 *
 * Discriminants match the high bits (`kind >> 8`) of the corresponding {@link PartKind} values.
 *
 * See the [Rust documentation for `category`](https://docs.rs/writeable/0.6.4/writeable/struct.Part.html#structfield.category) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class PartCategory {
public:
    enum Value {
        /**
         * An unknown part category.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Unknown = 0,
        /**
         * The `"writeable"` category (used for {@link PartKind::WriteableError}).
         *
         * Additional information: [1](https://docs.rs/writeable/0.6.4/writeable/struct.Part.html#associatedconstant.ERROR)
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Writeable = 1,
        /**
         * The `"list"` category (`icu_list::parts`).
         *
         * See the [Rust documentation for `parts`](https://docs.rs/icu/2.4.0/icu/list/parts/index.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        List = 2,
        /**
         * The `"decimalDigits"` category (`icu_decimal::parts`; split from `"decimal"` in FFI early,
         * see <https://github.com/unicode-org/icu4x/issues/8811>).
         *
         * See the [Rust documentation for `parts`](https://docs.rs/icu/2.4.0/icu/decimal/parts/index.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalDigits = 3,
        /**
         * The `"decimalSymbols"` category (`icu_decimal::parts`; split from `"decimal"` in FFI early,
         * see <https://github.com/unicode-org/icu4x/issues/8811>).
         *
         * See the [Rust documentation for `parts`](https://docs.rs/icu/2.4.0/icu/decimal/parts/index.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalSymbols = 4,
        /**
         * The `"datetime"` category (`icu_datetime::parts`).
         *
         * See the [Rust documentation for `parts`](https://docs.rs/icu/2.4.0/icu/datetime/parts/index.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Datetime = 5,
        /**
         * The `"datetimeRange"` category (`icu_datetime::parts`).
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DatetimeRange = 6,
        /**
         * The `"datetimeRelative"` category (`icu_experimental::relativetime::parts`).
         *
         * See the [Rust documentation for `parts`](https://docs.rs/icu/2.4.0/icu/experimental/relativetime/parts/index.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Relativetime = 7,
        /**
         * The `"duration"` category (`icu_experimental::duration::parts`).
         *
         * See the [Rust documentation for `parts`](https://docs.rs/icu/2.4.0/icu/experimental/duration/parts/index.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Duration = 8,
        /**
         * The `"percent"` category (`icu_experimental::dimension::percent::parts`).
         *
         * See the [Rust documentation for `parts`](https://docs.rs/icu/2.4.0/icu/experimental/dimension/percent/format/parts/index.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        Percent = 9,
        /**
         * The `"decimalCompact"` category (`icu_decimal::parts`).
         *
         * See the [Rust documentation for `parts`](https://docs.rs/icu/2.4.0/icu/decimal/parts/index.html) for more information.
         *
         * 🚧 This API is unstable and may experience breaking changes outside major releases.
         */
        DecimalCompact = 10,
    };

    PartCategory(): value(Value::Unknown) {}

    // Implicit conversions between enum and ::Value
    constexpr PartCategory(Value v) : value(v) {}
    constexpr operator Value() const { return value; }
    // Prevent usage as boolean value
    explicit operator bool() const = delete;

  /**
   * Returns the string name of this {@link PartCategory}, corresponding to
   * {@link writeable::Part::category} (for example `"list"`, `"decimalDigits"`, `"datetime"`).
   *
   * Returns `None` for {@link PartCategory::Unknown} or if the corresponding component feature
   * is not enabled in this build.
   *
   * See the [Rust documentation for `category`](https://docs.rs/writeable/0.6.4/writeable/struct.Part.html#structfield.category) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline std::optional<std::string_view> as_str() const;

    inline icu4x::capi::PartCategory AsFFI() const;
    inline static icu4x::PartCategory FromFFI(icu4x::capi::PartCategory c_enum);
private:
    Value value;
};

} // namespace
#endif // ICU4X_PartCategory_D_HPP
