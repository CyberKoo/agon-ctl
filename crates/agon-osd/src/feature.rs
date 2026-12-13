mod support;
mod value;
mod values;

use crate::Address;
use std::fmt;
pub(crate) use value::matches_normalized;
use values::*;

pub use support::SupportPath;
pub use value::{
    FeatureDefinition, NamedValue, NamedValueMaximum, NamedValueSelector, NamedValueVariant,
    ValueDomain, ValueParseError,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Feature {
    Brightness,
    Contrast,
    Sharpness,
    ColorPreset,
    InputSource,
    DisplayScaling,
    Volume,
    Mute,
    GameMode,
    Gamma,
    Overdrive,
    HdrMode,
    DcbMode,
    EcoMode,
    LowBlueMode,
    LowInputLag,
    ShadowControl,
    LightFx,
    LightFxMode,
    DialPoint,
    FrameCounter,
    SaturationRed,
    SaturationYellow,
    SaturationGreen,
    SaturationCyan,
    SaturationBlue,
    SaturationMagenta,
    HueRed,
    HueYellow,
    HueGreen,
    HueCyan,
    HueBlue,
    HueMagenta,
    ColorGamut,
    LocalDimming,
    ShadowBoost,
    SharpShooterSize,
    PixelOrbiting,
    ScreenSaver,
    MultiLogoProtection,
    BoundaryDimmer,
    TaskbarDimmer,
    AdaptiveSync,
    AutoWarning,
    Lea,
    ThermalProtection,
    AutoPixelRefresh,
    RaceAssist,
    Spotlight,
    NightSight,
    ClearSight,
    LifeGlow,
    AutoVision,
    AudioOutput,
    DaisyChain,
}

impl Feature {
    pub const ALL: &'static [Self] = &[
        Self::Brightness,
        Self::Contrast,
        Self::Sharpness,
        Self::ColorPreset,
        Self::InputSource,
        Self::DisplayScaling,
        Self::Volume,
        Self::Mute,
        Self::GameMode,
        Self::Gamma,
        Self::Overdrive,
        Self::HdrMode,
        Self::DcbMode,
        Self::EcoMode,
        Self::LowBlueMode,
        Self::LowInputLag,
        Self::ShadowControl,
        Self::LightFx,
        Self::LightFxMode,
        Self::DialPoint,
        Self::FrameCounter,
        Self::SaturationRed,
        Self::SaturationYellow,
        Self::SaturationGreen,
        Self::SaturationCyan,
        Self::SaturationBlue,
        Self::SaturationMagenta,
        Self::HueRed,
        Self::HueYellow,
        Self::HueGreen,
        Self::HueCyan,
        Self::HueBlue,
        Self::HueMagenta,
        Self::ColorGamut,
        Self::LocalDimming,
        Self::ShadowBoost,
        Self::SharpShooterSize,
        Self::PixelOrbiting,
        Self::ScreenSaver,
        Self::MultiLogoProtection,
        Self::BoundaryDimmer,
        Self::TaskbarDimmer,
        Self::AdaptiveSync,
        Self::AutoWarning,
        Self::Lea,
        Self::ThermalProtection,
        Self::AutoPixelRefresh,
        Self::RaceAssist,
        Self::Spotlight,
        Self::NightSight,
        Self::ClearSight,
        Self::LifeGlow,
        Self::AutoVision,
        Self::AudioOutput,
        Self::DaisyChain,
    ];

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|feature| matches_normalized(name, feature.definition().name))
    }

    pub const fn support_path(self) -> Option<SupportPath> {
        self.definition().support_path
    }

    pub const fn definition(self) -> FeatureDefinition {
        use SupportPath::{CapabilityList, Maximum};

        match self {
            Self::Brightness => numeric("brightness", Address::Standard(0x10), None),
            Self::Contrast => numeric("contrast", Address::Standard(0x12), None),
            Self::Sharpness => numeric("sharpness", Address::Standard(0x87), None),
            Self::ColorPreset => named(
                "color-preset",
                Address::Standard(0x14),
                COLOR_PRESET,
                Some(CapabilityList),
            ),
            Self::InputSource => named(
                "input-source",
                Address::Standard(0x60),
                INPUT_SOURCE,
                Some(CapabilityList),
            ),
            Self::DisplayScaling => named(
                "display-scaling",
                Address::Standard(0x86),
                DISPLAY_SCALING,
                Some(CapabilityList),
            ),
            Self::Volume => numeric("volume", Address::Standard(0x62), None),
            Self::Mute => named("mute", Address::Standard(0x8D), MUTE, None),
            Self::GameMode => named(
                "game-mode",
                Address::Standard(0xDC),
                GAME_MODE,
                Some(CapabilityList),
            ),
            Self::Gamma => named("gamma", Address::f8e1(0x12), GAMMA, Some(CapabilityList)),
            Self::Overdrive => named(
                "overdrive",
                Address::f8e1(0x51),
                OVERDRIVE,
                Some(CapabilityList),
            ),
            Self::HdrMode => named_by_maximum(
                "hdr-mode",
                Address::f8e1(0x52),
                NamedValueSelector::Hdr,
                Some(Maximum),
            ),
            Self::DcbMode => named("dcb-mode", Address::f8e1(0x08), DCB_MODE, None),
            Self::EcoMode => {
                named_up_to_maximum("eco-mode", Address::f8e1(0x11), ECO_MODE, Some(Maximum))
            }
            Self::LowBlueMode => named("low-blue-mode", Address::f8e1(0x59), LOW_BLUE_MODE, None),
            Self::LowInputLag => numeric("low-input-lag", Address::f8e1(0x55), None),
            Self::ShadowControl => numeric("shadow-control", Address::f8e1(0x58), None),
            Self::LightFx => named("light-fx", Address::f8e1(0x60), LIGHT_FX, None),
            Self::LightFxMode => named_by_maximum(
                "light-fx-mode",
                Address::f8e1(0x61),
                NamedValueSelector::LightFxMode,
                Some(Maximum),
            ),
            Self::DialPoint => named("dial-point", Address::f8e1(0x5A), SWITCH_FLAG, None),
            Self::FrameCounter => named("frame-counter", Address::f8e1(0x5B), FRAME_COUNTER, None),
            Self::SaturationRed => numeric("saturation-red", Address::f8e1(0x71), None),
            Self::SaturationYellow => numeric("saturation-yellow", Address::f8e1(0x72), None),
            Self::SaturationGreen => numeric("saturation-green", Address::f8e1(0x73), None),
            Self::SaturationCyan => numeric("saturation-cyan", Address::f8e1(0x74), None),
            Self::SaturationBlue => numeric("saturation-blue", Address::f8e1(0x75), None),
            Self::SaturationMagenta => numeric("saturation-magenta", Address::f8e1(0x76), None),
            Self::HueRed => numeric("hue-red", Address::f8e1(0x78), None),
            Self::HueYellow => numeric("hue-yellow", Address::f8e1(0x79), None),
            Self::HueGreen => numeric("hue-green", Address::f8e1(0x7A), None),
            Self::HueCyan => numeric("hue-cyan", Address::f8e1(0x7B), None),
            Self::HueBlue => numeric("hue-blue", Address::f8e1(0x7C), None),
            Self::HueMagenta => numeric("hue-magenta", Address::f8e1(0x7D), None),
            Self::ColorGamut => named(
                "color-gamut",
                Address::e2a0(0x20),
                COLOR_GAMUT,
                Some(CapabilityList),
            ),
            Self::LocalDimming => named(
                "local-dimming",
                Address::e2a0(0x18),
                LOCAL_DIMMING,
                Some(CapabilityList),
            ),
            Self::ShadowBoost => named(
                "shadow-boost",
                Address::e2a0(0x45),
                SHADOW_BOOST,
                Some(CapabilityList),
            ),
            Self::SharpShooterSize => named(
                "sharp-shooter-size",
                Address::e2a0(0x06),
                SHARP_SHOOTER_SIZE,
                Some(CapabilityList),
            ),
            Self::PixelOrbiting => named(
                "pixel-orbiting",
                Address::e2a0(0x34),
                PIXEL_ORBITING,
                Some(CapabilityList),
            ),
            Self::ScreenSaver => named(
                "screen-saver",
                Address::e2a0(0x35),
                SCREEN_SAVER,
                Some(CapabilityList),
            ),
            Self::MultiLogoProtection => named(
                "multi-logo-protection",
                Address::e2a0(0x4C),
                OLED_PROTECTION_LEVEL,
                Some(CapabilityList),
            ),
            Self::BoundaryDimmer => named(
                "boundary-dimmer",
                Address::e2a0(0x4D),
                OLED_PROTECTION_LEVEL,
                Some(CapabilityList),
            ),
            Self::TaskbarDimmer => named(
                "taskbar-dimmer",
                Address::e2a0(0x4E),
                OLED_PROTECTION_LEVEL,
                Some(CapabilityList),
            ),
            Self::AdaptiveSync => named(
                "adaptive-sync",
                Address::e2a0(0x40),
                SWITCH_FLAG,
                Some(CapabilityList),
            ),
            Self::AutoWarning => named(
                "auto-warning",
                Address::e2a0(0x43),
                SWITCH_FLAG,
                Some(CapabilityList),
            ),
            Self::Lea => named(
                "lea",
                Address::e2a0(0x46),
                SWITCH_FLAG,
                Some(CapabilityList),
            ),
            Self::ThermalProtection => named(
                "thermal-protection",
                Address::e2a0(0x4F),
                SWITCH_FLAG,
                Some(CapabilityList),
            ),
            Self::AutoPixelRefresh => named(
                "auto-pixel-refresh",
                Address::e2a0(0x61),
                SWITCH_FLAG,
                Some(CapabilityList),
            ),
            Self::RaceAssist => named(
                "race-assist",
                Address::e2a0(0x67),
                SWITCH_FLAG,
                Some(CapabilityList),
            ),
            Self::Spotlight => named(
                "spotlight",
                Address::e2a0(0x68),
                DIMMER,
                Some(CapabilityList),
            ),
            Self::NightSight => named(
                "night-sight",
                Address::e2a0(0x69),
                DIMMER,
                Some(CapabilityList),
            ),
            Self::ClearSight => named(
                "clear-sight",
                Address::e2a0(0x6A),
                SWITCH_FLAG,
                Some(CapabilityList),
            ),
            Self::LifeGlow => named(
                "life-glow",
                Address::e2a0(0x6B),
                SWITCH_FLAG,
                Some(CapabilityList),
            ),
            Self::AutoVision => named(
                "auto-vision",
                Address::e2a0(0x6C),
                SWITCH_FLAG,
                Some(CapabilityList),
            ),
            Self::AudioOutput => named(
                "audio-output",
                Address::e2a0(0x7F),
                AUDIO_OUTPUT,
                Some(CapabilityList),
            ),
            Self::DaisyChain => named(
                "daisy-chain",
                Address::e2a0(0x21),
                DAISY_CHAIN,
                Some(CapabilityList),
            ),
        }
    }
}

