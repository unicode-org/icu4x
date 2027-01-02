// This file is part of ICU4X. For terms of use, please see the file
// called LICENSE at the top level of the ICU4X source tree
// (online at: https://github.com/unicode-org/icu4x/blob/main/LICENSE ).

import 'dart:io';

import 'package:code_assets/code_assets.dart';
import 'package:crypto/crypto.dart' show sha256;
import 'package:hooks/hooks.dart';
import 'package:icu4x/src/hook_helpers/hashes.dart' show fileHashes, version;

Future<void> main(List<String> args) async {
  await build(args, (input, output) async {
    if (!input.config.buildCodeAssets) {
      print('Building code assets is disabled in this run, skipping build.');
      return;
    }
    BuildOptions buildOptions;
    try {
      buildOptions = BuildOptions.fromDefines(
        input.userDefines,
        input.config.code,
      );
    } catch (e) {
      throw ArgumentError('''
Error: $e


Set the build mode with either `fetch`, `local`, or `checkout` by writing into your pubspec:

* fetch: Fetch the precompiled binary from a CDN.
```
hooks:
  user_defines:
    icu4x:
      buildMode: fetch
```

* local: Use a locally existing binary.
```
hooks:
  user_defines:
    icu4x:
      buildMode: local
      localPath: path/to/dylib.so
```

* checkout: Build a fresh library from a local git checkout of the icu4x repository.
```
hooks:
  user_defines:
    icu4x:
      buildMode: checkout
      checkoutPath: path/to/checkout
```

* targets: Override the options above for a specific `<os>-<arch>` (or
  `ios-<arch>-simulator`) target, using `local`, `checkout`, or `fetch` (with
  optional `url` and `sha256`, where `{version}` expands to `$version`).
```
hooks:
  user_defines:
    icu4x:
      targets:
        tizen-arm64:
          buildMode: local
          localPath: path/to/libicu4x.so
        ohos-arm64:
          buildMode: fetch
          url: https://example.com/icu4x/{version}/libicu4x.so
          sha256: <64-hex-chars>
```

''');
    }
    print('Read build options: $buildOptions');
    final buildMode = switch (buildOptions.buildMode) {
      BuildModeEnum.local => LocalMode(input, buildOptions.localPath),
      BuildModeEnum.checkout => CheckoutMode(input, buildOptions.checkoutPath),
      BuildModeEnum.fetch => FetchMode(
        input,
        customUrl: buildOptions.url,
        customSha256: buildOptions.sha256,
      ),
    };

    final builtLibrary = await buildMode.build();

    output.assets.code.add(
      CodeAsset(
        package: input.packageName,
        name: 'src/bindings/lib.g.dart',
        linkMode: DynamicLoadingBundled(),
        file: builtLibrary,
      ),
      routing:
          buildOptions.buildMode != BuildModeEnum.local &&
              buildOptions.url == null &&
              input.config.linkingEnabled
          ? ToLinkHook(input.packageName)
          : const ToAppBundle(),
    );
    output.dependencies.addAll(buildMode.dependencies);
    output.dependencies.add(input.packageRoot.resolve('pubspec.yaml'));
  });
}

enum BuildModeEnum { local, checkout, fetch }

final _sha256Pattern = RegExp(r'^[0-9a-fA-F]{64}$');

class BuildOptions {
  final BuildModeEnum buildMode;
  final Uri? localPath;
  final Uri? checkoutPath;
  final Uri? url;
  final String? sha256;

  BuildOptions({
    required this.buildMode,
    this.localPath,
    this.checkoutPath,
    this.url,
    this.sha256,
  });

