# HACE SDK — Native Bindings (Executor Native)

> **CONA://executor.native.v1** — Native Language Bindings Umbrella

## Concept

Executor Native = **Native language bindings** — provides CEP CRI unified-FES contract across:
- Python (PyO3) — `hace-executor-cep-python`
- Go (cgo) — `hace-sdk-executor-go` + `hace_executor_cep_go`
- Dart (FFI) — `hace-sdk-executor-dart`
- C-ABI — `hace-cep-bindings` + `cep.h`

## Structure

```text
executor-native/
├── Cargo.toml                    # Parent crate (hace-sdk-executor-native)
├── cep-bindings/                 # C-ABI (hace-cep-bindings)
│   ├── Cargo.toml                # crate-type=["staticlib","cdylib","rlib"]
│   ├── src/lib.rs                # C-ABI shims + version
│   └── cep.h                     # **Canonical C-ABI** (COMPLETE)
├── python/                       # PyO3 (hace-executor-cep-python)
│   ├── Cargo.toml                # cdylib
│   └── src/lib.rs                # **Complete PyO3 module** (COMPLETE)
├── go/                           # cgo (hace-sdk-executor-go)
│   ├── Cargo.toml                # cdylib+rlib (stub)
│   ├── go.mod                    # hace_executor_cep_go
│   └── cep.go                    # **Complete Go CEP SDK** (COMPLETE)
└── dart/                         # FFI (hace-sdk-executor-dart)
    ├── Cargo.toml                # cdylib+rlib
    ├── pubspec.yaml              # Dart package
    └── lib/cep.dart              # **Complete Dart CEP SDK** (COMPLETE)
```

## cep.h — Canonical C-ABI Contract
- ExecuteParticle vtable (runtime-agnostic — "Runtime ONLY knows ExecuteParticle")
- Adapter vtables (FDI/FFI/FPI/WASM/DYLIB/STATICLIB/AME/Py/Go)
- CepRegistry (create/get_by_id/get_by_rns/get_by_adapter_type/list/unregister/len)
- CepManifest (JSON ser/deser), CepBundle
- Plugin/Fixer vtables (metric/tracing/auth/cache + compat/migration/shim)

## Status
- **cep.h**: Canonical C-ABI complete
- **Python**: PyO3 bindings complete
- **Dart**: Dart SDK complete
- **Go**: Rust shim stub; Go cep.go complete
- **Parent**: Complete workspace aggregation