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
        let digits: Vec<char> = hex.chars().collect();
        let six: String = match digits.len() {
            3 => digits.iter().flat_map(|&c| [c, c]).collect(),
            6 => hex.to_string(),
            _ => return Err(InvalidHexColor(hex.to_string())),
        };
        // Java's parseInt accepts a leading sign, as i32::from_str_radix does.
        let rgba = i32::from_str_radix(&six, 16).map_err(|_| InvalidHexColor(six.clone()))?;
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
