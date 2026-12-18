use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ColorError {
    BadFormat,
    OutOfRange,
}

impl FromStr for Rgb {
    type Err = ColorError;

    fn from_str(text: &str) -> Result<Rgb, ColorError> {
        let hex = text.strip_prefix('#').ok_or(ColorError::BadFormat)?;
        if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(ColorError::BadFormat);
        }
        let channel = |range| u8::from_str_radix(&hex[range], 16).map_err(|_| ColorError::BadFormat);
        Ok(Rgb { r: channel(0..2)?, g: channel(2..4)?, b: channel(4..6)? })
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

impl TryFrom<(i32, i32, i32)> for Rgb {
    type Error = ColorError;

    fn try_from((r, g, b): (i32, i32, i32)) -> Result<Rgb, ColorError> {
        let channel = |v: i32| u8::try_from(v).map_err(|_| ColorError::OutOfRange);
        Ok(Rgb { r: channel(r)?, g: channel(g)?, b: channel(b)? })
    }
}

impl From<Rgb> for u32 {
    fn from(c: Rgb) -> u32 {
        (u32::from(c.r) << 16) | (u32::from(c.g) << 8) | u32::from(c.b)
    }
}
