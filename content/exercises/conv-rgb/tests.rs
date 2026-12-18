#[cfg(test)]
mod tests {
    use super::*;

    const ORANGE: Rgb = Rgb { r: 255, g: 136, b: 0 };

    #[test]
    fn parses_hex() {
        assert_eq!("#ff8800".parse::<Rgb>(), Ok(ORANGE));
        assert_eq!("#FF8800".parse::<Rgb>(), Ok(ORANGE));
    }

    #[test]
    fn rejects_bad_text() {
        for bad in ["ff8800", "#ff88", "#gg0000", "#ff88001", "", "#+f8800"] {
            assert_eq!(bad.parse::<Rgb>(), Err(ColorError::BadFormat), "{bad:?}");
        }
    }

    #[test]
    fn displays_hex() {
        let c = Rgb { r: 10, g: 0, b: 255 };
        assert_eq!(c.to_string(), "#0a00ff");
        assert_eq!(c.to_string().parse::<Rgb>(), Ok(c));
    }

    #[test]
    fn tries_from_tuple() {
        assert_eq!(Rgb::try_from((1, 2, 3)), Ok(Rgb { r: 1, g: 2, b: 3 }));
        assert_eq!(Rgb::try_from((256, 0, 0)), Err(ColorError::OutOfRange));
        assert_eq!(Rgb::try_from((0, -1, 0)), Err(ColorError::OutOfRange));
    }

    #[test]
    fn converts_to_number() {
        assert_eq!(u32::from(ORANGE), 0xFF8800);
        let n: u32 = Rgb { r: 0, g: 0, b: 1 }.into();
        assert_eq!(n, 1);
    }
}
