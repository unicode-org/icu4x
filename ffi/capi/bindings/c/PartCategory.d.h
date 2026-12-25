#ifndef PartCategory_D_H
#define PartCategory_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"





typedef enum PartCategory {
  PartCategory_Unknown = 0,
  PartCategory_Writeable = 1,
  PartCategory_List = 2,
  PartCategory_DecimalDigits = 3,
  PartCategory_DecimalSymbols = 4,
  PartCategory_Datetime = 5,
  PartCategory_DatetimeRange = 6,
  PartCategory_Relativetime = 7,
  PartCategory_Duration = 8,
  PartCategory_Percent = 9,
  PartCategory_DecimalCompact = 10,
} PartCategory;

typedef struct PartCategory_option {union { PartCategory ok; }; bool is_ok; } PartCategory_option;



#endif // PartCategory_D_H
