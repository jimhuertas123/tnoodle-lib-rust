use std::fmt::{self, Write as _};

use crate::color::Color;
use crate::number::java_double;
use crate::path::Path;
use crate::transform::Transform;

/// An SVG element: a tag, attributes, style entries, a transform, children and
/// text content.
///
/// Port of `org.worldcubeassociation.tnoodle.svglite.Element` and its
/// subclasses, which differ only in their constructors: [`Element::group`]
/// (`Group`), [`Element::rectangle`] (`Rectangle`), [`Element::ellipse`]
/// (`Ellipse`), [`Element::circle`] (`Circle`, an `ellipse` tag as in Java),
/// [`Element::text`] (`Text`) and [`Element::path`] (`Path`).
///
/// Attributes keep their insertion order where Java's `HashMap` has its own;
/// AD-018 makes attribute order free.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    tag: String,
    attributes: Vec<(String, String)>,
    style: Vec<(String, String)>,
    children: Vec<Element>,
    content: Option<String>,
    transform: Transform,
    /// A `path` element writes its `d` attribute from these commands, as
    /// Java's `Path.buildString` does.
    path: Option<Path>,
}

impl Element {
    /// Port of `new Element(tag)`.
    #[must_use]
    pub fn new(tag: &str) -> Self {
        Self {
            tag: tag.to_string(),
            attributes: Vec::new(),
            style: Vec::new(),
            children: Vec::new(),
            content: None,
            transform: Transform::IDENTITY,
            path: None,
        }
    }

    /// Port of `new Group()`.
    #[must_use]
    pub fn group() -> Self {
        Self::new("g")
    }

    /// Port of `new Rectangle(x, y, width, height)`.
    #[must_use]
    pub fn rectangle(x: f64, y: f64, width: f64, height: f64) -> Self {
        let mut e = Self::new("rect");
        e.set_number("x", x);
        e.set_number("y", y);
        e.set_number("width", width);
        e.set_number("height", height);
        e
    }

