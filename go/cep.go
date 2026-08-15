// Package cep provides Go bindings for the CEP (Crystallized Execute Particle) SDK.
//
// This package provides Go types and interfaces that mirror the Rust CEP SDK,
// enabling Go programs to implement ExecuteParticle and interact with the
// CEP ecosystem (Registry, Manifest, Adapters, etc.).
//
// ## CRI (Cross Runtime Interface) Compliance
//
// Per CONA canon (conda-actor-executor.ail#L5927-5947), all executor-* crates
// MUST expose unified FES-layer features for cross-runtime compatibility.
// FES layers: ipoc, capor, racor, fan, race.

package cep

import (
	"encoding/json"
	"fmt"
	"sync"
)

// CriVersion is the Cross-Runtime Interface protocol version.
// MUST match across all runtime implementations (Rust, Python, Go, TS, PHP, Dart, WASM, FFI).
const CriVersion = "1.0.0"

// FesFeatures enumerates the FES (Fractal Execution Structure) layers
// that this SDK build supports, mirroring Rust Cargo.toml feature flags.
// These MUST be identical across all runtime implementations for CRI compliance.
type FesFeatures struct {
	Ipor  bool // IPO — Input → Process → Output (mandatory control-flow contract)
	Capor bool // CAPOR — Capacity Operation Router (WHAT: FAN → Particle)
	Racor bool // RACOR — RAC Operation Router (HOW/WHERE: RAC URI → Route)
	Fan   bool // FAN — FEATURES/FAN capability execution
	Race  bool // RACE — Dual role: Racer (server/sender/caller) + Racee (client/receiver/callee)
}

// DefaultFesFeatures returns the full FES feature set enabled by default.
func DefaultFesFeatures() FesFeatures {
	return FesFeatures{
		Ipor:  true,
		Capor: true,
		Racor: true,
		Fan:   true,
		Race:  true,
	}
}

// Hash32 represents a 32-byte hash
type Hash32 [32]byte

// ExecContext contains execution context (sepi_prev, epoch)
type ExecContext struct {
	SepiPrev *Hash32 `json:"sepi_prev,omitempty"`
	Epoch    uint64   `json:"epoch"`
}

// NewExecContext creates a new execution context
func NewExecContext(epoch uint64) *ExecContext {
	return &ExecContext{Epoch: epoch}
}

// WithSepiPrev sets the previous SEPI hash
func (c *ExecContext) WithSepiPrev(sepi Hash32) *ExecContext {
	c.SepiPrev = &sepi
	return c
}

// ExecInput represents execution input payload
type ExecInput struct {
	Payload []byte `json:"payload"`
}

// NewExecInput creates a new execution input
func NewExecInput(payload []byte) *ExecInput {
	return &ExecInput{Payload: payload}
}

// ExecOutput represents execution output payload
type ExecOutput struct {
	Data []byte `json:"data"`
}

// NewExecOutput creates a new execution output
func NewExecOutput(data []byte) *ExecOutput {
	return &ExecOutput{Data: data}
}

// SepiProof represents an execution receipt
type SepiProof struct {
	Root  Hash32  `json:"root"`
	Prev  *Hash32 `json:"prev,omitempty"`
	Epoch uint64  `json:"epoch"`
}

// NewSepiProof creates a new SEPI proof
func NewSepiProof(root Hash32, prev *Hash32, epoch uint64) *SepiProof {
	return &SepiProof{Root: root, Prev: prev, Epoch: epoch}
}

// ExecuteError represents execution errors
type ExecuteError struct {
	Code    string `json:"code"`
	Message string `json:"message"`
}

func (e *ExecuteError) Error() string {
	return fmt.Sprintf("%s: %s", e.Code, e.Message)
}

// Error codes
const (
	ErrCodeInvalidInput       = "INVALID_INPUT"
	ErrCodeExecutionFailed    = "EXECUTION_FAILED"
	ErrCodeAdapterError       = "ADAPTER_ERROR"
	ErrCodeSerializationError = "SERIALIZATION_ERROR"
	ErrCodeNotFound           = "NOT_FOUND"
)

// NewExecuteError creates a new execution error
func NewExecuteError(code, message string) *ExecuteError {
	return &ExecuteError{Code: code, Message: message}
}

// ExecuteParticle is the universal execution interface
// All adapters implement this interface.
type ExecuteParticle interface {
	ID() string
	Execute(ctx *ExecContext, input *ExecInput) (*ExecOutput, *SepiProof, error)
}

// ParticleClass classifies particles as Native or Artifact
type ParticleClass int

const (
	ParticleClassNative ParticleClass = iota
	ParticleClassArtifact
)

// NativeParticleType represents native particle types
type NativeParticleType int

const (
	NativeParticleTypeLEP NativeParticleType = iota
	NativeParticleTypeCEP
	NativeParticleTypeREP
	NativeParticleTypeMEP
)

// ArtifactParticleType represents artifact particle types
type ArtifactParticleType int

const (
	ArtifactParticleTypeKAP ArtifactParticleType = iota
	ArtifactParticleTypeSAP
	ArtifactParticleTypeMAP
	ArtifactParticleTypeRCP
)

