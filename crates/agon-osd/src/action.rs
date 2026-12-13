use crate::Address;
use crate::feature::matches_normalized;
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActionDefinition {
    pub name: &'static str,
    pub address: Address,
    pub value: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    PixelRefresh,
}

impl Action {
    pub const ALL: &'static [Self] = &[Self::PixelRefresh];

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|action| matches_normalized(name, action.definition().name))
    }

    pub const fn definition(self) -> ActionDefinition {
        match self {
            Self::PixelRefresh => ActionDefinition {
                name: "pixel-refresh",
                address: Address::e2a0(0x36),
                value: 1,
            },
        }
    }
}

impl fmt::Display for Action {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.definition().name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Feature;
    use std::collections::BTreeSet;

    #[test]
    fn action_catalog_has_unique_names_and_addresses_disjoint_from_features() {
        let mut names: BTreeSet<&str> = Feature::ALL
            .iter()
            .map(|feature| feature.definition().name)
            .collect();
        let mut addresses: BTreeSet<Address> = Feature::ALL
            .iter()
            .map(|feature| feature.definition().address)
            .collect();

        for &action in Action::ALL {
            let def = action.definition();
            assert!(
                names.insert(def.name),
                "duplicate or feature-colliding action name: {}",
                def.name
            );
            assert!(
                addresses.insert(def.address),
                "duplicate or feature-colliding action address {} for {}",
                def.address,
                def.name
            );
            assert_eq!(Action::from_name(def.name), Some(action));
            assert_eq!(action.to_string(), def.name);
        }
    }

    #[test]
    fn action_from_name_normalizes_case_whitespace_and_underscores() {
        assert_eq!(
            Action::from_name("pixel-refresh"),
            Some(Action::PixelRefresh)
        );
        assert_eq!(
            Action::from_name(" PIXEL_REFRESH "),
            Some(Action::PixelRefresh)
        );
        assert_eq!(Action::from_name("unknown-action"), None);
        assert_eq!(Action::from_name("brightness"), None);
    }
}
