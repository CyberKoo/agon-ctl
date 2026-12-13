use crate::framework::{core_display, core_graphics, io_kit};
use agon_osd::{DisplayInfo, PacketTransport, TransportError};
use std::collections::HashMap;
use std::error::Error;
use std::fmt;

const DDC_CI_ADDRESS: u32 = 0x37;
const MCDP29XX_DDC_CI_ADDRESS: u32 = 0xB7;
const DDC_CI_DATA_ADDRESS: u32 = 0x51;
const MAX_REGISTRY_RETRIES: usize = 3;

pub struct MacDisplay {
    info: DisplayInfo,
    service: io_kit::AvService,
    i2c_address: u32,
}

impl MacDisplay {
    pub fn info(&self) -> &DisplayInfo {
        &self.info
    }

    fn from_candidates(
        info: DisplayInfo,
        candidates: impl Iterator<Item = (io_kit::AvService, bool)>,
    ) -> Option<Self> {
        // There is no reliable discriminator between multiple usable services
        // associated with one framebuffer. Refuse the display rather than send
        // commands to the wrong one.
        unique_candidate(candidates).map(|(service, is_mcdp29xx)| Self {
            info,
            service,
            i2c_address: if is_mcdp29xx {
                MCDP29XX_DDC_CI_ADDRESS
            } else {
                DDC_CI_ADDRESS
            },
        })
    }
}

fn collect_av_services() -> Result<HashMap<String, Vec<(io_kit::AvService, bool)>>, MacDisplayError>
{
    let mut iterator = io_kit::registry_iterator().map_err(MacDisplayError::Registry)?;
    for attempt in 0..MAX_REGISTRY_RETRIES {
        let mut by_location: HashMap<String, Vec<(io_kit::AvService, bool)>> = HashMap::new();
        let mut display_location = None;
        for entry in iterator.by_ref() {
            match entry.name().as_deref() {
                Some("AppleCLCD2" | "IOMobileFramebufferShim") => {
                    display_location = entry.path();
                    continue;
                }
                Some("DCPAVServiceProxy") => {}
                _ => continue,
            }
            let Some(location) = display_location.as_ref() else {
                continue;
            };
            if entry.property_string("Location").as_deref() != Some("External") {
                continue;
            }
            let Some(service) = io_kit::AvService::new(&entry) else {
                continue;
            };
            let is_mcdp29xx = entry
                .parent()
                .and_then(|parent| parent.property_string("EPICProviderClass"))
                .as_deref()
                == Some("AppleDCPMCDP29XX");
            by_location
                .entry(location.clone())
                .or_default()
                .push((service, is_mcdp29xx));
        }
        if iterator.is_valid() || attempt + 1 == MAX_REGISTRY_RETRIES {
            return Ok(by_location);
        }
        iterator.reset();
    }
    Ok(HashMap::new())
}

fn unique_candidate<T>(mut candidates: impl Iterator<Item = T>) -> Option<T> {
    let candidate = candidates.next()?;
    if candidates.next().is_some() {
        None
    } else {
        Some(candidate)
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

#[derive(Debug)]
pub enum MacDisplayError {
    CoreGraphics(i32),
    Registry(i32),
}

impl fmt::Display for MacDisplayError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CoreGraphics(code) => write!(formatter, "CoreGraphics failed with error {code}"),
            Self::Registry(code) => write!(formatter, "IOKit registry failed with error {code:#x}"),
        }
    }
}

impl Error for MacDisplayError {}

pub fn enumerate() -> Result<Vec<MacDisplay>, MacDisplayError> {
    let ids =
        core_graphics::online_external_display_ids().map_err(MacDisplayError::CoreGraphics)?;
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut services = collect_av_services()?;
    let mut displays = Vec::new();
    for id in ids {
        let Some(dictionary) = core_display::display_info(id) else {
            continue;
        };
        let Some(location) = dictionary.string("IODisplayLocation") else {
            continue;
        };
        let vendor_id = core_graphics::vendor_number(id);
        let model_id = core_graphics::model_number(id);
        let name = dictionary
            .nested_string_or_any("DisplayProductName", "en_US")
            .unwrap_or_else(|| format!("{vendor_id:04x}:{model_id:04x}"));
        let Some(candidates) = services.remove(&location) else {
            continue;
        };
        let info = DisplayInfo::new(
            id.to_string(),
            name,
            vendor_id,
            model_id,
            core_graphics::serial_number(id),
            location,
        );
        if let Some(display) = MacDisplay::from_candidates(info, candidates.into_iter()) {
            displays.push(display);
        }
    }
    Ok(displays)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn no_usable_candidate_is_rejected() {
        assert_eq!(unique_candidate(std::iter::empty::<u32>()), None);
    }

    #[test]
    fn single_usable_candidate_is_selected() {
        let candidates = [None, Some((7, true)), None];
        assert_eq!(
            unique_candidate(candidates.into_iter().flatten()),
            Some((7, true))
        );
    }

    #[test]
    fn ambiguous_usable_candidates_are_rejected_and_dropped() {
        struct Candidate<'a>(&'a Cell<usize>);

        impl Drop for Candidate<'_> {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }

        let dropped = Cell::new(0);
        let candidates = [
            Candidate(&dropped),
            Candidate(&dropped),
            Candidate(&dropped),
        ];
        assert!(unique_candidate(candidates.into_iter()).is_none());
        assert_eq!(dropped.get(), 3);
    }
}
