use super::Dxva2Display;
use agon_osd::{Address, DdcError, DdcTransport, TransportError, VcpValue};
use windows_sys::Win32::Devices::Display::{GetVCPFeatureAndVCPFeatureReply, SetVCPFeature};
use windows_sys::Win32::Foundation::ERROR_GRAPHICS_MONITOR_NO_LONGER_EXISTS;

fn is_missing_monitor_error(error: &TransportError) -> bool {
    matches!(
        error,
        TransportError::Io { code, .. }
            if *code == ERROR_GRAPHICS_MONITOR_NO_LONGER_EXISTS
    )
}

pub(crate) fn is_refreshed_monitor_error(error: &DdcError) -> bool {
    matches!(
        error,
        DdcError::Transport(TransportError::Io {
            operation: "GetVCPFeatureAndVCPFeatureReply",
            code,
        }) if *code == ERROR_GRAPHICS_MONITOR_NO_LONGER_EXISTS
    )
}

impl DdcTransport for Dxva2Display {
    fn read_vcp(&mut self, address: Address) -> Result<VcpValue, DdcError> {
        let Address::Standard(vcp) = address else {
            return Err(DdcError::UnsupportedFeature { address });
        };
        let mut code_type = 0;
        let mut current = 0;
        let mut maximum = 0;
        // SAFETY: the monitor handle and all three output pointers are valid.
        let result = unsafe {
            GetVCPFeatureAndVCPFeatureReply(
                self.monitor.hPhysicalMonitor,
                vcp,
                &mut code_type,
                &mut current,
                &mut maximum,
            )
        };
        if result == 0 {
            let error = last_error("GetVCPFeatureAndVCPFeatureReply");
            if is_missing_monitor_error(&error) {
                self.refresh_monitor()?;
            }
            return Err(DdcError::Transport(error));
        }
        Ok(VcpValue {
            current: current as u16,
            maximum: maximum as u16,
        })
    }

    fn write_vcp(&mut self, address: Address, value: u16) -> Result<(), DdcError> {
        let Address::Standard(vcp) = address else {
            return Err(DdcError::UnsupportedFeature { address });
        };
        // SAFETY: the physical monitor handle is valid for the synchronous dxva2 call.
        let result = unsafe { SetVCPFeature(self.monitor.hPhysicalMonitor, vcp, u32::from(value)) };
        if result == 0 {
            Err(DdcError::Transport(last_error("SetVCPFeature")))
        } else {
            Ok(())
        }
    }
}

fn last_error(operation: &'static str) -> TransportError {
    TransportError::Io {
        operation,
        code: std::io::Error::last_os_error().raw_os_error().unwrap_or(-1),
    }
}
