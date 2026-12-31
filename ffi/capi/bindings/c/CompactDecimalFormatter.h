#ifndef CompactDecimalFormatter_H
#define CompactDecimalFormatter_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "CompactDecimalFormatterOptionsV1.d.h"
#include "DataError.d.h"
#include "DataProvider.d.h"
#include "Decimal.d.h"
#include "Locale.d.h"
#include "Parts.d.h"

#include "CompactDecimalFormatter.d.h"






typedef struct icu4x_CompactDecimalFormatter_create_short_v1_mv1_result {union {CompactDecimalFormatter* ok; DataError err;}; bool is_ok;} icu4x_CompactDecimalFormatter_create_short_v1_mv1_result;
icu4x_CompactDecimalFormatter_create_short_v1_mv1_result icu4x_CompactDecimalFormatter_create_short_v1_mv1(const Locale* locale, CompactDecimalFormatterOptionsV1 options);

typedef struct icu4x_CompactDecimalFormatter_create_short_v1_with_provider_mv1_result {union {CompactDecimalFormatter* ok; DataError err;}; bool is_ok;} icu4x_CompactDecimalFormatter_create_short_v1_with_provider_mv1_result;
icu4x_CompactDecimalFormatter_create_short_v1_with_provider_mv1_result icu4x_CompactDecimalFormatter_create_short_v1_with_provider_mv1(const DataProvider* provider, const Locale* locale, CompactDecimalFormatterOptionsV1 options);

typedef struct icu4x_CompactDecimalFormatter_create_long_v1_mv1_result {union {CompactDecimalFormatter* ok; DataError err;}; bool is_ok;} icu4x_CompactDecimalFormatter_create_long_v1_mv1_result;
icu4x_CompactDecimalFormatter_create_long_v1_mv1_result icu4x_CompactDecimalFormatter_create_long_v1_mv1(const Locale* locale, CompactDecimalFormatterOptionsV1 options);

typedef struct icu4x_CompactDecimalFormatter_create_long_v1_with_provider_mv1_result {union {CompactDecimalFormatter* ok; DataError err;}; bool is_ok;} icu4x_CompactDecimalFormatter_create_long_v1_with_provider_mv1_result;
icu4x_CompactDecimalFormatter_create_long_v1_with_provider_mv1_result icu4x_CompactDecimalFormatter_create_long_v1_with_provider_mv1(const DataProvider* provider, const Locale* locale, CompactDecimalFormatterOptionsV1 options);

void icu4x_CompactDecimalFormatter_format_mv1(const CompactDecimalFormatter* self, const Decimal* value, DiplomatWrite* write);

void icu4x_CompactDecimalFormatter_format_to_parts_mv1(const CompactDecimalFormatter* self, const Decimal* value, Parts* parts, DiplomatWrite* write);

void icu4x_CompactDecimalFormatter_format_to_parts_utf16_mv1(const CompactDecimalFormatter* self, const Decimal* value, Parts* parts, DiplomatWrite* write);

typedef struct icu4x_CompactDecimalFormatter_format_with_exponent_mv1_result { bool is_ok;} icu4x_CompactDecimalFormatter_format_with_exponent_mv1_result;
icu4x_CompactDecimalFormatter_format_with_exponent_mv1_result icu4x_CompactDecimalFormatter_format_with_exponent_mv1(const CompactDecimalFormatter* self, const Decimal* significand, uint8_t exponent, DiplomatWrite* write);

typedef struct icu4x_CompactDecimalFormatter_format_with_exponent_to_parts_mv1_result { bool is_ok;} icu4x_CompactDecimalFormatter_format_with_exponent_to_parts_mv1_result;
icu4x_CompactDecimalFormatter_format_with_exponent_to_parts_mv1_result icu4x_CompactDecimalFormatter_format_with_exponent_to_parts_mv1(const CompactDecimalFormatter* self, const Decimal* significand, uint8_t exponent, Parts* parts, DiplomatWrite* write);

typedef struct icu4x_CompactDecimalFormatter_format_with_exponent_to_parts_utf16_mv1_result { bool is_ok;} icu4x_CompactDecimalFormatter_format_with_exponent_to_parts_utf16_mv1_result;
icu4x_CompactDecimalFormatter_format_with_exponent_to_parts_utf16_mv1_result icu4x_CompactDecimalFormatter_format_with_exponent_to_parts_utf16_mv1(const CompactDecimalFormatter* self, const Decimal* significand, uint8_t exponent, Parts* parts, DiplomatWrite* write);

uint8_t icu4x_CompactDecimalFormatter_compact_exponent_for_magnitude_mv1(const CompactDecimalFormatter* self, int16_t magnitude);

void icu4x_CompactDecimalFormatter_destroy_mv1(CompactDecimalFormatter* self);





#endif // CompactDecimalFormatter_H
