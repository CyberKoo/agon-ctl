use agon_osd_macos_sys::cf::{
    CFDictionaryGetCount, CFDictionaryGetKeysAndValues, CFDictionaryGetTypeID,
    CFDictionaryGetValue, CFGetTypeID, CFRelease, CFStringCreateWithCString, CFStringGetCString,
    CFStringGetLength, CFStringGetMaximumSizeForEncoding, CFStringGetTypeID,
};
use std::ffi::{CStr, c_char};

pub(crate) use agon_osd_macos_sys::cf::CfRef;

const CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

pub(crate) struct OwnedCf {
    raw: CfRef,
}

impl OwnedCf {
    /// # Safety
    /// `raw` must be null or a valid CoreFoundation object owned under the create rule.
    pub(crate) unsafe fn from_created(raw: CfRef) -> Option<Self> {
        (!raw.is_null()).then(|| Self { raw })
    }

    pub(crate) fn as_ref(&self) -> CfRef {
        self.raw
    }
}

impl Drop for OwnedCf {
    fn drop(&mut self) {
        // SAFETY: `raw` is a non-null CoreFoundation object owned under the create rule.
        unsafe { CFRelease(self.raw) };
    }
}

pub(crate) struct CfString {
    owned: OwnedCf,
}

impl CfString {
    pub(crate) fn new(value: &str) -> Option<Self> {
        let Ok(value) = std::ffi::CString::new(value) else {
            return None;
        };
        // SAFETY: the CString is NUL-terminated and alive for the duration of the call.
        let raw = unsafe {
            CFStringCreateWithCString(std::ptr::null(), value.as_ptr(), CF_STRING_ENCODING_UTF8)
        };
        // SAFETY: a successful CFStringCreateWithCString result follows the create rule.
        let owned = unsafe { OwnedCf::from_created(raw)? };
        Some(Self { owned })
    }

    pub(crate) fn raw(&self) -> CfRef {
        self.owned.as_ref()
    }
}

pub(crate) struct CfDictionary {
    owned: OwnedCf,
}

impl CfDictionary {
    /// # Safety
    /// `raw` must be null or an owned CoreFoundation object under the create rule.
    pub(crate) unsafe fn from_created(raw: CfRef) -> Option<Self> {
        // SAFETY: the caller guarantees that `raw` is an owned CF object or null.
        let owned = unsafe { OwnedCf::from_created(raw)? };
        // SAFETY: `raw` is non-null; checking its dynamic type validates the dictionary contract.
        if unsafe { CFGetTypeID(raw) } != unsafe { CFDictionaryGetTypeID() } {
            return None;
        }
        Some(Self { owned })
    }

    pub(crate) fn string(&self, key: &str) -> Option<String> {
        // SAFETY: `self.owned` holds a live, verified CFDictionary.
        unsafe { string_from_dictionary(self.owned.as_ref(), key) }
    }

    pub(crate) fn nested_string_or_any(&self, key: &str, preferred_key: &str) -> Option<String> {
        // SAFETY: `self.owned` holds a live, verified CFDictionary.
        let dictionary = unsafe { typed_value(self.owned.as_ref(), key, CFDictionaryGetTypeID())? };
        // SAFETY: `dictionary` was dynamically verified as a CFDictionary retained by `self`.
        if let Some(value) = unsafe { string_from_dictionary(dictionary, preferred_key) }
            .filter(|value| !value.is_empty())
        {
            return Some(value);
        }
        // SAFETY: `dictionary` was dynamically verified as a CFDictionary above.
        let count = unsafe { CFDictionaryGetCount(dictionary) };
        let count = usize::try_from(count).ok().filter(|&count| count > 0)?;
        let mut keys = vec![std::ptr::null(); count];
        let mut values = vec![std::ptr::null(); count];
        // SAFETY: both buffers hold `count` pointers for `dictionary`'s entries.
        unsafe {
            CFDictionaryGetKeysAndValues(dictionary, keys.as_mut_ptr(), values.as_mut_ptr());
        }
        // SAFETY: CFStringGetTypeID takes no arguments and has no memory safety preconditions.
        let string_type = unsafe { CFStringGetTypeID() };
        let mut entries: Vec<(Option<String>, String)> = keys
            .into_iter()
            .zip(values)
            .filter_map(|(k, v)| {
                if v.is_null() || unsafe { CFGetTypeID(v) } != string_type {
                    return None;
                }
                // SAFETY: `v` is non-null, retained by `dictionary`, and verified as CFString.
                let text = unsafe { string_value(v) }.filter(|text| !text.is_empty())?;
                let key_text = (!k.is_null() && unsafe { CFGetTypeID(k) } == string_type)
                    // SAFETY: `k` is non-null, retained by `dictionary`, and verified as CFString.
                    .then(|| unsafe { string_value(k) })
                    .flatten();
                Some((key_text, text))
            })
            .collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        entries.into_iter().next().map(|(_, text)| text)
    }
}

