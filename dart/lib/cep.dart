// Dart bindings for CEP (Crystallized Execute Particle) SDK
//
// This library provides Dart classes and interfaces that mirror the Rust CEP SDK,
// enabling Dart/Flutter programs to implement ExecuteParticle and interact with
// the CEP ecosystem (Registry, Manifest, Adapters, etc.).
//
// ## CRI (Cross Runtime Interface) Compliance
//
// Per CONA canon (conda-actor-executor.ail#L5927-5947), all executor-* crates
// MUST expose unified FES-layer features for cross-runtime compatibility.
// FES layers: ipoc, capor, racor, fan, race.

library hace_executor_cep_dart;

import 'dart:typed_data';
import 'package:collection/collection.dart';

/// CRI version — MUST match across all runtime implementations.
const String kCriVersion = '1.0.0';

/// FES features enabled in this Dart SDK build, mirroring Rust Cargo.toml feature flags.
/// These MUST be identical across all runtime implementations for CRI compliance.
class FesFeatures {
  final bool ipoc;   // IPO — Input → Process → Output (mandatory control-flow contract)
  final bool capor;  // CAPOR — Capacity Operation Router (WHAT: FAN → Particle)
  final bool racor;  // RACOR — RAC Operation Router (HOW/WHERE: RAC URI → Route)
  final bool fan;    // FAN — FEATURES/FAN capability execution
  final bool race;   // RACE — Dual role: Racer (server/sender/caller) + Racee (client/receiver/callee)

  const FesFeatures({
    this.ipoc = true,
    this.capor = true,
    this.racor = true,
    this.fan = true,
    this.race = true,
  });
}

/// Default FES features enabled in this SDK build.
const kDefaultFesFeatures = FesFeatures(
  ipoc: true,
  capor: true,
  racor: true,
  fan: true,
  race: true,
);

/// IPO Feature — the mandatory fractal execution contract.
/// Every executor (Rust, Python, Go, TS, PHP, Dart, WASM, FFI) MUST implement this.
///
/// Canon: conda-actor-executor.ail#L5927-5947
///   Input → Process → Output
/// Dual role: Racer (server/sender/caller) + Racee (client/receiver/callee)
abstract class IpoFeature<TInput, TOutput> {
  /// Input Phase — Racee receives invocation (RAC URI + Payload).
  Future<TInput> input(String racUri, Uint8List payload, {ExecContext? ctx});

  /// Process Phase — Capor resolves WHAT capacity, Racor resolves HOW/WHERE route.
  Future<TOutput> process(TInput input);

  /// Output Phase — Finalize result, invoke hooks, dispatch to next Actor.
  /// Executor acts as Racer (sender/caller) when forwarding.
  Future<TOutput> output(TOutput processed, {String? receiver});

  /// Full lifecycle: input → process → output
  Future<TOutput> execute(String racUri, Uint8List payload, {ExecContext? ctx}) async {
    final inp = await input(racUri, payload, ctx: ctx);
    final proc = await process(inp);
    return await output(proc);
  }
}

/// 32-byte hash for SepiProof
typedef Hash32 = Uint8List; // Length 32

/// Execution context containing previous SEPI and epoch
class ExecContext {
  final Hash32? sepiPrev;
  final int epoch;

  ExecContext({this.sepiPrev, required this.epoch}) {
    if (sepiPrev != null && sepiPrev.length != 32) {
      throw ArgumentError('sepiPrev must be 32 bytes');
    }
  }

  factory ExecContext.newContext(int epoch) => ExecContext(epoch: epoch);

  ExecContext withSepiPrev(Hash32 sepi) => ExecContext(sepiPrev: sepi, epoch: epoch);

  Map<String, dynamic> toJson() => {
    'sepi_prev': sepiPrev,
    'epoch': epoch,
  };

  @override
  String toString() => 'ExecContext(epoch: $epoch, sepiPrev: ${sepiPrev != null})';
}

/// Execution input payload
class ExecInput {
  final Uint8List payload;

  ExecInput(this.payload);

  factory ExecInput.fromBytes(Uint8List bytes) => ExecInput(bytes);

  Map<String, dynamic> toJson() => {'payload': payload};

  @override
  String toString() => 'ExecInput(payloadLen: ${payload.length})';
}

/// Execution output payload
class ExecOutput {
  final Uint8List data;

