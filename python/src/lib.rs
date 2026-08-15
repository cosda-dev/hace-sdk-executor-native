//! Python Bindings for CEP SDK
//!
//! Provides Python classes for:
//! - ExecuteParticle trait
//! - ExecContext, ExecInput, ExecOutput, SepiProof
//! - Adapter types (Fdi, Ffi, Fpi, Wasm, Dylib, StaticLib, Ame, Py, Go)
//! - Registry
//! - Manifest
//!
//! ## CRI (Cross Runtime Interface) Compliance
//!
//! Per CONA canon (conda-actor-executor.ail#L5927-5947), all executor-* crates
//! MUST expose unified FES-layer features for cross-runtime compatibility.
//! FES layers: ipoc, capor, racor, fan, race.

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyBytes};
use pyo3::exceptions::{PyValueError, PyRuntimeError};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use hace_sdk_executor_cep::core::{
    ExecuteParticle, ExecContext, ExecInput, ExecOutput, SepiProof, ExecuteError,
    ParticleClass, NativeParticleType, ArtifactParticleType,
    Nep, Particle, Hash32,
};
use hace_sdk_executor_cep::capor::{
    FanId, FanCapability, FanRegistry, ExecutionContext, ParticleCapability, CapabilityProfile,
    CaporDecision, CaporRouter, ResolutionReason, ParticleRuntime, SecurityProfile, SecurityLevel,
};
use hace_sdk_executor_cep::addon::adapter::{
    Adapter, AdapterType, FdiAdapter, FfiAdapter, FpiAdapter, WasmAdapter,
    DylibAdapter, StaticLibAdapter, AmeAdapter, PyAdapter, GoAdapter,
};
use hace_sdk_executor_cep::registry::CepRegistry;
use hace_sdk_executor_cep::manifest::{CepManifest, CepManifestBuilder, AdapterConfig, PluginConfig, FixerConfig, ExecutionRequirements, CepBundle, ManifestFormat};

/// CRI version — MUST match across all runtime implementations.
const CRI_VERSION: &str = "1.0.0";

/// Python module
#[pymodule]
fn hace_executor_cep_python(_py: Python, m: &PyModule) -> PyResult<()> {
    // CRI feature declarations — MUST be identical across all runtime implementations
    m.add("CRI_VERSION", CRI_VERSION)?;
    m.add("FES_FEATURES", PyFesFeatures::default())?;
    m.add_class::<PyFesFeatures>()?;
    m.add_class::<PyExecContext>()?;
    m.add_class::<PyExecInput>()?;
    m.add_class::<PyExecOutput>()?;
    m.add_class::<PySepiProof>()?;
    m.add_class::<PyParticleClass>()?;
    m.add_class::<PyNativeParticleType>()?;
    m.add_class::<PyArtifactParticleType>()?;
    m.add_class::<PyNep>()?;
    m.add_class::<PyParticle>()?;
    m.add_class::<PyAdapterType>()?;
    m.add_class::<PyFdiAdapter>()?;
    m.add_class::<PyFfiAdapter>()?;
    m.add_class::<PyFpiAdapter>()?;
    m.add_class::<PyWasmAdapter>()?;
    m.add_class::<PyDylibAdapter>()?;
    m.add_class::<PyStaticLibAdapter>()?;
    m.add_class::<PyAmeAdapter>()?;
    m.add_class::<PyPyAdapter>()?;
    m.add_class::<PyGoAdapter>()?;
    m.add_class::<PyCepRegistry>()?;
    m.add_class::<PyCepManifest>()?;
    m.add_class::<PyCepManifestBuilder>()?;
    m.add_class::<PyCepBundle>()?;
    m.add_class::<PyAdapterConfig>()?;
    m.add_class::<PyPluginConfig>()?;
    m.add_class::<PyFixerConfig>()?;
    m.add_class::<PyExecutionRequirements>()?;
    m.add_class::<PyFanId>()?;
    m.add_class::<PyFanCapability>()?;
    m.add_class::<PyFanRegistry>()?;
    m.add_class::<PyExecutionContext>()?;
    m.add_class::<PyParticleCapability>()?;
    m.add_class::<PyCapabilityProfile>()?;
    m.add_class::<PyCaporDecision>()?;
    m.add_class::<PyCaporRouter>()?;
    m.add_class::<PyResolutionReason>()?;
    m.add_class::<PyParticleRuntime>()?;
    m.add_class::<PySecurityProfile>()?;
    m.add_class::<PySecurityLevel>()?;
    
    // Add enums as module attributes
    m.add("ParticleClass", _py.get_type::<PyParticleClass>())?;
    m.add("NativeParticleType", _py.get_type::<PyNativeParticleType>())?;
    m.add("ArtifactParticleType", _py.get_type::<PyArtifactParticleType>())?;
    m.add("AdapterType", _py.get_type::<PyAdapterType>())?;
    m.add("ParticleRuntime", _py.get_type::<PyParticleRuntime>())?;
    m.add("SecurityLevel", _py.get_type::<PySecurityLevel>())?;
    m.add("ResolutionReason", _py.get_type::<PyResolutionReason>())?;
    
    Ok(())
}

/// PyExecContext
#[pyclass]
#[derive(Clone)]
pub struct PyExecContext {
    inner: ExecContext,
}

#[pymethods]
impl PyExecContext {
    #[new]
    #[pyo3(signature = (epoch, sepi_prev=None))]
    fn new(epoch: u64, sepi_prev: Option<Vec<u8>>) -> PyResult<Self> {
        let sepi_prev_arr = sepi_prev.map(|v| {
            let mut arr = [0u8; 32];
            let len = v.len().min(32);
            arr[..len].copy_from_slice(&v[..len]);
            arr
        });
        Ok(Self {
            inner: ExecContext {
                sepi_prev: sepi_prev_arr,
                epoch,
            }
        })
    }
    
    #[getter]
    fn epoch(&self) -> u64 {
        self.inner.epoch
    }
    
    #[getter]
    fn sepi_prev(&self) -> Option<Vec<u8>> {
        self.inner.sepi_prev.map(|arr| arr.to_vec())
    }
    
    fn __repr__(&self) -> String {
        format!("ExecContext(epoch={}, sepi_prev={:?})", self.inner.epoch, self.inner.sepi_prev.is_some())
    }
}

/// PyExecInput
#[pyclass]
#[derive(Clone)]
pub struct PyExecInput {
    inner: ExecInput,
}

#[pymethods]
impl PyExecInput {
    #[new]
    #[pyo3(signature = (payload))]
    fn new(payload: &PyBytes) -> Self {
        Self {
            inner: ExecInput::from_bytes(payload.as_bytes()),
        }
    }
    
    #[getter]
    fn payload(&self) -> Vec<u8> {
        self.inner.payload.clone()
    }
    
