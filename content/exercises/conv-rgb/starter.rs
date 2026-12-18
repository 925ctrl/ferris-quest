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
        // Your code here
        todo!("parse {text:?}")
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Your code here
        write!(f, "{:?}", self)
    }
}

impl TryFrom<(i32, i32, i32)> for Rgb {
    type Error = ColorError;

    fn try_from((r, g, b): (i32, i32, i32)) -> Result<Rgb, ColorError> {
        // Your code here
        todo!("check ({r}, {g}, {b})")
    }
}

impl From<Rgb> for u32 {
    fn from(c: Rgb) -> u32 {
        // Your code here
        todo!("{c:?} as 0xRRGGBB")
    }
}