  ExecOutput(this.data);

  factory ExecOutput.fromBytes(Uint8List bytes) => ExecOutput(bytes);

  Map<String, dynamic> toJson() => {'data': data};

  @override
  String toString() => 'ExecOutput(dataLen: ${data.length})';
}

/// SepiProof — Execution receipt with cryptographic root, previous hash, and epoch
class SepiProof {
  final Hash32 root;
  final Hash32? prev;
  final int epoch;

  SepiProof({required this.root, this.prev, required this.epoch}) {
    if (root.length != 32) throw ArgumentError('root must be 32 bytes');
    if (prev != null && prev!.length != 32) throw ArgumentError('prev must be 32 bytes');
  }

  factory SepiProof.newProof(Hash32 root, Hash32? prev, int epoch) =>
      SepiProof(root: root, prev: prev, epoch: epoch);

  Map<String, dynamic> toJson() => {
    'root': root,
    'prev': prev,
    'epoch': epoch,
  };

  @override
  String toString() => 'SepiProof(epoch: $epoch, root: 32 bytes, prev: ${prev != null})';
}

/// Execution errors
class ExecuteError implements Exception {
  final String code;
  final String message;

  ExecuteError(this.code, this.message);

  @override
  String toString() => 'ExecuteError($code: $message)';
}

/// Error codes
class ExecuteErrorCodes {
  static const String invalidInput = 'INVALID_INPUT';
  static const String executionFailed = 'EXECUTION_FAILED';
  static const String adapterError = 'ADAPTER_ERROR';
  static const String serializationError = 'SERIALIZATION_ERROR';
  static const String notFound = 'NOT_FOUND';
}

/// Universal Execution Trait — The CEP Contract
abstract class ExecuteParticle {
  String get id;

  Future<ExecutionResult> execute(ExecContext ctx, ExecInput input);
}

/// Result of execution
class ExecutionResult {
  final ExecOutput output;
  final SepiProof proof;

  ExecutionResult(this.output, this.proof);

  @override
  String toString() => 'ExecutionResult(output: $output, proof: $proof)';
}

/// Particle Classification — Native vs Artifact
enum ParticleClass { native, artifact }

/// Native Particle Types — FAN → NEP → CEP → runtime artifact
enum NativeParticleType { lep, cep, rep, mep }

/// Artifact Particle Types
enum ArtifactParticleType { kap, sap, map, rcp }

/// NEP (Native Execution Particle) — Container of ExecuteParticles
class Nep {
  final String id;
  final List<ExecuteParticle> particles = [];

  Nep(this.id);

  void addParticle(ExecuteParticle particle) => particles.add(particle);

  @override
  String toString() => 'Nep(id: $id, particles: ${particles.length})';
}

/// Particle — Wrapper for ExecuteParticle with metadata
class Particle {
  final String id;
  final NativeParticleType type;
  final ExecuteParticle inner;

  Particle({required this.id, required this.type, required this.inner});

  Future<ExecutionResult> execute(ExecContext ctx, ExecInput input) =>
      inner.execute(ctx, input);

  @override
  String toString() => 'Particle(id: $id, type: $type)';
}

/// Adapter Type classification
enum AdapterType { fdi, ffi, fpi, wasm, dylib, staticlib, ame, py, go }

/// Adapter interface — all adapters implement ExecuteParticle
abstract class Adapter implements ExecuteParticle {
  AdapterType get adapterType;
}

/// FDI Adapter — Native in-memory direct call
class FdiAdapter implements Adapter {
  final ExecuteParticle inner;
  final String id;

  FdiAdapter(this.inner, this.id);

  @override
  String get id => id;

  @override
  AdapterType get adapterType => AdapterType.fdi;

  @override
  Future<ExecutionResult> execute(ExecContext ctx, ExecInput input) =>
      inner.execute(ctx, input);

  @override
  String toString() => 'FdiAdapter(id: $id)';
}

/// FFI Adapter — C-ABI boundary
class FfiAdapter implements Adapter {
  final String id;
  final String symbolName;
  final String libraryPath;

  FfiAdapter({required this.id, required this.symbolName, required this.libraryPath});

  @override
  String get id => id;

  @override
  AdapterType get adapterType => AdapterType.ffi;