    /// Port of `new Ellipse(cx, cy, rx, ry)`.
    #[must_use]
    pub fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64) -> Self {
        let mut e = Self::new("ellipse");
        e.set_number("cx", cx);
        e.set_number("cy", cy);
        e.set_number("rx", rx);
        e.set_number("ry", ry);
        e
    }

    /// Port of `new Circle(cx, cy, r)`, which Java draws as an `ellipse`.
    #[must_use]
    pub fn circle(cx: f64, cy: f64, r: f64) -> Self {
        Self::ellipse(cx, cy, r, r)
    }

    /// Port of `new Text(text, x, y)`.
    #[must_use]
    pub fn text(text: &str, x: f64, y: f64) -> Self {
        let mut e = Self::new("text");
        e.content = Some(text.to_string());
        e.set_number("x", x);
        e.set_number("y", y);
        e
    }

    /// Port of Java's `Path` element: a `path` tag whose `d` attribute is
    /// written from `path` when the element is serialized.
    #[must_use]
    pub fn path(path: Path) -> Self {
        let mut e = Self::new("path");
        e.path = Some(path);
        e
    }

    #[must_use]
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// The commands of a `path` element.
    #[must_use]
    pub fn path_commands(&self) -> Option<&Path> {
        self.path.as_ref()
    }

    /// Port of `getContent()`.
    #[must_use]
    pub fn content(&self) -> Option<&str> {
        self.content.as_deref()
    }

    /// Port of `setContent(content)`.
    pub fn set_content(&mut self, content: Option<&str>) {
        self.content = content.map(str::to_string);
    }

    /// Port of `getChildren()`.
    #[must_use]
    pub fn children(&self) -> &[Element] {
        &self.children
    }

    /// Takes every child out, leaving none, as Java's
    /// `while(!children.isEmpty()) children.remove(0)` does.
    pub fn take_children(&mut self) -> Vec<Element> {
        std::mem::take(&mut self.children)
    }

    /// Port of `appendChild(child)`.
    pub fn append_child(&mut self, child: Element) {
        self.children.push(child);
    }

    /// Port of `getAttributes()`, in insertion order.
    #[must_use]
    pub fn attributes(&self) -> &[(String, String)] {
        &self.attributes
    }

    /// Port of `getAttribute(key)`.
    #[must_use]
    pub fn attribute(&self, key: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Port of `setAttribute(key, value)`: replaces the value of an existing key.
    pub fn set_attribute(&mut self, key: &str, value: &str) {
        set_entry(&mut self.attributes, key, value);
    }

    fn set_number(&mut self, key: &str, value: f64) {
        self.set_attribute(key, &java_double(value));
    }

    /// Port of `setStyle(key, value)`.
    pub fn set_style(&mut self, key: &str, value: &str) {
        set_entry(&mut self.style, key, value);
    }

    /// Port of `getStyle(key)`.
    #[must_use]
    pub fn style(&self, key: &str) -> Option<&str> {
        self.style
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Port of `toStyleStr()`: `key:value;` entries joined by a space.
    #[must_use]
    pub fn to_style_str(&self) -> String {
        self.style
            .iter()
            .map(|(k, v)| format!("{k}:{v};"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Port of `setFill(c)`: `None` writes `none`.
    pub fn set_fill(&mut self, color: Option<Color>) {
        self.set_attribute("fill", &color_to_str(color));
    }

    /// Port of `setStroke(c)`: `None` writes `none`.
    pub fn set_stroke(&mut self, color: Option<Color>) {
        self.set_attribute("stroke", &color_to_str(color));
    }

    /// Port of `setStroke(strokeWidth, miterLimit, lineJoin)`.
    pub fn set_stroke_style(&mut self, stroke_width: i32, miter_limit: i32, line_join: &str) {
        self.set_style("stroke-width", &format!("{stroke_width}px"));
        self.set_style("stroke-miterlimit", &miter_limit.to_string());
        self.set_style("stroke-linejoin", line_join);
    }

    /// Port of `transform(t)`: `t` applies after this element's transform.
    pub fn transform(&mut self, t: &Transform) {
        self.transform.concatenate(t);
    }

    /// Port of `setTransform(t)`.
    pub fn set_transform(&mut self, t: &Transform) {
        self.transform = *t;
    }

    /// Port of `getTransform()`.
    #[must_use]
    pub fn get_transform(&self) -> Transform {
        self.transform
    }

    /// Port of `rotate(radians)`.
    pub fn rotate(&mut self, radians: f64) {
        self.transform.rotate(radians);
    }

    /// Port of `rotate(radians, anchorx, anchory)`.
    pub fn rotate_about(&mut self, radians: f64, anchor_x: f64, anchor_y: f64) {
        self.transform.rotate_about(radians, anchor_x, anchor_y);
    }

    /// Port of `translate(x, y)`.
    pub fn translate(&mut self, x: f64, y: f64) {
        self.transform.translate(x, y);
    }

    /// Port of `buildString(sb, level)`: tab indents, an explicit close tag
    /// for every element, children on their own lines.
    fn build_string(&self, sb: &mut String, level: usize) {
        indent(sb, level);
        sb.push('<');
        sb.push_str(&self.tag);
        let d = self.path.as_ref().map(Path::get_d);
        let attributes = self
            .attributes
            .iter()
            .filter(|(k, _)| d.is_none() || k != "d")
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .chain(d.as_deref().map(|d| ("d", d)));
        for (key, value) in attributes {
            let _ = write!(sb, " {key}=\"{value}\"");
        }
        if !self.style.is_empty() {
            let _ = write!(sb, " style=\"{}\"", self.to_style_str());
        }
        if !self.transform.is_identity() {
            let _ = write!(sb, " transform=\"{}\"", self.transform.to_svg_transform());
        }
        sb.push('>');
        if let Some(content) = &self.content {
            sb.push_str(content);
        }
        for child in &self.children {
            sb.push('\n');
            child.build_string(sb, level + 1);
        }
        sb.push('\n');
        indent(sb, level);
        sb.push_str("</");
        sb.push_str(&self.tag);
        sb.push('>');
    }
}

fn set_entry(entries: &mut Vec<(String, String)>, key: &str, value: &str) {
    match entries.iter_mut().find(|(k, _)| k == key) {
        Some(entry) => entry.1 = value.to_string(),
        None => entries.push((key.to_string(), value.to_string())),
    }
}

fn color_to_str(color: Option<Color>) -> String {
    color.map_or_else(|| "none".to_string(), |c| c.to_hex())
}

fn indent(sb: &mut String, level: usize) {
    for _ in 0..level {
        sb.push('\t');
    }
}

/// Port of `toString()`: the element and its children, with no trailing newline.
impl fmt::Display for Element {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut sb = String::new();
        self.build_string(&mut sb, 0);
        f.write_str(&sb)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_java_markup() {
        let mut g = Element::group();
        let mut rect = Element::rectangle(2.0, 0.5, 10.0, 10.0);
        rect.set_fill(Some(Color::GREEN));
        rect.set_stroke(None);
        g.append_child(rect);
        let mut circle = Element::circle(0.0, -17.0, 1.0);
        circle.set_stroke_style(2, 10, "round");
        circle.translate(3.0, 4.0);
        g.append_child(circle);
        let mut near = Element::text("U", 1.0, 2.0);
        near.translate(0.000_000_1, 0.0);
        g.append_child(near);
        assert_eq!(
            g.to_string(),
            "<g>\n\
             \t<rect x=\"2.0\" y=\"0.5\" width=\"10.0\" height=\"10.0\" fill=\"#00ff00\" stroke=\"none\">\n\
             \t</rect>\n\
             \t<ellipse cx=\"0.0\" cy=\"-17.0\" rx=\"1.0\" ry=\"1.0\" \
             style=\"stroke-width:2px; stroke-miterlimit:10; stroke-linejoin:round;\" \
             transform=\"matrix(1.0,0.0,0.0,1.0,3.0,4.0)\">\n\
             \t</ellipse>\n\
             \t<text x=\"1.0\" y=\"2.0\">U\n\
             \t</text>\n\
             </g>"
        );
    }

    #[test]
    fn path_writes_d_from_its_commands() {
        let mut p = Path::new();
        p.move_to(0.0, 0.0);
        p.line_to(1.5, -2.0);
        p.close_path();
        let mut e = Element::path(p);
        e.set_fill(Some(Color::BLACK));
        assert_eq!(
            e.to_string(),
            "<path fill=\"#000000\" d=\"M 0.0 0.0 L 1.5 -2.0 Z\">\n</path>"
        );
    }
}