    fn __repr__(&self) -> String {
        format!("ExecInput(payload_len={})", self.inner.payload.len())
    }
}

/// PyExecOutput
#[pyclass]
#[derive(Clone)]
pub struct PyExecOutput {
    inner: ExecOutput,
}

#[pymethods]
impl PyExecOutput {
    #[new]
    #[pyo3(signature = (data))]
    fn new(data: &PyBytes) -> Self {
        Self {
            inner: ExecOutput::from_bytes(data.as_bytes()),
        }
    }
    
    #[getter]
    fn data(&self) -> Vec<u8> {
        self.inner.data.clone()
    }
    
    fn __repr__(&self) -> String {
        format!("ExecOutput(data_len={})", self.inner.data.len())
    }
}

/// PySepiProof
#[pyclass]
#[derive(Clone)]
pub struct PySepiProof {
    inner: SepiProof,
}

#[pymethods]
impl PySepiProof {
    #[new]
    #[pyo3(signature = (root, prev=None, epoch=0))]
    fn new(root: &PyBytes, prev: Option<&PyBytes>, epoch: u64) -> PyResult<Self> {
        let mut root_arr = [0u8; 32];
        let root_bytes = root.as_bytes();
        let len = root_bytes.len().min(32);
        root_arr[..len].copy_from_slice(&root_bytes[..len]);
        
        let prev_arr = prev.map(|p| {
            let mut arr = [0u8; 32];
            let p_bytes = p.as_bytes();
            let len = p_bytes.len().min(32);
            arr[..len].copy_from_slice(&p_bytes[..len]);
            arr
        });
        
        Ok(Self {
            inner: SepiProof::new(root_arr, prev_arr, epoch)
        })
    }
    
    #[getter]
    fn root(&self) -> Vec<u8> {
        self.inner.root.to_vec()
    }
    
    #[getter]
    fn prev(&self) -> Option<Vec<u8>> {
        self.inner.prev.map(|arr| arr.to_vec())
    }
    
    #[getter]
    fn epoch(&self) -> u64 {
        self.inner.epoch
    }
    
    fn __repr__(&self) -> String {
        format!("SepiProof(epoch={}, root_len=32, prev={:?})", self.inner.epoch, self.inner.prev.is_some())
    }
}

/// PyParticleClass
#[pyclass(eq)]
#[derive(Clone, PartialEq)]
pub enum PyParticleClass {
    Native(PyNativeParticleType),
    Artifact(PyArtifactParticleType),
}

/// PyNativeParticleType
#[pyclass(eq)]
#[derive(Clone, PartialEq)]
pub enum PyNativeParticleType {
    LEP,
    CEP,
    REP,
    MEP,
}

/// PyArtifactParticleType
#[pyclass(eq)]
#[derive(Clone, PartialEq)]
pub enum PyArtifactParticleType {
    KAP,
    SAP,
    MAP,
    RCP,
}

/// PyNep
#[pyclass]
#[derive(Clone)]
pub struct PyNep {
    inner: Nep,
}

#[pymethods]
impl PyNep {
    #[new]
    #[pyo3(signature = (id))]
    fn new(id: String) -> Self {
        Self {
            inner: Nep::new(id),
        }
    }
    
    #[getter]
    fn id(&self) -> String {
        self.inner.id.clone()
    }
    
    fn add_particle(&mut self, particle: PyParticle) {
        self.inner.add_particle(particle.inner);
    }
    
    fn particles(&self) -> Vec<PyParticle> {
        self.inner.particles.iter().map(|p| PyParticle { inner: p.clone() }).collect()
    }
    
    fn __len__(&self) -> usize {
        self.inner.particles.len()
    }
    
    fn __repr__(&self) -> String {
        format!("Nep(id={}, particles={})", self.inner.id, self.inner.particles.len())
    }
}

/// PyParticle
#[pyclass]
#[derive(Clone)]
pub struct PyParticle {
    inner: Particle,
}

#[pymethods]
impl PyParticle {
    #[new]
    #[pyo3(signature = (id, ptype, execute_fn))]
    fn new(id: String, ptype: PyNativeParticleType, execute_fn: PyObject) -> PyResult<Self> {
        let native_type = match ptype {
            PyNativeParticleType::LEP => NativeParticleType::LEP,
            PyNativeParticleType::CEP => NativeParticleType::CEP,
            PyNativeParticleType::REP => NativeParticleType::REP,
            PyNativeParticleType::MEP => NativeParticleType::MEP,
        };
        
        // Create a Python-backed particle
        let particle = PythonParticle {
            id: id.clone(),
            ptype: native_type,
            execute_fn,
        };
        
        Ok(Self {
            inner: Particle::new(id, native_type, particle),
        })
    }
    
    #[getter]
    fn id(&self) -> String {
        self.inner.id.clone()
    }
    
    #[getter]
    fn ptype(&self) -> PyNativeParticleType {
        match self.inner.ptype {
            NativeParticleType::LEP => PyNativeParticleType::LEP,
            NativeParticleType::CEP => PyNativeParticleType::CEP,
            NativeParticleType::REP => PyNativeParticleType::REP,
            NativeParticleType::MEP => PyNativeParticleType::MEP,
        }
    }
    
    fn execute(&self, py: Python, context: PyExecContext, input: PyExecInput) -> PyResult<(PyExecOutput, PySepiProof)> {
        let result = self.inner.execute(&context.inner, input.inner)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        
        let output = PyExecOutput { inner: result.0 };
        let proof = PySepiProof { inner: result.1 };
        
        Ok((output, proof))
    }
    
    fn __repr__(&self) -> String {
        format!("Particle(id={}, type={:?})", self.inner.id, self.inner.ptype)
    }
}

/// Python-backed ExecuteParticle implementation
struct PythonParticle {
    id: String,
    ptype: NativeParticleType,
    execute_fn: PyObject,
}

impl ExecuteParticle for PythonParticle {
    fn id(&self) -> &str {
        &self.id
    }
    
    fn execute(&self, ctx: &ExecContext, input: ExecInput) -> Result<(ExecOutput, SepiProof), ExecuteError> {
        Python::with_gil(|py| {
            // Convert context and input to Python objects
            let py_ctx = PyExecContext { inner: ctx.clone() };
            let py_input = PyExecInput { inner: input };
            
            // Call the Python function
            let result: PyResult<(PyExecOutput, PySepiProof)> = self.execute_fn.call1(py, (py_ctx, py_input))?.extract(py);
            
            match result {
                Ok((output, proof)) => Ok((output.inner, proof.inner)),
                Err(e) => Err(ExecuteError::ExecutionFailed(e.to_string())),
            }
        })
    }
}

/// PyAdapterType
#[pyclass(eq)]
#[derive(Clone, PartialEq)]
pub enum PyAdapterType {
    Fdi,
    Ffi,
    Fpi,
    Wasm,
    Dylib,
    StaticLib,
    Ame,
    Py,
    Go,
}

