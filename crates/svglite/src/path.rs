use std::fmt;

use crate::number::java_double;

/// One path command. Port of `Path.Command`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathCommand {
    MoveTo(f64, f64),
    LineTo(f64, f64),
    Close,
}

/// The commands of an SVG path. Port of the drawing half of
/// `org.worldcubeassociation.tnoodle.svglite.Path`; [`crate::Element::path`]
/// makes it an element.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Path {
    commands: Vec<PathCommand>,
}

impl Path {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Port of `moveTo(x, y)`.
    pub fn move_to(&mut self, x: f64, y: f64) -> &mut Self {
        self.commands.push(PathCommand::MoveTo(x, y));
        self
    }

    /// Port of `lineTo(x, y)`.
    pub fn line_to(&mut self, x: f64, y: f64) -> &mut Self {
        self.commands.push(PathCommand::LineTo(x, y));
        self
    }

    /// Port of `closePath()`.
    pub fn close_path(&mut self) -> &mut Self {
        self.commands.push(PathCommand::Close);
        self
    }

    /// Port of `translate(x, y)`: moves every point.
    pub fn translate(&mut self, x: f64, y: f64) {
        for c in &mut self.commands {
            if let PathCommand::MoveTo(px, py) | PathCommand::LineTo(px, py) = c {
                *px += x;
                *py += y;
            }
        }
    }

    /// The commands in order; Java reads them through a `PathIterator`.
    #[must_use]
    pub fn commands(&self) -> &[PathCommand] {
        &self.commands
    }

    /// Port of `getD()`: `M 0.0 0.0 L 1.0 2.0 Z`.
    #[must_use]
    pub fn get_d(&self) -> String {
        self.commands
            .iter()
            .map(|c| match c {
                PathCommand::MoveTo(x, y) => format!("M {} {}", java_double(*x), java_double(*y)),
                PathCommand::LineTo(x, y) => format!("L {} {}", java_double(*x), java_double(*y)),
                PathCommand::Close => "Z".to_string(),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.get_d())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangle_path() {
        let mut p = Path::new();
        p.move_to(0.0, 0.0)
            .line_to(10.0, 0.0)
            .line_to(5.0, 10.0)
            .close_path();
        assert_eq!(p.get_d(), "M 0.0 0.0 L 10.0 0.0 L 5.0 10.0 Z");
        p.translate(1.0, -1.0);
        assert_eq!(p.get_d(), "M 1.0 -1.0 L 11.0 -1.0 L 6.0 9.0 Z");
    }
}