  @override
  Future<ExecutionResult> execute(ExecContext ctx, ExecInput input) async {
    // FFI: Marshal to C-ABI, call function, unmarshal result
    // Would use dart:ffi in real implementation
    throw ExecuteError(ExecuteErrorCodes.adapterError, 'FFI adapter not fully implemented');
  }

  Future<void> load() async {
    // Would use DynamicLibrary.open in real implementation
    throw ExecuteError(ExecuteErrorCodes.adapterError, 'FFI adapter load not implemented');
  }

  @override
  String toString() => 'FfiAdapter(id: $id, symbol: $symbolName)';
}

/// FPI Adapter — IPC/Process sandbox
class FpiAdapter implements Adapter {
  final String id;
  final String command;
  final List<String> args;

  FpiAdapter({required this.id, required this.command, required this.args});

  @override
  String get id => id;

  @override
  AdapterType get adapterType => AdapterType.fpi;

  @override
  Future<ExecutionResult> execute(ExecContext ctx, ExecInput input) async {
    // FPI: Spawn process, send input via stdin/stdout, receive output
    // Would use Process.run in real implementation
    throw ExecuteError(ExecuteErrorCodes.adapterError, 'FPI adapter not fully implemented');
  }

  @override
  String toString() => 'FpiAdapter(id: $id, command: $command)';
}

/// WASM Adapter — Linear memory sandbox
class WasmAdapter implements Adapter {
  final String id;
  final Uint8List wasmBytes;

  WasmAdapter({required this.id, required this.wasmBytes});

  @override
  String get id => id;

  @override
  AdapterType get adapterType => AdapterType.wasm;

  @override
  Future<ExecutionResult> execute(ExecContext ctx, ExecInput input) async {
    // WASM: Instantiate module, allocate memory, call export, read result
    // Would use wasmer or wasmtime Dart bindings in real implementation
    throw ExecuteError(ExecuteErrorCodes.adapterError, 'WASM adapter not fully implemented');
  }

  factory WasmAdapter.fromFile(String id, String path) {
    // Would read file in real implementation
    throw ExecuteError(ExecuteErrorCodes.adapterError, 'WASM adapter from file not implemented');
  }

  @override
  String toString() => 'WasmAdapter(id: $id, bytes: ${wasmBytes.length})';
}

/// Dynamic Library Adapter (.so, .dll, .dylib)
class DylibAdapter implements Adapter {
  final String id;
  final String path;
  final String symbol;

  DylibAdapter({required this.id, required this.path, required this.symbol});

  @override
  String get id => id;

  @override
  AdapterType get adapterType => AdapterType.dylib;

  @override
  Future<ExecutionResult> execute(ExecContext ctx, ExecInput input) async {
    // Dylib: dlopen/LoadLibrary, resolve symbol, call function
    // Would use dart:ffi DynamicLibrary in real implementation
    throw ExecuteError(ExecuteErrorCodes.adapterError, 'Dylib adapter not fully implemented');
  }

  Future<void> load() async {
    // Would use DynamicLibrary.open in real implementation
    throw ExecuteError(ExecuteErrorCodes.adapterError, 'Dylib adapter load not implemented');
  }

  @override
  String toString() => 'DylibAdapter(id: $id, path: $path, symbol: $symbol)';
}

/// Static Library Adapter (.a, .lib)
class StaticLibAdapter implements Adapter {
  final String id;
  final String symbol;

  StaticLibAdapter({required this.id, required this.symbol});

  @override
  String get id => id;

  @override
  AdapterType get adapterType => AdapterType.staticlib;

  @override
  Future<ExecutionResult> execute(ExecContext ctx, ExecInput input) async {
    // StaticLib: Link-time bound, direct call via symbol
    throw ExecuteError(ExecuteErrorCodes.adapterError, 'StaticLib adapter not fully implemented');
  }

  Future<void> initialize() async {
    // Static library symbols are linked at compile time
  }

  @override
  String toString() => 'StaticLibAdapter(id: $id, symbol: $symbol)';
}

/// AME (Actor Module Executable) Adapter
class AmeAdapter implements Adapter {
  final String id;
  final String manifestPath;
  ExecuteParticle? inner;

  AmeAdapter({required this.id, required this.manifestPath});

  @override
  String get id => id;

  @override
  AdapterType get adapterType => AdapterType.ame;