/// PyFdiAdapter
#[pyclass]
pub struct PyFdiAdapter {
    inner: FdiAdapter<PythonParticle>,
}

#[pymethods]
impl PyFdiAdapter {
    #[new]
    #[pyo3(signature = (particle, id))]
    fn new(particle: PyParticle, id: String) -> Self {
        let adapter = FdiAdapter::new(particle.inner, id);
        Self { inner: adapter }
    }
    
    fn execute(&self, py: Python, context: PyExecContext, input: PyExecInput) -> PyResult<(PyExecOutput, PySepiProof)> {
        let result = self.inner.execute(&context.inner, input.inner)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        
        let output = PyExecOutput { inner: result.0 };
        let proof = PySepiProof { inner: result.1 };
        
        Ok((output, proof))
    }
    
    #[getter]
    fn adapter_type(&self) -> PyAdapterType {
        PyAdapterType::Fdi
    }
}

/// PyFfiAdapter
#[pyclass]
pub struct PyFfiAdapter {
    inner: Option<FfiAdapter>,
}

#[pymethods]
impl PyFfiAdapter {
    #[new]
    #[pyo3(signature = (id, symbol_name))]
    fn new(id: String, symbol_name: String) -> Self {
        #[cfg(feature = "ffi")]
        {
            let adapter = FfiAdapter::new(id, symbol_name);
            Self { inner: Some(adapter) }
        }
        #[cfg(not(feature = "ffi"))]
        {
            Self { inner: None }
        }
    }
    
    fn load(&mut self) -> PyResult<()> {
        #[cfg(feature = "ffi")]
        {
            if let Some(adapter) = &mut self.inner {
                adapter.load().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
            }
            Ok(())
        }
        #[cfg(not(feature = "ffi"))]
        {
            Err(PyRuntimeError::new_err("FFI adapter requires 'ffi' feature"))
        }
    }
    
    fn execute(&self, py: Python, context: PyExecContext, input: PyExecInput) -> PyResult<(PyExecOutput, PySepiProof)> {
        #[cfg(feature = "ffi")]
        {
            if let Some(adapter) = &self.inner {
                let result = adapter.execute(&context.inner, input.inner)
                    .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
                
                let output = PyExecOutput { inner: result.0 };
                let proof = PySepiProof { inner: result.1 };
                
                Ok((output, proof))
            } else {
                Err(PyRuntimeError::new_err("Adapter not loaded"))
            }
        }
        #[cfg(not(feature = "ffi"))]
        {
            Err(PyRuntimeError::new_err("FFI adapter requires 'ffi' feature"))
        }
    }
    
    #[getter]
    fn adapter_type(&self) -> PyAdapterType {
        PyAdapterType::Ffi
    }
}

/// PyFpiAdapter
#[pyclass]
pub struct PyFpiAdapter {
    inner: FpiAdapter,
}

#[pymethods]
impl PyFpiAdapter {
    #[new]
    #[pyo3(signature = (id, command, args))]
    fn new(id: String, command: String, args: Vec<String>) -> Self {
        let adapter = FpiAdapter::new(id, command, args);
        Self { inner: adapter }
    }
    
    fn execute(&self, py: Python, context: PyExecContext, input: PyExecInput) -> PyResult<(PyExecOutput, PySepiProof)> {
        let result = self.inner.execute(&context.inner, input.inner)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        
        let output = PyExecOutput { inner: result.0 };
        let proof = PySepiProof { inner: result.1 };
        
        Ok((output, proof))
    }
    
    #[getter]
    fn adapter_type(&self) -> PyAdapterType {
        PyAdapterType::Fpi
    }
}

/// PyWasmAdapter
#[pyclass]
pub struct PyWasmAdapter {
    inner: Option<WasmAdapter>,
}

#[pymethods]
impl PyWasmAdapter {
    #[new]
    #[pyo3(signature = (id, wasm_bytes))]
    fn new(id: String, wasm_bytes: &PyBytes) -> Self {
        #[cfg(feature = "wasm")]
        {
            let adapter = WasmAdapter::new(id, wasm_bytes.as_bytes().to_vec());
            Self { inner: Some(adapter) }
        }
        #[cfg(not(feature = "wasm"))]
        {
            Self { inner: None }
        }
    }
    
    #[staticmethod]
    fn from_file(id: String, path: String) -> PyResult<Self> {
        #[cfg(feature = "wasm")]
        {
            let adapter = WasmAdapter::from_file(id, path)
                .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
            Ok(Self { inner: Some(adapter) })
        }
        #[cfg(not(feature = "wasm"))]
        {
            Err(PyRuntimeError::new_err("WASM adapter requires 'wasm' feature"))
        }
    }
    
    fn execute(&self, py: Python, context: PyExecContext, input: PyExecInput) -> PyResult<(PyExecOutput, PySepiProof)> {
        #[cfg(feature = "wasm")]
        {
            if let Some(adapter) = &self.inner {
                let result = adapter.execute(&context.inner, input.inner)
                    .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
                
                let output = PyExecOutput { inner: result.0 };
                let proof = PySepiProof { inner: result.1 };
                
                Ok((output, proof))
            } else {
                Err(PyRuntimeError::new_err("Adapter not loaded"))
            }
        }
        #[cfg(not(feature = "wasm"))]
        {
            Err(PyRuntimeError::new_err("WASM adapter requires 'wasm' feature"))
        }
    }
    
    #[getter]
    fn adapter_type(&self) -> PyAdapterType {
        PyAdapterType::Wasm
    }
}

/// PyDylibAdapter
#[pyclass]
pub struct PyDylibAdapter {
    inner: Option<DylibAdapter>,
}

#[pymethods]
impl PyDylibAdapter {
    #[new]
    #[pyo3(signature = (id, path, symbol))]
    fn new(id: String, path: String, symbol: String) -> Self {
        #[cfg(feature = "dylib")]
        {
            let adapter = DylibAdapter::new(id, path, symbol);
            Self { inner: Some(adapter) }
        }
        #[cfg(not(feature = "dylib"))]
        {
            Self { inner: None }
        }
    }
    
    fn load(&mut self) -> PyResult<()> {
        #[cfg(feature = "dylib")]
        {
            if let Some(adapter) = &mut self.inner {
                adapter.load().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
            }
            Ok(())
        }
        #[cfg(not(feature = "dylib"))]
        {
            Err(PyRuntimeError::new_err("Dylib adapter requires 'dylib' feature"))
        }
    }
    
