// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

import test from 'ava';

import {
  Decimal,
  Locale,
  DecimalFormatter,
  DecimalSign,
  DecimalGroupingStrategy,
  Parts,
  PartCategory,
  PartKind,
} from 'icu';

const locale = Locale.fromString('bn');
const format = DecimalFormatter.createWithGroupingStrategy(locale, DecimalGroupingStrategy.Auto);

test('format a simple decimal', t => {
  const decimal = Decimal.fromNumber(1234);
  decimal.multiplyPow10(-2);

  t.is(format.format(decimal), '১২.৩৪');
});

test('format a long decimal', t => {
  const decimal = Decimal.fromNumber(1000007);

  t.is(format.format(decimal), '১০,০০,০০৭');
});

test('format a negated, scaled decimal', t => {
  const decimal = Decimal.fromNumber(1000007);
  decimal.multiplyPow10(2);
  decimal.sign = DecimalSign.Negative;

  t.is(format.format(decimal), '-১০,০০,০০,৭০০');
});

test('format decimal to parts with UTF-16 indices', t => {
  const decimal = Decimal.fromNumber(-10000075);
  decimal.multiplyPow10(-1);
  const parts = new Parts();

  const out = format.formatToParts(decimal, parts);
  t.is(out, '-১০,০০,০০৭.৫');

  const expected = [
    { start: 0, end: 1, kind: PartKind.DecimalSymbolsMinusSign, cat: PartCategory.DecimalSymbols, text: '-' },
    { start: 1, end: 10, kind: PartKind.DecimalDigitsInteger, cat: PartCategory.DecimalDigits, text: '১০,০০,০০৭' },
    { start: 3, end: 4, kind: PartKind.DecimalSymbolsGroup, cat: PartCategory.DecimalSymbols, text: ',' },
    { start: 6, end: 7, kind: PartKind.DecimalSymbolsGroup, cat: PartCategory.DecimalSymbols, text: ',' },
    { start: 10, end: 11, kind: PartKind.DecimalSymbolsDecimal, cat: PartCategory.DecimalSymbols, text: '.' },
    { start: 11, end: 12, kind: PartKind.DecimalDigitsFraction, cat: PartCategory.DecimalDigits, text: '৫' },
  ];

  t.is(parts.length, expected.length);
  for (let i = 0; i < expected.length; i++) {
    const span = parts.get(i);
    t.truthy(span);
    t.is(span.start, expected[i].start);
    t.is(span.end, expected[i].end);
    t.is(span.kind, expected[i].kind);
    t.is(span.kind.category, expected[i].cat);
    t.is(out.slice(span.start, span.end), expected[i].text);
  }
});
