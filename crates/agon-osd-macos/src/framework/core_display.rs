use super::cf::CfDictionary;
use agon_osd_macos_sys::core_display as bindings;

pub(crate) fn display_info(display: u32) -> Option<CfDictionary> {
    // SAFETY: the online display ID is valid and the returned dictionary follows the create rule.
    let raw = unsafe { bindings::CoreDisplay_DisplayCreateInfoDictionary(display) };
    // SAFETY: `raw` is the owned result of CoreDisplay_DisplayCreateInfoDictionary.
    unsafe { CfDictionary::from_created(raw) }
}
