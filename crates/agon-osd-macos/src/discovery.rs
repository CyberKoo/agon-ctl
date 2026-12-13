use crate::display::MacDisplay;
use crate::error::MacDisplayError;
use crate::framework::{core_display, core_graphics, io_kit};
use agon_osd::DisplayInfo;
use std::collections::HashMap;

const MAX_REGISTRY_RETRIES: usize = 3;

/// Enumerates external displays without emitting recoverable diagnostics.
pub fn enumerate() -> Result<Vec<MacDisplay>, MacDisplayError> {
    enumerate_with_diagnostics(|_| {})
}

/// Enumerates external displays and reports recoverable diagnostics to the caller.
pub fn enumerate_with_diagnostics(
    mut diagnostic: impl FnMut(String),
) -> Result<Vec<MacDisplay>, MacDisplayError> {
    let ids =
        core_graphics::online_external_display_ids().map_err(MacDisplayError::CoreGraphics)?;
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut services = collect_av_services()?;
    let mut displays = Vec::new();
    for id in ids {
        let Some(dictionary) = core_display::display_info(id) else {
            diagnostic(format!(
                "display {id}: CoreDisplay returned no info dictionary; skipping"
            ));
            continue;
        };
        let Some(location) = dictionary.string("IODisplayLocation") else {
            diagnostic(format!(
                "display {id}: missing IODisplayLocation property; skipping"
            ));
            continue;
        };
        let vendor_id = core_graphics::vendor_number(id);
        let model_id = core_graphics::model_number(id);
        let name = dictionary
            .nested_string_or_any("DisplayProductName", "en_US")
            .unwrap_or_else(|| format!("{vendor_id:04x}:{model_id:04x}"));
        let Some(candidates) = services.remove(&location) else {
            diagnostic(format!(
                "display {id} ({name}): no usable external IOAVService found for {location}"
            ));
            continue;
        };
        let candidate_count = candidates.len();
        let Some((service, is_mcdp29xx)) = unique_candidate(candidates.into_iter()) else {
            diagnostic(format!(
                "display {id} ({name}): found {candidate_count} ambiguous IOAVService candidates for {location}; skipping"
            ));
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
        displays.push(MacDisplay::new(info, service, is_mcdp29xx));
    }
    Ok(displays)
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

// There is no reliable discriminator between multiple usable services
// associated with one framebuffer. Refuse the display rather than send
// commands to the wrong one.
fn unique_candidate<T>(mut candidates: impl Iterator<Item = T>) -> Option<T> {
    let candidate = candidates.next()?;
    if candidates.next().is_some() {
        None
    } else {
        Some(candidate)
    }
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
