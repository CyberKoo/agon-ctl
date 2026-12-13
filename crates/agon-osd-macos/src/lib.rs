#![cfg(target_os = "macos")]

mod discovery;
mod display;
mod error;
mod framework;

pub use agon_osd::DisplayInfo;
pub use discovery::{enumerate, enumerate_with_diagnostics};
pub use display::MacDisplay;
pub use error::MacDisplayError;
