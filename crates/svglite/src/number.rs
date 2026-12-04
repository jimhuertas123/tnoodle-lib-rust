/// A double as Java's `Double.toString` writes it: `2.0`, `0.5`, `-17.0`,
/// `1.0E7`, `6.123233995736766E-17`.
///
/// The digits are Rust's shortest round-trip form, which equals Java 19+'s
/// and is within one unit in the last place of older Java's (AD-018 compares
/// values, not text).
#[must_use]
pub fn java_double(v: f64) -> String {
    if v.is_nan() {
        return "NaN".to_string();
    }
    if v.is_infinite() {
        return if v > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    let abs = v.abs();
    if v == 0.0 || (1e-3..1e7).contains(&abs) {
        let s = format!("{v}");
        if s.contains('.') { s } else { s + ".0" }
    } else {
        // Java: one digit, a point, at least one more digit, then E and the exponent.
        let s = format!("{v:E}");
        let (mantissa, exponent) = s.split_once('E').unwrap_or((&s, "0"));
        let mantissa = if mantissa.contains('.') {
            mantissa.to_string()
        } else {
            format!("{mantissa}.0")
        };
        format!("{mantissa}E{exponent}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_java_double_text() {
        assert_eq!(java_double(2.0), "2.0");
        assert_eq!(java_double(0.5), "0.5");
        assert_eq!(java_double(-17.0), "-17.0");
        assert_eq!(java_double(0.0), "0.0");
        assert_eq!(java_double(-0.0), "-0.0");
        assert_eq!(java_double(20.0), "20.0");
        assert_eq!(java_double(0.001), "0.001");
        assert_eq!(java_double(1e7), "1.0E7");
        assert_eq!(
            java_double(6.123_233_995_736_766e-17),
            "6.123233995736766E-17"
        );
        assert_eq!(java_double(-1.5e-5), "-1.5E-5");
        assert_eq!(java_double(1.902_113_032_590_307), "1.902113032590307");
    }
}
