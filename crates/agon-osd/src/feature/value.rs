use super::SupportPath;
use super::values::{HDR_VARIANTS, LIGHT_FX_MODE_VARIANTS};
use crate::Address;
use std::error::Error;
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NamedValue {
    pub name: &'static str,
    pub value: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NamedValueMaximum {
    AtMost(u16),
    Equal(u16),
    Any,
}

impl NamedValueMaximum {
    pub(super) fn matches(self, maximum: u16) -> bool {
        match self {
            Self::AtMost(expected) => maximum <= expected,
            Self::Equal(expected) => maximum == expected,
            Self::Any => true,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NamedValueVariant {
    pub maximum: NamedValueMaximum,
    pub values: &'static [NamedValue],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NamedValueSelector {
    Hdr,
    LightFxMode,
}

impl NamedValueSelector {
    pub fn variants(self) -> &'static [NamedValueVariant] {
        match self {
            Self::Hdr => HDR_VARIANTS,
            Self::LightFxMode => LIGHT_FX_MODE_VARIANTS,
        }
    }

    pub(super) fn values(self, maximum: u16) -> &'static [NamedValue] {
        self.variants()
            .iter()
            .find(|variant| variant.maximum.matches(maximum))
            .map_or(&[], |variant| variant.values)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValueDomain {
    Number,
    Named(&'static [NamedValue]),
    /// Static table ordered by ascending `value`, truncated to entries with `value <= maximum`.
    NamedUpToMaximum(&'static [NamedValue]),
    NamedByMaximum(NamedValueSelector),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FeatureDefinition {
    pub name: &'static str,
    pub address: Address,
    pub domain: ValueDomain,
    pub support_path: Option<SupportPath>,
}

impl FeatureDefinition {
    /// Resolves a name using the value table selected by the display-reported maximum.
    /// Numeric input deliberately accepts any `u16`, including unlisted values used by
    /// other firmware variants.
    pub fn parse_value_for_maximum(
        &self,
        input: &str,
        maximum: u16,
    ) -> Result<u16, ValueParseError> {
        if let Some(value) = parse_number(input) {
            return Ok(value);
        }
        parse_named(input, self.named_values(maximum)).ok_or_else(|| self.value_error(input))
    }

    pub fn named_values(&self, maximum: u16) -> &'static [NamedValue] {
        match self.domain {
            ValueDomain::Number => &[],
            ValueDomain::Named(values) => values,
            ValueDomain::NamedUpToMaximum(values) => {
                let len = values.partition_point(|entry| entry.value <= maximum);
                &values[..len]
            }
            ValueDomain::NamedByMaximum(selector) => selector.values(maximum),
        }
    }

    pub fn value_name_for_maximum(&self, value: u16, maximum: u16) -> Option<&'static str> {
        value_name(self.named_values(maximum), value)
    }

    fn value_error(&self, input: &str) -> ValueParseError {
        ValueParseError {
            feature: self.name,
            input: input.to_owned(),
        }
    }
}

fn parse_named(input: &str, values: &'static [NamedValue]) -> Option<u16> {
    values
        .iter()
        .find(|named| matches_normalized(input, named.name))
        .map(|named| named.value)
}

fn value_name(values: &'static [NamedValue], value: u16) -> Option<&'static str> {
    values
        .iter()
        .find(|named| named.value == value)
        .map(|named| named.name)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValueParseError {
    feature: &'static str,
    input: String,
}

impl fmt::Display for ValueParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "invalid value '{}' for {}; expected a number or a named value supported by this feature",
            self.input, self.feature
        )
    }
}

impl Error for ValueParseError {}

pub(super) fn matches_normalized(input: &str, canonical: &str) -> bool {
    let input = input.trim().as_bytes();
    let canonical = canonical.as_bytes();
    input.len() == canonical.len()
        && input.iter().zip(canonical).all(|(&a, &b)| {
            let normalized = if a == b'_' {
                b'-'
            } else {
                a.to_ascii_lowercase()
            };
            normalized == b
        })
}

fn parse_number(input: &str) -> Option<u16> {
    let input = input.trim();
    if let Some(hex) = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
    {
        if hex.is_empty() || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        u16::from_str_radix(hex, 16).ok()
    } else {
        if input.is_empty() || !input.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        input.parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use crate::{Feature, ValueDomain};

    #[test]
    fn named_domain_keeps_numeric_escape_hatch_for_other_models() {
        let definition = Feature::ColorGamut.definition();
        assert_eq!(definition.parse_value_for_maximum("dci-p3", 0), Ok(4));
        assert_eq!(
            definition.parse_value_for_maximum("0xFFFF", 0),
            Ok(u16::MAX)
        );
        assert_eq!(definition.parse_value_for_maximum("32768", 0), Ok(32768));
        assert!(
            definition
                .parse_value_for_maximum("not-a-gamut", 0)
                .is_err()
        );
        assert!(definition.parse_value_for_maximum("65536", 0).is_err());
        assert!(definition.parse_value_for_maximum("-1", 0).is_err());
        assert!(definition.parse_value_for_maximum("+10", 0).is_err());
        assert!(definition.parse_value_for_maximum("0x+10", 0).is_err());
        assert_eq!(definition.parse_value_for_maximum(" DCI_P3 ", 0), Ok(4));
    }

    #[test]
    fn display_scaling_preserves_all_27_non_contiguous_values() {
        let definition = Feature::DisplayScaling.definition();
        let values = definition.named_values(0);
        assert_eq!(values.len(), 27);
        assert_eq!(
            values.iter().map(|value| value.value).collect::<Vec<_>>(),
            [
                1, 2, 5, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 33, 34, 35,
                39, 40, 41, 42, 43, 44,
            ]
        );
        assert_eq!(
            definition.parse_value_for_maximum("ratio-full-scale-ratio", 0),
            Ok(5)
        );
        assert_eq!(definition.parse_value_for_maximum("ratio-27", 0), Ok(44));
        assert_eq!(
            definition.value_name_for_maximum(39, 0),
            Some("ratio-full-16-9")
        );
    }

    #[test]
    fn hdr_names_and_parsing_use_the_maximum_selected_variant() {
        let definition = Feature::HdrMode.definition();
        assert_eq!(definition.named_values(0).len(), 2);
        assert_eq!(definition.named_values(1).len(), 2);
        assert_eq!(definition.named_values(3).len(), 4);
        assert_eq!(definition.named_values(2).len(), 7);
        assert_eq!(definition.named_values(6).len(), 7);
        assert_eq!(definition.value_name_for_maximum(1, 1), Some("auto"));
        assert_eq!(definition.value_name_for_maximum(1, 3), Some("hdr-picture"));
        assert_eq!(definition.value_name_for_maximum(2, 6), Some("hdr-picture"));
        assert_eq!(definition.parse_value_for_maximum("auto", 1), Ok(1));
        assert_eq!(definition.parse_value_for_maximum("HDR_Picture", 3), Ok(1));
        assert_eq!(definition.parse_value_for_maximum("hdr-picture", 6), Ok(2));
        assert_eq!(
            definition.parse_value_for_maximum("0xFFFF", 3),
            Ok(u16::MAX)
        );
    }

    #[test]
    fn light_fx_mode_selects_all_variants_and_rejects_unknown_maxima_for_names() {
        let definition = Feature::LightFxMode.definition();
        for (maximum, len, first_name) in [
            (12, 13, "static"),
            (13, 14, "audio"),
            (14, 15, "audio1"),
            (15, 16, "lol"),
            (16, 16, "cs"),
        ] {
            let values = definition.named_values(maximum);
            assert_eq!(values.len(), len);
            assert_eq!(values[0].name, first_name);
            assert_eq!(values[0].value, 0);
            assert_eq!(values.last().unwrap().name, "demo");
        }
        assert_eq!(definition.parse_value_for_maximum("static", 14), Ok(2));
        assert_eq!(definition.parse_value_for_maximum("static", 15), Ok(3));
        assert!(definition.named_values(11).is_empty());
        assert!(definition.named_values(17).is_empty());
        assert!(definition.parse_value_for_maximum("static", 11).is_err());
        assert_eq!(definition.parse_value_for_maximum("3", 11), Ok(3));
    }

    #[test]
    fn oled_protection_dimmers_share_five_level_table_while_spotlight_and_nightsight_keep_four() {
        for feature in [
            Feature::MultiLogoProtection,
            Feature::BoundaryDimmer,
            Feature::TaskbarDimmer,
        ] {
            let def = feature.definition();
            let values = def.named_values(0);
            assert_eq!(
                values
                    .iter()
                    .map(|entry| (entry.name, entry.value))
                    .collect::<Vec<_>>(),
                [
                    ("off", 0),
                    ("level1", 1),
                    ("level2", 2),
                    ("level3", 3),
                    ("level4", 4),
                ],
                "{feature}"
            );
            assert_eq!(def.parse_value_for_maximum("level2", 0), Ok(2));
            assert_eq!(def.parse_value_for_maximum("4", 0), Ok(4));
        }

        for feature in [Feature::Spotlight, Feature::NightSight] {
            let values = feature.definition().named_values(0);
            assert_eq!(
                values
                    .iter()
                    .map(|entry| (entry.name, entry.value))
                    .collect::<Vec<_>>(),
                [("off", 0), ("low", 1), ("medium", 2), ("strong", 3)],
                "{feature}"
            );
        }
    }

    #[test]
    fn eco_mode_truncates_named_values_by_maximum_and_keeps_numeric_escape_hatch() {
        let def = Feature::EcoMode.definition();
        assert_eq!(def.named_values(0).len(), 1);
        assert_eq!(def.named_values(0)[0].name, "standard");

        let max_six = def.named_values(6);
        assert_eq!(max_six.len(), 7);
        assert_eq!(max_six.last().unwrap().name, "reading");
        assert_eq!(def.value_name_for_maximum(6, 6), Some("reading"));
        assert_eq!(def.value_name_for_maximum(7, 6), None);
        assert!(def.parse_value_for_maximum("uniformity", 6).is_err());
        assert_eq!(def.parse_value_for_maximum("7", 6), Ok(7));

        for max in [7, 10] {
            let all = def.named_values(max);
            assert_eq!(all.len(), 8);
            assert_eq!(all.last().unwrap().name, "uniformity");
            assert_eq!(def.parse_value_for_maximum("uniformity", max), Ok(7));
        }
    }

    #[test]
    fn observed_switches_are_named_but_low_input_lag_remains_numeric() {
        for feature in [
            Feature::DialPoint,
            Feature::AdaptiveSync,
            Feature::AutoWarning,
            Feature::Lea,
            Feature::ThermalProtection,
            Feature::AutoPixelRefresh,
            Feature::RaceAssist,
            Feature::ClearSight,
            Feature::LifeGlow,
            Feature::AutoVision,
        ] {
            let values = feature.definition().named_values(u16::MAX);
            assert_eq!(values.len(), 2, "{feature}");
            assert_eq!((values[0].name, values[0].value), ("off", 0));
            assert_eq!((values[1].name, values[1].value), ("on", 1));
        }
        assert_eq!(
            Feature::LowInputLag.definition().domain,
            ValueDomain::Number
        );
    }
}