// String returns the string representation
func (t NativeParticleType) String() string {
	switch t {
	case NativeParticleTypeLEP:
		return "LEP"
	case NativeParticleTypeCEP:
		return "CEP"
	case NativeParticleTypeREP:
		return "REP"
	case NativeParticleTypeMEP:
		return "MEP"
	default:
		return "UNKNOWN"
	}
}

func (t ArtifactParticleType) String() string {
	switch t {
	case ArtifactParticleTypeKAP:
		return "KAP"
	case ArtifactParticleTypeSAP:
		return "SAP"
	case ArtifactParticleTypeMAP:
		return "MAP"
	case ArtifactParticleTypeRCP:
		return "RCP"
	default:
		return "UNKNOWN"
	}
}

// Nep is a container of ExecuteParticles (not an enum)
type Nep struct {
	ID        string
	Particles []ExecuteParticle
}

// NewNep creates a new NEP
func NewNep(id string) *Nep {
	return &Nep{ID: id, Particles: make([]ExecuteParticle, 0)}
}

// AddParticle adds a particle to the NEP
func (n *Nep) AddParticle(p ExecuteParticle) {
	n.Particles = append(n.Particles, p)
}

// Particle wraps an ExecuteParticle with metadata
type Particle struct {
	ID   string
	Type NativeParticleType
	Impl ExecuteParticle
}

// NewParticle creates a new particle
func NewParticle(id string, ptype NativeParticleType, impl ExecuteParticle) *Particle {
	return &Particle{ID: id, Type: ptype, Impl: impl}
}

// Execute executes the particle
func (p *Particle) Execute(ctx *ExecContext, input *ExecInput) (*ExecOutput, *SepiProof, error) {
	return p.Impl.Execute(ctx, input)
}

// AdapterType classifies adapter types
type AdapterType int

const (
	AdapterTypeFDI AdapterType = iota
	AdapterTypeFFI
	AdapterTypeFPI
	AdapterTypeWASM
	AdapterTypeDYLIB
	AdapterTypeSTATICLIB
	AdapterTypeAME
	AdapterTypePY
	AdapterTypeGO
)

func (t AdapterType) String() string {
	switch t {
	case AdapterTypeFDI:
		return "FDI"
	case AdapterTypeFFI:
		return "FFI"
	case AdapterTypeFPI:
		return "FPI"
	case AdapterTypeWASM:
		return "WASM"
	case AdapterTypeDYLIB:
		return "DYLIB"
	case AdapterTypeSTATICLIB:
		return "STATICLIB"
	case AdapterTypeAME:
		return "AME"
	case AdapterTypePY:
		return "PY"
	case AdapterTypeGO:
		return "GO"
	default:
		return "UNKNOWN"
	}
}

// Adapter is the interface all adapters implement
type Adapter interface {
	ExecuteParticle
	AdapterType() AdapterType
}

// FdiAdapter implements FDI (Function Direct Import) adapter
type FdiAdapter struct {
	Inner ExecuteParticle
	ID    string
}

// NewFdiAdapter creates a new FDI adapter
func NewFdiAdapter(inner ExecuteParticle, id string) *FdiAdapter {
	return &FdiAdapter{Inner: inner, ID: id}
}

func (a *FdiAdapter) ID() string {
	return a.ID
}

func (a *FdiAdapter) Execute(ctx *ExecContext, input *ExecInput) (*ExecOutput, *SepiProof, error) {
	return a.Inner.Execute(ctx, input)
}

func (a *FdiAdapter) AdapterType() AdapterType {
	return AdapterTypeFDI
}

// FfiAdapter implements FFI (Foreign Function Interface) adapter
type FfiAdapter struct {
	ID           string
	SymbolName   string
	LibraryPath  string
	libraryHandle uintptr // Would use plugin package in real impl
}

// NewFfiAdapter creates a new FFI adapter
func NewFfiAdapter(id, symbolName, libraryPath string) *FfiAdapter {
	return &FfiAdapter{ID: id, SymbolName: symbolName, LibraryPath: libraryPath}
}

func (a *FfiAdapter) ID() string {
	return a.ID
}

func (a *FfiAdapter) Execute(ctx *ExecContext, input *ExecInput) (*ExecOutput, *SepiProof, error) {
	// FFI: Marshal to C-ABI, call function, unmarshal result
	// This would use plugin.Open in real implementation
	return nil, nil, NewExecuteError(ErrCodeAdapterError, "FFI adapter not fully implemented")
}

func (a *FfiAdapter) AdapterType() AdapterType {
	return AdapterTypeFFI
}

// Load loads the dynamic library
func (a *FfiAdapter) Load() error {
	// Would use plugin.Open(a.LibraryPath) in real implementation
	return NewExecuteError(ErrCodeAdapterError, "FFI adapter Load not implemented")
}

// FpiAdapter implements FPI (Foreign Process Invocation) adapter
type FpiAdapter struct {
	ID      string
	Command string
	Args    []string
}

// NewFpiAdapter creates a new FPI adapter
func NewFpiAdapter(id, command string, args []string) *FpiAdapter {
	return &FpiAdapter{ID: id, Command: command, Args: args}
}

func (a *FpiAdapter) ID() string {
	return a.ID
}

