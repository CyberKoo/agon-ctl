//! C ABI for native applications. See `include/agon_osd.h` for ownership rules.

#[cfg(all(not(test), panic = "abort"))]
compile_error!(
    "agon-osd-ffi must be built with panic = \"unwind\" (use `--profile ffi`), \
     otherwise panics cannot be caught across the C ABI boundary"
);

mod abi;
mod action;
mod backend;
mod capability;
mod display;
mod error;
mod feature;
mod session;

pub use abi::{AgonError, AgonStatus, agon_error_destroy, agon_error_message};
pub use action::*;
pub use capability::*;
pub use display::{
    AgonDisplayInfo, AgonDisplayList, agon_display_list_count, agon_display_list_destroy,
    agon_display_list_get,
};
pub use feature::*;
pub use session::AgonSession;

use abi::{call, initialize, initialize_ptr};
use agon_osd::VcpValue;
use display::DisplayRecord;
use error::{ApiError, INVALID_ARGUMENT};
use session::{Session, request_inputs};
use std::ffi::c_char;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[cfg(test)]
use abi::{c_string, input_string};
#[cfg(test)]
use agon_osd::{Action, DisplayInfo, Feature};
#[cfg(test)]
use std::ffi::{CStr, CString};
#[cfg(test)]
use std::ptr;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AgonValue {
    pub current: u16,
    pub maximum: u16,
}

impl From<VcpValue> for AgonValue {
    fn from(value: VcpValue) -> Self {
        Self {
            current: value.current,
            maximum: value.maximum,
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn agon_abi_version() -> u32 {
    3
}

/// Creates a session and its dedicated hardware thread.
/// # Safety
/// Output pointers must satisfy the writable, non-overlapping contract in `agon_osd.h`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_session_create(
    out_session: *mut *mut AgonSession,
    out_error: *mut *mut AgonError,
) -> AgonStatus {
    // SAFETY: all pointer operations follow the caller's output contract.
    unsafe {
        call(out_error, || {
            initialize_ptr(out_session, "session output is NULL")?;
            let inner = Session::new()?;
            out_session.write(Box::into_raw(Box::new(AgonSession { inner })));
            Ok(())
        })
    }
}

/// Joins the worker and destroys its resources. NULL is accepted.
/// # Safety
/// The handle must be live, uniquely owned, and have no concurrent callers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_session_destroy(session: *mut AgonSession) {
    if !session.is_null() {
        // SAFETY: this consumes the allocation returned by agon_session_create once.
        let _ = catch_unwind(AssertUnwindSafe(|| unsafe { drop(Box::from_raw(session)) }));
    }
}

/// Refreshes device handles and returns an owned snapshot.
/// # Safety
/// Handles, outputs and lifetimes must follow `agon_osd.h`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_session_refresh(
    session: *mut AgonSession,
    out_list: *mut *mut AgonDisplayList,
    out_error: *mut *mut AgonError,
) -> AgonStatus {
    // SAFETY: pointer validity and disjoint outputs are required by the caller contract.
    unsafe {
        call(out_error, || {
            initialize_ptr(out_list, "list output is NULL")?;
            let session = session
                .as_ref()
                .ok_or_else(|| ApiError::new(INVALID_ARGUMENT, "session is NULL"))?;
            let entries = session
                .inner
                .refresh()?
                .into_iter()
                .map(DisplayRecord::from)
                .collect();
            out_list.write(Box::into_raw(Box::new(AgonDisplayList { entries })));
            Ok(())
        })
    }
}

/// # Safety
/// Session, UTF-8 input strings and output pointers must follow `agon_osd.h`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_read(
    session: *mut AgonSession,
    display_id: *const c_char,
    feature_name: *const c_char,
    out_value: *mut AgonValue,
    out_error: *mut *mut AgonError,
) -> AgonStatus {
    // SAFETY: caller supplies live inputs and disjoint writable outputs.
    unsafe {
        call(out_error, || {
            initialize(out_value)?;
            let (session, id, feature) = request_inputs(session, display_id, feature_name)?;
            out_value.write(session.read(id, feature)?.into());
            Ok(())
        })
    }
}

/// # Safety
/// Session, UTF-8 input strings and output pointers must follow `agon_osd.h`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_set(
    session: *mut AgonSession,
    display_id: *const c_char,
    feature_name: *const c_char,
    value: u16,
    out_value: *mut AgonValue,
    out_error: *mut *mut AgonError,
) -> AgonStatus {
    // SAFETY: caller supplies live inputs and disjoint writable outputs.
    unsafe {
        call(out_error, || {
            initialize(out_value)?;
            let (session, id, feature) = request_inputs(session, display_id, feature_name)?;
            out_value.write(session.set(id, feature, value)?.into());
            Ok(())
        })
    }
}

/// # Safety
/// Session, UTF-8 inputs and both disjoint output pointers must follow `agon_osd.h`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_probe(
    session: *mut AgonSession,
    display_id: *const c_char,
    feature_name: *const c_char,
    out_supported: *mut u8,
    out_value: *mut AgonValue,
    out_error: *mut *mut AgonError,
) -> AgonStatus {
    // SAFETY: caller supplies live inputs and disjoint writable outputs.
    unsafe {
        call(out_error, || {
            let supported_init = initialize(out_supported);
            let value_init = initialize(out_value);
            supported_init?;
            value_init?;
            let (session, id, feature) = request_inputs(session, display_id, feature_name)?;
            if let Some(value) = session.probe(id, feature)? {
                out_value.write(value.into());
                out_supported.write(1);
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests;
