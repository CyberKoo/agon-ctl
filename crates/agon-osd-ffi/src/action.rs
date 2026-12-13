use crate::abi::{AgonError, AgonStatus, c_string, call, initialize};
use crate::error::{ApiError, INVALID_ARGUMENT};
use crate::session::{AgonSession, action_request_inputs};
use agon_osd::Action;
use std::ffi::{CString, c_char};
use std::ptr;
use std::sync::OnceLock;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AgonActionInfo {
    pub name: *const c_char,
    pub address: *const c_char,
    pub value: u16,
}

impl Default for AgonActionInfo {
    fn default() -> Self {
        Self {
            name: ptr::null(),
            address: ptr::null(),
            value: 0,
        }
    }
}

struct ActionRecord {
    name: CString,
    address: CString,
    value: u16,
}

fn action_records() -> &'static [ActionRecord] {
    static ACTIONS: OnceLock<Vec<ActionRecord>> = OnceLock::new();
    ACTIONS.get_or_init(|| {
        Action::ALL
            .iter()
            .map(|action| {
                let definition = action.definition();
                ActionRecord {
                    name: c_string(definition.name),
                    address: c_string(&definition.address.to_string()),
                    value: definition.value,
                }
            })
            .collect()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn agon_action_count() -> usize {
    Action::ALL.len()
}

/// # Safety
/// `out_info` must be writable. Returned strings have library lifetime.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_action_get(
    index: usize,
    out_info: *mut AgonActionInfo,
) -> AgonStatus {
    // SAFETY: caller supplies writable output storage.
    unsafe {
        call(ptr::null_mut(), || {
            initialize(out_info)?;
            let action = action_records()
                .get(index)
                .ok_or_else(|| ApiError::new(INVALID_ARGUMENT, "invalid action index"))?;
            out_info.write(AgonActionInfo {
                name: action.name.as_ptr(),
                address: action.address.as_ptr(),
                value: action.value,
            });
            Ok(())
        })
    }
}

/// Checks whether the display advertises the action in its capability string,
/// reusing the session's cached capability snapshot.
/// # Safety
/// Session, UTF-8 inputs and output pointers must follow `agon_osd.h`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_action_supported(
    session: *mut AgonSession,
    display_id: *const c_char,
    action_name: *const c_char,
    out_supported: *mut u8,
    out_error: *mut *mut AgonError,
) -> AgonStatus {
    // SAFETY: caller supplies live inputs and disjoint writable outputs.
    unsafe {
        call(out_error, || {
            initialize(out_supported)?;
            let (session, id, action) = action_request_inputs(session, display_id, action_name)?;
            let supported = session.action_supported(id, action)?;
            out_supported.write(u8::from(supported));
            Ok(())
        })
    }
}

/// Triggers a one-shot action without pre-read, readback, or retry.
/// # Safety
/// Session, UTF-8 inputs and output pointers must follow `agon_osd.h`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_action_trigger(
    session: *mut AgonSession,
    display_id: *const c_char,
    action_name: *const c_char,
    out_error: *mut *mut AgonError,
) -> AgonStatus {
    // SAFETY: caller supplies live inputs and writable error output.
    unsafe {
        call(out_error, || {
            let (session, id, action) = action_request_inputs(session, display_id, action_name)?;
            session.trigger(id, action)
        })
    }
}
