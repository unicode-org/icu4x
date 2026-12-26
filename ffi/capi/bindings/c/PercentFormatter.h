#ifndef PercentFormatter_H
#define PercentFormatter_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "DataError.d.h"
#include "DataProvider.d.h"
#include "Decimal.d.h"
#include "Locale.d.h"
#include "Parts.d.h"
#include "PercentFormatterOptionsV1.d.h"

#include "PercentFormatter.d.h"






typedef struct icu4x_PercentFormatter_create_v1_mv1_result {union {PercentFormatter* ok; DataError err;}; bool is_ok;} icu4x_PercentFormatter_create_v1_mv1_result;
icu4x_PercentFormatter_create_v1_mv1_result icu4x_PercentFormatter_create_v1_mv1(const Locale* locale, PercentFormatterOptionsV1 options);

typedef struct icu4x_PercentFormatter_create_v1_with_provider_mv1_result {union {PercentFormatter* ok; DataError err;}; bool is_ok;} icu4x_PercentFormatter_create_v1_with_provider_mv1_result;
icu4x_PercentFormatter_create_v1_with_provider_mv1_result icu4x_PercentFormatter_create_v1_with_provider_mv1(const DataProvider* provider, const Locale* locale, PercentFormatterOptionsV1 options);

void icu4x_PercentFormatter_format_mv1(const PercentFormatter* self, const Decimal* value, DiplomatWrite* write);

void icu4x_PercentFormatter_format_to_parts_mv1(const PercentFormatter* self, const Decimal* value, Parts* parts, DiplomatWrite* write);

void icu4x_PercentFormatter_format_to_parts_utf16_mv1(const PercentFormatter* self, const Decimal* value, Parts* parts, DiplomatWrite* write);

void icu4x_PercentFormatter_destroy_mv1(PercentFormatter* self);





#endif // PercentFormatter_H
