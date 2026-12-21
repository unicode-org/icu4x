// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

import test from 'ava';

import {
  Calendar,
  CalendarKind,
  DateFormatter,
  DateRangeFormatter,
  DateTimeFormatter,
  DateTimeLength,
  DurationBaseStyle,
  DurationFormatter,
  DurationSign,
  IsoDate,
  Locale,
  PartCategory,
  PartKind,
  Parts,
  Time,
  TimeFormatter,
  TimePrecision,
  TimeZone,
  TimeZoneFormatter,
  UtcOffset,
  ZonedDateTimeFormatter,
} from 'icu';

test('format duration to parts', t => {
  const locale = Locale.fromString('en');
  const formatter = new DurationFormatter(locale, {
    base: DurationBaseStyle.Short,
  });
  const parts = new Parts();

  const out = formatter.formatToParts(
    {
      sign: DurationSign.Positive,
      years: 1n,
      months: 2n,
      weeks: 0n,
      days: 0n,
      hours: 0n,
      minutes: 0n,
      seconds: 0n,
      milliseconds: 0n,
      microseconds: 0n,
      nanoseconds: 0n,
    },
    parts
  );
  t.is(out, '1 yr, 2 mths');
  const expected = [
    { start: 0, end: 4, kind: PartKind.ListElement, text: '1 yr' },
    { start: 0, end: 4, kind: PartKind.DurationYear, text: '1 yr' },
    { start: 0, end: 1, kind: PartKind.DecimalDigitsInteger, text: '1' },
    { start: 4, end: 6, kind: PartKind.ListLiteral, text: ', ' },
    { start: 6, end: 12, kind: PartKind.ListElement, text: '2 mths' },
    { start: 6, end: 12, kind: PartKind.DurationMonth, text: '2 mths' },
    { start: 6, end: 7, kind: PartKind.DecimalDigitsInteger, text: '2' },
  ];
  t.is(parts.length, expected.length);
  for (let i = 0; i < expected.length; i++) {
    const span = parts.get(i);
    t.is(span.start, expected[i].start);
    t.is(span.end, expected[i].end);
    t.is(span.kind, expected[i].kind);
    t.is(out.slice(span.start, span.end), expected[i].text);
  }
});

test('format date, time, zoned datetime, and date range to parts', t => {
  const es = Locale.fromString('es');
  const date = IsoDate.fromString('2022-07-11');
  const time = Time.fromString('13:06:42');
  const parts = new Parts();

  const fmtYmd = DateFormatter.createYmd(es, DateTimeLength.Medium, null, null);
  const ymdOut = fmtYmd.formatIsoToParts(date, parts);
  t.is(ymdOut, '11 jul 2022');
  t.is(parts.length, 5);
  t.is(parts.get(0).kind, PartKind.DatetimeDay);
  t.is(ymdOut.slice(parts.get(0).start, parts.get(0).end), '11');
  t.is(parts.get(1).kind, PartKind.DecimalDigitsInteger);
  t.is(parts.get(2).kind, PartKind.DatetimeMonth);
  t.is(ymdOut.slice(parts.get(2).start, parts.get(2).end), 'jul');
  t.is(parts.get(3).kind, PartKind.DatetimeYear);
  t.is(ymdOut.slice(parts.get(3).start, parts.get(3).end), '2022');

  const gregDate = date.toCalendar(new Calendar(CalendarKind.Gregorian));
  t.is(fmtYmd.formatSameCalendarToParts(gregDate, parts), '11 jul 2022');
  t.is(parts.length, 5);
  const copticDate = date.toCalendar(new Calendar(CalendarKind.Coptic));
  t.throws(() => fmtYmd.formatSameCalendarToParts(copticDate, parts));

  const fmtTime = new TimeFormatter(es, null, TimePrecision.Minute, null);
  const timeOut = fmtTime.formatToParts(time, parts);
  t.is(timeOut, '13:06');
  t.is(parts.length, 4);
  t.is(parts.get(0).kind, PartKind.DatetimeHour);
  t.is(parts.get(2).kind, PartKind.DatetimeMinute);

  const tzInfo = TimeZone.createFromIanaId('america/chicago')
    .withOffset(UtcOffset.fromString('-05:00'))
    .atDateTimeIso(date, time);
  const fmtTz = TimeZoneFormatter.createGenericShort(es);
  const tzOut = fmtTz.formatToParts(tzInfo, parts);
  t.is(tzOut, 'hora de Chicago');
  t.is(parts.length, 1);
  t.is(parts.get(0).kind, PartKind.DatetimeTimeZoneName);

  const fmtMdt = DateTimeFormatter.createMdt(es, DateTimeLength.Medium, TimePrecision.Minute, null);
  const fmtZdt = ZonedDateTimeFormatter.createGenericShort(es, fmtMdt);
  const zdtOut = fmtZdt.formatIsoToParts(date, time, tzInfo, parts);
  t.is(zdtOut, '11 jul, 13:06 hora de Chicago');
  t.is(parts.length, 8);
  const tzSpan = parts.get(7);
  t.is(tzSpan.kind, PartKind.DatetimeTimeZoneName);
  t.is(zdtOut.slice(tzSpan.start, tzSpan.end), 'hora de Chicago');

  const en = Locale.fromString('en');
  const fmtRange = DateRangeFormatter.createYmd(en, DateTimeLength.Medium, null, null);
  const start = IsoDate.fromString('2023-12-22');
  const end = IsoDate.fromString('2023-12-23');
  const rangeOut = fmtRange.formatIsoToParts(start, end, parts);
  t.is(rangeOut, 'Dec 22\u2009\u2013\u200923, 2023');
  t.is(parts.length, 9);
  t.is(parts.get(0).kind, PartKind.DatetimeRangeStart);
  t.is(parts.get(0).kind.category, PartCategory.DatetimeRange);
  t.is(rangeOut.slice(parts.get(0).start, parts.get(0).end), 'Dec 22\u2009\u2013\u2009');
  t.is(parts.get(4).kind, PartKind.DatetimeRangeEnd);
  t.is(rangeOut.slice(parts.get(4).start, parts.get(4).end), '23, 2023');
});