impl fmt::Display for Feature {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.definition().name)
    }
}

const fn numeric(
    name: &'static str,
    address: Address,
    support_path: Option<SupportPath>,
) -> FeatureDefinition {
    FeatureDefinition {
        name,
        address,
        domain: ValueDomain::Number,
        support_path,
    }
}

const fn named(
    name: &'static str,
    address: Address,
    values: &'static [NamedValue],
    support_path: Option<SupportPath>,
) -> FeatureDefinition {
    FeatureDefinition {
        name,
        address,
        domain: ValueDomain::Named(values),
        support_path,
    }
}

const fn named_up_to_maximum(
    name: &'static str,
    address: Address,
    values: &'static [NamedValue],
    support_path: Option<SupportPath>,
) -> FeatureDefinition {
    FeatureDefinition {
        name,
        address,
        domain: ValueDomain::NamedUpToMaximum(values),
        support_path,
    }
}

const fn named_by_maximum(
    name: &'static str,
    address: Address,
    selector: NamedValueSelector,
    support_path: Option<SupportPath>,
) -> FeatureDefinition {
    FeatureDefinition {
        name,
        address,
        domain: ValueDomain::NamedByMaximum(selector),
        support_path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn feature_catalog_has_unique_names_and_addresses() {
        let mut names = BTreeSet::new();
        let mut addresses = BTreeSet::new();
        for &feature in Feature::ALL {
            let def = feature.definition();
            assert!(
                names.insert(def.name),
                "duplicate feature name: {}",
                def.name
            );
            assert!(
                addresses.insert(def.address),
                "duplicate address {} for {}",
                def.address,
                def.name
            );
            assert_eq!(Feature::from_name(def.name), Some(feature));
            if let ValueDomain::NamedUpToMaximum(values) = def.domain {
                assert!(
                    values.windows(2).all(|pair| pair[0].value < pair[1].value),
                    "NamedUpToMaximum values must be strictly ascending for {}",
                    def.name
                );
            }
        }
    }
}
