#ifndef PercentFormatterOptionsV1_D_H
#define PercentFormatterOptionsV1_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "DecimalGroupingStrategy.d.h"
#include "PercentDisplay.d.h"




typedef struct PercentFormatterOptionsV1 {
  PercentDisplay_option display;
  DecimalGroupingStrategy_option grouping_strategy;
} PercentFormatterOptionsV1;

typedef struct PercentFormatterOptionsV1_option {union { PercentFormatterOptionsV1 ok; }; bool is_ok; } PercentFormatterOptionsV1_option;



#endif // PercentFormatterOptionsV1_D_H
