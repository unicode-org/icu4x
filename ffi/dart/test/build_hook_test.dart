// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

import 'dart:convert';
import 'dart:io';

import 'package:code_assets/code_assets.dart';
import 'package:crypto/crypto.dart' show sha256;
import 'package:hooks/hooks.dart';
import 'package:icu4x/src/hook_helpers/hashes.dart' show version;
import 'package:test/test.dart';

import '../hook/build.dart' as build_hook;

void main() {
  late Directory tempDir;

  setUp(() async {
    final raw = await Directory.systemTemp.createTemp('icu4x_build_hook_test_');
    tempDir = Directory(await raw.resolveSymbolicLinks());
  });

  tearDown(() async {
    if (await tempDir.exists()) {
      await tempDir.delete(recursive: true);
    }
  });

  PackageUserDefines defines(Map<String, Object?> map, {Uri? basePath}) {
    return PackageUserDefines(
      workspacePubspec: PackageUserDefinesSource(
        defines: map,
        basePath: basePath ?? tempDir.uri,
      ),
    );
  }

  Future<File> writeDummyLib(String relativePath, String content) async {
    final file = File.fromUri(tempDir.uri.resolve(relativePath));
    await file.parent.create(recursive: true);
    await file.writeAsBytes(utf8.encode(content));
    return file;
  }

  group('targets local overrides', () {
    test(
      'supports unknown OS, resolves relative to basePath, and routes to app '
      'bundle even when linking is enabled',
      () async {
        final appDir = Directory.fromUri(tempDir.uri.resolve('app/'));
        await appDir.create();
        final lib = await writeDummyLib(
          'app/prebuilt/tizen/libicu4x.so',
          'dummy-tizen-arm64-lib',
        );

        await testCodeBuildHook(
          mainMethod: build_hook.main,
          targetOS: OS.fromString('tizen'),
          targetArchitecture: Architecture.arm64,
          linkingEnabled: true,
          userDefines: defines({
            'targets': {
              'tizen-arm64': {
                'buildMode': 'local',
                'localPath': 'prebuilt/tizen/libicu4x.so',
              },
            },
          }, basePath: appDir.uri),
          check: (input, output) async {
            expect(output.assets.code, hasLength(1));
            expect(output.assets.encodedAssetsForLinking, isEmpty);
            final asset = output.assets.code.single;
            expect(asset.file, isNotNull);
            expect(asset.file!.pathSegments.last, 'libicu4x.so');
            expect(
              await File.fromUri(asset.file!).readAsString(),
              'dummy-tizen-arm64-lib',
            );
            expect(output.dependencies, contains(lib.uri));
          },
        );
      },
    );

    test('selects matching entry from multiple targets', () async {
      await writeDummyLib('tizen/libicu4x_tizen.so', 'tizen-bytes');
      await writeDummyLib('webos/libicu4x_webos.so', 'webos-bytes');
      final userDefines = defines({
        'targets': {
          'tizen-arm64': {
            'buildMode': 'local',
            'localPath': 'tizen/libicu4x_tizen.so',
          },
          'webos-arm64': {
            'buildMode': 'local',
            'localPath': 'webos/libicu4x_webos.so',
          },
        },
      });

      for (final (osName, expectedName, expectedBytes) in [
        ('tizen', 'libicu4x_tizen.so', 'tizen-bytes'),
        ('webos', 'libicu4x_webos.so', 'webos-bytes'),
      ]) {
        await testCodeBuildHook(
          mainMethod: build_hook.main,
          targetOS: OS.fromString(osName),
          targetArchitecture: Architecture.arm64,
          userDefines: userDefines,
          check: (input, output) async {
            final asset = output.assets.code.single;
            expect(asset.file!.pathSegments.last, expectedName);
            expect(
              await File.fromUri(asset.file!).readAsString(),
              expectedBytes,
            );
          },
        );
      }
    });

    test('uses OS dylib filename and accepts file URI on known OS', () async {
      final lib = await writeDummyLib('custom_name.bin', 'linux-bytes');

      await testCodeBuildHook(
        mainMethod: build_hook.main,
        targetOS: OS.linux,
        targetArchitecture: Architecture.x64,
        userDefines: defines({
          'targets': {
            'linux-x64': {
              'buildMode': 'local',
              'localPath': lib.uri.toString(),
            },
          },
        }),
        check: (input, output) async {
          final asset = output.assets.code.single;
          expect(
            asset.file!.pathSegments.last,
            OS.linux.dylibFileName('icu4x'),
          );
          expect(await File.fromUri(asset.file!).readAsString(), 'linux-bytes');
        },
      );
    });

    test('matches ios simulator key separately from ios device key', () async {
      await writeDummyLib('ios_dev.dylib', 'device-bytes');
      await writeDummyLib('ios_sim.dylib', 'sim-bytes');
      final userDefines = defines({
        'targets': {
          'ios-arm64': {'buildMode': 'local', 'localPath': 'ios_dev.dylib'},
          'ios-arm64-simulator': {
            'buildMode': 'local',
            'localPath': 'ios_sim.dylib',
          },
        },
      });

      await testCodeBuildHook(
        mainMethod: build_hook.main,
        targetOS: OS.iOS,
        targetArchitecture: Architecture.arm64,
        targetIOSSdk: IOSSdk.iPhoneSimulator,
        userDefines: userDefines,
        check: (input, output) async {
          expect(
            await File.fromUri(output.assets.code.single.file!).readAsString(),
            'sim-bytes',
          );
        },
      );
    });

    test('falls back to top-level options when target is unmatched', () async {
      await writeDummyLib('default.so', 'default-bytes');
      await writeDummyLib('tizen.so', 'tizen-bytes');

      await testCodeBuildHook(
        mainMethod: build_hook.main,
        targetOS: OS.linux,
        targetArchitecture: Architecture.x64,
        userDefines: defines({
          'buildMode': 'local',
          'localPath': 'default.so',
          'targets': {
            'tizen-arm64': {'buildMode': 'local', 'localPath': 'tizen.so'},
          },
        }),
        check: (input, output) async {
          expect(
            await File.fromUri(output.assets.code.single.file!).readAsString(),
            'default-bytes',
          );
        },
      );
    });

    test('does not inherit top-level localPath into target override', () async {
      await writeDummyLib('default.so', 'default-bytes');

      await expectLater(
        testCodeBuildHook(
          mainMethod: build_hook.main,
          targetOS: OS.fromString('tizen'),
          targetArchitecture: Architecture.arm64,
          userDefines: defines({
            'buildMode': 'local',
            'localPath': 'default.so',
            'targets': {
              'tizen-arm64': {'buildMode': 'local'},
            },
          }),
          check: (input, output) {},
        ),
        throwsArgumentError,
      );
    });
  });

  group('custom url and sha256 fetch', () {
    late HttpServer server;
    late int requestCount;
    late List<int> servedBytes;
    late String? lastRequestedPath;

    setUp(() async {
      requestCount = 0;
      lastRequestedPath = null;
      servedBytes = utf8.encode('dummy-fetched-icu4x-binary');
      server = await HttpServer.bind(InternetAddress.loopbackIPv4, 0);
      server.listen((request) async {
        requestCount++;
        lastRequestedPath = request.uri.path;
        request.response.statusCode = HttpStatus.ok;
        request.response.add(servedBytes);
        await request.response.close();
      });
    });

    tearDown(() async {
      await server.close(force: true);
    });

    test(
      'expands version, verifies uppercase sha256, and reuses shared cache',
      () async {
        final digest = sha256.convert(servedBytes).toString().toUpperCase();
        final url =
            'http://${server.address.address}:${server.port}'
            '/releases/{version}/libicu4x.so';

        await testCodeBuildHook(
          mainMethod: (args) async {
            await build_hook.main(args);
            await build_hook.main(args);
          },
          targetOS: OS.fromString('ohos'),
          targetArchitecture: Architecture.arm64,
          linkingEnabled: true,
          userDefines: defines({
            'targets': {
              'ohos-arm64': {'url': url, 'sha256': digest},
            },
          }),
          check: (input, output) async {
            expect(requestCount, 1);
            expect(lastRequestedPath, '/releases/$version/libicu4x.so');
            expect(output.assets.code, hasLength(1));
            expect(output.assets.encodedAssetsForLinking, isEmpty);
            final asset = output.assets.code.single;
            expect(asset.file!.pathSegments.last, 'libicu4x.so');
            expect(await File.fromUri(asset.file!).readAsBytes(), servedBytes);
          },
        );
      },
    );

    test('routes custom url on known OS to app bundle with dylib filename when '
        'linking is enabled', () async {
      final digest = sha256.convert(servedBytes).toString();
      final url =
          'http://${server.address.address}:${server.port}/icu4x-custom-bin';

      await testCodeBuildHook(
        mainMethod: build_hook.main,
        targetOS: OS.linux,
        targetArchitecture: Architecture.x64,
        linkingEnabled: true,
        userDefines: defines({
          'targets': {
            'linux-x64': {'buildMode': 'fetch', 'url': url, 'sha256': digest},
          },
        }),
        check: (input, output) {
          expect(output.assets.code, hasLength(1));
          expect(output.assets.encodedAssetsForLinking, isEmpty);
          expect(
            output.assets.code.single.file!.pathSegments.last,
            OS.linux.dylibFileName('icu4x'),
          );
        },
      );
    });

    test('throws on sha256 mismatch', () async {
      final wrongDigest = '0' * 64;
      final url = 'http://${server.address.address}:${server.port}/libicu4x.so';

      await expectLater(
        testCodeBuildHook(
          mainMethod: build_hook.main,
          targetOS: OS.fromString('ohos'),
          targetArchitecture: Architecture.arm64,
          userDefines: defines({
            'targets': {
              'ohos-arm64': {
                'buildMode': 'fetch',
                'url': url,
                'sha256': wrongDigest,
              },
            },
          }),
          check: (input, output) {},
        ),
        throwsException,
      );
    });
  });

  group('invalid targets configuration', () {
    final validDigest = 'a' * 64;
    final cases = <String, Map<String, Object?>>{
      'non-map targets': {'targets': 'tizen-arm64'},
      'non-map target entry': {
        'targets': {'tizen-arm64': 'local'},
      },
      'unknown buildMode': {
        'targets': {
          'tizen-arm64': {'buildMode': 'bogus'},
        },
      },
      'url without sha256': {
        'targets': {
          'tizen-arm64': {'url': 'https://example.com/libicu4x.so'},
        },
      },
      'sha256 without url': {
        'targets': {
          'tizen-arm64': {'sha256': validDigest},
        },
      },
      'invalid sha256 format': {
        'targets': {
          'tizen-arm64': {
            'url': 'https://example.com/libicu4x.so',
            'sha256': 'not-a-sha256',
          },
        },
      },
      'unsupported url scheme': {
        'targets': {
          'tizen-arm64': {
            'url': 'ftp://example.com/libicu4x.so',
            'sha256': validDigest,
          },
        },
      },
      'url combined with local buildMode': {
        'targets': {
          'tizen-arm64': {
            'buildMode': 'local',
            'localPath': 'libicu4x.so',
            'url': 'https://example.com/libicu4x.so',
            'sha256': validDigest,
          },
        },
      },
      'non-string localPath': {
        'targets': {
          'tizen-arm64': {'buildMode': 'local', 'localPath': 42},
        },
      },
    };

    for (final entry in cases.entries) {
      test('rejects ${entry.key}', () async {
        await expectLater(
          testCodeBuildHook(
            mainMethod: build_hook.main,
            targetOS: OS.fromString('tizen'),
            targetArchitecture: Architecture.arm64,
            userDefines: defines(entry.value),
            check: (input, output) {},
          ),
          throwsArgumentError,
        );
      });
    }
  });
}
