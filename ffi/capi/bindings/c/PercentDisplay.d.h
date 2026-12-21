#ifndef PercentDisplay_D_H
#define PercentDisplay_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"





typedef enum PercentDisplay {
  PercentDisplay_Standard = 0,
  PercentDisplay_Approximate = 1,
  PercentDisplay_ExplicitSign = 2,
} PercentDisplay;

typedef struct PercentDisplay_option {union { PercentDisplay ok; }; bool is_ok; } PercentDisplay_option;



#endif // PercentDisplay_D_H