    fn execute(&self, py: Python, context: PyExecContext, input: PyExecInput) -> PyResult<(PyExecOutput, PySepiProof)> {
        #[cfg(feature = "dylib")]
        {
            if let Some(adapter) = &self.inner {
                let result = adapter.execute(&context.inner, input.inner)
                    .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
                
                let output = PyExecOutput { inner: result.0 };
                let proof = PySepiProof { inner: result.1 };
                
                Ok((output, proof))
            } else {
                Err(PyRuntimeError::new_err("Adapter not loaded"))
            }
        }
        #[cfg(not(feature = "dylib"))]
        {
            Err(PyRuntimeError::new_err("Dylib adapter requires 'dylib' feature"))
        }
    }
    
    #[getter]
    fn adapter_type(&self) -> PyAdapterType {
        PyAdapterType::Dylib
    }
}

/// PyStaticLibAdapter
#[pyclass]
pub struct PyStaticLibAdapter {
    inner: Option<StaticLibAdapter>,
}

#[pymethods]
impl PyStaticLibAdapter {
    #[new]
    #[pyo3(signature = (id, symbol))]
    fn new(id: String, symbol: String) -> Self {
        #[cfg(feature = "staticlib")]
        {
            let adapter = StaticLibAdapter::new(id, symbol);
            Self { inner: Some(adapter) }
        }
        #[cfg(not(feature = "staticlib"))]
        {
            Self { inner: None }
        }
    }
    
    fn initialize(&mut self) -> PyResult<()> {
        #[cfg(feature = "staticlib")]
        {
            if let Some(adapter) = &mut self.inner {
                adapter.initialize().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
            }
            Ok(())
        }
        #[cfg(not(feature = "staticlib"))]
        {
            Err(PyRuntimeError::new_err("StaticLib adapter requires 'staticlib' feature"))
        }
    }
    
    fn execute(&self, py: Python, context: PyExecContext, input: PyExecInput) -> PyResult<(PyExecOutput, PySepiProof)> {
        #[cfg(feature = "staticlib")]
        {
            if let Some(adapter) = &self.inner {
                let result = adapter.execute(&context.inner, input.inner)
                    .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
                
                let output = PyExecOutput { inner: result.0 };
                let proof = PySepiProof { inner: result.1 };
                
                Ok((output, proof))
            } else {
                Err(PyRuntimeError::new_err("Adapter not initialized"))
            }
        }
        #[cfg(not(feature = "staticlib"))]
        {
            Err(PyRuntimeError::new_err("StaticLib adapter requires 'staticlib' feature"))
        }
    }
    
    #[getter]
    fn adapter_type(&self) -> PyAdapterType {
        PyAdapterType::StaticLib
    }
}

/// PyAmeAdapter
#[pyclass]
pub struct PyAmeAdapter {
    inner: Option<AmeAdapter>,
}

#[pymethods]
impl PyAmeAdapter {
    #[new]
    #[pyo3(signature = (id, manifest_path))]
    fn new(id: String, manifest_path: String) -> Self {
        #[cfg(feature = "ame")]
        {
            let adapter = AmeAdapter::new(id, manifest_path);
            Self { inner: Some(adapter) }
        }
        #[cfg(not(feature = "ame"))]
        {
            Self { inner: None }
        }
    }
    
    fn initialize(&mut self) -> PyResult<()> {
        #[cfg(feature = "ame")]
        {
            if let Some(adapter) = &mut self.inner {
                adapter.initialize().map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
            }
            Ok(())
        }
        #[cfg(not(feature = "ame"))]
        {
            Err(PyRuntimeError::new_err("AME adapter requires 'ame' feature"))
        }
    }
    
    fn execute(&self, py: Python, context: PyExecContext, input: PyExecInput) -> PyResult<(PyExecOutput, PySepiProof)> {
        #[cfg(feature = "ame")]
        {
            if let Some(adapter) = &self.inner {
                let result = adapter.execute(&context.inner, input.inner)
                    .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
                
                let output = PyExecOutput { inner: result.0 };
                let proof = PySepiProof { inner: result.1 };
                
                Ok((output, proof))
            } else {
                Err(PyRuntimeError::new_err("Adapter not initialized"))
            }
        }
        #[cfg(not(feature = "ame"))]
        {
            Err(PyRuntimeError::new_err("AME adapter requires 'ame' feature"))
        }
    }
    
    #[getter]
    fn adapter_type(&self) -> PyAdapterType {
        PyAdapterType::Ame
    }
}

/// PyPyAdapter
#[pyclass]
pub struct PyPyAdapter {
    inner: PyAdapter,
}

#[pymethods]
impl PyPyAdapter {
    #[new]
    #[pyo3(signature = (id, module_path, function_name))]
    fn new(id: String, module_path: String, function_name: String) -> Self {
        let adapter = PyAdapter::new(id, module_path, function_name);
        Self { inner: adapter }
    }
    
    fn execute(&self, py: Python, context: PyExecContext, input: PyExecInput) -> PyResult<(PyExecOutput, PySepiProof)> {
        let result = self.inner.execute(&context.inner, input.inner)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        
        let output = PyExecOutput { inner: result.0 };
        let proof = PySepiProof { inner: result.1 };
        
        Ok((output, proof))
    }
    
    #[getter]
    fn adapter_type(&self) -> PyAdapterType {
        PyAdapterType::Py
    }
}

/// PyGoAdapter
#[pyclass]
pub struct PyGoAdapter {
    inner: GoAdapter,
}

#[pymethods]
impl PyGoAdapter {
    #[new]
    #[pyo3(signature = (id, package_path, function_name))]
    fn new(id: String, package_path: String, function_name: String) -> Self {
        let adapter = GoAdapter::new(id, package_path, function_name);
        Self { inner: adapter }
    }
    
    fn execute(&self, py: Python, context: PyExecContext, input: PyExecInput) -> PyResult<(PyExecOutput, PySepiProof)> {
        let result = self.inner.execute(&context.inner, input.inner)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        
        let output = PyExecOutput { inner: result.0 };
        let proof = PySepiProof { inner: result.1 };
        
        Ok((output, proof))
    }
    
    #[getter]
    fn adapter_type(&self) -> PyAdapterType {
        PyAdapterType::Go
    }
}

/// PyCepRegistry
#[pyclass]
pub struct PyCepRegistry {
    inner: Arc<RwLock<CepRegistry>>,
}

