use crate::framework::io_kit;
use agon_osd::{DisplayInfo, PacketTransport, TransportError};

const DDC_CI_ADDRESS: u32 = 0x37;
const MCDP29XX_DDC_CI_ADDRESS: u32 = 0xB7;
const DDC_CI_DATA_ADDRESS: u32 = 0x51;

pub struct MacDisplay {
    info: DisplayInfo,
    service: io_kit::AvService,
    i2c_address: u32,
}

impl MacDisplay {
    pub(crate) fn new(info: DisplayInfo, service: io_kit::AvService, is_mcdp29xx: bool) -> Self {
        Self {
            info,
            service,
            i2c_address: if is_mcdp29xx {
                MCDP29XX_DDC_CI_ADDRESS
            } else {
                DDC_CI_ADDRESS
            },
        }
    }

    pub fn info(&self) -> &DisplayInfo {
        &self.info
    }
}

impl PacketTransport for MacDisplay {
    fn write_packet(&mut self, packet: &[u8]) -> Result<(), TransportError> {
        if packet.len() < 2 || packet[0] != DDC_CI_DATA_ADDRESS as u8 {
            return Err(TransportError::InvalidRequest(
                "invalid DDC packet passed to the macOS transport",
            ));
        }
        self.service
            .write_i2c(self.i2c_address, DDC_CI_DATA_ADDRESS, &packet[1..])
            .map_err(|code| TransportError::Io {
                operation: "IOAVServiceWriteI2C",
                code,
            })
    }

    fn read_packet(&mut self, response: &mut [u8]) -> Result<(), TransportError> {
        self.service
            .read_i2c(self.i2c_address, 0, response)
            .map_err(|code| TransportError::Io {
                operation: "IOAVServiceReadI2C",
                code,
            })
    }
}