  @override
  Future<ExecutionResult> execute(ExecContext ctx, ExecInput input) async {
    if (inner == null) {
      throw ExecuteError(ExecuteErrorCodes.adapterError, 'AME adapter not initialized');
    }
    return inner!.execute(ctx, input);
  }

  Future<void> initialize() async {
    // Would parse manifest and create inner adapter
    throw ExecuteError(ExecuteErrorCodes.adapterError, 'AME adapter initialize not implemented');
  }

  @override
  String toString() => 'AmeAdapter(id: $id, manifest: $manifestPath)';
}

/// Python Adapter
class PyAdapter implements Adapter {
  final String id;
  final String modulePath;
  final String functionName;

  PyAdapter({required this.id, required this.modulePath, required this.functionName});

  @override
  String get id => id;

  @override
  AdapterType get adapterType => AdapterType.py;

  @override
  Future<ExecutionResult> execute(ExecContext ctx, ExecInput input) async {
    // Py: Use Python C API or embed Python
    throw ExecuteError(ExecuteErrorCodes.adapterError, 'Py adapter not fully implemented');
  }

  @override
  String toString() => 'PyAdapter(id: $id, module: $modulePath, func: $functionName)';
}

/// Go Adapter
class GoAdapter implements Adapter {
  final String id;
  final String packagePath;
  final String functionName;

  GoAdapter({required this.id, required this.packagePath, required this.functionName});

  @override
  String get id => id;

  @override
  AdapterType get adapterType => AdapterType.go;

  @override
  Future<ExecutionResult> execute(ExecContext ctx, ExecInput input) async {
    // Go: Direct function call or plugin
    throw ExecuteError(ExecuteErrorCodes.adapterError, 'Go adapter not fully implemented');
  }

  @override
  String toString() => 'GoAdapter(id: $id, package: $packagePath, func: $functionName)';
}

/// Particle Metadata for registry
class ParticleMetadata {
  String version = '';
  String description = '';
  List<String> tags = [];
  List<String> capabilities = [];
  String author = '';

  ParticleMetadata();

  Map<String, dynamic> toJson() => {
    'version': version,
    'description': description,
    'tags': tags,
    'capabilities': capabilities,
    'author': author,
  };
}

/// Registry Entry
class RegistryEntry {
  final String id;
  final String rns;
  final ExecuteParticle particle;
  final AdapterType? adapterType;
  final ParticleMetadata metadata;

  RegistryEntry({
    required this.id,
    required this.rns,
    required this.particle,
    this.adapterType,
    required this.metadata,
  });
}

/// CEP Registry — manages ExecuteParticle instances
class CepRegistry {
  final Map<String, RegistryEntry> _entries = {};
  final Map<String, String> _byRns = {};
  final Map<AdapterType, List<String>> _byAdapterType = {};

  void register(
    String id,
    String rns,
    ExecuteParticle particle,
    ParticleMetadata metadata,
  ) {
    if (_entries.containsKey(id)) {
      throw ExecuteError(ExecuteErrorCodes.notFound, "Particle '$id' already registered");
    }

    AdapterType? adapterType;
    if (particle is Adapter) {
      adapterType = particle.adapterType;
    }

    final entry = RegistryEntry(
      id: id,
      rns: rns,
      particle: particle,
      adapterType: adapterType,
      metadata: metadata,
    );

    _entries[id] = entry;
    _byRns[rns] = id;

    if (adapterType != null) {
      _byAdapterType.putIfAbsent(adapterType, () => []).add(id);
    }
  }

  ExecuteParticle? get(String id) => _entries[id]?.particle;

  ExecuteParticle? getByRns(String rns) {
    final id = _byRns[rns];
    return id != null ? _entries[id]?.particle : null;
  }

  List<ExecuteParticle> getByAdapterType(AdapterType adapterType) {
    final ids = _byAdapterType[adapterType] ?? [];
    return ids.map((id) => _entries[id]?.particle).whereNotNull().toList();
  }

  List<String> listIds() => _entries.keys.toList();

  List<String> listRns() => _byRns.keys.toList();

  void unregister(String id) {
    final entry = _entries.remove(id);
    if (entry == null) {
      throw ExecuteError(ExecuteErrorCodes.notFound, "Particle '$id' not found");
    }
    _byRns.remove(entry.rns);
    if (entry.adapterType != null) {
      final ids = _byAdapterType[entry.adapterType];
      if (ids != null) {
        ids.remove(id);
      }
    }
  }

