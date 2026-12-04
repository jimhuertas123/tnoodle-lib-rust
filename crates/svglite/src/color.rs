use std::fmt;

/// An RGB colour with an alpha that, as in Java, never reaches the SVG.
///
/// Port of `org.worldcubeassociation.tnoodle.svglite.Color`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const RED: Self = Self::new(255, 0, 0);
    pub const GREEN: Self = Self::new(0, 255, 0);
    pub const BLUE: Self = Self::new(0, 0, 255);
    pub const WHITE: Self = Self::new(255, 255, 255);
    pub const BLACK: Self = Self::new(0, 0, 0);
    pub const GRAY: Self = Self::new(128, 128, 128);
    pub const YELLOW: Self = Self::new(255, 255, 0);

    /// Port of `new Color(r, g, b)`.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Port of `new Color(r, g, b, a)`.
    #[must_use]
    pub const fn with_alpha(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Port of `new Color(int rgba)`: alpha in the top byte, then red, green, blue.
    #[must_use]
    #[allow(
        clippy::cast_possible_truncation,
        reason = "each byte is masked out of the int, as Java's `& 0xff`"
    )]
    pub const fn from_rgba(rgba: u32) -> Self {
        Self {
            r: (rgba >> 16) as u8,
            g: (rgba >> 8) as u8,
            b: rgba as u8,
            a: (rgba >> 24) as u8,
        }
    }

    /// Port of `new Color(String)`: three or six hex digits with an optional
    /// leading `#`, read by Java's `Integer.parseInt(hex, 16)`.
    ///
    /// # Errors
    ///
    /// [`InvalidHexColor`] where Java throws `InvalidHexColorException` (a length
    /// other than 3 or 6) or `NumberFormatException` (a digit that is not hex).
    pub fn from_hex(html_hex: &str) -> Result<Self, InvalidHexColor> {
        let hex = html_hex.strip_prefix('#').unwrap_or(html_hex);
        // Java's String.length() counts UTF-16 units, and charAt reads them.
        let six: String = match hex.encode_utf16().count() {
            3 => hex.chars().flat_map(|c| [c, c]).collect(),
            6 => hex.to_string(),
            _ => return Err(InvalidHexColor(hex.to_string())),
        };
        let rgba = java_parse_hex(&six).ok_or_else(|| InvalidHexColor(six.clone()))?;
        #[allow(clippy::cast_sign_loss, reason = "Java reads the int's bits as rgba")]
        Ok(Self::from_rgba(rgba as u32))
    }

    /// Port of `invertColor()`.
    #[must_use]
    pub const fn invert_color(&self) -> Self {
        Self::new(255 - self.r, 255 - self.g, 255 - self.b)
    }

    /// Port of `getRGB()`.
    #[must_use]
    pub const fn rgb(&self) -> u32 {
        ((self.a as u32) << 24) | ((self.r as u32) << 16) | ((self.g as u32) << 8) | self.b as u32
    }

    /// `#rrggbb` in lowercase, alpha left out: `"#" + toHex()` as Java writes
    /// a fill or stroke.
    #[must_use]
    pub fn to_hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

/// Every character Java 17's `Character.digit(c, 16)` reads as a digit, as
/// runs of consecutive characters with consecutive values: (first, last,
/// value of first). Generated from the JDK; supplementary characters reach
/// `parseInt` as surrogates, which are never digits.
const JAVA_HEX_DIGITS: [(u32, u32, u32); 41] = [
    (0x0030, 0x0039, 0),
    (0x0041, 0x0046, 10),
    (0x0061, 0x0066, 10),
    (0x0660, 0x0669, 0),
    (0x06F0, 0x06F9, 0),
    (0x07C0, 0x07C9, 0),
    (0x0966, 0x096F, 0),
    (0x09E6, 0x09EF, 0),
    (0x0A66, 0x0A6F, 0),
    (0x0AE6, 0x0AEF, 0),
    (0x0B66, 0x0B6F, 0),
    (0x0BE6, 0x0BEF, 0),
    (0x0C66, 0x0C6F, 0),
    (0x0CE6, 0x0CEF, 0),
    (0x0D66, 0x0D6F, 0),
    (0x0DE6, 0x0DEF, 0),
    (0x0E50, 0x0E59, 0),
    (0x0ED0, 0x0ED9, 0),
    (0x0F20, 0x0F29, 0),
    (0x1040, 0x1049, 0),
    (0x1090, 0x1099, 0),
    (0x17E0, 0x17E9, 0),
    (0x1810, 0x1819, 0),
    (0x1946, 0x194F, 0),
    (0x19D0, 0x19D9, 0),
    (0x1A80, 0x1A89, 0),
    (0x1A90, 0x1A99, 0),
    (0x1B50, 0x1B59, 0),
    (0x1BB0, 0x1BB9, 0),
    (0x1C40, 0x1C49, 0),
    (0x1C50, 0x1C59, 0),
    (0xA620, 0xA629, 0),
    (0xA8D0, 0xA8D9, 0),
    (0xA900, 0xA909, 0),
    (0xA9D0, 0xA9D9, 0),
    (0xA9F0, 0xA9F9, 0),
    (0xAA50, 0xAA59, 0),
    (0xABF0, 0xABF9, 0),
    (0xFF10, 0xFF19, 0),
    (0xFF21, 0xFF26, 10),
    (0xFF41, 0xFF46, 10),
];

