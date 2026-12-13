use agon_osd::{PacketTransport, TransportError};
use agon_osd_linux_sys::{I2C_SLAVE, c_ulong, ioctl};
use std::ffi::OsStr;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::path::Path;

const DDC_CI_DATA_ADDRESS: u8 = 0x51;

pub(crate) struct I2cDevice {
    file: File,
}

impl I2cDevice {
    pub(crate) fn open(path: &Path, slave_address: u16) -> io::Result<Self> {
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        set_slave_address(&file, slave_address)?;
        Ok(Self { file })
    }

    // NVIDIA's proprietary driver rejects i2c-dev I2C_RDWR; keep using file I/O.
    pub(crate) fn write_all(&mut self, packet: &[u8]) -> io::Result<()> {
        self.file.write_all(packet)
    }

    pub(crate) fn read_exact(&mut self, response: &mut [u8]) -> io::Result<()> {
        self.file.read_exact(response)
    }
}

impl PacketTransport for I2cDevice {
    fn write_packet(&mut self, packet: &[u8]) -> Result<(), TransportError> {
        if packet.len() < 2 || packet[0] != DDC_CI_DATA_ADDRESS {
            return Err(TransportError::InvalidRequest(
                "invalid DDC packet passed to the Linux transport",
            ));
        }
        self.write_all(packet)
            .map_err(|error| transport_error("i2c-dev write", error))
    }

    fn read_packet(&mut self, response: &mut [u8]) -> Result<(), TransportError> {
        self.read_exact(response)
            .map_err(|error| transport_error("i2c-dev read", error))
    }
}

pub(crate) fn bus_number(name: &OsStr) -> Option<u32> {
    let digits = name.to_str()?.strip_prefix("i2c-")?;
    if digits.is_empty()
        || !digits.bytes().all(|byte| byte.is_ascii_digit())
        || (digits.len() > 1 && digits.starts_with('0'))
    {
        return None;
    }
    digits.parse::<u32>().ok()
}

fn transport_error(operation: &'static str, error: io::Error) -> TransportError {
    if error.kind() == io::ErrorKind::UnexpectedEof {
        TransportError::UnexpectedEof(operation)
    } else {
        TransportError::Io {
            operation,
            code: error.raw_os_error().unwrap_or(-1),
        }
    }
}

fn set_slave_address(file: &File, address: u16) -> io::Result<()> {
    // SAFETY: `file` is an open i2c-dev fd, and `I2C_SLAVE` expects a `c_ulong`
    // slave address value rather than a pointer. Do not escalate to `I2C_SLAVE_FORCE`,
    // which would hijack kernel-owned I2C devices that returned `EBUSY`.
    let result = unsafe { ioctl(file.as_raw_fd(), I2C_SLAVE, c_ulong::from(address)) };
    if result < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bus_number_requires_canonical_decimal_digits() {
        assert_eq!(bus_number(OsStr::new("i2c-0")), Some(0));
        assert_eq!(bus_number(OsStr::new("i2c-12")), Some(12));
        for invalid in ["i2c-", "i2c-+1", "i2c--1", "i2c-01", "i2c-1a", "not-i2c"] {
            assert_eq!(bus_number(OsStr::new(invalid)), None, "{invalid}");
        }
    }
}
