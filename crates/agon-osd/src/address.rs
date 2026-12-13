use std::fmt;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Address {
    Standard(u8),
    Extended { prefix: [u8; 2], code: u8 },
}

impl Address {
    pub const fn e2a0(code: u8) -> Self {
        Self::Extended {
            prefix: [0xE2, 0xA0],
            code,
        }
    }

    pub const fn f8e1(code: u8) -> Self {
        Self::Extended {
            prefix: [0xF8, 0xE1],
            code,
        }
    }
}

impl fmt::Display for Address {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Standard(code) => write!(formatter, "{code:02x}"),
            Self::Extended { prefix, code } => {
                write!(formatter, "{:02x}:{:02x}:{code:02x}", prefix[0], prefix[1])
            }
        }
    }
}