func (a *FpiAdapter) Execute(ctx *ExecContext, input *ExecInput) (*ExecOutput, *SepiProof, error) {
	// FPI: Spawn process, send input via stdin/stdout, receive output
	// This would use os/exec in real implementation
	return nil, nil, NewExecuteError(ErrCodeAdapterError, "FPI adapter not fully implemented")
}

func (a *FpiAdapter) AdapterType() AdapterType {
	return AdapterTypeFPI
}

// WasmAdapter implements WASM adapter
type WasmAdapter struct {
	ID        string
	WasmBytes []byte
}

// NewWasmAdapter creates a new WASM adapter
func NewWasmAdapter(id string, wasmBytes []byte) *WasmAdapter {
	return &WasmAdapter{ID: id, WasmBytes: wasmBytes}
}

// NewWasmAdapterFromFile creates a WASM adapter from file
func NewWasmAdapterFromFile(id, path string) (*WasmAdapter, error) {
	// Would read file in real implementation
	return nil, NewExecuteError(ErrCodeAdapterError, "WASM adapter from file not implemented")
}

func (a *WasmAdapter) ID() string {
	return a.ID
}

func (a *WasmAdapter) Execute(ctx *ExecContext, input *ExecInput) (*ExecOutput, *SepiProof, error) {
	// WASM: Instantiate module, allocate memory, call export, read result
	// Would use wasmtime-go or wazero in real implementation
	return nil, nil, NewExecuteError(ErrCodeAdapterError, "WASM adapter not fully implemented")
}

func (a *WasmAdapter) AdapterType() AdapterType {
	return AdapterTypeWASM
}

// DylibAdapter implements dynamic library adapter (.so, .dll, .dylib)
type DylibAdapter struct {
	ID       string
	Path     string
	Symbol   string
	handle   uintptr // Would use plugin package
}

// NewDylibAdapter creates a new dynamic library adapter
func NewDylibAdapter(id, path, symbol string) *DylibAdapter {
	return &DylibAdapter{ID: id, Path: path, Symbol: symbol}
}

func (a *DylibAdapter) ID() string {
	return a.ID
}

func (a *DylibAdapter) Execute(ctx *ExecContext, input *ExecInput) (*ExecOutput, *SepiProof, error) {
	// Dylib: dlopen/LoadLibrary, resolve symbol, call function
	// Would use plugin.Open in real implementation
	return nil, nil, NewExecuteError(ErrCodeAdapterError, "Dylib adapter not fully implemented")
}

func (a *DylibAdapter) AdapterType() AdapterType {
	return AdapterTypeDYLIB
}

// Load loads the dynamic library
func (a *DylibAdapter) Load() error {
	// Would use plugin.Open(a.Path) in real implementation
	return NewExecuteError(ErrCodeAdapterError, "Dylib adapter Load not implemented")
}

// StaticLibAdapter implements static library adapter (.a, .lib)
type StaticLibAdapter struct {
	ID     string
	Symbol string
}

// NewStaticLibAdapter creates a new static library adapter
func NewStaticLibAdapter(id, symbol string) *StaticLibAdapter {
	return &StaticLibAdapter{ID: id, Symbol: symbol}
}

func (a *StaticLibAdapter) ID() string {
	return a.ID
}

func (a *StaticLibAdapter) Execute(ctx *ExecContext, input *ExecInput) (*ExecOutput, *SepiProof, error) {
	// StaticLib: Link-time bound, direct call via symbol
	return nil, nil, NewExecuteError(ErrCodeAdapterError, "StaticLib adapter not fully implemented")
}

func (a *StaticLibAdapter) AdapterType() AdapterType {
	return AdapterTypeSTATICLIB
}

// Initialize initializes the static library
func (a *StaticLibAdapter) Initialize() error {
	// Static library symbols are linked at compile time
	return nil
}

// AmeAdapter implements AME (Actor Module Executable) adapter
type AmeAdapter struct {
	ID           string
	ManifestPath string
	Inner        ExecuteParticle
}

// NewAmeAdapter creates a new AME adapter
func NewAmeAdapter(id, manifestPath string) *AmeAdapter {
	return &AmeAdapter{ID: id, ManifestPath: manifestPath}
}

func (a *AmeAdapter) ID() string {
	return a.ID
}

func (a *AmeAdapter) Execute(ctx *ExecContext, input *ExecInput) (*ExecOutput, *SepiProof, error) {
	if a.Inner == nil {
		return nil, nil, NewExecuteError(ErrCodeAdapterError, "AME adapter not initialized")
	}
	return a.Inner.Execute(ctx, input)
}

func (a *AmeAdapter) AdapterType() AdapterType {
	return AdapterTypeAME
}

// Initialize initializes the AME adapter
func (a *AmeAdapter) Initialize() error {
	// Would parse manifest and create inner adapter
	return NewExecuteError(ErrCodeAdapterError, "AME adapter Initialize not implemented")
}

// PyAdapter implements Python adapter
type PyAdapter struct {
	ID           string
	ModulePath   string
	FunctionName string
}

// NewPyAdapter creates a new Python adapter
func NewPyAdapter(id, modulePath, functionName string) *PyAdapter {
	return &PyAdapter{ID: id, ModulePath: modulePath, FunctionName: functionName}
}