  factory BuildOptions.fromDefines(
    HookInputUserDefines defines,
    CodeConfig code,
  ) {
    final targets = defines['targets'];
    if (targets != null) {
      if (targets is! Map) {
        throw ArgumentError.value(
          targets,
          'targets',
          'Expected a map of target keys to build options.',
        );
      }
      final targetKey = _targetKey(code);
      if (targets.containsKey(targetKey) && targets[targetKey] != null) {
        final entry = targets[targetKey];
        if (entry is! Map) {
          throw ArgumentError.value(
            entry,
            'targets.$targetKey',
            'Expected a map of build options.',
          );
        }
        return BuildOptions._fromTargetMap(entry, defines, targetKey);
      }
    }
    final buildMode = BuildModeEnum.values.firstWhere(
      (element) => element.name == defines['buildMode'],
      orElse: () => BuildModeEnum.fetch,
    );
    final (url, sha256) = _parseCustomFetch(
      defines['url'],
      defines['sha256'],
      buildMode,
      null,
    );
    return BuildOptions(
      buildMode: buildMode,
      localPath: defines.path('localPath'),
      checkoutPath: defines.path('checkoutPath'),
      url: url,
      sha256: sha256,
    );
  }

  factory BuildOptions._fromTargetMap(
    Map<Object?, Object?> entry,
    HookInputUserDefines defines,
    String targetKey,
  ) {
    final rawBuildMode = entry['buildMode'];
    final BuildModeEnum buildMode;
    if (rawBuildMode == null) {
      buildMode = BuildModeEnum.fetch;
    } else if (rawBuildMode is String) {
      buildMode = BuildModeEnum.values.firstWhere(
        (element) => element.name == rawBuildMode,
        orElse: () => throw ArgumentError.value(
          rawBuildMode,
          'targets.$targetKey.buildMode',
          'Expected one of: '
              '${BuildModeEnum.values.map((e) => e.name).join(', ')}.',
        ),
      );
    } else {
      throw ArgumentError.value(
        rawBuildMode,
        'targets.$targetKey.buildMode',
        'Expected a string.',
      );
    }
    final (url, sha256) = _parseCustomFetch(
      entry['url'],
      entry['sha256'],
      buildMode,
      targetKey,
    );
    return BuildOptions(
      buildMode: buildMode,
      localPath: _resolveTargetPath(entry, defines, targetKey, 'localPath'),
      checkoutPath: _resolveTargetPath(
        entry,
        defines,
        targetKey,
        'checkoutPath',
      ),
      url: url,
      sha256: sha256,
    );
  }

  @override
  String toString() {
    return 'BuildOptions(buildMode: $buildMode, localPath: $localPath, '
        'checkoutPath: $checkoutPath, url: $url, sha256: $sha256)';
  }
}

String _targetKey(CodeConfig code) {
  final base = '${code.targetOS.name}-${code.targetArchitecture.name}';
  if (code.targetOS == OS.iOS && code.iOS.targetSdk == IOSSdk.iPhoneSimulator) {
    return '$base-simulator';
  }
  return base;
}

Uri? _resolveTargetPath(
  Map<Object?, Object?> entry,
  HookInputUserDefines defines,
  String targetKey,
  String field,
) {
  final raw = entry[field];
  if (raw == null) {
    return null;
  }
  if (raw is! String) {
    throw ArgumentError.value(
      raw,
      'targets.$targetKey.$field',
      'Expected a string path.',
    );
  }
  if (File(raw).isAbsolute) {
    return Uri.file(raw);
  }
  final baseUri = defines.baseUri(['targets', targetKey, field]);
  if (baseUri == null) {
    return Uri.parse(raw);
  }
  return baseUri.resolve(raw);
}

(Uri?, String?) _parseCustomFetch(
  Object? rawUrl,
  Object? rawSha256,
  BuildModeEnum buildMode,
  String? targetKey,
) {
  if (rawUrl == null && rawSha256 == null) {
    return (null, null);
  }
  final scope = targetKey == null ? 'icu4x' : 'targets.$targetKey';
  final fieldPrefix = targetKey == null ? '' : 'targets.$targetKey.';
  if (buildMode != BuildModeEnum.fetch) {
    throw ArgumentError(
      '`$scope` cannot specify `url` or `sha256` when `buildMode` is '
      '`${buildMode.name}`.',
    );
  }
  if (rawUrl is! String || rawUrl.isEmpty) {
    throw ArgumentError.value(
      rawUrl,
      '${fieldPrefix}url',
      'Expected a non-empty URL string when specifying a custom download.',
    );
  }
  if (rawSha256 is! String || !_sha256Pattern.hasMatch(rawSha256)) {
    throw ArgumentError.value(
      rawSha256,
      '${fieldPrefix}sha256',
      'Expected a 64-character hexadecimal SHA-256 digest when specifying '
          'a custom download `url`.',
    );
  }
  final parsedUrl = Uri.tryParse(rawUrl.replaceAll('{version}', version));
  if (parsedUrl == null ||
      (parsedUrl.scheme != 'https' && parsedUrl.scheme != 'http') ||
      parsedUrl.host.isEmpty) {
    throw ArgumentError.value(
      rawUrl,
      '${fieldPrefix}url',
      'Expected a valid `http` or `https` URL.',
    );
  }
  return (parsedUrl, rawSha256.toLowerCase());
}

