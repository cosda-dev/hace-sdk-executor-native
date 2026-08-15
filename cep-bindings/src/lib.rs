//! CEP C-ABI Bindings
//!
//! This crate provides C-ABI bindings for the Crystallized Execute Particle (CEP) SDK.
//! It implements the C interface defined in `cep.h`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_uint, c_uint8, c_void};

extern crate hace_sdk_executor_cep;

/// Convert ExecuteError to C error code
fn error_to_code(e: &hace_sdk_executor_cep::ExecuteError) -> c_int {
    use hace_sdk_executor_cep::ExecuteError;
    match e {
        ExecuteError::InvalidInput(_) => -1,
        ExecuteError::ExecutionFailed(_) => -2,
        ExecuteError::AdapterError(_) => -3,
        ExecuteError::SerializationError(_) => -4,
        ExecuteError::NotFound(_) => -5,
    }
}

/// Get CEP SDK version
#[no_mangle]
pub extern "C" fn hace_cep_version() -> *const c_char {
    static VERSION: &str = "1.0.0\0";
    VERSION.as_ptr() as *const c_char
}

/// Get CEP ABI version
#[no_mangle]
pub extern "C" fn hace_cep_abi_version() -> c_uint {
    1
}

/// Free output data allocated by execute
#[no_mangle]
pub unsafe extern "C" fn hace_cep_free_output(output: *mut hace_cep_exec_output_t) {
    if !output.is_null() {
        let _ = std::slice::from_raw_parts_mut((*output).data, (*output).data_len as usize);
        std::alloc::dealloc(
            (*output).data as *mut std::alloc::Layout::from_size_align((*output).data_len as usize, 1).unwrap().pad(),
            std::alloc::Layout::from_size_align((*output).data_len as usize, 1).unwrap()
        );
        (*output).data = std::ptr::null_mut();
        (*output).data_len = 0;
    }
}

// Type definitions matching the C header

#[repr(C)]
pub struct hace_cep_exec_output_t {
    pub data: *mut u8,
    pub data_len: u32,
}

#[repr(C)]
pub struct hace_cep_exec_input_t {
    pub payload: *const u8,
    pub payload_len: u32,
}

#[repr(C)]
pub struct hace_cep_exec_context_t {
    pub sepi_prev: [u8; 32],
    pub has_sepi_prev: u8,
    pub epoch: u64,
}

#[repr(C)]
pub struct hace_cep_sepi_proof_t {
    pub root: [u8; 32],
    pub prev: [u8; 32],
    pub has_prev: u8,
    pub epoch: u64,
}
