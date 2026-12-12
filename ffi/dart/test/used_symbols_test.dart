// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

import 'package:icu4x/src/hook_helpers/used_symbols.dart';
import 'package:record_use/record_use.dart';
import 'package:test/test.dart';

void main() {
  const bindings = Library('package:icu4x/src/bindings/lib.g.dart');
  const call = CallWithArguments(
    positionalArguments: [],
    namedArguments: {},
    loadingUnit: LoadingUnit('1'),
  );

  Recordings recordingsOf(List<Method> methods) => Recordings(
    calls: {
      for (final method in methods) method: [call],
    },
    instances: const {},
  );

  test('maps native functions to their symbols', () {
    final recordings = recordingsOf(const [
      Method('_icu4x_Locale_from_string_mv1', bindings),
      Method('_diplomat_alloc', bindings),
    ]);

    expect(
      usedSymbols(recordings),
      unorderedEquals(['icu4x_Locale_from_string_mv1', 'diplomat_alloc']),
    );
  });

  test('maps finalizer wrappers, which are static methods of a class', () {
    final recordings = recordingsOf(const [
      Method('_icu4x_Locale_destroy_mv1', Class('Locale', bindings)),
    ]);

    expect(usedSymbols(recordings), ['icu4x_Locale_destroy_mv1']);
  });

  test('ignores recorded uses of other libraries', () {
    final recordings = recordingsOf(const [
      Method('_icu4x_Locale_from_string_mv1', Library('package:a/a.dart')),
    ]);

    expect(usedSymbols(recordings), isEmpty);
  });

  test('ignores recorded uses which are not named after a symbol', () {
    final recordings = recordingsOf(const [Method('fromString', bindings)]);

    expect(usedSymbols(recordings), isEmpty);
  });

  test('returns nothing when nothing is recorded', () {
    expect(usedSymbols(recordingsOf(const [])), isEmpty);
  });
}
