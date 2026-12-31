#ifndef ICU4X_DateTimeFieldNamesUnstable_D_HPP
#define ICU4X_DateTimeFieldNamesUnstable_D_HPP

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
    struct DateTimeFieldNamesUnstable;
} // namespace capi
} // namespace

namespace icu4x {
/**
 * An ICU4X object for looking up localized date and time field display names.
 *
 * See the [Rust documentation for `DateTimeFieldDisplayName`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html) for more information.
 *
 * 🚧 This API is unstable and may experience breaking changes outside major releases.
 */
class DateTimeFieldNamesUnstable {
public:

  /**
   * Looks up the long localized display name for the era field using compiled data.
   *
   * See the [Rust documentation for `try_new_long_era`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_era) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> long_era(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> long_era_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the era field using a data provider.
   *
   * See the [Rust documentation for `try_new_long_era`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_era) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> long_era_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> long_era_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the year field using compiled data.
   *
   * See the [Rust documentation for `try_new_long_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_year) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> long_year(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> long_year_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the year field using a data provider.
   *
   * See the [Rust documentation for `try_new_long_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_year) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> long_year_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> long_year_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the quarter field using compiled data.
   *
   * See the [Rust documentation for `try_new_long_quarter`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_quarter) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> long_quarter(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> long_quarter_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the quarter field using a data provider.
   *
   * See the [Rust documentation for `try_new_long_quarter`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_quarter) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> long_quarter_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> long_quarter_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the month field using compiled data.
   *
   * See the [Rust documentation for `try_new_long_month`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_month) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> long_month(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> long_month_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the month field using a data provider.
   *
   * See the [Rust documentation for `try_new_long_month`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_month) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> long_month_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> long_month_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the week of year field using compiled data.
   *
   * See the [Rust documentation for `try_new_long_week_of_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_week_of_year) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> long_week_of_year(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> long_week_of_year_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the week of year field using a data provider.
   *
   * See the [Rust documentation for `try_new_long_week_of_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_week_of_year) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> long_week_of_year_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> long_week_of_year_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the weekday field using compiled data.
   *
   * See the [Rust documentation for `try_new_long_weekday`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_weekday) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> long_weekday(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> long_weekday_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the weekday field using a data provider.
   *
   * See the [Rust documentation for `try_new_long_weekday`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_weekday) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> long_weekday_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> long_weekday_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the day field using compiled data.
   *
   * See the [Rust documentation for `try_new_long_day`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_day) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> long_day(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> long_day_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the day field using a data provider.
   *
   * See the [Rust documentation for `try_new_long_day`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_day) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> long_day_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> long_day_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the day period field using compiled data.
   *
   * See the [Rust documentation for `try_new_long_day_period`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_day_period) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> long_day_period(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> long_day_period_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the day period field using a data provider.
   *
   * See the [Rust documentation for `try_new_long_day_period`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_day_period) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> long_day_period_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> long_day_period_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the hour field using compiled data.
   *
   * See the [Rust documentation for `try_new_long_hour`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_hour) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> long_hour(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> long_hour_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the hour field using a data provider.
   *
   * See the [Rust documentation for `try_new_long_hour`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_hour) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> long_hour_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> long_hour_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the minute field using compiled data.
   *
   * See the [Rust documentation for `try_new_long_minute`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_minute) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> long_minute(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> long_minute_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the minute field using a data provider.
   *
   * See the [Rust documentation for `try_new_long_minute`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_minute) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> long_minute_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> long_minute_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the second field using compiled data.
   *
   * See the [Rust documentation for `try_new_long_second`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_second) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> long_second(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> long_second_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the second field using a data provider.
   *
   * See the [Rust documentation for `try_new_long_second`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_second) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> long_second_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> long_second_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the time zone name field using compiled data.
   *
   * See the [Rust documentation for `try_new_long_time_zone_name`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_time_zone_name) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> long_time_zone_name(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> long_time_zone_name_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the long localized display name for the time zone name field using a data provider.
   *
   * See the [Rust documentation for `try_new_long_time_zone_name`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_long_time_zone_name) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> long_time_zone_name_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> long_time_zone_name_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the era field using compiled data.
   *
   * See the [Rust documentation for `try_new_short_era`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_era) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> short_era(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> short_era_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the era field using a data provider.
   *
   * See the [Rust documentation for `try_new_short_era`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_era) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> short_era_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> short_era_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the year field using compiled data.
   *
   * See the [Rust documentation for `try_new_short_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_year) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> short_year(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> short_year_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the year field using a data provider.
   *
   * See the [Rust documentation for `try_new_short_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_year) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> short_year_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> short_year_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the quarter field using compiled data.
   *
   * See the [Rust documentation for `try_new_short_quarter`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_quarter) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> short_quarter(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> short_quarter_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the quarter field using a data provider.
   *
   * See the [Rust documentation for `try_new_short_quarter`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_quarter) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> short_quarter_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> short_quarter_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the month field using compiled data.
   *
   * See the [Rust documentation for `try_new_short_month`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_month) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> short_month(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> short_month_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the month field using a data provider.
   *
   * See the [Rust documentation for `try_new_short_month`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_month) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> short_month_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> short_month_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the week of year field using compiled data.
   *
   * See the [Rust documentation for `try_new_short_week_of_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_week_of_year) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> short_week_of_year(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> short_week_of_year_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the week of year field using a data provider.
   *
   * See the [Rust documentation for `try_new_short_week_of_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_week_of_year) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> short_week_of_year_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> short_week_of_year_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the weekday field using compiled data.
   *
   * See the [Rust documentation for `try_new_short_weekday`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_weekday) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> short_weekday(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> short_weekday_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the weekday field using a data provider.
   *
   * See the [Rust documentation for `try_new_short_weekday`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_weekday) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> short_weekday_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> short_weekday_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the day field using compiled data.
   *
   * See the [Rust documentation for `try_new_short_day`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_day) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> short_day(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> short_day_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the day field using a data provider.
   *
   * See the [Rust documentation for `try_new_short_day`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_day) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> short_day_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> short_day_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the day period field using compiled data.
   *
   * See the [Rust documentation for `try_new_short_day_period`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_day_period) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> short_day_period(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> short_day_period_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the day period field using a data provider.
   *
   * See the [Rust documentation for `try_new_short_day_period`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_day_period) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> short_day_period_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> short_day_period_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the hour field using compiled data.
   *
   * See the [Rust documentation for `try_new_short_hour`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_hour) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> short_hour(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> short_hour_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the hour field using a data provider.
   *
   * See the [Rust documentation for `try_new_short_hour`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_hour) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> short_hour_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> short_hour_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the minute field using compiled data.
   *
   * See the [Rust documentation for `try_new_short_minute`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_minute) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> short_minute(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> short_minute_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the minute field using a data provider.
   *
   * See the [Rust documentation for `try_new_short_minute`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_minute) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> short_minute_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> short_minute_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the second field using compiled data.
   *
   * See the [Rust documentation for `try_new_short_second`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_second) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> short_second(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> short_second_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the second field using a data provider.
   *
   * See the [Rust documentation for `try_new_short_second`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_second) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> short_second_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> short_second_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the time zone name field using compiled data.
   *
   * See the [Rust documentation for `try_new_short_time_zone_name`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_time_zone_name) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> short_time_zone_name(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> short_time_zone_name_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the short localized display name for the time zone name field using a data provider.
   *
   * See the [Rust documentation for `try_new_short_time_zone_name`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_short_time_zone_name) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> short_time_zone_name_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> short_time_zone_name_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the era field using compiled data.
   *
   * See the [Rust documentation for `try_new_narrow_era`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_era) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> narrow_era(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> narrow_era_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the era field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow_era`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_era) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> narrow_era_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> narrow_era_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the year field using compiled data.
   *
   * See the [Rust documentation for `try_new_narrow_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_year) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> narrow_year(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> narrow_year_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the year field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_year) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> narrow_year_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> narrow_year_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the quarter field using compiled data.
   *
   * See the [Rust documentation for `try_new_narrow_quarter`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_quarter) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> narrow_quarter(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> narrow_quarter_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the quarter field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow_quarter`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_quarter) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> narrow_quarter_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> narrow_quarter_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the month field using compiled data.
   *
   * See the [Rust documentation for `try_new_narrow_month`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_month) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> narrow_month(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> narrow_month_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the month field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow_month`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_month) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> narrow_month_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> narrow_month_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the week of year field using compiled data.
   *
   * See the [Rust documentation for `try_new_narrow_week_of_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_week_of_year) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> narrow_week_of_year(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> narrow_week_of_year_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the week of year field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow_week_of_year`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_week_of_year) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> narrow_week_of_year_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> narrow_week_of_year_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the weekday field using compiled data.
   *
   * See the [Rust documentation for `try_new_narrow_weekday`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_weekday) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> narrow_weekday(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> narrow_weekday_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the weekday field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow_weekday`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_weekday) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> narrow_weekday_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> narrow_weekday_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the day field using compiled data.
   *
   * See the [Rust documentation for `try_new_narrow_day`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_day) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> narrow_day(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> narrow_day_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the day field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow_day`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_day) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> narrow_day_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> narrow_day_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the day period field using compiled data.
   *
   * See the [Rust documentation for `try_new_narrow_day_period`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_day_period) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> narrow_day_period(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> narrow_day_period_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the day period field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow_day_period`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_day_period) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> narrow_day_period_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> narrow_day_period_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the hour field using compiled data.
   *
   * See the [Rust documentation for `try_new_narrow_hour`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_hour) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> narrow_hour(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> narrow_hour_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the hour field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow_hour`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_hour) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> narrow_hour_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> narrow_hour_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the minute field using compiled data.
   *
   * See the [Rust documentation for `try_new_narrow_minute`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_minute) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> narrow_minute(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> narrow_minute_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the minute field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow_minute`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_minute) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> narrow_minute_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> narrow_minute_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the second field using compiled data.
   *
   * See the [Rust documentation for `try_new_narrow_second`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_second) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> narrow_second(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> narrow_second_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the second field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow_second`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_second) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> narrow_second_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> narrow_second_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the time zone name field using compiled data.
   *
   * See the [Rust documentation for `try_new_narrow_time_zone_name`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_time_zone_name) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static std::optional<std::string> narrow_time_zone_name(const icu4x::Locale& locale);
  template<typename W>
  inline static std::optional<std::monostate> narrow_time_zone_name_write(const icu4x::Locale& locale, W& writeable_output);

  /**
   * Looks up the narrow localized display name for the time zone name field using a data provider.
   *
   * See the [Rust documentation for `try_new_narrow_time_zone_name`](https://docs.rs/icu/2.4.0/icu/datetime/struct.DateTimeFieldDisplayName.html#method.try_new_narrow_time_zone_name) for more information.
   *
   * 🚧 This API is unstable and may experience breaking changes outside major releases.
   */
  inline static icu4x::diplomat::result<std::string, icu4x::DataError> narrow_time_zone_name_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale);
  template<typename W>
  inline static icu4x::diplomat::result<std::monostate, icu4x::DataError> narrow_time_zone_name_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable_output);

    inline const icu4x::capi::DateTimeFieldNamesUnstable* AsFFI() const;
    inline icu4x::capi::DateTimeFieldNamesUnstable* AsFFI();
    inline static const icu4x::DateTimeFieldNamesUnstable* FromFFI(const icu4x::capi::DateTimeFieldNamesUnstable* ptr);
    inline static icu4x::DateTimeFieldNamesUnstable* FromFFI(icu4x::capi::DateTimeFieldNamesUnstable* ptr);
    inline static void operator delete(void* ptr);
private:
    DateTimeFieldNamesUnstable() = delete;
    DateTimeFieldNamesUnstable(const icu4x::DateTimeFieldNamesUnstable&) = delete;
    DateTimeFieldNamesUnstable(icu4x::DateTimeFieldNamesUnstable&&) noexcept = delete;
    DateTimeFieldNamesUnstable operator=(const icu4x::DateTimeFieldNamesUnstable&) = delete;
    DateTimeFieldNamesUnstable operator=(icu4x::DateTimeFieldNamesUnstable&&) noexcept = delete;
    static void operator delete[](void*, size_t) = delete;
};

} // namespace
#endif // ICU4X_DateTimeFieldNamesUnstable_D_HPP