func (a *PyAdapter) ID() string {
	return a.ID
}

func (a *PyAdapter) Execute(ctx *ExecContext, input *ExecInput) (*ExecOutput, *SepiProof, error) {
	// Py: Use Python C API or gopy to call function
	return nil, nil, NewExecuteError(ErrCodeAdapterError, "Py adapter not fully implemented")
}

func (a *PyAdapter) AdapterType() AdapterType {
	return AdapterTypePY
}

// GoAdapter implements Go adapter (for cross-package calls)
type GoAdapter struct {
	ID           string
	PackagePath  string
	FunctionName string
}

// NewGoAdapter creates a new Go adapter
func NewGoAdapter(id, packagePath, functionName string) *GoAdapter {
	return &GoAdapter{ID: id, PackagePath: packagePath, FunctionName: functionName}
}

func (a *GoAdapter) ID() string {
	return a.ID
}

func (a *GoAdapter) Execute(ctx *ExecContext, input *ExecInput) (*ExecOutput, *SepiProof, error) {
	// Go: Direct function call or plugin
	return nil, nil, NewExecuteError(ErrCodeAdapterError, "Go adapter not fully implemented")
}

func (a *GoAdapter) AdapterType() AdapterType {
	return AdapterTypeGO
}

// ParticleMetadata contains metadata for registry
type ParticleMetadata struct {
	Version      string   `json:"version"`
	Description  string   `json:"description"`
	Tags         []string `json:"tags"`
	Capabilities []string `json:"capabilities"`
	Author       string   `json:"author"`
}

// RegistryEntry represents a registered particle
type RegistryEntry struct {
	ID           string
	RNS          string
	Particle     ExecuteParticle
	AdapterType  *AdapterType
	Metadata     ParticleMetadata
}

// CepRegistry manages ExecuteParticle instances
type CepRegistry struct {
	entries       map[string]*RegistryEntry
	byRNS         map[string]string
	byAdapterType map[AdapterType][]string
	mu            sync.RWMutex
}

// NewCepRegistry creates a new registry
func NewCepRegistry() *CepRegistry {
	return &CepRegistry{
		entries:       make(map[string]*RegistryEntry),
		byRNS:         make(map[string]string),
		byAdapterType: make(map[AdapterType][]string),
	}
}

// Register registers a particle
func (r *CepRegistry) Register(id, rns string, particle ExecuteParticle, metadata ParticleMetadata) error {
	r.mu.Lock()
	defer r.mu.Unlock()

	if _, exists := r.entries[id]; exists {
		return NewExecuteError(ErrCodeNotFound, fmt.Sprintf("Particle '%s' already registered", id))
	}

	var adapterType *AdapterType
	if adapter, ok := particle.(Adapter); ok {
		at := adapter.AdapterType()
		adapterType = &at
	}

	entry := &RegistryEntry{
		ID:          id,
		RNS:         rns,
		Particle:    particle,
		AdapterType: adapterType,
		Metadata:    metadata,
	}

	r.entries[id] = entry
	r.byRNS[rns] = id

	if adapterType != nil {
		r.byAdapterType[*adapterType] = append(r.byAdapterType[*adapterType], id)
	}

	return nil
}

// Get retrieves a particle by ID
func (r *CepRegistry) Get(id string) (ExecuteParticle, bool) {
	r.mu.RLock()
	defer r.mu.RUnlock()

	if entry, ok := r.entries[id]; ok {
		return entry.Particle, true
	}
	return nil, false
}

// GetByRNS retrieves a particle by RNS
func (r *CepRegistry) GetByRNS(rns string) (ExecuteParticle, bool) {
	r.mu.RLock()
	defer r.mu.RUnlock()

	if id, ok := r.byRNS[rns]; ok {
		if entry, ok := r.entries[id]; ok {
			return entry.Particle, true
		}
	}
	return nil, false
}

// GetByAdapterType retrieves all particles of an adapter type
func (r *CepRegistry) GetByAdapterType(adapterType AdapterType) []ExecuteParticle {
	r.mu.RLock()
	defer r.mu.RUnlock()

	ids := r.byAdapterType[adapterType]
	result := make([]ExecuteParticle, 0, len(ids))
	for _, id := range ids {
		if entry, ok := r.entries[id]; ok {
			result = append(result, entry.Particle)
		}
	}
	return result
}

// ListIDs returns all registered IDs
func (r *CepRegistry) ListIDs() []string {
	r.mu.RLock()
	defer r.mu.RUnlock()

	ids := make([]string, 0, len(r.entries))
	for id := range r.entries {
		ids = append(ids, id)
	}
	return ids
}

// ListRNS returns all registered RNS
func (r *CepRegistry) ListRNS() []string {
	r.mu.RLock()
	defer r.mu.RUnlock()

	rns := make([]string, 0, len(r.byRNS))
	for k := range r.byRNS {
		rns = append(rns, k)
	}
	return rns
}

