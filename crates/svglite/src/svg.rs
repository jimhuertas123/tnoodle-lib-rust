use std::fmt;
use std::ops::{Deref, DerefMut};

use crate::dimension::Dimension;
use crate::element::Element;

/// The root `<svg>` element.
///
/// Port of `org.worldcubeassociation.tnoodle.svglite.Svg`; it derefs to the
/// [`Element`] it is, as the Java class extends `Element`.
#[derive(Debug, Clone, PartialEq)]
pub struct Svg(Element);

impl Svg {
    /// Port of `new Svg(size)`: `width` and `height` in `px`, `viewBox`,
    /// `version="1.1"` and the SVG namespace.
    #[must_use]
    pub fn new(size: Dimension) -> Self {
        let mut svg = Self(Element::new("svg"));
        svg.set_size(size);
        svg.set_attribute("version", "1.1");
        svg.set_attribute("xmlns", "http://www.w3.org/2000/svg");
        svg
    }

    /// Port of `setSize(size)`.
    pub fn set_size(&mut self, size: Dimension) {
        self.set_attribute("width", &format!("{}px", size.width));
        self.set_attribute("height", &format!("{}px", size.height));
        self.set_attribute("viewBox", &format!("0 0 {} {}", size.width, size.height));
    }

    /// Port of `getSize()`.
    ///
    /// # Panics
    ///
    /// If `width` or `height` was overwritten with something other than `<int>px`.
    #[must_use]
    pub fn get_size(&self) -> Dimension {
        let read = |key| {
            self.attribute(key)
                .and_then(|v| v.trim_end_matches("px").parse().ok())
                .expect("size attribute")
        };
        Dimension::new(read("width"), read("height"))
    }
}

impl Deref for Svg {
    type Target = Element;

    fn deref(&self) -> &Element {
        &self.0
    }
}

impl DerefMut for Svg {
    fn deref_mut(&mut self) -> &mut Element {
        &mut self.0
    }
}

impl fmt::Display for Svg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_has_java_attributes() {
        let svg = Svg::new(Dimension::new(146, 110));
        assert_eq!(svg.attribute("width"), Some("146px"));
        assert_eq!(svg.attribute("height"), Some("110px"));
        assert_eq!(svg.attribute("viewBox"), Some("0 0 146 110"));
        assert_eq!(svg.attribute("version"), Some("1.1"));
        assert_eq!(svg.attribute("xmlns"), Some("http://www.w3.org/2000/svg"));
        assert_eq!(svg.get_size(), Dimension::new(146, 110));
        assert!(svg.to_string().ends_with("\n</svg>"));
    }
}
