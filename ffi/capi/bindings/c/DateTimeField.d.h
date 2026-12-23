#ifndef DateTimeField_D_H
#define DateTimeField_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"





typedef enum DateTimeField {
  DateTimeField_Era = 0,
  DateTimeField_Year = 1,
  DateTimeField_Quarter = 2,
  DateTimeField_Month = 3,
  DateTimeField_WeekOfYear = 4,
  DateTimeField_Weekday = 5,
  DateTimeField_Day = 6,
  DateTimeField_DayPeriod = 7,
  DateTimeField_Hour = 8,
  DateTimeField_Minute = 9,
  DateTimeField_Second = 10,
  DateTimeField_TimeZoneName = 11,
} DateTimeField;

typedef struct DateTimeField_option {union { DateTimeField ok; }; bool is_ok; } DateTimeField_option;



#endif // DateTimeField_D_H
