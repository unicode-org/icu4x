#ifndef CompactDecimalFormatterOptionsV1_D_H
#define CompactDecimalFormatterOptionsV1_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"

#include "DecimalGroupingStrategy.d.h"




typedef struct CompactDecimalFormatterOptionsV1 {
  DecimalGroupingStrategy_option grouping_strategy;
} CompactDecimalFormatterOptionsV1;

typedef struct CompactDecimalFormatterOptionsV1_option {union { CompactDecimalFormatterOptionsV1 ok; }; bool is_ok; } CompactDecimalFormatterOptionsV1_option;



#endif // CompactDecimalFormatterOptionsV1_D_H
