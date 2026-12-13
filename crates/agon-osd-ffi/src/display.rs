use crate::abi::{AgonStatus, c_string, call, initialize};
use crate::error::{ApiError, INVALID_ARGUMENT};
use agon_osd::DisplayInfo;
use std::ffi::{CString, c_char};
use std::ptr;

/// Owned snapshot, independent of future refreshes and session destruction.
pub struct AgonDisplayList {
    pub(crate) entries: Vec<DisplayRecord>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AgonDisplayInfo {
    pub id: *const c_char,
    pub name: *const c_char,
    pub location: *const c_char,
    pub vendor_id: u32,
    pub model_id: u32,
    pub serial_number: u32,
}

impl Default for AgonDisplayInfo {
    fn default() -> Self {
        Self {
            id: ptr::null(),
            name: ptr::null(),
            location: ptr::null(),
            vendor_id: 0,
            model_id: 0,
            serial_number: 0,
        }
    }
}

pub(crate) struct DisplayRecord {
    id: CString,
    name: CString,
    location: CString,
    vendor_id: u32,
    model_id: u32,
    serial_number: u32,
}

impl From<DisplayInfo> for DisplayRecord {
    fn from(info: DisplayInfo) -> Self {
        Self {
            id: c_string(info.id()),
            name: c_string(info.name()),
            location: c_string(info.location()),
            vendor_id: info.vendor_id(),
            model_id: info.model_id(),
            serial_number: info.serial_number(),
        }
    }
}

/// # Safety
/// `list` must be NULL or a live snapshot; it must not be destroyed concurrently.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_display_list_count(list: *const AgonDisplayList) -> usize {
    // SAFETY: caller supplies NULL or a live immutable snapshot.
    unsafe { list.as_ref() }.map_or(0, |list| list.entries.len())
}

/// # Safety
/// `list` must be live and `out_info` writable. Strings are borrowed until list destruction.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_display_list_get(
    list: *const AgonDisplayList,
    index: usize,
    out_info: *mut AgonDisplayInfo,
) -> AgonStatus {
    // SAFETY: output validity and the snapshot lifetime are guaranteed by the caller.
    unsafe {
        call(ptr::null_mut(), || {
            initialize(out_info)?;
            let entry = list
                .as_ref()
                .and_then(|list| list.entries.get(index))
                .ok_or_else(|| ApiError::new(INVALID_ARGUMENT, "invalid display list or index"))?;
            out_info.write(AgonDisplayInfo {
                id: entry.id.as_ptr(),
                name: entry.name.as_ptr(),
                location: entry.location.as_ptr(),
                vendor_id: entry.vendor_id,
                model_id: entry.model_id,
                serial_number: entry.serial_number,
            });
            Ok(())
        })
    }
}

/// # Safety
/// `list` must be NULL or a uniquely owned snapshot returned by this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn agon_display_list_destroy(list: *mut AgonDisplayList) {
    if !list.is_null() {
        // SAFETY: caller transfers the snapshot allocation back exactly once.
        unsafe { drop(Box::from_raw(list)) };
    }
}
