#ifndef CurrencyFormatterOptionsV1_D_H
#define CurrencyFormatterOptionsV1_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "CurrencySign.d.h"
#include "CurrencyUsage.d.h"




typedef struct CurrencyFormatterOptionsV1 {
  CurrencySign_option sign;
  CurrencyUsage_option usage;
} CurrencyFormatterOptionsV1;

typedef struct CurrencyFormatterOptionsV1_option {union { CurrencyFormatterOptionsV1 ok; }; bool is_ok; } CurrencyFormatterOptionsV1_option;



#endif // CurrencyFormatterOptionsV1_D_H