#[pymethods]
impl PyCepRegistry {
    #[new]
    fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(CepRegistry::new())),
        }
    }
    
    fn register(&self, id: String, rns: String, particle: PyParticle, metadata: Option<PyDict>) -> PyResult<()> {
        let mut registry = self.inner.write().unwrap();
        
        let mut meta = ParticleMetadata::default();
        if let Some(dict) = metadata {
            if let Ok(version) = dict.get_item("version") {
                meta.version = version.extract::<String>().unwrap_or_default();
            }
            if let Ok(description) = dict.get_item("description") {
                meta.description = description.extract::<String>().unwrap_or_default();
            }
            if let Ok(author) = dict.get_item("author") {
                meta.author = author.extract::<String>().unwrap_or_default();
            }
            if let Ok(tags) = dict.get_item("tags") {
                if let Ok(list) = tags.downcast::<PyList>() {
                    meta.tags = list.iter().filter_map(|v| v.extract::<String>().ok()).collect();
                }
            }
        }
        
        registry.register(id, rns, Box::new(particle.inner), meta)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))
    }
    
    fn get(&self, id: String) -> PyResult<Option<PyParticle>> {
        let registry = self.inner.read().unwrap();
        Ok(registry.get(&id).map(|p| PyParticle { inner: p }))
    }
    
    fn get_by_rns(&self, rns: String) -> PyResult<Option<PyParticle>> {
        let registry = self.inner.read().unwrap();
        Ok(registry.get_by_rns(&rns).map(|p| PyParticle { inner: p }))
    }
    
    fn list_ids(&self) -> Vec<String> {
        let registry = self.inner.read().unwrap();
        registry.list_ids()
    }
    
    fn list_rns(&self) -> Vec<String> {
        let registry = self.inner.read().unwrap();
        registry.list_rns()
    }
    
    fn unregister(&self, id: String) -> PyResult<()> {
        let registry = self.inner.write().unwrap();
        registry.unregister(&id)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))
    }
    
    fn len(&self) -> usize {
        let registry = self.inner.read().unwrap();
        registry.len()
    }
}

/// PyCepManifest
#[pyclass]
#[derive(Clone)]
pub struct PyCepManifest {
    inner: CepManifest,
}

#[pymethods]
impl PyCepManifest {
    #[new]
    #[pyo3(signature = (id, rns, version))]
    fn new(id: String, rns: String, version: String) -> Self {
        Self {
            inner: CepManifest::new(id, rns, version),
        }
    }
    
    #[getter]
    fn id(&self) -> String {
        self.inner.id.clone()
    }
    
    #[getter]
    fn rns(&self) -> String {
        self.inner.rns.clone()
    }
    
    #[getter]
    fn version(&self) -> String {
        self.inner.version.clone()
    }
    
    #[getter]
    fn description(&self) -> String {
        self.inner.description.clone()
    }
    
    #[setter]
    fn set_description(&mut self, desc: String) {
        self.inner.description = desc;
    }
    
    #[getter]
    fn author(&self) -> String {
        self.inner.author.clone()
    }
    
    #[setter]
    fn set_author(&mut self, author: String) {
        self.inner.author = author;
    }
    
    #[getter]
    fn tags(&self) -> Vec<String> {
        self.inner.tags.clone()
    }
    
    fn add_tag(&mut self, tag: String) {
        self.inner.tags.push(tag);
    }
    
    #[getter]
    fn capabilities(&self) -> Vec<String> {
        self.inner.capabilities.clone()
    }
    
    fn add_capability(&mut self, cap: String) {
        self.inner.capabilities.push(cap);
    }
    
    fn to_json(&self) -> PyResult<String> {
        serde_json::to_string_pretty(&self.inner)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))
    }
    
    fn to_yaml(&self) -> PyResult<String> {
        serde_yaml::to_string(&self.inner)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))
    }
    
    #[staticmethod]
    fn from_json(json: String) -> PyResult<Self> {
        let manifest = serde_json::from_str(&json)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        Ok(Self { inner: manifest })
    }
    
    #[staticmethod]
    fn from_yaml(yaml: String) -> PyResult<Self> {
        let manifest = serde_yaml::from_str(&yaml)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        Ok(Self { inner: manifest })
    }
}

/// PyCepManifestBuilder
#[pyclass]
pub struct PyCepManifestBuilder {
    builder: CepManifestBuilder,
}

#[pymethods]
impl PyCepManifestBuilder {
    #[new]
    #[pyo3(signature = (id, rns, version))]
    fn new(id: String, rns: String, version: String) -> Self {
        Self {
            builder: CepManifestBuilder::new(id, rns, version),
        }
    }
    
    fn description(&mut self, desc: String) -> PyResult<()> {
        self.builder = std::mem::replace(&mut self.builder, CepManifestBuilder::new("", "", "")).description(desc);
        Ok(())
    }
    
    fn author(&mut self, author: String) -> PyResult<()> {
        self.builder = std::mem::replace(&mut self.builder, CepManifestBuilder::new("", "", "")).author(author);
        Ok(())
    }
    
    fn tag(&mut self, tag: String) -> PyResult<()> {
        self.builder = std::mem::replace(&mut self.builder, CepManifestBuilder::new("", "", "")).tag(tag);
        Ok(())
    }
    
    fn capability(&mut self, cap: String) -> PyResult<()> {
        self.builder = std::mem::replace(&mut self.builder, CepManifestBuilder::new("", "", "")).capability(cap);
        Ok(())
    }
    
    fn build(&mut self) -> PyCepManifest {
        let manifest = std::mem::replace(&mut self.builder, CepManifestBuilder::new("", "", "")).build();
        PyCepManifest { inner: manifest }
    }
}

/// PyCepBundle
#[pyclass]
pub struct PyCepBundle {
    inner: CepBundle,
}

#[pymethods]
impl PyCepBundle {
    #[new]
    #[pyo3(signature = (id, version))]
    fn new(id: String, version: String) -> Self {
        Self {
            inner: CepBundle::new(id, version),
        }
    }
    
    fn add_particle(&mut self, manifest: PyCepManifest) {
        self.inner = std::mem::replace(&mut self.inner, CepBundle::new("", "")).add_particle(manifest.inner);
    }
    
    fn particles(&self) -> Vec<PyCepManifest> {
        self.inner.particles.iter().map(|m| PyCepManifest { inner: m.clone() }).collect()
    }
    
    fn to_json(&self) -> PyResult<String> {
        serde_json::to_string_pretty(&self.inner)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))
    }
}

/// PyAdapterConfig
#[pyclass]
#[derive(Clone)]
pub struct PyAdapterConfig {
    pub adapter_type: String,
    pub default: bool,
    pub path: Option<String>,
    pub symbol: Option<String>,
    pub config: HashMap<String, String>,
}

/// PyPluginConfig
#[pyclass]
#[derive(Clone)]
pub struct PyPluginConfig {
    pub plugin_type: String,
    pub name: String,
    pub config: HashMap<String, String>,
}

/// PyFixerConfig
#[pyclass]
#[derive(Clone)]
pub struct PyFixerConfig {
    pub fixer_type: String,
    pub name: String,
    pub from_version: Option<String>,
    pub to_version: Option<String>,
    pub config: HashMap<String, String>,
}

/// PyExecutionRequirements
#[pyclass]
#[derive(Clone, Default)]
pub struct PyExecutionRequirements {
    pub min_memory: Option<u64>,
    pub cpu_features: Vec<String>,
    pub os: Vec<String>,
    pub arch: Vec<String>,
    pub runtime: Vec<String>,
    pub network: bool,
    pub filesystem: bool,
    pub max_execution_time_ms: Option<u64>,
}

