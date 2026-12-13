use super::cf::CfRef;
use std::ffi::{c_char, c_void};

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    pub fn IORegistryGetRootEntry(main_port: u32) -> u32;
    pub fn IORegistryEntryCreateIterator(
        entry: u32,
        plane: *const c_char,
        options: u32,
        iterator: *mut u32,
    ) -> i32;
    pub fn IOIteratorNext(iterator: u32) -> u32;
    pub fn IOIteratorIsValid(iterator: u32) -> u8;
    pub fn IOIteratorReset(iterator: u32);
    pub fn IOObjectRelease(object: u32) -> i32;
    pub fn IORegistryEntryGetName(entry: u32, name: *mut c_char) -> i32;
    pub fn IORegistryEntryCopyPath(entry: u32, plane: *const c_char) -> CfRef;
    pub fn IORegistryEntryCreateCFProperty(
        entry: u32,
        key: CfRef,
        allocator: CfRef,
        options: u32,
    ) -> CfRef;
    pub fn IORegistryEntryGetParentEntry(entry: u32, plane: *const c_char, parent: *mut u32)
    -> i32;
    pub fn IOAVServiceCreateWithService(allocator: CfRef, service: u32) -> CfRef;
    pub fn IOAVServiceWriteI2C(
        service: CfRef,
        chip_address: u32,
        data_address: u32,
        input_buffer: *const c_void,
        input_buffer_size: u32,
    ) -> i32;
    pub fn IOAVServiceReadI2C(
        service: CfRef,
        chip_address: u32,
        offset: u32,
        output_buffer: *mut c_void,
        output_buffer_size: u32,
    ) -> i32;
}