// Unregister removes a particle
func (r *CepRegistry) Unregister(id string) error {
	r.mu.Lock()
	defer r.mu.Unlock()

	entry, ok := r.entries[id]
	if !ok {
		return NewExecuteError(ErrCodeNotFound, fmt.Sprintf("Particle '%s' not found", id))
	}

	delete(r.entries, id)
	delete(r.byRNS, entry.RNS)

	if entry.AdapterType != nil {
		ids := r.byAdapterType[*entry.AdapterType]
		for i, v := range ids {
			if v == id {
				r.byAdapterType[*entry.AdapterType] = append(ids[:i], ids[i+1:]...)
				break
			}
		}
	}

	return nil
}

// Len returns the number of registered particles
func (r *CepRegistry) Len() int {
	r.mu.RLock()
	defer r.mu.RUnlock()
	return len(r.entries)
}

// CepManifest represents a particle manifest
type CepManifest struct {
	ID           string                 `json:"id"`
	RNS          string                 `json:"rns"`
	Version      string                 `json:"version"`
	Class        ParticleClass          `json:"class"`
	Description  string                 `json:"description"`
	Author       string                 `json:"author"`
	Tags         []string               `json:"tags"`
	Capabilities []string               `json:"capabilities"`
	Adapters     map[string]AdapterConfig `json:"adapters"`
	Plugins      []PluginConfig         `json:"plugins"`
	Fixers       []FixerConfig          `json:"fixers"`
	Requirements ExecutionRequirements  `json:"requirements"`
	Extra        map[string]interface{} `json:"-"`
}

// NewCepManifest creates a new manifest
func NewCepManifest(id, rns, version string) *CepManifest {
	return &CepManifest{
		ID:           id,
		RNS:          rns,
		Version:      version,
		Class:        ParticleClassNative,
		Adapters:     make(map[string]AdapterConfig),
		Plugins:      make([]PluginConfig, 0),
		Fixers:       make([]FixerConfig, 0),
		Requirements: ExecutionRequirements{},
		Extra:        make(map[string]interface{}),
	}
}

// AdapterConfig represents adapter configuration in manifest
type AdapterConfig struct {
	AdapterType string                 `json:"adapter_type"`
	Default     bool                   `json:"default"`
	Path        string                 `json:"path,omitempty"`
	Symbol      string                 `json:"symbol,omitempty"`
	Config      map[string]interface{} `json:"-"`
}

// PluginConfig represents plugin configuration in manifest
type PluginConfig struct {
	PluginType string                 `json:"plugin_type"`
	Name       string                 `json:"name"`
	Config     map[string]interface{} `json:"-"`
}

// FixerConfig represents fixer configuration in manifest
type FixerConfig struct {
	FixerType  string                 `json:"fixer_type"`
	Name       string                 `json:"name"`
	FromVersion string                `json:"from_version,omitempty"`
	ToVersion   string                `json:"to_version,omitempty"`
	Config      map[string]interface{} `json:"-"`
}

// ExecutionRequirements represents execution requirements
type ExecutionRequirements struct {
	MinMemory           *uint64  `json:"min_memory,omitempty"`
	CPUFeatures         []string `json:"cpu_features"`
	OS                  []string `json:"os"`
	Arch                []string `json:"arch"`
	Runtime             []string `json:"runtime"`
	Network             bool     `json:"network"`
	Filesystem          bool     `json:"filesystem"`
	MaxExecutionTimeMs  *uint64  `json:"max_execution_time_ms,omitempty"`
}

// ToJSON serializes manifest to JSON
func (m *CepManifest) ToJSON() (string, error) {
	data, err := json.MarshalIndent(m, "", "  ")
	if err != nil {
		return "", err
	}
	return string(data), nil
}

// FromJSON deserializes manifest from JSON
func FromJSON(data string) (*CepManifest, error) {
	var m CepManifest
	err := json.Unmarshal([]byte(data), &m)
	if err != nil {
		return nil, err
	}
	return &m, nil
}

// CepBundle represents a collection of particles
type CepBundle struct {
	ID                 string         `json:"id"`
	Version            string         `json:"version"`
	Particles          []*CepManifest `json:"particles"`
	SharedPlugins      []PluginConfig `json:"shared_plugins"`
	SharedFixers       []FixerConfig  `json:"shared_fixers"`
	SharedRequirements ExecutionRequirements `json:"shared_requirements"`
}

// NewCepBundle creates a new bundle
func NewCepBundle(id, version string) *CepBundle {
	return &CepBundle{
		ID:                 id,
		Version:            version,
		Particles:          make([]*CepManifest, 0),
		SharedPlugins:      make([]PluginConfig, 0),
		SharedFixers:       make([]FixerConfig, 0),
		SharedRequirements: ExecutionRequirements{},
	}
}

// AddParticle adds a particle to the bundle
func (b *CepBundle) AddParticle(manifest *CepManifest) *CepBundle {
	b.Particles = append(b.Particles, manifest)
	return b
}

// ToJSON serializes bundle to JSON
func (b *CepBundle) ToJSON() (string, error) {
	data, err := json.MarshalIndent(b, "", "  ")
	if err != nil {
		return "", err
	}
	return string(data), nil
}

// ExampleParticle is a simple example implementation
type ExampleParticle struct {
	ID string
}

func (p *ExampleParticle) ID() string {
	return p.ID
}