/// # Safety
/// `dictionary` must be a live, non-null `CFDictionaryRef`.
unsafe fn string_from_dictionary(dictionary: CfRef, key: &str) -> Option<String> {
    // SAFETY: caller guarantees `dictionary` is a live CFDictionaryRef.
    let value = unsafe { typed_value(dictionary, key, CFStringGetTypeID())? };
    // SAFETY: `value` was verified as a live CFStringRef retained by `dictionary`.
    unsafe { string_value(value) }
}

/// # Safety
/// `dictionary` must be a live, non-null `CFDictionaryRef`.
unsafe fn typed_value(dictionary: CfRef, key: &str, expected_type: usize) -> Option<CfRef> {
    let key = CfString::new(key)?;
    // SAFETY: both references are valid CoreFoundation objects for this call.
    let value = unsafe { CFDictionaryGetValue(dictionary, key.raw()) };
    if value.is_null() {
        return None;
    }
    // SAFETY: `value` is a non-null CoreFoundation object retained by the dictionary.
    (unsafe { CFGetTypeID(value) } == expected_type).then_some(value)
}

/// # Safety
/// `value` must be a live, non-null `CFStringRef`.
unsafe fn string_value(value: CfRef) -> Option<String> {
    // SAFETY: caller guarantees `value` is a live CFStringRef.
    let length = unsafe { CFStringGetLength(value) };
    // SAFETY: `value` remains alive while its maximum UTF-8 buffer size is calculated.
    let capacity = unsafe { CFStringGetMaximumSizeForEncoding(length, CF_STRING_ENCODING_UTF8) };
    let capacity = usize::try_from(capacity).ok()?.checked_add(1)?;
    let buffer_size = i64::try_from(capacity).ok()?;
    let mut buffer = vec![0 as c_char; capacity];
    // SAFETY: the buffer has `capacity` writable bytes and the source is a valid CFString.
    let converted = unsafe {
        CFStringGetCString(
            value,
            buffer.as_mut_ptr(),
            buffer_size,
            CF_STRING_ENCODING_UTF8,
        )
    };
    if converted == 0 {
        return None;
    }
    // SAFETY: a successful CFStringGetCString call NUL-terminates the output buffer.
    Some(
        unsafe { CStr::from_ptr(buffer.as_ptr()) }
            .to_string_lossy()
            .into_owned(),
    )
}

