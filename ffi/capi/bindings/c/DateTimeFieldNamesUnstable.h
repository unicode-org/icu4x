#ifndef DateTimeFieldNamesUnstable_H
#define DateTimeFieldNamesUnstable_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "DataError.d.h"
#include "DataProvider.d.h"
#include "DateTimeFieldUnstable.d.h"
#include "Locale.d.h"

#include "DateTimeFieldNamesUnstable.d.h"






typedef struct icu4x_DateTimeFieldNamesUnstable_for_field_long_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_for_field_long_mv1_result;
icu4x_DateTimeFieldNamesUnstable_for_field_long_mv1_result icu4x_DateTimeFieldNamesUnstable_for_field_long_mv1(const Locale* locale, DateTimeFieldUnstable field, DiplomatWrite* write);

typedef struct icu4x_DateTimeFieldNamesUnstable_for_field_long_with_provider_mv1_result {union { DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_for_field_long_with_provider_mv1_result;
icu4x_DateTimeFieldNamesUnstable_for_field_long_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_for_field_long_with_provider_mv1(const DataProvider* provider, const Locale* locale, DateTimeFieldUnstable field, DiplomatWrite* write);

typedef struct icu4x_DateTimeFieldNamesUnstable_for_field_short_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_for_field_short_mv1_result;
icu4x_DateTimeFieldNamesUnstable_for_field_short_mv1_result icu4x_DateTimeFieldNamesUnstable_for_field_short_mv1(const Locale* locale, DateTimeFieldUnstable field, DiplomatWrite* write);

typedef struct icu4x_DateTimeFieldNamesUnstable_for_field_short_with_provider_mv1_result {union { DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_for_field_short_with_provider_mv1_result;
icu4x_DateTimeFieldNamesUnstable_for_field_short_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_for_field_short_with_provider_mv1(const DataProvider* provider, const Locale* locale, DateTimeFieldUnstable field, DiplomatWrite* write);

typedef struct icu4x_DateTimeFieldNamesUnstable_for_field_narrow_mv1_result { bool is_ok;} icu4x_DateTimeFieldNamesUnstable_for_field_narrow_mv1_result;
icu4x_DateTimeFieldNamesUnstable_for_field_narrow_mv1_result icu4x_DateTimeFieldNamesUnstable_for_field_narrow_mv1(const Locale* locale, DateTimeFieldUnstable field, DiplomatWrite* write);

typedef struct icu4x_DateTimeFieldNamesUnstable_for_field_narrow_with_provider_mv1_result {union { DataError err;}; bool is_ok;} icu4x_DateTimeFieldNamesUnstable_for_field_narrow_with_provider_mv1_result;
icu4x_DateTimeFieldNamesUnstable_for_field_narrow_with_provider_mv1_result icu4x_DateTimeFieldNamesUnstable_for_field_narrow_with_provider_mv1(const DataProvider* provider, const Locale* locale, DateTimeFieldUnstable field, DiplomatWrite* write);

void icu4x_DateTimeFieldNamesUnstable_destroy_mv1(DateTimeFieldNamesUnstable* self);





#endif // DateTimeFieldNamesUnstable_H
