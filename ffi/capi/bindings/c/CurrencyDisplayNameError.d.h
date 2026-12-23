#ifndef CurrencyDisplayNameError_D_H
#define CurrencyDisplayNameError_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"





typedef enum CurrencyDisplayNameError {
  CurrencyDisplayNameError_Unknown = 0,
  CurrencyDisplayNameError_InvalidCurrencyCode = 2049,
  CurrencyDisplayNameError_DataMarkerNotFound = 1,
  CurrencyDisplayNameError_DataIdentifierNotFound = 2,
  CurrencyDisplayNameError_DataInvalidRequest = 3,
  CurrencyDisplayNameError_DataInconsistentData = 4,
  CurrencyDisplayNameError_DataDowncast = 5,
  CurrencyDisplayNameError_DataDeserialize = 6,
  CurrencyDisplayNameError_DataCustom = 7,
  CurrencyDisplayNameError_DataIo = 8,
} CurrencyDisplayNameError;

typedef struct CurrencyDisplayNameError_option {union { CurrencyDisplayNameError ok; }; bool is_ok; } CurrencyDisplayNameError_option;



#endif // CurrencyDisplayNameError_D_H
