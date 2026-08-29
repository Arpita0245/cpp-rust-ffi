mod bindings;

use std::ffi::{CStr, CString};

/// Errors that can occur while calling the C++ string utilities.
#[derive(Debug)]
pub enum FfiError {
    /// The input contains a null byte.
    InvalidInput,

    /// C++ returned a null pointer.
    NullPointer,

    /// C++ returned a string that is not valid UTF-8.
    InvalidUtf8,
}

impl std::fmt::Display for FfiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FfiError::InvalidInput => {
                write!(f, "Input contains an embedded null byte")
            }
            FfiError::NullPointer => {
                write!(f, "C++ returned a null pointer")
            }
            FfiError::InvalidUtf8 => {
                write!(f, "C++ returned invalid UTF-8")
            }
        }
    }
}

impl std::error::Error for FfiError {}

/// Returns the length of a string using the C++ implementation.
pub fn string_length(input: &str) -> Result<i32, FfiError> {
    let c_string = CString::new(input)
        .map_err(|_| FfiError::InvalidInput)?;

    let length = unsafe {
        bindings::str_length(c_string.as_ptr())
    };

    Ok(length)
}

/// Counts the vowels in a string using the C++ implementation.
pub fn count_vowels(input: &str) -> Result<i32, FfiError> {
    let c_string = CString::new(input)
        .map_err(|_| FfiError::InvalidInput)?;

    let count = unsafe {
        bindings::count_vowels(c_string.as_ptr())
    };

    Ok(count)
}

/// Reverses a string using the C++ implementation.
///
/// The memory returned by C++ is always released using `free_string()`.
pub fn reverse_string(input: &str) -> Result<String, FfiError> {
    let c_string = CString::new(input)
        .map_err(|_| FfiError::InvalidInput)?;

    let result_ptr = unsafe {
        bindings::str_reverse(c_string.as_ptr())
    };

    if result_ptr.is_null() {
        return Err(FfiError::NullPointer);
    }

    let result = unsafe {
        CStr::from_ptr(result_ptr)
            .to_str()
            .map(|value| value.to_owned())
            .map_err(|_| FfiError::InvalidUtf8)
    };

    // Always release memory allocated by C++,
    // even if the returned string is invalid UTF-8.
    unsafe {
        bindings::free_string(result_ptr);
    }

    result
}

/// Converts a string to uppercase using the C++ implementation.
///
/// The memory returned by C++ is always released using `free_string()`.
pub fn to_uppercase(input: &str) -> Result<String, FfiError> {
    let c_string = CString::new(input)
        .map_err(|_| FfiError::InvalidInput)?;

    let result_ptr = unsafe {
        bindings::to_uppercase(c_string.as_ptr())
    };

    if result_ptr.is_null() {
        return Err(FfiError::NullPointer);
    }

    let result = unsafe {
        CStr::from_ptr(result_ptr)
            .to_str()
            .map(|value| value.to_owned())
            .map_err(|_| FfiError::InvalidUtf8)
    };

    // Always release memory allocated by C++,
    // even if the returned string is invalid UTF-8.
    unsafe {
        bindings::free_string(result_ptr);
    }

    result
}