  int get length => _entries.length;

  bool get isEmpty => _entries.isEmpty;
}

/// CEP Manifest
class CepManifest {
  String id;
  String rns;
  String version;
  ParticleClass cls = ParticleClass.native;
  String description = '';
  String author = '';
  List<String> tags = [];
  List<String> capabilities = [];
  Map<String, AdapterConfig> adapters = {};
  List<PluginConfig> plugins = [];
  List<FixerConfig> fixers = [];
  ExecutionRequirements requirements = ExecutionRequirements();
  Map<String, dynamic> extra = {};

  CepManifest({required this.id, required this.rns, required this.version});

  Map<String, dynamic> toJson() => {
    'id': id,
    'rns': rns,
    'version': version,
    'class': cls.name,
    'description': description,
    'author': author,
    'tags': tags,
    'capabilities': capabilities,
    'adapters': adapters.map((k, v) => MapEntry(k, v.toJson())),
    'plugins': plugins.map((p) => p.toJson()).toList(),
    'fixers': fixers.map((f) => f.toJson()).toList(),
    'requirements': requirements.toJson(),
    ...extra,
  };

  String toJsonString() => const JsonEncoder.withIndent('  ').convert(toJson());

  factory CepManifest.fromJsonString(String json) {
    final map = JsonDecoder().convert(json) as Map<String, dynamic>;
    final manifest = CepManifest(
      id: map['id'] as String,
      rns: map['rns'] as String,
      version: map['version'] as String,
    );
    manifest.cls = ParticleClass.values.firstWhere(
      (e) => e.name == map['class'],
      orElse: () => ParticleClass.native,
    );
    manifest.description = map['description'] as String? ?? '';
    manifest.author = map['author'] as String? ?? '';
    manifest.tags = (map['tags'] as List? ?? []).cast<String>();
    manifest.capabilities = (map['capabilities'] as List? ?? []).cast<String>();
    manifest.adapters = (map['adapters'] as Map? ?? {}).map(
      (k, v) => MapEntry(k as String, AdapterConfig.fromJson(v as Map<String, dynamic>)),
    );
    manifest.plugins = (map['plugins'] as List? ?? []).map((v) => PluginConfig.fromJson(v as Map<String, dynamic>)).toList();
    manifest.fixers = (map['fixers'] as List? ?? []).map((v) => FixerConfig.fromJson(v as Map<String, dynamic>)).toList();
    manifest.requirements = ExecutionRequirements.fromJson(map['requirements'] as Map? ?? {});
    manifest.extra = map['extra'] as Map<String, dynamic>? ?? {};
    return manifest;
  }
}

/// Adapter Configuration in Manifest
class AdapterConfig {
  String adapterType;
  bool defaultAdapter = false;
  String? path;
  String? symbol;
  Map<String, dynamic> config = {};

  AdapterConfig({required this.adapterType});

  Map<String, dynamic> toJson() => {
    'adapter_type': adapterType,
    'default': defaultAdapter,
    'path': path,
    'symbol': symbol,
    ...config,
  };

  factory AdapterConfig.fromJson(Map<String, dynamic> json) => AdapterConfig(
    adapterType: json['adapter_type'] as String,
  ).._applyJson(json);

  void _applyJson(Map<String, dynamic> json) {
    defaultAdapter = json['default'] as bool? ?? false;
    path = json['path'] as String?;
    symbol = json['symbol'] as String?;
    config = Map.from(json)..removeWhere((k, _) => ['adapter_type', 'default', 'path', 'symbol'].contains(k));
  }
}

/// Plugin Configuration in Manifest
class PluginConfig {
  String pluginType;
  String name;
  Map<String, dynamic> config = {};

  PluginConfig({required this.pluginType, required this.name});

  Map<String, dynamic> toJson() => {
    'plugin_type': pluginType,
    'name': name,
    ...config,
  };

  factory PluginConfig.fromJson(Map<String, dynamic> json) => PluginConfig(
    pluginType: json['plugin_type'] as String,
    name: json['name'] as String,
  ).._applyJson(json);

  void _applyJson(Map<String, dynamic> json) {
    config = Map.from(json)..removeWhere((k, _) => ['plugin_type', 'name'].contains(k));
  }
}

