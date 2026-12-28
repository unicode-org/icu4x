#ifndef CurrencyNamesUnstable_H
#define CurrencyNamesUnstable_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "DataError.d.h"
#include "DataProvider.d.h"
#include "Locale.d.h"

#include "CurrencyNamesUnstable.d.h"






typedef struct icu4x_CurrencyNamesUnstable_for_currency_mv1_result { bool is_ok;} icu4x_CurrencyNamesUnstable_for_currency_mv1_result;
icu4x_CurrencyNamesUnstable_for_currency_mv1_result icu4x_CurrencyNamesUnstable_for_currency_mv1(const Locale* locale, DiplomatStringView currency, DiplomatWrite* write);

typedef struct icu4x_CurrencyNamesUnstable_for_currency_with_provider_mv1_result {union { DataError err;}; bool is_ok;} icu4x_CurrencyNamesUnstable_for_currency_with_provider_mv1_result;
icu4x_CurrencyNamesUnstable_for_currency_with_provider_mv1_result icu4x_CurrencyNamesUnstable_for_currency_with_provider_mv1(const DataProvider* provider, const Locale* locale, DiplomatStringView currency, DiplomatWrite* write);

void icu4x_CurrencyNamesUnstable_destroy_mv1(CurrencyNamesUnstable* self);





#endif // CurrencyNamesUnstable_H
