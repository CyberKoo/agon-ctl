use super::cf::CfRef;

#[link(name = "CoreDisplay", kind = "framework")]
unsafe extern "C" {
    pub fn CoreDisplay_DisplayCreateInfoDictionary(display: u32) -> CfRef;
}
