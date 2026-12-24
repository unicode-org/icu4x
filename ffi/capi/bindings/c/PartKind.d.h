#ifndef PartKind_D_H
#define PartKind_D_H

#include <stdio.h>
#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include "diplomat_runtime.h"





typedef enum PartKind {
  PartKind_Unknown = 0,
  PartKind_WriteableError = 256,
  PartKind_ListElement = 512,
  PartKind_ListLiteral = 513,
  PartKind_DecimalDigitsInteger = 768,
  PartKind_DecimalDigitsFraction = 769,
  PartKind_DecimalSymbolsPlusSign = 1024,
  PartKind_DecimalSymbolsMinusSign = 1025,
  PartKind_DecimalSymbolsGroup = 1026,
  PartKind_DecimalSymbolsDecimal = 1027,
  PartKind_DatetimeEra = 1280,
  PartKind_DatetimeYear = 1281,
  PartKind_DatetimeRelatedYear = 1282,
  PartKind_DatetimeYearName = 1283,
  PartKind_DatetimeMonth = 1284,
  PartKind_DatetimeDay = 1285,
  PartKind_DatetimeExtendedYear = 1286,
  PartKind_DatetimeJulianDay = 1287,
  PartKind_DatetimeWeekday = 1288,
  PartKind_DatetimeDayPeriod = 1289,
  PartKind_DatetimeHour = 1290,
  PartKind_DatetimeMinute = 1291,
  PartKind_DatetimeSecond = 1292,
  PartKind_DatetimeTimeZoneName = 1293,
  PartKind_DatetimeRangeStart = 1536,
  PartKind_DatetimeRangeEnd = 1537,
  PartKind_RelativetimeLiteral = 1792,
  PartKind_RelativetimeNumber = 1793,
  PartKind_DurationLiteral = 2048,
  PartKind_DurationYear = 2049,
  PartKind_DurationMonth = 2050,
  PartKind_DurationWeek = 2051,
  PartKind_DurationDay = 2052,
  PartKind_DurationHour = 2053,
  PartKind_DurationMinute = 2054,
  PartKind_DurationSecond = 2055,
  PartKind_DurationMillisecond = 2056,
  PartKind_DurationMicrosecond = 2057,
  PartKind_DurationNanosecond = 2058,
  PartKind_PercentPercentSign = 2304,
  PartKind_PercentApproximatelySign = 2305,
  PartKind_DecimalCompactCompact = 2560,
} PartKind;

typedef struct PartKind_option {union { PartKind ok; }; bool is_ok; } PartKind_option;



#endif // PartKind_D_H
