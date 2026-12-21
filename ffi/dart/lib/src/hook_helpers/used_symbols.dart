// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

import 'package:record_use/record_use.dart';

/// The library with the generated bindings.
const _bindings = Library('package:icu4x/src/bindings/lib.g.dart');

/// The symbols of the native library which are used according to
/// [recordings].
///
/// The generated bindings annotate each native function with `@RecordUse()`
/// and name it after its symbol, prefixed with an underscore. Each recorded
/// call in the bindings therefore stands for one symbol to keep.
///
/// This only depends on `package:record_use`, so that build systems which
/// cannot run `hook/link.dart` can use the same selection.
Iterable<String> usedSymbols(Recordings recordings) => recordings.calls.keys
    .where((definition) => definition.library == _bindings)
    .map((definition) => definition.name)
    .where((name) => name.startsWith('_'))
    .map((name) => name.substring(1));
