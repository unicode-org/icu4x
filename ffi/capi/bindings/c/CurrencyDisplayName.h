#ifndef CurrencyDisplayName_H
#define CurrencyDisplayName_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "CurrencyDisplayNameError.d.h"
#include "CurrencyDisplayNameFallback.d.h"
#include "DataProvider.d.h"
#include "Locale.d.h"

#include "CurrencyDisplayName.d.h"






typedef struct icu4x_CurrencyDisplayName_for_code_mv1_result {union { CurrencyDisplayNameError err;}; bool is_ok;} icu4x_CurrencyDisplayName_for_code_mv1_result;
icu4x_CurrencyDisplayName_for_code_mv1_result icu4x_CurrencyDisplayName_for_code_mv1(const Locale* locale, DiplomatStringView currency_code, CurrencyDisplayNameFallback fallback, DiplomatWrite* write);

typedef struct icu4x_CurrencyDisplayName_for_code_with_provider_mv1_result {union { CurrencyDisplayNameError err;}; bool is_ok;} icu4x_CurrencyDisplayName_for_code_with_provider_mv1_result;
icu4x_CurrencyDisplayName_for_code_with_provider_mv1_result icu4x_CurrencyDisplayName_for_code_with_provider_mv1(const DataProvider* provider, const Locale* locale, DiplomatStringView currency_code, CurrencyDisplayNameFallback fallback, DiplomatWrite* write);

void icu4x_CurrencyDisplayName_destroy_mv1(CurrencyDisplayName* self);





#endif // CurrencyDisplayName_H
