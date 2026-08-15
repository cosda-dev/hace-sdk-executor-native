# HACE SDK — Native Bindings Agents Guide

> For Cogninfer working on `sdk/executor-native`.

## Sub-crates

### cep-bindings/ (C-ABI) — `hace-cep-bindings`
- **cep.h** = Canonical C-ABI — **COMPLETE**
- ExecuteParticle vtable, Adapter vtables, CepRegistry, CepManifest, Plugin/Fixer vtables
- Rust shim: types + version only (partial)

### python/ (PyO3) — `hace-executor-cep-python`
- **Complete PyO3 module** — **COMPLETE**
- PyExecContext, PyExecInput, PyExecOutput, PySepiProof, PyParticleClass, PyNativeParticleType, PyArtifactParticleType, PyNep, PyParticle, PyAdapterType, Py*Adapter, PyCepRegistry, PyCepManifest, PyCepManifestBuilder, PyCepBundle, PyAdapterConfig, PyPluginConfig, PyFixerConfig, PyExecutionRequirements, PyFanId, PyFanCapability, PyFanRegistry, PyExecutionContext, PyParticleCapability, PyCapabilityProfile, PyCaporDecision, PyCaporRouter, PyResolutionReason, PyParticleRuntime, PySecurityProfile, PySecurityLevel, PyFesFeatures, IpoFeature trait

### dart/ — `hace-sdk-executor-dart`
- **Complete Dart CEP SDK** — **COMPLETE**
- kCriVersion, FesFeatures, IpoFeature abstract, Hash32/ExecContext/ExecInput/ExecOutput/SepiProof/ExecuteError, ExecuteParticle abstract, ParticleClass enum, NativeParticleType/ArtifactParticleType enums, Nep/Particle, AdapterType + 9 adapters, ParticleMetadata, CepRegistry, CepManifest+JSON, CepBundle, ExampleParticle

### go/ — `hace-sdk-executor-go` + `hace_executor_cep_go`
- Rust: `hace-sdk-executor-go` cdylib+rlib (stub)
- Go: `cep.go` = **Complete Go CEP SDK + CaporRouter** — **COMPLETE**

## Invariant
- **cep.h** is canonical — all adapters implement ExecuteParticle vtable
- Runtime ONLY knows ExecuteParticle, does NOT know DLL/SO/WASM
- Python/Dart/Go expose full CEP type system to their runtimes