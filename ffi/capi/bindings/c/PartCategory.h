#ifndef PartCategory_H
#define PartCategory_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"


#include "PartCategory.d.h"






typedef struct icu4x_PartCategory_as_str_mv1_result {union {DiplomatStringView ok; }; bool is_ok;} icu4x_PartCategory_as_str_mv1_result;
icu4x_PartCategory_as_str_mv1_result icu4x_PartCategory_as_str_mv1(PartCategory self);





#endif // PartCategory_H
