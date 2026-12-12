#ifndef PartKind_H
#define PartKind_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "PartCategory.d.h"

#include "PartKind.d.h"






PartCategory icu4x_PartKind_category_mv1(PartKind self);

typedef struct icu4x_PartKind_as_str_mv1_result {union {DiplomatStringView ok; }; bool is_ok;} icu4x_PartKind_as_str_mv1_result;
icu4x_PartKind_as_str_mv1_result icu4x_PartKind_as_str_mv1(PartKind self);





#endif // PartKind_H