/// # Safety
/// `value` must be null or an owned CoreFoundation object under the create rule.
pub(crate) unsafe fn string_from_created(value: CfRef) -> Option<String> {
    // SAFETY: the caller guarantees that `value` is an owned CFTypeRef or null.
    let owned = unsafe { OwnedCf::from_created(value)? };
    // SAFETY: `value` is non-null and owned for the duration of this function.
    if unsafe { CFGetTypeID(value) } != unsafe { CFStringGetTypeID() } {
        return None;
    }
    // SAFETY: `owned` holds a live, verified CFStringRef.
    unsafe { string_value(owned.as_ref()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_created_objects_are_rejected_without_release() {
        // SAFETY: all three constructors explicitly accept null.
        unsafe {
            assert!(OwnedCf::from_created(std::ptr::null()).is_none());
            assert!(CfDictionary::from_created(std::ptr::null()).is_none());
            assert!(string_from_created(std::ptr::null()).is_none());
        }
    }

    #[test]
    fn created_string_is_owned_and_converted() {
        let value = std::ffi::CString::new("AGON 显示器").unwrap();
        // SAFETY: the CString is NUL-terminated and alive during the call.
        let raw = unsafe {
            CFStringCreateWithCString(std::ptr::null(), value.as_ptr(), CF_STRING_ENCODING_UTF8)
        };
        assert!(!raw.is_null());
        // SAFETY: ownership of the newly created CFString is transferred to the wrapper.
        let owned = unsafe { OwnedCf::from_created(raw) }.unwrap();
        assert_eq!(owned.as_ref(), raw);
        // SAFETY: `owned` holds a live CFStringRef created above.
        assert_eq!(
            unsafe { string_value(owned.as_ref()) }.as_deref(),
            Some("AGON 显示器")
        );
        drop(owned);
    }

    #[test]
    fn wrong_dictionary_type_is_released_and_rejected() {
        let value = std::ffi::CString::new("not a dictionary").unwrap();
        // SAFETY: the CString is NUL-terminated and alive during the call.
        let raw = unsafe {
            CFStringCreateWithCString(std::ptr::null(), value.as_ptr(), CF_STRING_ENCODING_UTF8)
        };
        assert!(!raw.is_null());
        // SAFETY: this is an owned CF object; the constructor checks its dynamic type.
        assert!(unsafe { CfDictionary::from_created(raw) }.is_none());
    }

    #[test]
    fn nested_string_or_any_falls_back_to_other_locales() {
        #[link(name = "CoreFoundation", kind = "framework")]
        unsafe extern "C" {
            static kCFTypeDictionaryKeyCallBacks: std::ffi::c_void;
            static kCFTypeDictionaryValueCallBacks: std::ffi::c_void;
            fn CFDictionaryCreate(
                allocator: CfRef,
                keys: *const CfRef,
                values: *const CfRef,
                num_values: i64,
                key_callbacks: *const std::ffi::c_void,
                value_callbacks: *const std::ffi::c_void,
            ) -> CfRef;
        }

        let zh_key = CfString::new("zh_CN").unwrap();
        let zh_val = CfString::new("AG326UZD2").unwrap();
        let inner_keys = [zh_key.raw()];
        let inner_vals = [zh_val.raw()];
        // SAFETY: valid CFString key/value arrays and standard CFType dictionary callbacks.
        let inner_raw = unsafe {
            CFDictionaryCreate(
                std::ptr::null(),
                inner_keys.as_ptr(),
                inner_vals.as_ptr(),
                1,
                &kCFTypeDictionaryKeyCallBacks,
                &kCFTypeDictionaryValueCallBacks,
            )
        };
        let inner = unsafe { CfDictionary::from_created(inner_raw) }.unwrap();

        let outer_key = CfString::new("DisplayProductName").unwrap();
        let outer_keys = [outer_key.raw()];
        let outer_vals = [inner.owned.as_ref()];
        // SAFETY: valid CFString key and CFDictionary value arrays.
        let outer_raw = unsafe {
            CFDictionaryCreate(
                std::ptr::null(),
                outer_keys.as_ptr(),
                outer_vals.as_ptr(),
                1,
                &kCFTypeDictionaryKeyCallBacks,
                &kCFTypeDictionaryValueCallBacks,
            )
        };
        let outer = unsafe { CfDictionary::from_created(outer_raw) }.unwrap();

        assert_eq!(
            outer
                .nested_string_or_any("DisplayProductName", "en_US")
                .as_deref(),
            Some("AG326UZD2")
        );
    }
}