func (p *ExampleParticle) Execute(ctx *ExecContext, input *ExecInput) (*ExecOutput, *SepiProof, error) {
	output := NewExecOutput([]byte("executed: " + string(input.Payload)))
	proof := NewSepiProof(Hash32{}, nil, ctx.Epoch)
	return output, proof, nil
}

// ExampleUsage demonstrates basic usage
func ExampleUsage() {
	// Create a particle
	particle := &ExampleParticle{ID: "example-1"}

	// Create FDI adapter
	adapter := NewFdiAdapter(particle, "example-fdi")

	// Create registry
	registry := NewCepRegistry()

	// Register
	registry.Register("example-1", "hace/example", adapter, ParticleMetadata{
		Version:     "1.0.0",
		Description: "Example particle",
		Author:      "Test",
	})

	// Execute
	ctx := NewExecContext(1)
	input := NewExecInput([]byte("hello"))
	output, proof, err := adapter.Execute(ctx, input)
	if err != nil {
		fmt.Printf("Error: %v\n", err)
		return
	}

	fmt.Printf("Output: %s\n", string(output.Data))
	fmt.Printf("Proof Epoch: %d\n", proof.Epoch)
}

// ============================================================================
// CAPOR Types - Capacity Operation Router (CRD Canon)
// ============================================================================

// FanId - Immutable capability identifier
type FanId string

func NewFanId(id string) FanId {
return FanId(id)
}

func (f FanId) String() string {
return string(f)
}

// FanCapability - What the capability does (immutable)
type FanCapability struct {
ID          FanId   json:\"id\"
Intent      string  json:\"intent\"
Description string  json:\"description\"
Version     string  json:\"version\"
Tags        []string json:\"tags\"
}

// FanRegistry - Catalogue of capabilities in a FEM
type FanRegistry struct {
capabilities map[FanId]*FanCapability
mu           sync.RWMutex
}

func NewFanRegistry() *FanRegistry {
return &FanRegistry{
capabilities: make(map[FanId]*FanCapability),
}
}

func (r *FanRegistry) Register(cap *FanCapability) {
r.mu.Lock()
defer r.mu.Unlock()
r.capabilities[cap.ID] = cap
}

func (r *FanRegistry) Get(id FanId) (*FanCapability, bool) {
r.mu.RLock()
defer r.mu.RUnlock()
cap, ok := r.capabilities[id]
return cap, ok
}

func (r *FanRegistry) List() []*FanCapability {
r.mu.RLock()
defer r.mu.RUnlock()
result := make([]*FanCapability, 0, len(r.capabilities))
for _, cap := range r.capabilities {
result = append(result, cap)
}
return result
}

// ParticleRuntime - Execution substrate
type ParticleRuntime int

const (
ParticleRuntimeRust ParticleRuntime = iota
ParticleRuntimePython
ParticleRuntimeGo
ParticleRuntimePhp
ParticleRuntimeDart
ParticleRuntimeTypeScript
ParticleRuntimeWASM
ParticleRuntimeDLL
ParticleRuntimeSO
ParticleRuntimeAME
ParticleRuntimeGPU
)

var particleRuntimeNames = []string{
\"rust\", \"python\", \"go\", \"php\", \"dart\", \"typescript\",
\"wasm\", \"dll\", \"so\", \"ame\", \"gpu\",
}

func (r ParticleRuntime) String() string {
if int(r) < len(particleRuntimeNames) {
return particleRuntimeNames[r]
}
return \"unknown\"
}

// CapabilityProfile - Scored attributes for CAPOR matching
type CapabilityProfile struct {
LatencyNs         uint64            json:\"latency_ns\"
SandboxScore      uint8             json:\"sandbox_score\"
SecurityScore     uint8             json:\"security_score\"
MemoryMB          uint64            json:\"memory_mb\"
CPUFeatures       []string          json:\"cpu_features\"
Portable          bool              json:\"portable\"
GPUAccelerated    bool              json:\"gpu_accelerated\"
AILibraries       bool              json:\"ai_libraries\"
Custom            map[string]uint32 json:\"custom\"
}

func NewCapabilityProfile() *CapabilityProfile {
return &CapabilityProfile{
LatencyNs:    1_000_000,
SandboxScore: 0,
SecurityScore: 50,
MemoryMB:     64,
CPUFeatures:  []string{},
Portable:     false,
GPUAccelerated: false,
AILibraries:  false,
Custom:       make(map[string]uint32),
}
}

// ExecutionContext - Mandatory input for CAPOR
type ExecutionContext struct {
RACURI           string            json:\"rac_uri\"
Provider         string            json:\"provider\"
FanID            FanId             json:\"fan_id\"
Platform         string            json:\"platform\"
HostOS           string            json:\"host_os\"
Ruleset          string            json:\"ruleset\"
Security         SecurityProfile   json:\"security\"
LatencyBudgetNs  uint64            json:\"latency_budget_ns\"
MemoryBudgetMB   uint64            json:\"memory_budget_mb\"
SandboxRequired  bool              json:\"sandbox_required\"
Custom           map[string]string json:\"custom\"
}

