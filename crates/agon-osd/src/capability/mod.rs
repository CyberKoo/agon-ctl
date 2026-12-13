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

    pub fn contains(&self, address: Address) -> bool {
        self.values.contains_key(&address)
    }

    pub fn listed_values(&self, address: Address) -> Option<&[u8]> {
        self.values.get(&address).map(Vec::as_slice)
    }

    pub fn listed_values_for(&self, feature: crate::Feature) -> Option<&[u8]> {
        self.listed_values(feature.definition().address)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contains_distinguishes_bare_code_valued_code_and_missing_code() {
        let bare = DeviceCapabilities::parse("(vcp(10 E2A036))").unwrap();
        assert!(bare.contains(Address::e2a0(0x36)));
        assert_eq!(bare.listed_values(Address::e2a0(0x36)), Some(&[][..]));

        let valued = DeviceCapabilities::parse("(vcp(E2A036(00 01)))").unwrap();
        assert!(valued.contains(Address::e2a0(0x36)));
        assert_eq!(valued.listed_values(Address::e2a0(0x36)), Some(&[0, 1][..]));

        let namespaced = DeviceCapabilities::parse("(vcp(E2(A0(36))))").unwrap();
        assert!(namespaced.contains(Address::e2a0(0x36)));

        let missing = DeviceCapabilities::parse("(vcp(10 E2A020(00 02)))").unwrap();
        assert!(!missing.contains(Address::e2a0(0x36)));
        assert_eq!(missing.listed_values(Address::e2a0(0x36)), None);
    }
}
