// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

import 'package:code_assets/code_assets.dart'
    show CodeAsset, HookConfigCodeConfig, LinkInputCodeAssets, OS;
import 'package:hooks/hooks.dart' show link;
import 'package:logging/logging.dart' show Level, Logger;
import 'package:native_toolchain_c/native_toolchain_c.dart'
    show CLinker, LinkerOptions;
import 'package:record_use/record_use.dart' as record_use;

/// Run the linker to turn a static into a treeshaken dynamic library.
Future<void> main(List<String> args) async {
  await link(args, (input, output) async {
    print('Start linking');
    final CodeAsset staticLib;
    try {
      staticLib = input.assets.code.firstWhere(
        (asset) => asset.id == 'package:icu4x/src/bindings/lib.g.dart',
      );
    } catch (e) {
      // No static lib built, so assume a dynamic one was already bundled.
      return;
    }

    final recordedUses = input.recordedUses;
    Iterable<String>? usedSymbols;
    if (recordedUses == null) {
      print('No recorded uses found to treeshake unused symbols.');
    } else {
      usedSymbols = recordedUses.calls.keys
          .where(
            (id) =>
                id.library ==
                const record_use.Library(
                  'package:icu4x/src/bindings/lib.g.dart',
                ),
          )
          .map((id) => id.name)
          .where((methodName) => methodName.startsWith('_'))
          .map((methodName) => methodName.substring(1));
    }

    print('''
### Using symbols:
  ${usedSymbols?.join('\n') ?? 'Treeshaking disabled, using all symbols.'}
### End using symbols
''');

    await CLinker.library(
      name: 'icu4x',
      packageName: input.packageName,
      assetName: 'src/bindings/lib.g.dart',
      sources: [staticLib.file!.toFilePath()],
      libraries: switch (input.config.code.targetOS) {
        // On Windows, icu4x.lib is lacking /DEFAULTLIB directives to advise
        // the linker on what libraries to link against. To make up for that,
        // the libraries used have to be provided to the linker explicitly.
        OS.windows => const [
          'MSVCRT',
          'kernel32',
          'ws2_32',
          'userenv',
          'ntdll',
        ],
        // On Android, libm (math library) is not linked by default, but math
        // functions like `expf` referenced in Rust libicu4x require libm.
        OS.android => const ['m'],
        _ => const [],
      },
      linkerOptions: LinkerOptions.treeshake(
        symbolsToKeep: usedSymbols,
        // On ELF linkers, `--strip-debug` overrides an earlier `--strip-all`,
        // so disable `stripDebug` when passing `--strip-all`.
        stripDebug: switch (input.config.code.targetOS) {
          OS.linux || OS.android => false,
          _ => true,
        },
        flags: switch (input.config.code.targetOS) {
          // Strip debug info and non-dynamic symbol tables (.symtab/.strtab);
          // exported FFI symbols stay in .dynsym.
          OS.linux || OS.android => const ['--strip-all'],
          // Strip local/non-global symbols on Darwin (in addition to -S).
          OS.macOS || OS.iOS => const ['-x'],
          _ => const [],
        },
      ),
    ).run(
      input: input,
      output: output,
      logger: Logger('')
        ..level = Level.ALL
        ..onRecord.listen((record) => print(record.message)),
    );
  });
}
