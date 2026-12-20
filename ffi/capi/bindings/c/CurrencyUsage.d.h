#ifndef CurrencyUsage_D_H
#define CurrencyUsage_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"





typedef enum CurrencyUsage {
  CurrencyUsage_Standard = 0,
  CurrencyUsage_Accounting = 1,
} CurrencyUsage;

typedef struct CurrencyUsage_option {union { CurrencyUsage ok; }; bool is_ok; } CurrencyUsage_option;



#endif // CurrencyUsage_D_H
