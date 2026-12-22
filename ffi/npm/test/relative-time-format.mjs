// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

import test from 'ava';

import {
  Decimal,
  DecimalSign,
  Locale,
  Parts,
  PartCategory,
  PartKind,
  RelativeTimeFormatter,
  RelativeTimeNumeric,
} from 'icu';

test('format relative time', t => {
  const locale = Locale.fromString('en');
  const formatter = RelativeTimeFormatter.createLongDay(locale, {
    numeric: RelativeTimeNumeric.Auto,
  });

  // 1. Numeric::Auto relative literal (-1 -> "yesterday")
  const minusOne = Decimal.fromNumber(-1);
  t.is(formatter.format(minusOne), 'yesterday');

  // 2. Numeric::Auto with -0 -> "today", Numeric::Always with -0 -> "0 days ago"
  const negZero = Decimal.fromNumber(0);
  negZero.sign = DecimalSign.Negative;
  t.is(formatter.format(negZero), 'today');
  // Pass `numeric: Always` explicitly: Diplomat's JS runtime currently does not clear
  // Option tag bytes in `FUNCTION_PARAM_ALLOC` when a field is omitted (`null`), so `{}`
  // would reuse the previous call's `Auto` option from WASM memory.
  const formatterAlways = RelativeTimeFormatter.createLongDay(locale, {
    numeric: RelativeTimeNumeric.Always,
  });
  t.is(formatterAlways.format(negZero), '0 days ago');

  // 3. Grouped number (1234 -> "in 1,234 days")
  const thousand = Decimal.fromNumber(1234);
  t.is(formatter.format(thousand), 'in 1,234 days');

  // 4. Bengali ("bn", narrow year)
  const bn = Locale.fromString('bn');
  const bnFormatter = RelativeTimeFormatter.createNarrowYear(bn, {});
  const three = Decimal.fromNumber(3);
  t.is(bnFormatter.format(three), '৩ বছরে');
});

test('format relative time to parts', t => {
  const locale = Locale.fromString('en');
  const formatter = RelativeTimeFormatter.createLongDay(locale, {
    numeric: RelativeTimeNumeric.Auto,
  });
  const parts = new Parts();

  const outLit = formatter.formatToParts(Decimal.fromNumber(-1), parts);
  t.is(outLit, 'yesterday');
  t.is(parts.length, 1);
  t.is(parts.get(0).start, 0);
  t.is(parts.get(0).end, 9);
  t.is(parts.get(0).kind, PartKind.RelativetimeLiteral);
  t.is(parts.get(0).kind.category, PartCategory.Relativetime);

  const outNum = formatter.formatToParts(Decimal.fromNumber(1234), parts);
  t.is(outNum, 'in 1,234 days');
  t.is(parts.length, 3);
  t.is(outNum.slice(parts.get(0).start, parts.get(0).end), '1,234');
  t.is(parts.get(0).kind, PartKind.RelativetimeNumber);
  t.is(outNum.slice(parts.get(1).start, parts.get(1).end), '1,234');
  t.is(parts.get(1).kind, PartKind.DecimalDigitsInteger);
  t.is(outNum.slice(parts.get(2).start, parts.get(2).end), ',');
  t.is(parts.get(2).kind, PartKind.DecimalSymbolsGroup);

  const bn = Locale.fromString('bn');
  const bnFormatter = RelativeTimeFormatter.createNarrowYear(bn, {
    numeric: RelativeTimeNumeric.Always,
  });
  const bnOut = bnFormatter.formatToParts(Decimal.fromNumber(3), parts);
  t.is(bnOut, '৩ বছরে');
  t.is(parts.length, 2);
  t.is(parts.get(0).start, 0);
  t.is(parts.get(0).end, 1);
  t.is(parts.get(0).kind, PartKind.RelativetimeNumber);
  t.is(parts.get(1).start, 0);
  t.is(parts.get(1).end, 1);
  t.is(parts.get(1).kind, PartKind.DecimalDigitsInteger);
  t.is(bnOut.slice(parts.get(0).start, parts.get(0).end), '৩');
});
