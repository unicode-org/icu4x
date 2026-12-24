#ifndef DateTimeFieldUnstable_D_H
#define DateTimeFieldUnstable_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"





typedef enum DateTimeFieldUnstable {
  DateTimeFieldUnstable_Era = 0,
  DateTimeFieldUnstable_Year = 1,
  DateTimeFieldUnstable_Quarter = 2,
  DateTimeFieldUnstable_Month = 3,
  DateTimeFieldUnstable_WeekOfYear = 4,
  DateTimeFieldUnstable_Weekday = 5,
  DateTimeFieldUnstable_Day = 6,
  DateTimeFieldUnstable_DayPeriod = 7,
  DateTimeFieldUnstable_Hour = 8,
  DateTimeFieldUnstable_Minute = 9,
  DateTimeFieldUnstable_Second = 10,
  DateTimeFieldUnstable_TimeZoneName = 11,
} DateTimeFieldUnstable;

typedef struct DateTimeFieldUnstable_option {union { DateTimeFieldUnstable ok; }; bool is_ok; } DateTimeFieldUnstable_option;



#endif // DateTimeFieldUnstable_D_H
