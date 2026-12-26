#ifndef CurrencySign_D_H
#define CurrencySign_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"





typedef enum CurrencySign {
  CurrencySign_Standard = 0,
  CurrencySign_Accounting = 1,
} CurrencySign;

typedef struct CurrencySign_option {union { CurrencySign ok; }; bool is_ok; } CurrencySign_option;



#endif // CurrencySign_D_H