// SecurityProfile - Security requirements
type SecurityProfile struct {
Level             SecurityLevel json:\"level\"
TEERequired       bool          json:\"tee_required\"
EncryptionRequired bool         json:\"encryption_required\"
AuditRequired     bool          json:\"audit_required\"
}

// SecurityLevel - Security classification
type SecurityLevel int

const (
SecurityLevelLow SecurityLevel = iota
SecurityLevelMedium
SecurityLevelHigh
SecurityLevelCritical
)

func (s SecurityLevel) String() string {
switch s {
case SecurityLevelLow:
return \"Low\"
case SecurityLevelMedium:
return \"Medium\"
case SecurityLevelHigh:
return \"High\"
case SecurityLevelCritical:
return \"Critical\"
default:
return \"Unknown\"
}
}

// ResolutionReason - Why CAPOR chose this particle
type ResolutionReason int

const (
ResolutionReasonExactMatch ResolutionReason = iota
ResolutionReasonBestScore
ResolutionReasonFallback
ResolutionReasonPolicyRequired
ResolutionReasonProviderMatch
ResolutionReasonSecurityMatch
ResolutionReasonSandboxMatch
ResolutionReasonLatencyBudget
ResolutionReasonMemoryBudget
ResolutionReasonCustom
)

func (r ResolutionReason) String() string {
switch r {
case ResolutionReasonExactMatch:
return \"ExactMatch\"
case ResolutionReasonBestScore:
return \"BestScore\"
case ResolutionReasonFallback:
return \"Fallback\"
case ResolutionReasonPolicyRequired:
return \"PolicyRequired\"
case ResolutionReasonProviderMatch:
return \"ProviderMatch\"
case ResolutionReasonSecurityMatch:
return \"SecurityMatch\"
case ResolutionReasonSandboxMatch:
return \"SandboxMatch\"
case ResolutionReasonLatencyBudget:
return \"LatencyBudget\"
case ResolutionReasonMemoryBudget:
return \"MemoryBudget\"
case ResolutionReasonCustom:
return \"Custom\"
default:
return \"Unknown\"
}
}

// CaporDecision - Result of routing
type CaporDecision struct {
FanID             FanId            json:\"fan_id\"
ParticleID        string           json:\"particle_id\"
Runtime           ParticleRuntime  json:\"runtime\"
Score             uint16           json:\"score\"
Reason            ResolutionReason json:\"reason\"
CapabilityProfile CapabilityProfile json:\"capability_profile\"
Alternatives      []CaporDecision  json:\"alternatives\"
}

// ExecuteParticle extension for CAPOR
type CaporParticle interface {
ExecuteParticle
FanID() FanId
Runtime() ParticleRuntime
Profile() *CapabilityProfile
}

// ParticleRegistry - Implementation catalogue for CAPOR
type ParticleRegistry struct {
particles map[string]CaporParticle
byFan     map[FanId][]string
mu        sync.RWMutex
}

func NewParticleRegistry() *ParticleRegistry {
return &ParticleRegistry{
particles: make(map[string]CaporParticle),
byFan:     make(map[FanId][]string),
}
}

func (r *ParticleRegistry) Register(particle CaporParticle) {
r.mu.Lock()
defer r.mu.Unlock()
id := particle.ID()
r.particles[id] = particle
r.byFan[particle.FanID()] = append(r.byFan[particle.FanID()], id)
}

func (r *ParticleRegistry) Get(id string) (CaporParticle, bool) {
r.mu.RLock()
defer r.mu.RUnlock()
p, ok := r.particles[id]
return p, ok
}

func (r *ParticleRegistry) GetByFan(fanId FanId) []CaporParticle {
r.mu.RLock()
defer r.mu.RUnlock()
ids := r.byFan[fanId]
result := make([]CaporParticle, 0, len(ids))
for _, id := range ids {
if p, ok := r.particles[id]; ok {
result = append(result, p)
}
}
return result
}

// RuleEngine - Filters by RNS, ruleset, platform, provider
type RuleEngine struct {
rules []Rule
}

type Rule interface {
Apply(candidates []CaporParticle, ctx *ExecutionContext) ([]CaporParticle, error)
}

func NewRuleEngine() *RuleEngine {
return &RuleEngine{rules: []Rule{}}
}

func (e *RuleEngine) AddRule(rule Rule) {
e.rules = append(e.rules, rule)
}

func (e *RuleEngine) Filter(candidates []CaporParticle, ctx *ExecutionContext) ([]CaporParticle, error) {
result := candidates
for _, rule := range e.rules {
var err error
result, err = rule.Apply(result, ctx)
if err != nil {
return nil, err
}
}
return result, nil
}

// PolicyResolver - Applies RNS, ruleset, authority, security
type PolicyResolver struct {
policies []Policy
}

type Policy interface {
Apply(candidates []CaporParticle, ctx *ExecutionContext) ([]CaporParticle, error)
}

func NewPolicyResolver() *PolicyResolver {
return &PolicyResolver{policies: []Policy{}}
}

func (p *PolicyResolver) AddPolicy(policy Policy) {
p.policies = append(p.policies, policy)
}