/// PyFanId
#[pyclass]
#[derive(Clone)]
pub struct PyFanId {
    inner: FanId,
}

#[pymethods]
impl PyFanId {
    #[new]
    fn new(id: String) -> Self {
        Self { inner: FanId::new(id) }
    }
    
    #[getter]
    fn id(&self) -> String {
        self.inner.0.clone()
    }
    
    fn __repr__(&self) -> String {
        format!("FanId({})", self.inner.0)
    }
}

/// PyFanCapability
#[pyclass]
#[derive(Clone)]
pub struct PyFanCapability {
    inner: FanCapability,
}

#[pymethods]
impl PyFanCapability {
    #[new]
    #[pyo3(signature = (id, intent, description, version, tags))]
    fn new(id: String, intent: String, description: String, version: String, tags: Vec<String>) -> Self {
        Self {
            inner: FanCapability {
                id: FanId::new(id),
                intent,
                description,
                version,
                tags,
            }
        }
    }
    
    #[getter]
    fn id(&self) -> PyFanId {
        PyFanId { inner: self.inner.id.clone() }
    }
    
    #[getter]
    fn intent(&self) -> String {
        self.inner.intent.clone()
    }
    
    #[getter]
    fn description(&self) -> String {
        self.inner.description.clone()
    }
    
    #[getter]
    fn version(&self) -> String {
        self.inner.version.clone()
    }
    
    #[getter]
    fn tags(&self) -> Vec<String> {
        self.inner.tags.clone()
    }
    
    fn __repr__(&self) -> String {
        format!("FanCapability(id={}, intent={})", self.inner.id.0, self.inner.intent)
    }
}

/// PyFanRegistry
#[pyclass]
pub struct PyFanRegistry {
    inner: FanRegistry,
}

#[pymethods]
impl PyFanRegistry {
    #[new]
    fn new() -> Self {
        Self { inner: FanRegistry::new() }
    }
    
    fn register(&mut self, cap: PyFanCapability) {
        self.inner.register(cap.inner);
    }
    
    fn get(&self, fan_id: PyFanId) -> Option<PyFanCapability> {
        self.inner.get(&fan_id.inner).map(|c| PyFanCapability { inner: c.clone() })
    }
    
    fn list(&self) -> Vec<PyFanCapability> {
        self.inner.list().into_iter().map(|c| PyFanCapability { inner: c.clone() }).collect()
    }
    
    fn __len__(&self) -> usize {
        self.inner.capabilities.len()
    }
}

/// PyParticleRuntime
#[pyclass(eq)]
#[derive(Clone, PartialEq)]
pub enum PyParticleRuntime {
    Rust,
    Python,
    Go,
    Php,
    Dart,
    TypeScript,
    WASM,
    DLL,
    SO,
    AME,
    GPU,
}

/// PySecurityLevel
#[pyclass(eq)]
#[derive(Clone, PartialEq)]
pub enum PySecurityLevel {
    Low,
    Medium,
    High,
    Critical,
}

/// PySecurityProfile
#[pyclass]
#[derive(Clone)]
pub struct PySecurityProfile {
    inner: SecurityProfile,
}

#[pymethods]
impl PySecurityProfile {
    #[new]
    #[pyo3(signature = (level, tee_required=false, encryption_required=false, audit_required=false))]
    fn new(level: PySecurityLevel, tee_required: bool, encryption_required: bool, audit_required: bool) -> Self {
        let rust_level = match level {
            PySecurityLevel::Low => SecurityLevel::Low,
            PySecurityLevel::Medium => SecurityLevel::Medium,
            PySecurityLevel::High => SecurityLevel::High,
            PySecurityLevel::Critical => SecurityLevel::Critical,
        };
        Self {
            inner: SecurityProfile {
                level: rust_level,
                tee_required,
                encryption_required,
                audit_required,
            }
        }
    }
    
    #[getter]
    fn level(&self) -> PySecurityLevel {
        match &self.inner.level {
            SecurityLevel::Low => PySecurityLevel::Low,
            SecurityLevel::Medium => PySecurityLevel::Medium,
            SecurityLevel::High => PySecurityLevel::High,
            SecurityLevel::Critical => PySecurityLevel::Critical,
        }
    }
    
    #[getter]
    fn tee_required(&self) -> bool { self.inner.tee_required }
    
    #[getter]
    fn encryption_required(&self) -> bool { self.inner.encryption_required }
    
    #[getter]
    fn audit_required(&self) -> bool { self.inner.audit_required }
}

/// PyExecutionContext
#[pyclass]
#[derive(Clone)]
pub struct PyExecutionContext {
    inner: ExecutionContext,
}

#[pymethods]
impl PyExecutionContext {
    #[new]
    #[pyo3(signature = (rac_uri, provider, fan_id, platform, host_os, ruleset, security, latency_budget_ns, memory_budget_mb, sandbox_required, custom=None))]
    fn new(
        rac_uri: String,
        provider: String,
        fan_id: PyFanId,
        platform: String,
        host_os: String,
        ruleset: String,
        security: PySecurityProfile,
        latency_budget_ns: u64,
        memory_budget_mb: u64,
        sandbox_required: bool,
        custom: Option<HashMap<String, String>>,
    ) -> Self {
        Self {
            inner: ExecutionContext {
                rac_uri,
                provider,
                fan_id: fan_id.inner,
                platform,
                host_os,
                ruleset,
                security: security.inner,
                latency_budget_ns,
                memory_budget_mb,
                sandbox_required,
                custom: custom.unwrap_or_default(),
            }
        }
    }
    
    #[getter]
    fn rac_uri(&self) -> String { self.inner.rac_uri.clone() }
    
    #[getter]
    fn provider(&self) -> String { self.inner.provider.clone() }
    
    #[getter]
    fn fan_id(&self) -> PyFanId { PyFanId { inner: self.inner.fan_id.clone() } }
    
    #[getter]
    fn platform(&self) -> String { self.inner.platform.clone() }
    
    #[getter]
    fn host_os(&self) -> String { self.inner.host_os.clone() }
    
    #[getter]
    fn ruleset(&self) -> String { self.inner.ruleset.clone() }
    
    #[getter]
    fn security(&self) -> PySecurityProfile { PySecurityProfile { inner: self.inner.security.clone() } }
    
    #[getter]
    fn latency_budget_ns(&self) -> u64 { self.inner.latency_budget_ns }
    
    #[getter]
    fn memory_budget_mb(&self) -> u64 { self.inner.memory_budget_mb }
    
    #[getter]
    fn sandbox_required(&self) -> bool { self.inner.sandbox_required }
    
    #[getter]
    fn custom(&self) -> HashMap<String, String> { self.inner.custom.clone() }
    
