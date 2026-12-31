#ifndef ICU4X_DateTimeFieldNamesUnstable_HPP
#define ICU4X_DateTimeFieldNamesUnstable_HPP

#include "DateTimeFieldNamesUnstable.d.hpp"

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <memory>
#include <functional>
#include <optional>
#include <cstdlib>
#include "DataError.hpp"
#include "DataProvider.hpp"
#include "Locale.hpp"
#include "diplomat_runtime.hpp"


namespace icu4x {
namespace capi {
    extern "C" {

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_era_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_era_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_era_mv1_result icu4x_DateTimeFieldNamesUnstable_long_era_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_era_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_era_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_era_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_long_era_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_year_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_year_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_year_mv1_result icu4x_DateTimeFieldNamesUnstable_long_year_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_year_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_year_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_year_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_long_year_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_quarter_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_quarter_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_quarter_mv1_result icu4x_DateTimeFieldNamesUnstable_long_quarter_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_quarter_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_quarter_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_quarter_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_long_quarter_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_month_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_month_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_month_mv1_result icu4x_DateTimeFieldNamesUnstable_long_month_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_month_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_month_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_month_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_long_month_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_week_of_year_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_week_of_year_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_week_of_year_mv1_result icu4x_DateTimeFieldNamesUnstable_long_week_of_year_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_week_of_year_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_week_of_year_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_week_of_year_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_long_week_of_year_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_weekday_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_weekday_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_weekday_mv1_result icu4x_DateTimeFieldNamesUnstable_long_weekday_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_weekday_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_weekday_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_weekday_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_long_weekday_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_day_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_day_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_day_mv1_result icu4x_DateTimeFieldNamesUnstable_long_day_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_day_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_day_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_day_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_long_day_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_day_period_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_day_period_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_day_period_mv1_result icu4x_DateTimeFieldNamesUnstable_long_day_period_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_day_period_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_day_period_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_day_period_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_long_day_period_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_hour_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_hour_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_hour_mv1_result icu4x_DateTimeFieldNamesUnstable_long_hour_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_hour_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_hour_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_hour_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_long_hour_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_minute_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_minute_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_minute_mv1_result icu4x_DateTimeFieldNamesUnstable_long_minute_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_minute_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_minute_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_minute_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_long_minute_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_second_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_second_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_second_mv1_result icu4x_DateTimeFieldNamesUnstable_long_second_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_second_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_second_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_second_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_long_second_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_mv1_result icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_era_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_era_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_era_mv1_result icu4x_DateTimeFieldNamesUnstable_short_era_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_era_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_era_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_era_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_short_era_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_year_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_year_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_year_mv1_result icu4x_DateTimeFieldNamesUnstable_short_year_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_year_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_year_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_year_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_short_year_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_quarter_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_quarter_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_quarter_mv1_result icu4x_DateTimeFieldNamesUnstable_short_quarter_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_quarter_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_quarter_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_quarter_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_short_quarter_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_month_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_month_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_month_mv1_result icu4x_DateTimeFieldNamesUnstable_short_month_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_month_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_month_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_month_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_short_month_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_week_of_year_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_week_of_year_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_week_of_year_mv1_result icu4x_DateTimeFieldNamesUnstable_short_week_of_year_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_week_of_year_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_week_of_year_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_week_of_year_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_short_week_of_year_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_weekday_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_weekday_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_weekday_mv1_result icu4x_DateTimeFieldNamesUnstable_short_weekday_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_weekday_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_weekday_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_weekday_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_short_weekday_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_day_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_day_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_day_mv1_result icu4x_DateTimeFieldNamesUnstable_short_day_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_day_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_day_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_day_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_short_day_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_day_period_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_day_period_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_day_period_mv1_result icu4x_DateTimeFieldNamesUnstable_short_day_period_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_day_period_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_day_period_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_day_period_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_short_day_period_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_hour_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_hour_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_hour_mv1_result icu4x_DateTimeFieldNamesUnstable_short_hour_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_hour_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_hour_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_hour_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_short_hour_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_minute_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_minute_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_minute_mv1_result icu4x_DateTimeFieldNamesUnstable_short_minute_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_minute_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_minute_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_minute_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_short_minute_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_second_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_second_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_second_mv1_result icu4x_DateTimeFieldNamesUnstable_short_second_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_second_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_second_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_second_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_short_second_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_mv1_result icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_era_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_era_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_era_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_era_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_era_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_era_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_era_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_era_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_year_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_year_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_year_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_year_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_year_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_year_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_year_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_year_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_quarter_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_quarter_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_quarter_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_quarter_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_quarter_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_quarter_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_quarter_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_quarter_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_month_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_month_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_month_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_month_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_month_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_month_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_month_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_month_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_weekday_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_weekday_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_weekday_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_weekday_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_weekday_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_weekday_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_weekday_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_weekday_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_day_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_day_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_day_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_day_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_day_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_day_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_day_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_day_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_day_period_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_day_period_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_day_period_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_day_period_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_day_period_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_day_period_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_day_period_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_day_period_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_hour_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_hour_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_hour_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_hour_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_hour_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_hour_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_hour_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_hour_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_minute_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_minute_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_minute_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_minute_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_minute_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_minute_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_minute_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_minute_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_second_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_second_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_second_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_second_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_second_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_second_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_second_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_second_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_mv1(const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    typedef struct icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_with_provider_mv1_result {union { icu4x::capi::DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_with_provider_mv1_result;
    icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_with_provider_mv1(const icu4x::capi::DataProvider* provider, const icu4x::capi::Locale* locale, icu4x::diplomat::capi::DiplomatWrite* write);

    void icu4x_DateTimeFieldNamesUnstable_destroy_mv1(DateTimeFieldNamesUnstable* self);

    } // extern "C"
} // namespace capi
} // namespace

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::long_era(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_era_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::long_era_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_era_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_era_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_era_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_era_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_era_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::long_year(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_year_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::long_year_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_year_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_year_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_year_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_year_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_year_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::long_quarter(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_quarter_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::long_quarter_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_quarter_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_quarter_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_quarter_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_quarter_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_quarter_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::long_month(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_month_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::long_month_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_month_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_month_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_month_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_month_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_month_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::long_week_of_year(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_week_of_year_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::long_week_of_year_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_week_of_year_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_week_of_year_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_week_of_year_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_week_of_year_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_week_of_year_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::long_weekday(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_weekday_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::long_weekday_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_weekday_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_weekday_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_weekday_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_weekday_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_weekday_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::long_day(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_day_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::long_day_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_day_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_day_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_day_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_day_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_day_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::long_day_period(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_day_period_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::long_day_period_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_day_period_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_day_period_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_day_period_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_day_period_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_day_period_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::long_hour(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_hour_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::long_hour_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_hour_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_hour_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_hour_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_hour_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_hour_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::long_minute(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_minute_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::long_minute_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_minute_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_minute_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_minute_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_minute_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_minute_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::long_second(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_second_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::long_second_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_second_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_second_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_second_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_second_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_second_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::long_time_zone_name(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::long_time_zone_name_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_time_zone_name_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::long_time_zone_name_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_long_time_zone_name_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::short_era(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_era_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::short_era_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_era_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_era_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_era_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_era_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_era_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::short_year(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_year_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::short_year_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_year_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_year_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_year_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_year_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_year_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::short_quarter(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_quarter_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::short_quarter_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_quarter_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_quarter_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_quarter_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_quarter_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_quarter_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::short_month(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_month_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::short_month_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_month_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_month_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_month_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_month_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_month_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::short_week_of_year(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_week_of_year_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::short_week_of_year_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_week_of_year_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_week_of_year_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_week_of_year_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_week_of_year_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_week_of_year_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::short_weekday(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_weekday_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::short_weekday_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_weekday_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_weekday_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_weekday_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_weekday_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_weekday_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::short_day(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_day_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::short_day_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_day_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_day_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_day_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_day_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_day_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::short_day_period(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_day_period_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::short_day_period_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_day_period_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_day_period_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_day_period_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_day_period_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_day_period_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::short_hour(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_hour_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::short_hour_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_hour_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_hour_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_hour_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_hour_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_hour_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::short_minute(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_minute_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::short_minute_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_minute_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_minute_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_minute_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_minute_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_minute_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::short_second(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_second_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::short_second_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_second_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_second_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_second_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_second_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_second_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::short_time_zone_name(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::short_time_zone_name_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_time_zone_name_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::short_time_zone_name_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_short_time_zone_name_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::narrow_era(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_era_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::narrow_era_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_era_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_era_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_era_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_era_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_era_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::narrow_year(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_year_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::narrow_year_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_year_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_year_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_year_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_year_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_year_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::narrow_quarter(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_quarter_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::narrow_quarter_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_quarter_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_quarter_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_quarter_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_quarter_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_quarter_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::narrow_month(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_month_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::narrow_month_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_month_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_month_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_month_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_month_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_month_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::narrow_week_of_year(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::narrow_week_of_year_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_week_of_year_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_week_of_year_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_week_of_year_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::narrow_weekday(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_weekday_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::narrow_weekday_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_weekday_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_weekday_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_weekday_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_weekday_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_weekday_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::narrow_day(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_day_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::narrow_day_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_day_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_day_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_day_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_day_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_day_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::narrow_day_period(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_day_period_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::narrow_day_period_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_day_period_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_day_period_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_day_period_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_day_period_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_day_period_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::narrow_hour(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_hour_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::narrow_hour_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_hour_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_hour_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_hour_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_hour_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_hour_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::narrow_minute(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_minute_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::narrow_minute_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_minute_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_minute_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_minute_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_minute_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_minute_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::narrow_second(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_second_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::narrow_second_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_second_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_second_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_second_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_second_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_second_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline std::optional<std::string> icu4x::DateTimeFieldNamesUnstable::narrow_time_zone_name(const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::string>(std::move(output)) : std::nullopt;
}
template<typename W>
inline std::optional<std::monostate> icu4x::DateTimeFieldNamesUnstable::narrow_time_zone_name_write(const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_mv1(locale.AsFFI(),
        &write);
    return result.is_ok ? std::optional<std::monostate>() : std::nullopt;
}

inline icu4x::diplomat::result<std::string, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_time_zone_name_with_provider(const icu4x::DataProvider& provider, const icu4x::Locale& locale) {
    std::string output;
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteFromString(output);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Ok<std::string>(std::move(output))) : icu4x::diplomat::result<std::string, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}
template<typename W>
inline icu4x::diplomat::result<std::monostate, icu4x::DataError> icu4x::DateTimeFieldNamesUnstable::narrow_time_zone_name_with_provider_write(const icu4x::DataProvider& provider, const icu4x::Locale& locale, W& writeable) {
    icu4x::diplomat::capi::DiplomatWrite write = icu4x::diplomat::WriteTrait<W>::Construct(writeable);
    auto result = icu4x::capi::icu4x_DateTimeFieldNamesUnstable_narrow_time_zone_name_with_provider_mv1(provider.AsFFI(),
        locale.AsFFI(),
        &write);
    return result.is_ok ? icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Ok<std::monostate>()) : icu4x::diplomat::result<std::monostate, icu4x::DataError>(icu4x::diplomat::Err<icu4x::DataError>(icu4x::DataError::FromFFI(result.err)));
}

inline const icu4x::capi::DateTimeFieldNamesUnstable* icu4x::DateTimeFieldNamesUnstable::AsFFI() const {
    return reinterpret_cast<const icu4x::capi::DateTimeFieldNamesUnstable*>(this);
}

inline icu4x::capi::DateTimeFieldNamesUnstable* icu4x::DateTimeFieldNamesUnstable::AsFFI() {
    return reinterpret_cast<icu4x::capi::DateTimeFieldNamesUnstable*>(this);
}

inline const icu4x::DateTimeFieldNamesUnstable* icu4x::DateTimeFieldNamesUnstable::FromFFI(const icu4x::capi::DateTimeFieldNamesUnstable* ptr) {
    return reinterpret_cast<const icu4x::DateTimeFieldNamesUnstable*>(ptr);
}

inline icu4x::DateTimeFieldNamesUnstable* icu4x::DateTimeFieldNamesUnstable::FromFFI(icu4x::capi::DateTimeFieldNamesUnstable* ptr) {
    return reinterpret_cast<icu4x::DateTimeFieldNamesUnstable*>(ptr);
}

inline void icu4x::DateTimeFieldNamesUnstable::operator delete(void* ptr) {
    icu4x::capi::icu4x_DateTimeFieldNamesUnstable_destroy_mv1(reinterpret_cast<icu4x::capi::DateTimeFieldNamesUnstable*>(ptr));
}


#endif // ICU4X_DateTimeFieldNamesUnstable_HPP