func (p *PolicyResolver) Filter(candidates []CaporParticle, ctx *ExecutionContext) ([]CaporParticle, error) {
result := candidates
for _, policy := range p.policies {
var err error
result, err = policy.Apply(result, ctx)
if err != nil {
return nil, err
}
}
return result, nil
}

// Scorer - Computes capability match score
type Scorer struct {
weights ScorerWeights
}

type ScorerWeights struct {
Latency  float32
Sandbox  float32
Security float32
Memory   float32
Custom   map[string]float32
}

func NewScorer() *Scorer {
return &Scorer{
weights: ScorerWeights{
Latency:  0.3,
Sandbox:  0.2,
Security: 0.2,
Memory:   0.1,
Custom:   make(map[string]float32),
},
}
}

type ScoredParticle struct {
Particle CaporParticle
Score    uint16
}

func (s *Scorer) Score(candidates []CaporParticle, ctx *ExecutionContext) ([]ScoredParticle, error) {
var scored []ScoredParticle
for _, particle := range candidates {
profile := particle.Profile()
var score float32

// Latency score (lower is better)
latencyRatio := float32(ctx.LatencyBudgetNs) / float32(profile.LatencyNs)
if latencyRatio > 1.0 {
latencyRatio = 1.0
}
score += latencyRatio * s.weights.Latency * 10000.0

// Sandbox score
if ctx.SandboxRequired {
score += float32(profile.SandboxScore) / 100.0 * s.weights.Sandbox * 10000.0
}

// Security score
securityMult := float32(0.2)
switch ctx.Security.Level {
case SecurityLevelCritical:
securityMult = 1.0
case SecurityLevelHigh:
securityMult = 0.8
case SecurityLevelMedium:
securityMult = 0.5
case SecurityLevelLow:
securityMult = 0.2
}
score += float32(profile.SecurityScore) / 100.0 * s.weights.Security * securityMult * 10000.0

// Memory score (lower is better)
memoryRatio := float32(ctx.MemoryBudgetMB) / float32(profile.MemoryMB)
if memoryRatio > 1.0 {
memoryRatio = 1.0
}
score += memoryRatio * s.weights.Memory * 10000.0

scored = append(scored, ScoredParticle{
Particle: particle,
Score:    uint16(score),
})
}
return scored, nil
}

// CaporRouter - Context-aware capability router
type CaporRouter struct {
femID           string
particleRegistry *ParticleRegistry
fanRegistry      *FanRegistry
ruleEngine       *RuleEngine
policyResolver   *PolicyResolver
scorer           *Scorer
}

func NewCaporRouter(femID string) *CaporRouter {
return &CaporRouter{
femID:            femID,
particleRegistry: NewParticleRegistry(),
fanRegistry:      NewFanRegistry(),
ruleEngine:       NewRuleEngine(),
policyResolver:   NewPolicyResolver(),
scorer:           NewScorer(),
}
}

func (r *CaporRouter) RegisterParticle(particle CaporParticle) {
r.particleRegistry.Register(particle)
}

func (r *CaporRouter) RegisterFan(cap *FanCapability) {
r.fanRegistry.Register(cap)
}

func (r *CaporRouter) Resolve(ctx *ExecutionContext) (*CaporDecision, error) {
// 1. Get FAN capability
fanCap, ok := r.fanRegistry.Get(ctx.FanID)
if !ok {
return nil, NewExecuteError(ErrCodeNotFound, fmt.Sprintf(\"FAN '%s' not found\", ctx.FanID))
}
_ = fanCap // used for validation

// 2. Get candidate particles for this FAN
candidates := r.particleRegistry.GetByFan(ctx.FanID)
if len(candidates) == 0 {
return nil, NewExecuteError(ErrCodeNotFound, fmt.Sprintf(\"No particles for FAN '%s'\", ctx.FanID))
}

// 3. Apply rule engine
filtered, err := r.ruleEngine.Filter(candidates, ctx)
if err != nil {
return nil, err
}

// 4. Apply policy resolver
policyFiltered, err := r.policyResolver.Filter(filtered, ctx)
if err != nil {
return nil, err
}

// 5. Score candidates
scored, err := r.scorer.Score(policyFiltered, ctx)
if err != nil {
return nil, err
}

// 6. Select best
if len(scored) == 0 {
return nil, NewExecuteError(ErrCodeExecutionFailed, \"No suitable particle after scoring\")
}

best := scored[0]
for _, sp := range scored {
if sp.Score > best.Score {
best = sp
}
}

// 7. Build alternatives
alternatives := make([]CaporDecision, 0, len(scored)-1)
for _, sp := range scored {
if sp.Particle.ID() != best.Particle.ID() {
alternatives = append(alternatives, CaporDecision{
FanID:             ctx.FanID,
ParticleID:        sp.Particle.ID(),
Runtime:           sp.Particle.Runtime(),
Score:             sp.Score,
Reason:            ResolutionReasonFallback,
CapabilityProfile: *sp.Particle.Profile(),
})
}
}

return &CaporDecision{
FanID:             ctx.FanID,
ParticleID:        best.Particle.ID(),
Runtime:           best.Particle.Runtime(),
Score:             best.Score,
Reason:            ResolutionReasonBestScore,
CapabilityProfile: *best.Particle.Profile(),
Alternatives:      alternatives,
}, nil
}