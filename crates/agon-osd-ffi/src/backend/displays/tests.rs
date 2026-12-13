use super::*;
use agon_osd::{Action, Address, CapabilityFragment, DdcError, DdcTransport, VcpValue};
use std::cell::Cell;
use std::rc::Rc;

struct CapabilityTransport {
    raw: Vec<u8>,
    requests: Rc<Cell<usize>>,
}

impl CapabilityTransport {
    fn new(raw: &str) -> (Self, Rc<Cell<usize>>) {
        let requests = Rc::new(Cell::new(0));
        (
            Self {
                raw: raw.as_bytes().to_vec(),
                requests: Rc::clone(&requests),
            },
            requests,
        )
    }
}

impl DdcTransport for CapabilityTransport {
    fn read_vcp(&mut self, address: Address) -> Result<VcpValue, DdcError> {
        Err(DdcError::UnsupportedFeature { address })
    }

    fn write_vcp(&mut self, address: Address, _value: u16) -> Result<(), DdcError> {
        Err(DdcError::UnsupportedFeature { address })
    }

    fn read_capabilities(&mut self, offset: u16) -> Result<CapabilityFragment, DdcError> {
        self.requests.set(self.requests.get() + 1);
        let start = usize::from(offset);
        if start > self.raw.len() {
            return Err(DdcError::InvalidResponse("unexpected capability offset"));
        }
        let end = (start + 32).min(self.raw.len());
        Ok(CapabilityFragment {
            offset,
            data: self.raw[start..end].to_vec(),
        })
    }
}

fn info(id: &str) -> DisplayInfo {
    DisplayInfo::new(id.into(), "display".into(), 1, 2, 3, "location".into())
}

fn listed_values<T: DdcTransport>(displays: &mut Displays<T>, id: &str) -> Vec<u8> {
    displays
        .display(id)
        .unwrap()
        .read_capabilities()
        .unwrap()
        .listed_values(Address::Standard(0x60))
        .unwrap()
        .to_vec()
}

#[test]
fn lookup_requires_a_unique_exact_id() {
    let infos = [info("12"), info("123"), info("12")];
    assert_eq!(exact_index(&infos, "123").unwrap(), 1);
    assert_eq!(
        exact_index(&infos, "12").unwrap_err().status,
        crate::error::INTERNAL_ERROR
    );
    for id in ["", "1", " 123", "123 "] {
        assert_eq!(
            exact_index(&infos, id).unwrap_err().status,
            crate::error::DISPLAY_NOT_FOUND
        );
    }
    assert_eq!(
        exact_index(&[], "123").unwrap_err().status,
        crate::error::DISPLAY_NOT_FOUND
    );
}

#[test]
fn embedded_nul_ids_round_trip_through_c_escaping_and_detect_collisions() {
    let infos = [info("display\0id")];
    assert_eq!(exact_index(&infos, "display\\0id").unwrap(), 0);
    assert_eq!(
        exact_index(&infos, "display\0id").unwrap_err().status,
        crate::error::DISPLAY_NOT_FOUND
    );

    let colliding = [info("display\0id"), info("display\\0id")];
    assert_eq!(
        exact_index(&colliding, "display\\0id").unwrap_err().status,
        crate::error::INTERNAL_ERROR
    );
}

#[test]
fn capability_caches_are_isolated_between_displays() {
    let (first, first_requests) = CapabilityTransport::new("(vcp(60(01)))");
    let (second, second_requests) = CapabilityTransport::new("(vcp(60(02)))");
    let mut displays = Displays::new();
    displays.replace(vec![(info("first"), first), (info("second"), second)]);

    assert_eq!(listed_values(&mut displays, "first"), [1]);
    assert_eq!(listed_values(&mut displays, "first"), [1]);
    assert_eq!(listed_values(&mut displays, "second"), [2]);
    assert_eq!(listed_values(&mut displays, "second"), [2]);

    assert_eq!(first_requests.get(), 2);
    assert_eq!(second_requests.get(), 2);
}

#[test]
fn replacement_rebuilds_connections_and_invalidates_capabilities() {
    let (old, old_requests) = CapabilityTransport::new("(vcp(60(01)))");
    let mut displays = Displays::new();
    displays.replace(vec![(info("display"), old)]);
    assert_eq!(listed_values(&mut displays, "display"), [1]);

    let (new, new_requests) = CapabilityTransport::new("(vcp(60(02)))");
    displays.replace(vec![(info("display"), new)]);

    assert_eq!(listed_values(&mut displays, "display"), [2]);
    assert_eq!(listed_values(&mut displays, "display"), [2]);
    assert_eq!(old_requests.get(), 2);
    assert_eq!(new_requests.get(), 2);
}

#[test]
fn supports_action_reuses_display_capability_cache_without_rereading() {
    let (bare, bare_requests) = CapabilityTransport::new("(vcp(60(01) E2A036))");
    let (valued, valued_requests) = CapabilityTransport::new("(vcp(60(02) E2A036(00 01)))");
    let (missing, missing_requests) = CapabilityTransport::new("(vcp(60(03)))");
    let mut displays = Displays::new();
    displays.replace(vec![
        (info("bare"), bare),
        (info("valued"), valued),
        (info("missing"), missing),
    ]);

    assert_eq!(listed_values(&mut displays, "bare"), [1]);
    let bare_after_cap = bare_requests.get();
    assert_eq!(
        displays
            .display("bare")
            .unwrap()
            .supports_action(Action::PixelRefresh),
        Ok(true)
    );
    assert_eq!(bare_requests.get(), bare_after_cap);

    assert_eq!(
        displays
            .display("valued")
            .unwrap()
            .supports_action(Action::PixelRefresh),
        Ok(true)
    );
    let valued_after_action = valued_requests.get();
    assert_eq!(listed_values(&mut displays, "valued"), [2]);
    assert_eq!(valued_requests.get(), valued_after_action);

    assert_eq!(
        displays
            .display("missing")
            .unwrap()
            .supports_action(Action::PixelRefresh),
        Ok(false)
    );
    let missing_after_action = missing_requests.get();
    assert_eq!(
        displays
            .display("missing")
            .unwrap()
            .supports_action(Action::PixelRefresh),
        Ok(false)
    );
    assert_eq!(missing_requests.get(), missing_after_action);
}