/// Fixer Configuration in Manifest
class FixerConfig {
  String fixerType;
  String name;
  String? fromVersion;
  String? toVersion;
  Map<String, dynamic> config = {};

  FixerConfig({required this.fixerType, required this.name});

  Map<String, dynamic> toJson() => {
    'fixer_type': fixerType,
    'name': name,
    'from_version': fromVersion,
    'to_version': toVersion,
    ...config,
  };

  factory FixerConfig.fromJson(Map<String, dynamic> json) => FixerConfig(
    fixerType: json['fixer_type'] as String,
    name: json['name'] as String,
  ).._applyJson(json);

  void _applyJson(Map<String, dynamic> json) {
    fromVersion = json['from_version'] as String?;
    toVersion = json['to_version'] as String?;
    config = Map.from(json)..removeWhere((k, _) => ['fixer_type', 'name', 'from_version', 'to_version'].contains(k));
  }
}

/// Execution Requirements
class ExecutionRequirements {
  int? minMemory;
  List<String> cpuFeatures = [];
  List<String> os = [];
  List<String> arch = [];
  List<String> runtime = [];
  bool network = false;
  bool filesystem = false;
  int? maxExecutionTimeMs;

  ExecutionRequirements();

  Map<String, dynamic> toJson() => {
    'min_memory': minMemory,
    'cpu_features': cpuFeatures,
    'os': os,
    'arch': arch,
    'runtime': runtime,
    'network': network,
    'filesystem': filesystem,
    'max_execution_time_ms': maxExecutionTimeMs,
  };

  factory ExecutionRequirements.fromJson(Map<String, dynamic> json) => ExecutionRequirements()
    ..minMemory = json['min_memory'] as int?
    ..cpuFeatures = (json['cpu_features'] as List? ?? []).cast<String>()
    ..os = (json['os'] as List? ?? []).cast<String>()
    ..arch = (json['arch'] as List? ?? []).cast<String>()
    ..runtime = (json['runtime'] as List? ?? []).cast<String>()
    ..network = json['network'] as bool? ?? false
    ..filesystem = json['filesystem'] as bool? ?? false
    ..maxExecutionTimeMs = json['max_execution_time_ms'] as int?;
}

/// CEP Bundle — collection of particles
class CepBundle {
  String id;
  String version;
  List<CepManifest> particles = [];
  List<PluginConfig> sharedPlugins = [];
  List<FixerConfig> sharedFixers = [];
  ExecutionRequirements sharedRequirements = ExecutionRequirements();

  CepBundle({required this.id, required this.version});

  void addParticle(CepManifest manifest) => particles.add(manifest);

  Map<String, dynamic> toJson() => {
    'id': id,
    'version': version,
    'particles': particles.map((p) => p.toJson()).toList(),
    'shared_plugins': sharedPlugins.map((p) => p.toJson()).toList(),
    'shared_fixers': sharedFixers.map((f) => f.toJson()).toList(),
    'shared_requirements': sharedRequirements.toJson(),
  };

  String toJsonString() => const JsonEncoder.withIndent('  ').convert(toJson());
}

/// Example particle implementation
class ExampleParticle extends ExecuteParticle {
  @override
  final String id;

  ExampleParticle(this.id);

  @override
  Future<ExecutionResult> execute(ExecContext ctx, ExecInput input) async {
    final output = ExecOutput.fromBytes(Uint8List.fromList('executed: '.codeUnits)..addAll(input.payload));
    final proof = SepiProof.newProof(Uint8List(32), null, ctx.epoch);
    return ExecutionResult(output, proof);
  }
}

/// Example usage
Future<void> exampleUsage() async {
  // Create a particle
  final particle = ExampleParticle('example-1');

  // Create FDI adapter
  final adapter = FdiAdapter(particle, 'example-fdi');

  // Create registry
  final registry = CepRegistry();

  // Register
  registry.register('example-1', 'hace/example', adapter, ParticleMetadata()
    ..version = '1.0.0'
    ..description = 'Example particle'
    ..author = 'Test');

  // Execute
  final ctx = ExecContext.newContext(1);
  final input = ExecInput.fromBytes('hello'.codeUnits);
  final result = await adapter.execute(ctx, input);

  print('Output: ${String.fromCharCodes(result.output.data)}');
  print('Proof Epoch: ${result.proof.epoch}');
}
