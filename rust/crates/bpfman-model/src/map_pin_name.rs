use alloc::string::String;
use core::{borrow::Borrow, fmt, str::FromStr};

/// A nonempty map name that can be used as one bpffs path component.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct MapPinName(String);

/// The input cannot be used as a map pin name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidMapPinName;

impl fmt::Display for InvalidMapPinName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("map pin name must contain only ASCII letters, digits, and underscores")
    }
}

impl core::error::Error for InvalidMapPinName {}

impl MapPinName {
    /// The validated component, with its original spelling.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for MapPinName {
    type Err = InvalidMapPinName;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(InvalidMapPinName);
        }
        Ok(Self(name.into()))
    }
}

impl Borrow<str> for MapPinName {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for MapPinName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
