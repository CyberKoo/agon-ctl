use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub enum MacDisplayError {
    CoreGraphics(i32),
    Registry(i32),
}

impl fmt::Display for MacDisplayError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CoreGraphics(code) => write!(formatter, "CoreGraphics failed with error {code}"),
            Self::Registry(code) => write!(formatter, "IOKit registry failed with error {code:#x}"),
        }
    }
}

impl Error for MacDisplayError {}
