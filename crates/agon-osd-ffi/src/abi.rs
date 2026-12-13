use crate::error::{ApiError, INVALID_ARGUMENT, OK};
use std::ffi::{CStr, CString, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;

/// A function's numeric status. Values are declared in `agon_osd.h`.
pub type AgonStatus = u32;

/// An owned, per-call UTF-8 error message.
pub struct AgonError {
    pub(crate) message: CString,
}

pub(crate) fn escape_nul(value: &str) -> String {
    value.replace('\0', "\\0")
}

pub(crate) fn c_string(value: &str) -> CString {
    // Device labels can contain embedded NULs; preserve the rest of the label.
    CString::new(escape_nul(value)).expect("embedded NULs were escaped")
}

/// # Safety
/// If non-null, `output` must be valid, aligned, writable storage.
pub(crate) unsafe fn initialize<T: Default>(output: *mut T) -> Result<(), ApiError> {
    if output.is_null() {
        return Err(ApiError::new(INVALID_ARGUMENT, "output pointer is NULL"));
    }
    // SAFETY: checked non-null; caller supplies writable, aligned output storage.
    unsafe { output.write(T::default()) };
    Ok(())
}

/// # Safety
/// If non-null, `output` must be valid, aligned, writable pointer storage.
pub(crate) unsafe fn initialize_ptr<T>(
    output: *mut *mut T,
    null_message: &'static str,
) -> Result<(), ApiError> {
    if output.is_null() {
        return Err(ApiError::new(INVALID_ARGUMENT, null_message));
    }
    // SAFETY: checked non-null; caller supplies writable, aligned pointer storage.
    unsafe { output.write(ptr::null_mut()) };
    Ok(())
}

/// # Safety
/// If non-null, `input` must point to a readable, NUL-terminated string for this call.
pub(crate) unsafe fn input_string(input: *const c_char, label: &str) -> Result<String, ApiError> {
    if input.is_null() {
        return Err(ApiError::new(INVALID_ARGUMENT, format!("{label} is NULL")));
    }
    // SAFETY: caller supplies a readable NUL-terminated string for this call.
    let value = unsafe { CStr::from_ptr(input) }
        .to_str()
        .map_err(|_| ApiError::new(INVALID_ARGUMENT, format!("{label} is not UTF-8")))?;
    if value.is_empty() {
        return Err(ApiError::new(INVALID_ARGUMENT, format!("{label} is empty")));
    }
    Ok(value.to_owned())
}

/// # Safety
/// If non-null, `out_error` must be valid, aligned, writable storage disjoint from other outputs.
pub(crate) unsafe fn call(
    out_error: *mut *mut AgonError,
    operation: impl FnOnce() -> Result<(), ApiError>,
) -> AgonStatus {
    if !out_error.is_null() {
        // SAFETY: caller supplies writable storage, separate from other arguments.
        unsafe { out_error.write(ptr::null_mut()) };
    }
    let result = catch_unwind(AssertUnwindSafe(operation))
        .unwrap_or_else(|_| Err(ApiError::internal("internal Rust panic")));
    match result {
        Ok(()) => OK,
        Err(error) => {
            if !out_error.is_null() {
                let owned = Box::new(AgonError {
                    message: c_string(&error.message),
                });
                // SAFETY: caller owns this returned allocation and frees it via agon_error_destroy.
                unsafe { out_error.write(Box::into_raw(owned)) };
            }
            error.status
        }
    }
}

/// # Safety
/// `error` must be NULL or a live error object. The returned message is borrowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_error_message(error: *const AgonError) -> *const c_char {
    // SAFETY: caller supplies NULL or a live immutable error object.
    unsafe { error.as_ref() }.map_or(c"".as_ptr(), |error| error.message.as_ptr())
}

/// # Safety
/// `error` must be NULL or a uniquely owned error returned by this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_error_destroy(error: *mut AgonError) {
    if !error.is_null() {
        // SAFETY: caller transfers this allocation back exactly once.
        unsafe { drop(Box::from_raw(error)) };
    }
}
