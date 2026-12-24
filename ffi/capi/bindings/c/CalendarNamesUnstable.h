#ifndef CalendarNamesUnstable_H
#define CalendarNamesUnstable_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "DataError.d.h"
#include "DataProvider.d.h"
#include "Locale.d.h"

#include "CalendarNamesUnstable.d.h"






typedef struct icu4x_CalendarNamesUnstable_for_calendar_mv1_result { bool is_ok;} icu4x_CalendarNamesUnstable_for_calendar_mv1_result;
icu4x_CalendarNamesUnstable_for_calendar_mv1_result icu4x_CalendarNamesUnstable_for_calendar_mv1(const Locale* locale, DiplomatStringView calendar, DiplomatWrite* write);

typedef struct icu4x_CalendarNamesUnstable_for_calendar_with_provider_mv1_result {union { DataError err;}; bool is_ok;} icu4x_CalendarNamesUnstable_for_calendar_with_provider_mv1_result;
icu4x_CalendarNamesUnstable_for_calendar_with_provider_mv1_result icu4x_CalendarNamesUnstable_for_calendar_with_provider_mv1(const DataProvider* provider, const Locale* locale, DiplomatStringView calendar, DiplomatWrite* write);

void icu4x_CalendarNamesUnstable_destroy_mv1(CalendarNamesUnstable* self);





#endif // CalendarNamesUnstable_H
