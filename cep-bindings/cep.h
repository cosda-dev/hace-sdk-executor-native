/* CEP C-ABI Bindings — Universal Execution Contract
 *
 * This header defines the C-ABI for the Crystallized Execute Particle (CEP) SDK.
 * All adapters (wasm, ffi, dylib, staticlib, ame, py, go, fdi) implement this interface.
 *
 * The Runtime ONLY knows ExecuteParticle — it does NOT know DLL, SO, WASM.
 *
 * Version: 1.0.0
 * Era: 5 (AA DEC)
 */

#ifndef HACE_CEP_H
#define HACE_CEP_H

#ifdef __cplusplus
extern "C" {
#endif

#include <stdint.h>
#include <stddef.h>

/* ============================================================================
 * Basic Types
 * ============================================================================ */

/** 32-byte hash for SepiProof */
typedef uint8_t hace_cep_hash32_t[32];

/** Execution context */
typedef struct {
    hace_cep_hash32_t sepi_prev;
    uint8_t has_sepi_prev;  /* 0 = none, 1 = has value */
    uint64_t epoch;
} hace_cep_exec_context_t;

/** Execution input payload */
typedef struct {
    const uint8_t* payload;
    uint32_t payload_len;
} hace_cep_exec_input_t;

/** Execution output payload */
typedef struct {
    uint8_t* data;
    uint32_t data_len;
    /* Ownership: caller must free with hace_cep_free_output() */
} hace_cep_exec_output_t;

/** SepiProof — Execution receipt */
typedef struct {
    hace_cep_hash32_t root;
    hace_cep_hash32_t prev;
    uint8_t has_prev;
    uint64_t epoch;
} hace_cep_sepi_proof_t;

/** Error codes */
typedef enum {
    HACE_CEP_OK = 0,
    HACE_CEP_ERR_INVALID_INPUT = -1,
    HACE_CEP_ERR_EXECUTION_FAILED = -2,
    HACE_CEP_ERR_ADAPTER_ERROR = -3,
    HACE_CEP_ERR_SERIALIZATION_ERROR = -4,
    HACE_CEP_ERR_NOT_FOUND = -5,
    HACE_CEP_ERR_NOT_INITIALIZED = -6,
    HACE_CEP_ERR_UNSUPPORTED = -7,
} hace_cep_error_t;

/** Particle Class */
typedef enum {
    HACE_CEP_CLASS_NATIVE = 0,
    HACE_CEP_CLASS_ARTIFACT = 1,
} hace_cep_particle_class_t;

/** Native Particle Types */
typedef enum {
    HACE_CEP_NATIVE_LEP = 0,
    HACE_CEP_NATIVE_CEP = 1,
    HACE_CEP_NATIVE_REP = 2,
    HACE_CEP_NATIVE_MEP = 3,
} hace_cep_native_particle_type_t;

/** Artifact Particle Types */
typedef enum {
    HACE_CEP_ARTIFACT_KAP = 0,
    HACE_CEP_ARTIFACT_SAP = 1,
    HACE_CEP_ARTIFACT_MAP = 2,
    HACE_CEP_ARTIFACT_RCP = 3,
} hace_cep_artifact_particle_type_t;

/** Adapter Types */
typedef enum {
    HACE_CEP_ADAPTER_FDI = 0,
    HACE_CEP_ADAPTER_FFI = 1,
    HACE_CEP_ADAPTER_FPI = 2,
    HACE_CEP_ADAPTER_WASM = 3,
    HACE_CEP_ADAPTER_DYLIB = 4,
    HACE_CEP_ADAPTER_STATICLIB = 5,
    HACE_CEP_ADAPTER_AME = 6,
    HACE_CEP_ADAPTER_PY = 7,
    HACE_CEP_ADAPTER_GO = 8,
} hace_cep_adapter_type_t;

/* ============================================================================
 * ExecuteParticle Interface (The CEP Contract)
 * ============================================================================ */

/** ExecuteParticle vtable */
typedef struct hace_cep_execute_particle_vtable_t {
    /** Get particle ID */
    const char* (*get_id)(void* self);

    /** Execute particle */
    int (*execute)(void* self, const hace_cep_exec_context_t* ctx,
                   const hace_cep_exec_input_t* input,
                   hace_cep_exec_output_t* output,
                   hace_cep_sepi_proof_t* proof);

    /** Destroy particle */
    void (*destroy)(void* self);
} hace_cep_execute_particle_vtable_t;

/** ExecuteParticle instance */
typedef struct {
    const hace_cep_execute_particle_vtable_t* vtable;
    void* self;
} hace_cep_execute_particle_t;

/* ============================================================================
 * Adapter Interface
 * ============================================================================ */

/** Adapter vtable (extends ExecuteParticle) */
typedef struct hace_cep_adapter_vtable_t {
    /* ExecuteParticle vtable */
    const char* (*get_id)(void* self);
    int (*execute)(void* self, const hace_cep_exec_context_t* ctx,
                   const hace_cep_exec_input_t* input,
                   hace_cep_exec_output_t* output,
                   hace_cep_sepi_proof_t* proof);
    void (*destroy)(void* self);

    /** Get adapter type */
    hace_cep_adapter_type_t (*get_adapter_type)(void* self);
} hace_cep_adapter_vtable_t;

/** Adapter instance */
typedef struct {
    const hace_cep_adapter_vtable_t* vtable;
    void* self;
} hace_cep_adapter_t;

/* ============================================================================
 * Memory Management
 * ============================================================================ */

/** Free output data allocated by execute() */
HACE_CEP_API void hace_cep_free_output(hace_cep_exec_output_t* output);

/** Free particle instance */
HACE_CEP_API void hace_cep_free_particle(hace_cep_execute_particle_t* particle);

/** Free adapter instance */
HACE_CEP_API void hace_cep_free_adapter(hace_cep_adapter_t* adapter);

/* ============================================================================
 * FDI Adapter (Function Direct Import)
 * ============================================================================ */

/** Create FDI adapter wrapping an ExecuteParticle */
HACE_CEP_API int hace_cep_fdi_adapter_create(
    const hace_cep_execute_particle_t* inner,
    const char* id,
    hace_cep_adapter_t* out_adapter);

/* ============================================================================
 * FFI Adapter (Foreign Function Interface)
 * ============================================================================ */

/** FFI Adapter configuration */
typedef struct {
    const char* library_path;
    const char* execute_symbol;
    const char* init_symbol;      /* optional */
    const char* deinit_symbol;    /* optional */
} hace_cep_ffi_config_t;

/** Create FFI adapter */
HACE_CEP_API int hace_cep_ffi_adapter_create(
    const char* id,
    const hace_cep_ffi_config_t* config,
    hace_cep_adapter_t* out_adapter);

/** Load FFI adapter library */
HACE_CEP_API int hace_cep_ffi_adapter_load(hace_cep_adapter_t* adapter);

/* ============================================================================
 * FPI Adapter (Foreign Process Invocation)
 * ============================================================================ */

/** FPI Adapter configuration */
typedef struct {
    const char* command;
    const char** args;
    uint32_t args_count;
} hace_cep_fpi_config_t;

/** Create FPI adapter */
HACE_CEP_API int hace_cep_fpi_adapter_create(
    const char* id,
    const hace_cep_fpi_config_t* config,
    hace_cep_adapter_t* out_adapter);

/* ============================================================================
 * WASM Adapter
 * ============================================================================ */

/** WASM Adapter configuration */
typedef struct {
    const uint8_t* wasm_bytes;
    uint32_t wasm_bytes_len;
    uint32_t memory_pages;
    uint8_t allow_wasi;
} hace_cep_wasm_config_t;

/** Create WASM adapter */
HACE_CEP_API int hace_cep_wasm_adapter_create(
    const char* id,
    const hace_cep_wasm_config_t* config,
    hace_cep_adapter_t* out_adapter);

/** Create WASM adapter from file */
HACE_CEP_API int hace_cep_wasm_adapter_create_from_file(
    const char* id,
    const char* path,
    hace_cep_adapter_t* out_adapter);

/* ============================================================================
 * Dynamic Library Adapter
 * ============================================================================ */

/** Dylib Adapter configuration */
typedef struct {
    const char* library_path;
    const char* execute_symbol;
    const char* init_symbol;      /* optional */
    const char* deinit_symbol;    /* optional */
} hace_cep_dylib_config_t;

/** Create Dylib adapter */
HACE_CEP_API int hace_cep_dylib_adapter_create(
    const char* id,
    const hace_cep_dylib_config_t* config,
    hace_cep_adapter_t* out_adapter);

/** Load Dylib adapter */
HACE_CEP_API int hace_cep_dylib_adapter_load(hace_cep_adapter_t* adapter);

/* ============================================================================
 * Static Library Adapter
 * ============================================================================ */

/** StaticLib Adapter configuration */
typedef struct {
    const char* execute_symbol;
    const char* init_symbol;      /* optional */
    const char* deinit_symbol;    /* optional */
} hace_cep_staticlib_config_t;

/** Create StaticLib adapter */
HACE_CEP_API int hace_cep_staticlib_adapter_create(
    const char* id,
    const hace_cep_staticlib_config_t* config,
    hace_cep_adapter_t* out_adapter);

/** Initialize StaticLib adapter */
HACE_CEP_API int hace_cep_staticlib_adapter_initialize(hace_cep_adapter_t* adapter);

/* ============================================================================
 * AME Adapter
 * ============================================================================ */

/** AME Adapter configuration */
typedef struct {
    const char* manifest_path;
} hace_cep_ame_config_t;

/** Create AME adapter */
HACE_CEP_API int hace_cep_ame_adapter_create(
    const char* id,
    const hace_cep_ame_config_t* config,
    hace_cep_adapter_t* out_adapter);

/** Initialize AME adapter */
HACE_CEP_API int hace_cep_ame_adapter_initialize(hace_cep_adapter_t* adapter);

/* ============================================================================
 * Python Adapter
 * ============================================================================ */

/** Py Adapter configuration */
typedef struct {
    const char* module_path;
    const char* function_name;
} hace_cep_py_config_t;

/** Create Py adapter */
HACE_CEP_API int hace_cep_py_adapter_create(
    const char* id,
    const hace_cep_py_config_t* config,
    hace_cep_adapter_t* out_adapter);

/* ============================================================================
 * Go Adapter
 * ============================================================================ */

/** Go Adapter configuration */
typedef struct {
    const char* package_path;
    const char* function_name;
} hace_cep_go_config_t;

/** Create Go adapter */
HACE_CEP_API int hace_cep_go_adapter_create(
    const char* id,
    const hace_cep_go_config_t* config,
    hace_cep_adapter_t* out_adapter);

/* ============================================================================
 * Registry
 * ============================================================================ */

/** Particle metadata */
typedef struct {
    const char* version;
    const char* description;
    const char** tags;
    uint32_t tags_count;
    const char** capabilities;
    uint32_t capabilities_count;
    const char* author;
} hace_cep_particle_metadata_t;

/** Registry handle (opaque) */
typedef struct hace_cep_registry_t hace_cep_registry_t;

/** Create registry */
HACE_CEP_API int hace_cep_registry_create(hace_cep_registry_t** out_registry);

/** Destroy registry */
HACE_CEP_API void hace_cep_registry_destroy(hace_cep_registry_t* registry);

/** Register particle */
HACE_CEP_API int hace_cep_registry_register(
    hace_cep_registry_t* registry,
    const char* id,
    const char* rns,
    const hace_cep_execute_particle_t* particle,
    const hace_cep_particle_metadata_t* metadata);

/** Get particle by ID */
HACE_CEP_API int hace_cep_registry_get(
    hace_cep_registry_t* registry,
    const char* id,
    hace_cep_execute_particle_t* out_particle);

/** Get particle by RNS */
HACE_CEP_API int hace_cep_registry_get_by_rns(
    hace_cep_registry_t* registry,
    const char* rns,
    hace_cep_execute_particle_t* out_particle);

/** Get particles by adapter type */
HACE_CEP_API int hace_cep_registry_get_by_adapter_type(
    hace_cep_registry_t* registry,
    hace_cep_adapter_type_t adapter_type,
    hace_cep_execute_particle_t** out_particles,
    uint32_t* out_count);

/** List all IDs */
HACE_CEP_API int hace_cep_registry_list_ids(
    hace_cep_registry_t* registry,
    char*** out_ids,
    uint32_t* out_count);

/** List all RNS */
HACE_CEP_API int hace_cep_registry_list_rns(
    hace_cep_registry_t* registry,
    char*** out_rns,
    uint32_t* out_count);

/** Unregister particle */
HACE_CEP_API int hace_cep_registry_unregister(
    hace_cep_registry_t* registry,
    const char* id);

/** Get registry length */
HACE_CEP_API uint32_t hace_cep_registry_len(hace_cep_registry_t* registry);

/* ============================================================================
 * Manifest
 * ============================================================================ */

/** Manifest handle (opaque) */
typedef struct hace_cep_manifest_t hace_cep_manifest_t;

/** Adapter config in manifest */
typedef struct {
    const char* adapter_type;  /* "fdi", "ffi", "fpi", "wasm", "dylib", "staticlib", "ame", "py", "go" */
    uint8_t default_adapter;
    const char* path;          /* optional */
    const char* symbol;        /* optional */
    const char* config_json;   /* optional JSON config */
} hace_cep_manifest_adapter_config_t;

/** Plugin config in manifest */
typedef struct {
    const char* plugin_type;
    const char* name;
    const char* config_json;   /* optional JSON config */
} hace_cep_manifest_plugin_config_t;

/** Fixer config in manifest */
typedef struct {
    const char* fixer_type;
    const char* name;
    const char* from_version;  /* optional */
    const char* to_version;    /* optional */
    const char* config_json;   /* optional JSON config */
} hace_cep_manifest_fixer_config_t;

/** Execution requirements */
typedef struct {
    uint64_t min_memory;       /* 0 = not specified */
    const char** cpu_features;
    uint32_t cpu_features_count;
    const char** os;
    uint32_t os_count;
    const char** arch;
    uint32_t arch_count;
    const char** runtime;
    uint32_t runtime_count;
    uint8_t network;
    uint8_t filesystem;
    uint64_t max_execution_time_ms;  /* 0 = not specified */
} hace_cep_execution_requirements_t;

/** Create manifest */
HACE_CEP_API int hace_cep_manifest_create(
    const char* id,
    const char* rns,
    const char* version,
    hace_cep_manifest_t** out_manifest);

/** Destroy manifest */
HACE_CEP_API void hace_cep_manifest_destroy(hace_cep_manifest_t* manifest);

/** Set manifest description */
HACE_CEP_API int hace_cep_manifest_set_description(
    hace_cep_manifest_t* manifest,
    const char* description);

/** Set manifest author */
HACE_CEP_API int hace_cep_manifest_set_author(
    hace_cep_manifest_t* manifest,
    const char* author);

/** Add tag */
HACE_CEP_API int hace_cep_manifest_add_tag(
    hace_cep_manifest_t* manifest,
    const char* tag);

/** Add capability */
HACE_CEP_API int hace_cep_manifest_add_capability(
    hace_cep_manifest_t* manifest,
    const char* capability);

/** Add adapter config */
HACE_CEP_API int hace_cep_manifest_add_adapter(
    hace_cep_manifest_t* manifest,
    const char* name,
    const hace_cep_manifest_adapter_config_t* config);

/** Add plugin config */
HACE_CEP_API int hace_cep_manifest_add_plugin(
    hace_cep_manifest_t* manifest,
    const hace_cep_manifest_plugin_config_t* config);

/** Add fixer config */
HACE_CEP_API int hace_cep_manifest_add_fixer(
    hace_cep_manifest_t* manifest,
    const hace_cep_manifest_fixer_config_t* config);

/** Set requirements */
HACE_CEP_API int hace_cep_manifest_set_requirements(
    hace_cep_manifest_t* manifest,
    const hace_cep_execution_requirements_t* requirements);

/** Serialize manifest to JSON */
HACE_CEP_API int hace_cep_manifest_to_json(
    hace_cep_manifest_t* manifest,
    char** out_json);

/** Deserialize manifest from JSON */
HACE_CEP_API int hace_cep_manifest_from_json(
    const char* json,
    hace_cep_manifest_t** out_manifest);

/* ============================================================================
 * Bundle
 * ============================================================================ */

/** Bundle handle (opaque) */
typedef struct hace_cep_bundle_t hace_cep_bundle_t;

/** Create bundle */
HACE_CEP_API int hace_cep_bundle_create(
    const char* id,
    const char* version,
    hace_cep_bundle_t** out_bundle);

/** Destroy bundle */
HACE_CEP_API void hace_cep_bundle_destroy(hace_cep_bundle_t* bundle);

/** Add particle to bundle */
HACE_CEP_API int hace_cep_bundle_add_particle(
    hace_cep_bundle_t* bundle,
    hace_cep_manifest_t* manifest);

/** Serialize bundle to JSON */
HACE_CEP_API int hace_cep_bundle_to_json(
    hace_cep_bundle_t* bundle,
    char** out_json);

/* ============================================================================
 * Plugin Interface (Behavior Extensions)
 * ============================================================================ */

/** Plugin vtable */
typedef struct hace_cep_plugin_vtable_t {
    const char* (*get_name)(void* self);
    int (*wrap)(void* self, const hace_cep_execute_particle_t* particle,
                hace_cep_execute_particle_t* out_wrapped);
    void (*destroy)(void* self);
} hace_cep_plugin_vtable_t;

/** Plugin instance */
typedef struct {
    const hace_cep_plugin_vtable_t* vtable;
    void* self;
} hace_cep_plugin_t;

/** Create metrics plugin */
HACE_CEP_API int hace_cep_metrics_plugin_create(
    const char* name,
    hace_cep_plugin_t* out_plugin);

/** Create tracing plugin */
HACE_CEP_API int hace_cep_tracing_plugin_create(
    const char* name,
    hace_cep_plugin_t* out_plugin);

/** Create auth plugin */
HACE_CEP_API int hace_cep_auth_plugin_create(
    const char* name,
    hace_cep_plugin_t* out_plugin);

/** Create cache plugin */
HACE_CEP_API int hace_cep_cache_plugin_create(
    const char* name,
    hace_cep_plugin_t* out_plugin);

/* ============================================================================
 * Fixer Interface (Compatibility Layer)
 * ============================================================================ */

/** Fixer vtable */
typedef struct hace_cep_fixer_vtable_t {
    const char* (*get_name)(void* self);
    int (*fix_input)(void* self, const hace_cep_exec_input_t* input,
                     hace_cep_exec_input_t* out_fixed);
    int (*fix_output)(void* self, const hace_cep_exec_output_t* output,
                      hace_cep_exec_output_t* out_fixed);
    int (*wrap)(void* self, const hace_cep_execute_particle_t* particle,
                hace_cep_execute_particle_t* out_wrapped);
    void (*destroy)(void* self);
} hace_cep_fixer_vtable_t;

/** Fixer instance */
typedef struct {
    const hace_cep_fixer_vtable_t* vtable;
    void* self;
} hace_cep_fixer_t;

/** Create compat fixer */
HACE_CEP_API int hace_cep_compat_fixer_create(
    const char* name,
    const char* from_version,
    const char* to_version,
    int (*transform_fn)(const uint8_t* input, uint32_t input_len,
                        uint8_t** output, uint32_t* output_len),
    hace_cep_fixer_t* out_fixer);

/** Create migration fixer */
HACE_CEP_API int hace_cep_migration_fixer_create(
    const char* name,
    int (*migration_fn)(const uint8_t* input, uint32_t input_len,
                        uint8_t** output, uint32_t* output_len),
    hace_cep_fixer_t* out_fixer);

/** Create shim fixer */
HACE_CEP_API int hace_cep_shim_fixer_create(
    const char* name,
    int (*shim_fn)(const uint8_t* input, uint32_t input_len,
                   uint8_t** output, uint32_t* output_len),
    hace_cep_fixer_t* out_fixer);

/* ============================================================================
 * Version Info
 * ============================================================================ */

/** Get CEP SDK version */
HACE_CEP_API const char* hace_cep_version(void);

/** Get CEP ABI version */
HACE_CEP_API uint32_t hace_cep_abi_version(void);

#ifdef __cplusplus
}
#endif

#endif /* HACE_CEP_H */
