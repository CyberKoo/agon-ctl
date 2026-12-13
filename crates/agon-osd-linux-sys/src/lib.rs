#![cfg(target_os = "linux")]

pub use libc::{EACCES, EBUSY, EPERM, Ioctl, c_ulong, ioctl};

pub const I2C_SLAVE: Ioctl = 0x0703;
pub const I2C_SLAVE_FORCE: Ioctl = 0x0706;
