#ifndef CurrencyFormatterError_D_H
#define CurrencyFormatterError_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"





typedef enum CurrencyFormatterError {
  CurrencyFormatterError_Unknown = 0,
  CurrencyFormatterError_InvalidCurrencyCode = 2049,
  CurrencyFormatterError_DataMarkerNotFound = 1,
  CurrencyFormatterError_DataIdentifierNotFound = 2,
  CurrencyFormatterError_DataInvalidRequest = 3,
  CurrencyFormatterError_DataInconsistentData = 4,
  CurrencyFormatterError_DataDowncast = 5,
  CurrencyFormatterError_DataDeserialize = 6,
  CurrencyFormatterError_DataCustom = 7,
  CurrencyFormatterError_DataIo = 8,
} CurrencyFormatterError;

typedef struct CurrencyFormatterError_option {union { CurrencyFormatterError ok; }; bool is_ok; } CurrencyFormatterError_option;



#endif // CurrencyFormatterError_D_H