fn java_hex_digit(c: char) -> Option<i32> {
    let c = u32::from(c);
    JAVA_HEX_DIGITS
        .iter()
        .find(|&&(first, last, _)| (first..=last).contains(&c))
        .and_then(|&(first, _, value)| i32::try_from(value + c - first).ok())
}

/// Port of `Integer.parseInt(s, 16)` for at most six digits: an optional
/// leading sign, then Java's hex digits.
fn java_parse_hex(s: &str) -> Option<i32> {
    let mut chars = s.chars().peekable();
    let negative = match chars.peek() {
        Some('-') => true,
        Some('+') => false,
        _ => return chars.try_fold(0, |n: i32, c| Some(n * 16 + java_hex_digit(c)?)),
    };
    chars.next();
    chars.peek()?;
    let n = chars.try_fold(0, |n: i32, c| Some(n * 16 + java_hex_digit(c)?))?;
    Some(if negative { -n } else { n })
}

/// A colour string Java's `new Color(String)` rejects. Port of
/// `InvalidHexColorException`, which also stands in for the
/// `NumberFormatException` Java throws for a non-hex digit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidHexColor(pub String);

impl fmt::Display for InvalidHexColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid hex color: {}", self.0)
    }
}

impl std::error::Error for InvalidHexColor {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_hex_matches_java() {
        let aabbcc = Color::from_rgba(0x00aa_bbcc);
        for text in ["#abc", "abc", "aabbcc", "#AABBCC"] {
            let c = Color::from_hex(text).unwrap();
            assert_eq!(c.to_hex(), "#aabbcc", "{text}");
            assert_eq!(c, aabbcc, "{text}");
        }
        for text in ["1234", "zzzzzz", "#aabbccdd", "", "#", "zzz"] {
            assert!(
                matches!(Color::from_hex(text), Err(InvalidHexColor(_))),
                "{text}"
            );
        }
        // Java's parseInt reads Unicode decimal digits, fullwidth letters and a sign.
        for (text, hex) in [
            ("\u{FF21}\u{FF22}\u{FF23}", "#aabbcc"),
            ("\u{FF11}\u{FF12}\u{FF13}", "#112233"),
            ("\u{660}\u{661}\u{662}\u{663}\u{664}\u{665}", "#012345"),
            ("-00001", "#ffffff"),
            ("+12345", "#012345"),
        ] {
            assert_eq!(
                Color::from_hex(text).map(|c| c.to_hex()),
                Ok(hex.to_string()),
                "{text}"
            );
        }
        for text in [
            "+",
            "-ab",
            "+-1234",
            "\u{1D7CE}\u{1D7CF}\u{1D7D0}",
            "\u{FF27}bc",
        ] {
            assert!(Color::from_hex(text).is_err(), "{text}");
        }
        assert_eq!(
            Color::from_hex("#aabbccdd"),
            Err(InvalidHexColor("aabbccdd".to_string()))
        );
    }

    #[test]
    fn java_constants_and_hex() {
        assert_eq!(Color::GREEN.to_hex(), "#00ff00");
        assert_eq!(Color::RED.to_hex(), "#ff0000");
        assert_eq!(Color::BLUE.to_hex(), "#0000ff");
        assert_eq!(Color::WHITE.to_hex(), "#ffffff");
        assert_eq!(Color::BLACK.to_hex(), "#000000");
        assert_eq!(Color::GRAY.to_hex(), "#808080");
        assert_eq!(Color::YELLOW.to_hex(), "#ffff00");
        assert_eq!(Color::with_alpha(0xAB, 0xCD, 0xEF, 128).to_hex(), "#abcdef");
        assert_eq!(Color::new(0xAB, 0, 0x0F).to_string(), "#ab000f");
    }
}