String _basenameOrDefault(Uri uri, String fallback) {
  final last = uri.pathSegments.lastWhere(
    (segment) => segment.isNotEmpty,
    orElse: () => fallback,
  );
  if (last == '.' ||
      last == '..' ||
      last.contains('/') ||
      last.contains(r'\')) {
    return fallback;
  }
  return last;
}

sealed class BuildMode {
  final BuildInput input;

  const BuildMode(this.input);

  List<Uri> get dependencies;

  Future<Uri> build();
}

final class FetchMode extends BuildMode {
  final Uri? customUrl;
  final String? customSha256;

  FetchMode(super.input, {this.customUrl, this.customSha256})
    : assert(
        (customUrl == null) == (customSha256 == null),
        'customUrl and customSha256 must either both be set or both be null.',
      );

  @override
  Future<Uri> build() async {
    print('Running in `fetch` mode');
    final String targetLabel;
    final String targetFilename;
    final String? expectedFileHash;
    final Uri dylibRemoteUri;
    final String cacheSubdir;

    if (customUrl != null && customSha256 != null) {
      final targetOS = input.config.code.targetOS;
      targetLabel = _targetKey(input.config.code);
      targetFilename = OS.values.contains(targetOS)
          ? targetOS.dylibFileName('icu4x')
          : _basenameOrDefault(customUrl!, 'libicu4x.so');
      expectedFileHash = customSha256;
      dylibRemoteUri = customUrl!;
      cacheSubdir = 'custom-$customSha256';
    } else {
      final rustTarget = _asRustTarget(input.config.code);
      final libraryType = input.config.buildStatic
          ? 'static-with_data'
          : 'dynamic-with_data';
      targetLabel = '$rustTarget-$libraryType';
      targetFilename = input.config.filename('icu4x');
      expectedFileHash = fileHashes[(rustTarget, libraryType)];
      dylibRemoteUri = Uri.parse(
        'https://github.com/unicode-org/icu4x/releases/'
        'download/$version/icu4x-2-$libraryType-$rustTarget',
      );
      cacheSubdir = '$rustTarget-$libraryType';
    }

    final cachedLibrary = File.fromUri(
      input.outputDirectoryShared
          .resolve('icu4x-$version/$cacheSubdir/')
          .resolve(targetFilename),
    );
    if (await cachedLibrary.exists()) {
      final fileHash = sha256
          .convert(await cachedLibrary.readAsBytes())
          .toString();
      if (fileHash == expectedFileHash) {
        print('Using cached binary from shared output directory.');
        return cachedLibrary.uri;
      }
    }

    print('Fetching pre-built binary for $version, $targetLabel');
    final httpClient = HttpClient();
    final List<int> bytes;
    try {
      final request = await httpClient.getUrl(dylibRemoteUri);
      final response = await request.close();
      if (response.statusCode != 200) {
        throw ArgumentError('The request to $dylibRemoteUri failed');
      }
      bytes = await response.fold<List<int>>([], (a, b) => a..addAll(b));
    } finally {
      httpClient.close();
    }
    final fileHash = sha256.convert(bytes).toString();
    if (fileHash != expectedFileHash) {
      final source = customSha256 != null
          ? 'configured in user_defines'
          : 'fixed in the build hook of package:icu4x';
      throw Exception(
        'The pre-built binary for the target $targetLabel at '
        '$dylibRemoteUri has a hash of $fileHash, which does not match '
        '$expectedFileHash $source.',
      );
    }
    await cachedLibrary.parent.create(recursive: true);
    await cachedLibrary.writeAsBytes(bytes);
    return cachedLibrary.uri;
  }

  @override
  List<Uri> get dependencies => [];
}

final class LocalMode extends BuildMode {
  final Uri? localPath;
  LocalMode(super.input, this.localPath);

  String get _localLibraryPath {
    if (localPath != null) {
      return localPath!.toFilePath(windows: Platform.isWindows);
    }
    throw ArgumentError(
      '`localPath` is not set in the build options. '
      'If the `buildMode` is set to `local`, the '
      '`localPath` key must contain the path to '
      'the binary.',
    );
  }

  @override
  Future<Uri> build() async {
    print('Running in `local` mode');
    final targetOS = input.config.code.targetOS;
    final localLibraryPath = _localLibraryPath;
    final dylibFileName = OS.values.contains(targetOS)
        ? targetOS.dylibFileName('icu4x')
        : _basenameOrDefault(
            Uri.file(localLibraryPath, windows: Platform.isWindows),
            'libicu4x.so',
          );
    final dylibFileUri = input.outputDirectory.resolve(dylibFileName);
    final file = File(localLibraryPath);
    if (!(await file.exists())) {
      throw FileSystemException('Could not find binary.', localLibraryPath);
    }
    await File.fromUri(dylibFileUri).parent.create(recursive: true);
    await file.copy(dylibFileUri.toFilePath(windows: Platform.isWindows));
    return dylibFileUri;
  }

  @override
  List<Uri> get dependencies => [Uri.file(_localLibraryPath)];
}

final class CheckoutMode extends BuildMode {
  final Uri? checkoutPath;

  CheckoutMode(super.input, this.checkoutPath);

  @override
  Future<Uri> build() async {
    print('Running in `checkout` mode');
    if (checkoutPath == null) {
      throw ArgumentError(
        'Specify the ICU4X checkout folder with the `checkoutPath` key in your '
        'pubspec build options.',
      );
    }
    if (!File.fromUri(checkoutPath!.resolve('Cargo.lock')).existsSync()) {
      throw ArgumentError(
        'The `Cargo.lock` file could not by found at $checkoutPath',
      );
    }
    final out = input.outputDirectory.resolve(input.config.filename('icu4x'));
    final rustTarget = _asRustTarget(input.config.code);
    final buildStatic = input.config.buildStatic;
    final workingDirectory = Directory.fromUri(checkoutPath!);

    // TODO: use build.sh

    final isNoStd = _isNoStdTarget(rustTarget);

    final nightly =
        Platform.environment['PINNED_CI_NIGHTLY'] ?? 'nightly-2026-06-01';

    if (buildStatic || isNoStd) {
      await runProcess('rustup', [
        'toolchain',
        'install',
        '--no-self-update',
        nightly,
        '--component',
        'rust-src',
      ], workingDirectory: workingDirectory);
    }

    await runProcess('rustup', [
      'target',
      'add',
      rustTarget,
      if (buildStatic || isNoStd) ...['--toolchain', nightly],
    ], workingDirectory: workingDirectory);

    final existingRustflags = Platform.environment['RUSTFLAGS'];
    final rustflags = [
      '-Zunstable-options',
      '-Cpanic=immediate-abort',
      // Windows targets require unwind tables, so rustc rejects -Cforce-unwind-tables=no.
      if (input.config.code.targetOS != OS.windows) '-Cforce-unwind-tables=no',
      '-Zlocation-detail=none',
      '-Zfmt-debug=none',
      if (existingRustflags != null && existingRustflags.isNotEmpty)
        existingRustflags,
    ];
    final additionalFeatures = isNoStd
        ? ['libc_alloc', 'looping_panic_handler']
        : ['simple_logger'];
    await runProcess(
      'cargo',
      [
        if (buildStatic || isNoStd) '+$nightly',
        'rustc',
        '-m=ffi/capi/Cargo.toml',
        '--crate-type=${buildStatic ? 'staticlib' : 'cdylib'}',
        '--release',
        '--config=profile.release.panic="abort"',
        '--config=profile.release.lto=true',
        '--config=profile.release.codegen-units=1',
        '--no-default-features',
        '--features=${{
          ...['default_components', 'experimental', 'unstable', 'buffer_provider', 'compiled_data'],
          ...additionalFeatures,
        }.join(',')}',
        if (isNoStd)
          '-Zbuild-std=core,alloc'
        else if (buildStatic)
          '-Zbuild-std=std,panic_abort',
        '--target=$rustTarget',
        '--',
        '--emit',
        'link=${out.toFilePath(windows: Platform.isWindows)}',
      ],
      workingDirectory: workingDirectory,
      environment: {
        if (buildStatic || isNoStd) 'RUSTFLAGS': rustflags.join(' '),
      },
    );
    return out;
  }

  @override
  List<Uri> get dependencies => [checkoutPath!.resolve('Cargo.lock')];
}