    fn __repr__(&self) -> String {
        format!("ExecutionContext(fan={}, provider={}, platform={})", 
                self.inner.fan_id.0, self.inner.provider, self.inner.platform)
    }
}

/// PyCapabilityProfile
#[pyclass]
#[derive(Clone)]
pub struct PyCapabilityProfile {
    inner: CapabilityProfile,
}

#[pymethods]
impl PyCapabilityProfile {
    #[new]
    #[pyo3(signature = (latency_ns=1000000, sandbox_score=0, security_score=50, memory_mb=64, cpu_features=None, portable=false, gpu_accelerated=false, ai_libraries=false, custom=None))]
    fn new(
        latency_ns: u64,
        sandbox_score: u8,
        security_score: u8,
        memory_mb: u64,
        cpu_features: Option<Vec<String>>,
        portable: bool,
        gpu_accelerated: bool,
        ai_libraries: bool,
        custom: Option<HashMap<String, u32>>,
    ) -> Self {
        Self {
            inner: CapabilityProfile {
                latency_ns,
                sandbox_score,
                security_score,
                memory_mb,
                cpu_features: cpu_features.unwrap_or_default(),
                portable,
                gpu_accelerated,
                ai_libraries,
                custom: custom.unwrap_or_default().into_iter().collect(),
            }
        }
    }
    
    #[getter]
    fn latency_ns(&self) -> u64 { self.inner.latency_ns }
    
    #[getter]
    fn sandbox_score(&self) -> u8 { self.inner.sandbox_score }
    
    #[getter]
    fn security_score(&self) -> u8 { self.inner.security_score }
    
    #[getter]
    fn memory_mb(&self) -> u64 { self.inner.memory_mb }
    
    #[getter]
    fn cpu_features(&self) -> Vec<String> { self.inner.cpu_features.clone() }
    
    #[getter]
    fn portable(&self) -> bool { self.inner.portable }
    
    #[getter]
    fn gpu_accelerated(&self) -> bool { self.inner.gpu_accelerated }
    
    #[getter]
    fn ai_libraries(&self) -> bool { self.inner.ai_libraries }
    
    #[getter]
    fn custom(&self) -> HashMap<String, u32> { 
        self.inner.custom.clone().into_iter().collect() 
    }
}

/// PyParticleCapability
#[pyclass]
#[derive(Clone)]
pub struct PyParticleCapability {
    inner: ParticleCapability,
}

#[pymethods]
impl PyParticleCapability {
    #[new]
    #[pyo3(signature = (particle_id, fan_id, runtime, profile))]
    fn new(particle_id: String, fan_id: PyFanId, runtime: PyParticleRuntime, profile: PyCapabilityProfile) -> Self {
        let rust_runtime = match runtime {
            PyParticleRuntime::Rust => ParticleRuntime::Rust,
            PyParticleRuntime::Python => ParticleRuntime::Python,
            PyParticleRuntime::Go => ParticleRuntime::Go,
            PyParticleRuntime::Php => ParticleRuntime::Php,
            PyParticleRuntime::Dart => ParticleRuntime::Dart,
            PyParticleRuntime::TypeScript => ParticleRuntime::TypeScript,
            PyParticleRuntime::WASM => ParticleRuntime::WASM,
            PyParticleRuntime::DLL => ParticleRuntime::DLL,
            PyParticleRuntime::SO => ParticleRuntime::SO,
            PyParticleRuntime::AME => ParticleRuntime::AME,
            PyParticleRuntime::GPU => ParticleRuntime::GPU,
        };
        Self {
            inner: ParticleCapability {
                particle_id,
                fan_id: fan_id.inner,
                runtime: rust_runtime,
                profile: profile.inner,
            }
        }
    }
    
    #[getter]
    fn particle_id(&self) -> String { self.inner.particle_id.clone() }
    
    #[getter]
    fn fan_id(&self) -> PyFanId { PyFanId { inner: self.inner.fan_id.clone() } }
    
    #[getter]
    fn runtime(&self) -> PyParticleRuntime {
        match &self.inner.runtime {
            ParticleRuntime::Rust => PyParticleRuntime::Rust,
            ParticleRuntime::Python => PyParticleRuntime::Python,
            ParticleRuntime::Go => PyParticleRuntime::Go,
            ParticleRuntime::Php => PyParticleRuntime::Php,
            ParticleRuntime::Dart => PyParticleRuntime::Dart,
            ParticleRuntime::TypeScript => PyParticleRuntime::TypeScript,
            ParticleRuntime::WASM => PyParticleRuntime::WASM,
            ParticleRuntime::DLL => PyParticleRuntime::DLL,
            ParticleRuntime::SO => PyParticleRuntime::SO,
            ParticleRuntime::AME => PyParticleRuntime::AME,
            ParticleRuntime::GPU => PyParticleRuntime::GPU,
            ParticleRuntime::Custom(s) => PyParticleRuntime::Custom(s.clone()),
        }
    }
    
    #[getter]
    fn profile(&self) -> PyCapabilityProfile { PyCapabilityProfile { inner: self.inner.profile.clone() } }
}

/// PyResolutionReason
#[pyclass(eq)]
#[derive(Clone, PartialEq)]
pub enum PyResolutionReason {
    ExactMatch,
    BestScore,
    Fallback,
    PolicyRequired,
    ProviderMatch,
    SecurityMatch,
    SandboxMatch,
    LatencyBudget,
    MemoryBudget,
    Custom(String),
}

/// PyCaporDecision
#[pyclass]
#[derive(Clone)]
pub struct PyCaporDecision {
    inner: CaporDecision,
}

