use std::fmt;

use crate::number::java_double;

/// How close to identity a transform must be for Java to leave it out of the SVG.
const NEAR_THRESHOLD: f64 = 0.000_001;

/// 2D affine transform matrix:
/// ```text
/// | a  c  e |
/// | b  d  f |
/// | 0  0  1 |
/// ```
/// Port of `org.worldcubeassociation.tnoodle.svglite.Transform`, whose
/// mutating methods each prepend a transform: `t.translate(..)` makes `t`
/// translate after everything it already did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}

impl Transform {
    pub const IDENTITY: Self = Self::new(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);

    /// Port of `new Transform(a, b, c, d, e, f)`.
    #[must_use]
    #[allow(clippy::many_single_char_names, reason = "Java's matrix entry names")]
    pub const fn new(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) -> Self {
        Self { a, b, c, d, e, f }
    }

    /// Port of `Transform.getTranslateInstance(tx, ty)`.
    #[must_use]
    pub const fn get_translate_instance(tx: f64, ty: f64) -> Self {
        Self::new(1.0, 0.0, 0.0, 1.0, tx, ty)
    }

    /// Port of `Transform.getRotateInstance(radians)`.
    #[must_use]
    pub fn get_rotate_instance(radians: f64) -> Self {
        let (sin, cos) = radians.sin_cos();
        Self::new(cos, sin, -sin, cos, 0.0, 0.0)
    }

    /// Port of `Transform.getRotateInstance(radians, anchorx, anchory)`.
    #[must_use]
    pub fn get_rotate_instance_about(radians: f64, anchor_x: f64, anchor_y: f64) -> Self {
        let mut t = Self::IDENTITY;
        t.translate(-anchor_x, -anchor_y);
        t.rotate(radians);
        t.translate(anchor_x, anchor_y);
        t
    }

    /// Port of `concatenate(that)`: `self = that * self`, so `that` applies
    /// after what `self` already did.
    #[allow(clippy::many_single_char_names, reason = "Java's matrix entry names")]
    pub fn concatenate(&mut self, that: &Self) {
        let (l, r) = (that, *self);
        *self = Self::new(
            l.a * r.a + l.c * r.b,
            l.b * r.a + l.d * r.b,
            l.a * r.c + l.c * r.d,
            l.b * r.c + l.d * r.d,
            l.a * r.e + l.c * r.f + l.e,
            l.b * r.e + l.d * r.f + l.f,
        );
    }

    /// Port of `rotate(radians)`.
    pub fn rotate(&mut self, radians: f64) {
        self.concatenate(&Self::get_rotate_instance(radians));
    }

    /// Port of `rotate(radians, anchorx, anchory)`.
    pub fn rotate_about(&mut self, radians: f64, anchor_x: f64, anchor_y: f64) {
        self.concatenate(&Self::get_rotate_instance_about(
            radians, anchor_x, anchor_y,
        ));
    }

    /// Port of `translate(x, y)`.
    pub fn translate(&mut self, x: f64, y: f64) {
        self.concatenate(&Self::get_translate_instance(x, y));
    }

    /// Port of `setToIdentity()`.
    pub fn set_to_identity(&mut self) {
        *self = Self::IDENTITY;
    }

    /// Port of `isIdentity()`: every entry within 1e-6 of identity's.
    #[must_use]
    pub fn is_identity(&self) -> bool {
        let near = |x: f64, y: f64| (x - y).abs() <= NEAR_THRESHOLD;
        near(self.a, 1.0)
            && near(self.d, 1.0)
            && near(self.c, 0.0)
            && near(self.e, 0.0)
            && near(self.b, 0.0)
            && near(self.f, 0.0)
    }

    /// The image of the point (x, y).
    #[must_use]
    pub fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        (
            self.a * x + self.c * y + self.e,
            self.b * x + self.d * y + self.f,
        )
    }

    /// Port of `toSvgTransform()`: `matrix(a,b,c,d,e,f)`.
    #[must_use]
    pub fn to_svg_transform(&self) -> String {
        format!(
            "matrix({},{},{},{},{},{})",
            java_double(self.a),
            java_double(self.b),
            java_double(self.c),
            java_double(self.d),
            java_double(self.e),
            java_double(self.f)
        )
    }
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl fmt::Display for Transform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_svg_transform())
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::FRAC_PI_2;

    use super::*;

    fn assert_point(t: &Transform, from: (f64, f64), to: (f64, f64)) {
        let (x, y) = t.apply(from.0, from.1);
        assert!(
            (x - to.0).abs() < 1e-12 && (y - to.1).abs() < 1e-12,
            "{from:?} went to ({x}, {y}), not {to:?}"
        );
    }

    #[test]
    fn concatenate_applies_other_after_self() {
        // Translate by (10, 0), then rotate by a quarter turn: (0, 0) -> (10, 0) -> (0, 10).
        let mut t = Transform::get_translate_instance(10.0, 0.0);
        t.concatenate(&Transform::get_rotate_instance(FRAC_PI_2));
        assert_point(&t, (0.0, 0.0), (0.0, 10.0));

        // The mutating helpers prepend the same way, as Java's do.
        let mut u = Transform::IDENTITY;
        u.translate(10.0, 0.0);
        u.rotate(FRAC_PI_2);
        assert_point(&u, (0.0, 0.0), (0.0, 10.0));
        let mut v = Transform::IDENTITY;
        v.rotate(FRAC_PI_2);
        v.translate(10.0, 0.0);
        assert_point(&v, (0.0, 0.0), (10.0, 0.0));
        assert_point(&v, (1.0, 0.0), (10.0, 1.0));

        // Rotating about an anchor keeps the anchor fixed.
        let w = Transform::get_rotate_instance_about(FRAC_PI_2, 5.0, 5.0);
        assert_point(&w, (5.0, 5.0), (5.0, 5.0));
        assert_point(&w, (6.0, 5.0), (5.0, 6.0));
    }

    #[test]
    fn identity_within_java_threshold() {
        assert!(Transform::IDENTITY.is_identity());
        assert!(Transform::get_translate_instance(0.000_000_5, 0.0).is_identity());
        assert!(!Transform::get_translate_instance(0.000_002, 0.0).is_identity());
        assert_eq!(
            Transform::get_translate_instance(0.5, 0.5).to_string(),
            "matrix(1.0,0.0,0.0,1.0,0.5,0.5)"
        );
    }
}
