pub(crate) mod adl;
pub(crate) mod igcl;
pub(crate) mod nvapi;

#[cfg(all(test, target_os = "windows"))]
mod tests;

use crate::WindowsError;
use crate::identity::Provider;
use agon_osd::{DisplayInfo, PacketTransport, TransportError};

pub(crate) const MAX_SDK_HANDLES: usize = 256;

pub(crate) fn enumerate_providers(
    diagnostic: &mut dyn FnMut(String),
) -> [(&'static str, Result<Vec<DiscoveredDisplay>, WindowsError>); 3] {
    [
        (
            "IGCL",
            igcl::IgclProvider::new().and_then(|provider| provider.enumerate(diagnostic)),
        ),
        (
            "ADL",
            adl::AdlProvider::new().and_then(|provider| provider.enumerate(diagnostic)),
        ),
        (
            "NvAPI",
            nvapi::NvProvider::new().and_then(|provider| provider.enumerate(diagnostic)),
        ),
    ]
}

pub(crate) fn check_status(
    provider: &'static str,
    status: i32,
    ok: i32,
    operation: &'static str,
) -> Result<(), WindowsError> {
    if status == ok {
        Ok(())
    } else {
        Err(WindowsError::Call {
            provider,
            operation,
            code: status,
        })
    }
}

pub(crate) struct DiscoveredDisplay {
    pub(crate) info: DisplayInfo,
    pub(crate) edid: [u8; 128],
    pub(crate) raw: RawDisplay,
}

pub(crate) enum RawDisplay {
    Intel(igcl::IgclDisplay),
    Amd(adl::AdlDisplay),
    Nvidia(nvapi::NvDisplay),
}

impl RawDisplay {
    pub(crate) fn provider(&self) -> Provider {
        match self {
            Self::Intel(_) => Provider::Intel,
            Self::Amd(_) => Provider::Amd,
            Self::Nvidia(_) => Provider::Nvidia,
        }
    }
}

impl PacketTransport for RawDisplay {
    fn write_packet(&mut self, packet: &[u8]) -> Result<(), TransportError> {
        match self {
            Self::Intel(display) => display.write_packet(packet),
            Self::Amd(display) => display.write_packet(packet),
            Self::Nvidia(display) => display.write_packet(packet),
        }
    }

    fn read_packet(&mut self, response: &mut [u8]) -> Result<(), TransportError> {
        match self {
            Self::Intel(display) => display.read_packet(response),
            Self::Amd(display) => display.read_packet(response),
            Self::Nvidia(display) => display.read_packet(response),
        }
    }
}