#[pymethods]
impl PyCaporDecision {
    #[new]
    #[pyo3(signature = (fan_id, particle_id, runtime, score, reason, capability_profile, alternatives))]
    fn new(
        fan_id: PyFanId,
        particle_id: String,
        runtime: PyParticleRuntime,
        score: u16,
        reason: PyResolutionReason,
        capability_profile: PyCapabilityProfile,
        alternatives: Vec<PyCaporDecision>,
    ) -> Self {
        let rust_runtime = match runtime {
            PyParticleRuntime::Rust => ParticleRuntime::Rust,
            PyParticleRuntime::Python => ParticleRuntime::Python,
            PyParticleRuntime::Go => ParticleRuntime::Go,
            PyParticleRuntime::Php => ParticleRuntime::Php,
            PyParticleRuntime::Dart => ParticleRuntime::Dart,
            PyParticleRuntime::TypeScript => ParticleRuntime::TypeScript,
            PyParticleRuntime::WASM => ParticleRuntime::WASM,
            PyParticleRuntime::DLL => ParticleRuntime::DLL,
            PyParticleRuntime::SO => ParticleRuntime::SO,
            PyParticleRuntime::AME => ParticleRuntime::AME,
            PyParticleRuntime::GPU => ParticleRuntime::GPU,
            PyParticleRuntime::Custom(s) => ParticleRuntime::Custom(s),
        };
        let rust_reason = match reason {
            PyResolutionReason::ExactMatch => ResolutionReason::ExactMatch,
            PyResolutionReason::BestScore => ResolutionReason::BestScore,
            PyResolutionReason::Fallback => ResolutionReason::Fallback,
            PyResolutionReason::PolicyRequired => ResolutionReason::PolicyRequired,
            PyResolutionReason::ProviderMatch => ResolutionReason::ProviderMatch,
            PyResolutionReason::SecurityMatch => ResolutionReason::SecurityMatch,
            PyResolutionReason::SandboxMatch => ResolutionReason::SandboxMatch,
            PyResolutionReason::LatencyBudget => ResolutionReason::LatencyBudget,
            PyResolutionReason::MemoryBudget => ResolutionReason::MemoryBudget,
            PyResolutionReason::Custom(s) => ResolutionReason::Custom(s),
        };
        let rust_alts = alternatives.into_iter().map(|a| a.inner).collect();
        Self {
            inner: CaporDecision {
                fan_id: fan_id.inner,
                particle_id,
                runtime: rust_runtime,
                score,
                reason: rust_reason,
                capability_profile: capability_profile.inner,
                alternatives: rust_alts,
            }
        }
    }
    
    #[getter]
    fn fan_id(&self) -> PyFanId { PyFanId { inner: self.inner.fan_id.clone() } }
    
    #[getter]
    fn particle_id(&self) -> String { self.inner.particle_id.clone() }
    
    #[getter]
    fn runtime(&self) -> PyParticleRuntime {
        match &self.inner.runtime {
            ParticleRuntime::Rust => PyParticleRuntime::Rust,
            ParticleRuntime::Python => PyParticleRuntime::Python,
            ParticleRuntime::Go => PyParticleRuntime::Go,
            ParticleRuntime::Php => PyParticleRuntime::Php,
            ParticleRuntime::Dart => PyParticleRuntime::Dart,
            ParticleRuntime::TypeScript => PyParticleRuntime::TypeScript,
            ParticleRuntime::WASM => PyParticleRuntime::WASM,
            ParticleRuntime::DLL => PyParticleRuntime::DLL,
            ParticleRuntime::SO => PyParticleRuntime::SO,
            ParticleRuntime::AME => PyParticleRuntime::AME,
            ParticleRuntime::GPU => PyParticleRuntime::GPU,
            ParticleRuntime::Custom(s) => PyParticleRuntime::Custom(s.clone()),
        }
    }
    
    #[getter]
    fn score(&self) -> u16 { self.inner.score }
    
    #[getter]
    fn reason(&self) -> PyResolutionReason {
        match &self.inner.reason {
            ResolutionReason::ExactMatch => PyResolutionReason::ExactMatch,
            ResolutionReason::BestScore => PyResolutionReason::BestScore,
            ResolutionReason::Fallback => PyResolutionReason::Fallback,
            ResolutionReason::PolicyRequired => PyResolutionReason::PolicyRequired,
            ResolutionReason::ProviderMatch => PyResolutionReason::ProviderMatch,
            ResolutionReason::SecurityMatch => PyResolutionReason::SecurityMatch,
            ResolutionReason::SandboxMatch => PyResolutionReason::SandboxMatch,
            ResolutionReason::LatencyBudget => PyResolutionReason::LatencyBudget,
            ResolutionReason::MemoryBudget => PyResolutionReason::MemoryBudget,
            ResolutionReason::Custom(s) => PyResolutionReason::Custom(s.clone()),
        }
    }
    
    #[getter]
    fn capability_profile(&self) -> PyCapabilityProfile { PyCapabilityProfile { inner: self.inner.capability_profile.clone() } }
    
    #[getter]
    fn alternatives(&self) -> Vec<PyCaporDecision> { 
        self.inner.alternatives.iter().map(|a| PyCaporDecision { inner: a.clone() }).collect() 
    }
}

/// PyCaporRouter
#[pyclass]
pub struct PyCaporRouter {
    inner: CaporRouter,
}

#[pymethods]
impl PyCaporRouter {
    #[new]
    fn new(fem_id: String) -> Self {
        Self { inner: CaporRouter::new(fem_id) }
    }
    
    fn resolve(&self, ctx: PyExecutionContext) -> PyResult<PyCaporDecision> {
        let decision = self.inner.resolve(&ctx.inner)
            .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        Ok(PyCaporDecision { inner: decision })
    }
    
    fn register_particle(&mut self, particle: PyParticle) {
        // Would need to wrap particle
    }
    
    fn register_fan(&mut self, fan: PyFanCapability) {
        self.inner.register_fan(fan.inner);
    }
}

/// FES features structure — MUST be identical across all runtime implementations for CRI compliance.
#[pyclass]
#[derive(Clone, Debug)]
pub struct PyFesFeatures {
    /// IPO — Input → Process → Output (mandatory control-flow contract)
    pub ipoc: bool,
    /// CAPOR — Capacity Operation Router (WHAT: FAN → Particle)
    pub capor: bool,
    /// RACOR — RAC Operation Router (HOW/WHERE: RAC URI → Route)
    pub racor: bool,
    /// FAN — FEATURES/FAN capability execution
    pub fan: bool,
    /// RACE — Dual role: Racer (server/sender/caller) + Racee (client/receiver/callee)
    pub race: bool,
}

#[pymethods]
impl PyFesFeatures {
    #[new]
    fn new(ipoc: bool, capor: bool, racor: bool, fan: bool, race: bool) -> Self {
        Self { ipoc, capor, racor, fan, race }
    }
}

impl Default for PyFesFeatures {
    fn default() -> Self {
        Self {
            ipoc: true,
            capor: true,
            racor: true,
            fan: true,
            race: true,
        }
    }
}

/// IPO Feature trait — the mandatory fractal execution contract.
/// Every executor (Rust, Python, Go, TS, PHP, Dart, WASM, FFI) MUST implement this.
///
/// Canon: conda-actor-executor.ail#L5927-5947
///   Input → Process → Output
/// Dual role: Racer (server/sender/caller) + Racee (client/receiver/callee)
#[pyclass]
pub trait IpoFeature: Send + Sync {
    /// Input Phase — Racee receives invocation (RAC URI + Payload).
    fn input(&self, rac_uri: String, payload: Vec<u8>, ctx: Option<PyExecContext>) -> PyResult<PyExecInput>;
    /// Process Phase — Capor resolves WHAT capacity, Racor resolves HOW/WHERE route.
    fn process(&self, input: PyExecInput) -> PyResult<PyExecOutput>;
    /// Output Phase — Finalize result, invoke hooks, dispatch to next Actor.
    fn output(&self, processed: PyExecOutput, receiver: Option<String>) -> PyResult<PyExecOutput>;
}
