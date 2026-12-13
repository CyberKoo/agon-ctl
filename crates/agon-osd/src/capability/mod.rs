mod cache;
mod parser;

pub(crate) use cache::CapabilityCache;
pub use parser::CapabilityParseError;

use crate::Address;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeviceCapabilities {
    raw: String,
    values: BTreeMap<Address, Vec<u8>>,
}

impl DeviceCapabilities {
    pub fn parse(raw: impl Into<String>) -> Result<Self, CapabilityParseError> {
        let raw = raw.into();
        let values = parser::parse(&raw)?;
        Ok(Self { raw, values })
    }

    pub fn raw(&self) -> &str {
        &self.raw
    }

    pub fn listed_values(&self, address: Address) -> Option<&[u8]> {
        self.values.get(&address).map(Vec::as_slice)
    }

    pub fn listed_values_for(&self, feature: crate::Feature) -> Option<&[u8]> {
        self.listed_values(feature.definition().address)
    }
}
