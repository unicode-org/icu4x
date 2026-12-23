#ifndef CurrencyDisplayNameFallback_D_H
#define CurrencyDisplayNameFallback_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"





typedef enum CurrencyDisplayNameFallback {
  CurrencyDisplayNameFallback_Code = 0,
  CurrencyDisplayNameFallback_None = 1,
} CurrencyDisplayNameFallback;

typedef struct CurrencyDisplayNameFallback_option {union { CurrencyDisplayNameFallback ok; }; bool is_ok; } CurrencyDisplayNameFallback_option;



#endif // CurrencyDisplayNameFallback_D_H