bool _isNoStdTarget(String target) =>
    ['riscv64-linux-android', 'riscv64gc-unknown-linux-gnu'].contains(target);

String _asRustTarget(CodeConfig code) {
  if (code.targetOS == OS.iOS &&
      code.targetArchitecture == Architecture.arm64 &&
      code.iOS.targetSdk == IOSSdk.iPhoneSimulator) {
    return 'aarch64-apple-ios-sim';
  }
  return switch ((code.targetOS, code.targetArchitecture)) {
    (OS.android, Architecture.arm) => 'armv7-linux-androideabi',
    (OS.android, Architecture.arm64) => 'aarch64-linux-android',
    (OS.android, Architecture.ia32) => 'i686-linux-android',
    (OS.android, Architecture.riscv64) => 'riscv64-linux-android',
    (OS.android, Architecture.x64) => 'x86_64-linux-android',
    (OS.fuchsia, Architecture.arm64) => 'aarch64-unknown-fuchsia',
    (OS.fuchsia, Architecture.x64) => 'x86_64-unknown-fuchsia',
    (OS.iOS, Architecture.arm64) => 'aarch64-apple-ios',
    (OS.iOS, Architecture.x64) => 'x86_64-apple-ios',
    (OS.linux, Architecture.arm) => 'armv7-unknown-linux-gnueabihf',
    (OS.linux, Architecture.arm64) => 'aarch64-unknown-linux-gnu',
    (OS.linux, Architecture.ia32) => 'i686-unknown-linux-gnu',
    (OS.linux, Architecture.riscv32) => 'riscv32gc-unknown-linux-gnu',
    (OS.linux, Architecture.riscv64) => 'riscv64gc-unknown-linux-gnu',
    (OS.linux, Architecture.x64) => 'x86_64-unknown-linux-gnu',
    (OS.macOS, Architecture.arm64) => 'aarch64-apple-darwin',
    (OS.macOS, Architecture.x64) => 'x86_64-apple-darwin',
    (OS.windows, Architecture.arm64) => 'aarch64-pc-windows-msvc',
    (OS.windows, Architecture.ia32) => 'i686-pc-windows-msvc',
    (OS.windows, Architecture.x64) => 'x86_64-pc-windows-msvc',
    (_, _) => throw UnimplementedError('Target $code not available for rust'),
  };
}

extension on BuildConfig {
  bool get buildStatic =>
      code.linkModePreference == LinkModePreference.static || linkingEnabled;

  String Function(String) get filename => buildStatic
      ? code.targetOS.staticlibFileName
      : code.targetOS.dylibFileName;
}

Future<void> runProcess(
  String executable,
  List<String> arguments, {
  Directory? workingDirectory,
  bool dryRun = false,
  Map<String, String>? environment,
}) async {
  print('----------');
  print('Running `$executable $arguments` in $workingDirectory');
  if (!dryRun) {
    final processResult = await Process.run(
      executable,
      arguments,
      workingDirectory: workingDirectory?.path,
      environment: environment,
    );
    print('stdout:');
    print(processResult.stdout);
    if ((processResult.stderr as String).isNotEmpty) {
      print('stderr:');
      print(processResult.stderr);
    }
    if (processResult.exitCode != 0) {
      throw ProcessException(executable, arguments, '', processResult.exitCode);
    }
  } else {
    print('Not running, as --dry-run is set.');
  }
  print('==========');
}
