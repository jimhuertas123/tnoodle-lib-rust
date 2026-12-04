//! Drawing scrambles and colour schemes. Port of `Puzzle.drawScramble`,
//! `getDefaultColorScheme`, `getFaceNames` and `parseColorScheme`.

use std::fmt;

use tnoodle_svglite::Color;

use super::clock::ClockPuzzle;
use super::cube_puzzle::CubePuzzle;
use super::megaminx::MegaminxPuzzle;
use crate::puzzle::{ColorScheme, Puzzle};
use crate::puzzle_registry::PuzzleType;

/// Why a scramble could not be drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawError {
    /// The scramble has a move the puzzle does not have, where Java throws
    /// `InvalidScrambleException`. Carries the scramble.
    InvalidScramble(String),
    /// The puzzle has no model to draw yet (AD-020, `PARITY.md`).
    Unsupported(PuzzleType),
}

impl fmt::Display for DrawError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidScramble(s) => write!(f, "invalid scramble: {s}"),
            Self::Unsupported(t) => write!(f, "drawing {} is not supported yet", t.short_name()),
        }
    }
}

impl std::error::Error for DrawError {}

/// Why a colour scheme could not be parsed, where Java's `parseColorScheme`
/// returns `null`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColorSchemeError {
    /// The scheme does not name one colour per face.
    WrongCount { expected: usize, got: usize },
    /// A colour is not three or six hex digits. Carries that colour's text.
    InvalidColor(String),
}

impl fmt::Display for ColorSchemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongCount { expected, got } => write!(
                f,
                "Incorrect number of colors specified (expecting {expected}, got {got})"
            ),
            Self::InvalidColor(c) => write!(f, "Invalid color: {c}"),
        }
    }
}

impl std::error::Error for ColorSchemeError {}

fn cube_size(puzzle_type: PuzzleType) -> Option<usize> {
    match puzzle_type {
        PuzzleType::Two => Some(2),
        PuzzleType::Three | PuzzleType::ThreeNi | PuzzleType::ThreeFm => Some(3),
        PuzzleType::Four | PuzzleType::FourFast | PuzzleType::FourNi => Some(4),
        PuzzleType::Five | PuzzleType::FiveNi => Some(5),
        PuzzleType::Six => Some(6),
        PuzzleType::Seven => Some(7),
        _ => None,
    }
}

fn scheme(entries: &[(&str, Color)]) -> ColorScheme {
    entries
        .iter()
        .map(|&(face, color)| (face.to_string(), color))
        .collect()
}

fn draw<P: Puzzle>(puzzle: &P, scramble: &str, colors: &ColorScheme) -> Result<String, DrawError> {
    puzzle
        .draw_scramble(scramble, Some(colors))
        .map(|svg| svg.to_string())
        .map_err(|_| DrawError::InvalidScramble(scramble.to_string()))
}

/// The scramble drawn with the puzzle's default colours. Port of
/// `drawScramble(scramble, null).toString()`.
///
/// # Errors
///
/// [`DrawError::InvalidScramble`] for a move the puzzle does not have, and
/// [`DrawError::Unsupported`] for Pyraminx, Skewb and Square-1.
pub fn generate_scramble_svg(puzzle_type: PuzzleType, scramble: &str) -> Result<String, DrawError> {
    generate_scramble_svg_with(puzzle_type, scramble, &ColorScheme::new())
}

/// The scramble drawn with `colors` merged over the puzzle's default colours.
/// Port of `drawScramble(scramble, colorScheme).toString()`.
///
/// # Errors
///
/// As [`generate_scramble_svg`].
pub fn generate_scramble_svg_with(
    puzzle_type: PuzzleType,
    scramble: &str,
    colors: &ColorScheme,
) -> Result<String, DrawError> {
    if let Some(size) = cube_size(puzzle_type) {
        return draw(&CubePuzzle::new(size), scramble, colors);
    }
    match puzzle_type {
        PuzzleType::Clock => draw(&ClockPuzzle, scramble, colors),
        PuzzleType::Mega => draw(&MegaminxPuzzle::new(), scramble, colors),
        _ => Err(DrawError::Unsupported(puzzle_type)),
    }
}

/// Port of `getDefaultColorScheme()`, for every puzzle including those
/// that cannot be drawn yet.
#[must_use]
pub fn default_color_scheme(puzzle_type: PuzzleType) -> ColorScheme {
    if let Some(size) = cube_size(puzzle_type) {
        return CubePuzzle::new(size).default_color_scheme();
    }
    match puzzle_type {
        PuzzleType::Clock => ClockPuzzle.default_color_scheme(),
        PuzzleType::Mega => MegaminxPuzzle::new().default_color_scheme(),
        // PyraminxPuzzle, SkewbPuzzle and SquareOnePuzzle `defaultColorScheme`.
        PuzzleType::Pyra => scheme(&[
            ("F", Color::from_rgba(0x00_FF00)),
            ("D", Color::from_rgba(0xFF_FF00)),
            ("L", Color::from_rgba(0xFF_0000)),
            ("R", Color::from_rgba(0x00_00FF)),
        ]),
        PuzzleType::Skewb => scheme(&[
            ("U", Color::WHITE),
            ("R", Color::BLUE),
            ("F", Color::RED),
            ("D", Color::YELLOW),
            ("L", Color::GREEN),
            ("B", Color::from_rgba(0xFF_8000)),
        ]),
        _ => scheme(&[
            ("B", Color::new(255, 128, 0)),
            ("D", Color::WHITE),
            ("F", Color::RED),
            ("L", Color::BLUE),
            ("R", Color::GREEN),
            ("U", Color::YELLOW),
        ]),
    }
}

/// Port of `getFaceNames()`: the default scheme's face names, sorted.
#[must_use]
pub fn face_names(puzzle_type: PuzzleType) -> Vec<String> {
    default_color_scheme(puzzle_type).into_keys().collect()
}

/// Port of `parseColorScheme(scheme)`: one colour per face in
/// [`face_names`] order, comma-separated, or one character each when the
/// text has no comma after its first character. Empty text is the default
/// scheme.
///
/// # Errors
///
/// [`ColorSchemeError::WrongCount`] and [`ColorSchemeError::InvalidColor`]
/// where Java returns `null` (AD-002).
pub fn parse_color_scheme(
    puzzle_type: PuzzleType,
    text: &str,
) -> Result<ColorScheme, ColorSchemeError> {
    let mut colors = default_color_scheme(puzzle_type);
    if text.is_empty() {
        return Ok(colors);
    }
    let faces = face_names(puzzle_type);
    let parts: Vec<String> = if text.find(',').is_some_and(|i| i > 0) {
        // Java's String.split drops trailing empty strings.
        let mut parts: Vec<&str> = text.split(',').collect();
        while parts.last() == Some(&"") {
            parts.pop();
        }
        parts.into_iter().map(str::to_string).collect()
    } else {
        text.chars().map(String::from).collect()
    };
    if parts.len() != faces.len() {
        return Err(ColorSchemeError::WrongCount {
            expected: faces.len(),
            got: parts.len(),
        });
    }
    for (face, part) in faces.into_iter().zip(parts) {
        let color = Color::from_hex(&part).map_err(|_| ColorSchemeError::InvalidColor(part))?;
        colors.insert(face, color);
    }
    Ok(colors)
}

#[cfg(test)]
mod tests {
    use tnoodle_svglite::Element;

    use super::*;
    use crate::puzzle::Puzzle;

    const CUBES: [PuzzleType; 11] = [
        PuzzleType::Two,
        PuzzleType::Three,
        PuzzleType::ThreeNi,
        PuzzleType::ThreeFm,
        PuzzleType::Four,
        PuzzleType::FourFast,
        PuzzleType::FourNi,
        PuzzleType::Five,
        PuzzleType::FiveNi,
        PuzzleType::Six,
        PuzzleType::Seven,
    ];

    fn hex(scheme: &ColorScheme) -> Vec<(String, String)> {
        scheme
            .iter()
            .map(|(face, color)| (face.clone(), color.to_hex()))
            .collect()
    }

    fn expected(entries: &[(&str, &str)]) -> Vec<(String, String)> {
        entries
            .iter()
            .map(|&(f, c)| (f.to_string(), c.to_string()))
            .collect()
    }

    fn count(svg: &str, needle: &str) -> usize {
        svg.matches(needle).count()
    }

    #[test]
    fn solved_three_has_java_root_and_half_pixel_group() {
        let svg = CubePuzzle::new(3).draw_scramble("", None).unwrap();
        assert_eq!(svg.tag(), "svg");
        assert_eq!(svg.attribute("width"), Some("130px"));
        assert_eq!(svg.attribute("height"), Some("98px"));
        assert_eq!(svg.attribute("viewBox"), Some("0 0 130 98"));
        assert_eq!(svg.attribute("version"), Some("1.1"));
        assert_eq!(svg.attribute("xmlns"), Some("http://www.w3.org/2000/svg"));
        let [g] = svg.children() else {
            panic!("one child expected, got {}", svg.children().len());
        };
        assert_eq!(g.tag(), "g");
        assert_eq!(
            g.get_transform().to_svg_transform(),
            "matrix(1.0,0.0,0.0,1.0,0.5,0.5)"
        );
        assert_eq!(g.children().len(), 54);
        assert!(g.children().iter().all(|e: &Element| e.tag() == "rect"));
        let text = generate_scramble_svg(PuzzleType::Three, "").unwrap();
        assert!(text.starts_with("<svg "), "{text}");
        assert!(text.ends_with("\n</svg>"), "{text}");
        assert!(text.contains("transform=\"matrix(1.0,0.0,0.0,1.0,0.5,0.5)\""));
    }

    #[test]
    fn cube_default_scheme_and_face_names() {
        let java = expected(&[
            ("B", "#0000ff"),
            ("D", "#ffff00"),
            ("F", "#00ff00"),
            ("L", "#ff8000"),
            ("R", "#ff0000"),
            ("U", "#ffffff"),
        ]);
        for puzzle in CUBES {
            assert_eq!(hex(&default_color_scheme(puzzle)), java, "{puzzle:?}");
            assert_eq!(
                face_names(puzzle),
                ["B", "D", "F", "L", "R", "U"],
                "{puzzle:?}"
            );
        }
    }

    #[test]
    fn partial_scheme_overrides_u_only() {
        let colors: ColorScheme = [("U".to_string(), Color::from_hex("#ff00ff").unwrap())].into();
        let svg = generate_scramble_svg_with(PuzzleType::Three, "R U F", &colors).unwrap();
        assert_eq!(count(&svg, "fill=\"#ff00ff\""), 9, "{svg}");
        assert_eq!(count(&svg, "fill=\"#ffffff\""), 0, "{svg}");
        for default in ["#0000ff", "#ffff00", "#00ff00", "#ff8000", "#ff0000"] {
            assert_eq!(count(&svg, &format!("fill=\"{default}\"")), 9, "{default}");
        }
    }

    #[test]
    fn parse_color_scheme_examples() {
        let three = PuzzleType::Three;
        let defaults = hex(&default_color_scheme(three));
        let parsed = parse_color_scheme(three, "00f,ff0,0f0,ff8000,f00,fff").unwrap();
        assert_eq!(hex(&parsed), defaults);
        assert_eq!(hex(&parse_color_scheme(three, "").unwrap()), defaults);
        // "f80" is #ff8800, not the default orange #ff8000.
        let orange = parse_color_scheme(three, "00f,ff0,0f0,f80,f00,fff").unwrap();
        assert_eq!(orange["L"].to_hex(), "#ff8800");
        assert_eq!(
            parse_color_scheme(three, "00f,ff0,0f0,f80,f00"),
            Err(ColorSchemeError::WrongCount {
                expected: 6,
                got: 5
            })
        );
        assert_eq!(
            parse_color_scheme(three, "zzzzzz,ff0,0f0,f80,f00,fff"),
            Err(ColorSchemeError::InvalidColor("zzzzzz".to_string()))
        );
        assert_eq!(
            parse_color_scheme(three, "bdflru"),
            Err(ColorSchemeError::InvalidColor("b".to_string()))
        );
        let custom = parse_color_scheme(three, "111,222,333,444,555,ff00ff").unwrap();
        assert_eq!(custom["B"].to_hex(), "#111111");
        assert_eq!(custom["U"].to_hex(), "#ff00ff");
    }

    #[test]
    fn invalid_cube_moves_are_errors() {
        for (puzzle, scramble) in [
            (PuzzleType::Two, "R x"),
            (PuzzleType::Two, "R y"),
            (PuzzleType::Two, "R z"),
            (PuzzleType::Three, "R3"),
            // Java's splitAlgorithm: a leading separator is an empty move, and
            // only ASCII whitespace separates moves.
            (PuzzleType::Three, " R"),
            (PuzzleType::Three, "R\u{A0}U"),
            (PuzzleType::Clock, " UR1+"),
            (PuzzleType::Mega, "\nR++ D--"),
        ] {
            assert_eq!(
                generate_scramble_svg(puzzle, scramble),
                Err(DrawError::InvalidScramble(scramble.to_string())),
                "{puzzle:?} {scramble}"
            );
        }
        let drawn = generate_scramble_svg(PuzzleType::Three, "R x").unwrap();
        assert_eq!(count(&drawn, "<rect "), 54);
    }

    #[test]
    fn unmodelled_puzzles_are_unsupported() {
        for puzzle in [PuzzleType::Pyra, PuzzleType::Skewb, PuzzleType::Sq1] {
            assert_eq!(
                generate_scramble_svg(puzzle, ""),
                Err(DrawError::Unsupported(puzzle))
            );
        }
    }

    #[test]
    fn clock_default_scheme() {
        assert_eq!(
            hex(&default_color_scheme(PuzzleType::Clock)),
            expected(&[
                ("Back", "#ccddee"),
                ("BackClock", "#113366"),
                ("BackHand", "#ccddee"),
                ("BackHandBorder", "#ccddee"),
                ("BackPin", "#446699"),
                ("BackTopClock", "#cc6600"),
                ("Front", "#113366"),
                ("FrontClock", "#ccddee"),
                ("FrontHand", "#113366"),
                ("FrontHandBorder", "#113366"),
                ("FrontPin", "#88aacc"),
                ("FrontTopClock", "#ffcc44"),
            ])
        );
    }

    #[test]
    fn invalid_clock_tokens_are_errors() {
        for scramble in ["UR7+", "x"] {
            assert_eq!(
                generate_scramble_svg(PuzzleType::Clock, scramble),
                Err(DrawError::InvalidScramble(scramble.to_string())),
                "{scramble}"
            );
        }
        let drawn = generate_scramble_svg(PuzzleType::Clock, "y2").unwrap();
        assert!(drawn.contains("<ellipse "), "{drawn}");
    }

    #[test]
    fn megaminx_labels_u_and_f() {
        let svg = MegaminxPuzzle::new().draw_scramble("", None).unwrap();
        let [g] = svg.children() else {
            panic!("one child expected");
        };
        let paths = g.children().iter().filter(|e| e.tag() == "path").count();
        let texts: Vec<&Element> = g.children().iter().filter(|e| e.tag() == "text").collect();
        assert_eq!(paths, 132);
        let mut labels: Vec<&str> = texts.iter().filter_map(|t| t.content()).collect();
        labels.sort_unstable();
        assert_eq!(labels, ["F", "U"]);
        for t in texts {
            assert_eq!(t.attribute("text-anchor"), Some("middle"));
            assert!(t.attribute("dy").is_some_and(|dy| dy.ends_with("px")));
            assert_eq!(t.style("font-family"), Some("sans-serif"));
        }
    }

    #[test]
    fn megaminx_default_scheme() {
        assert_eq!(
            hex(&default_color_scheme(PuzzleType::Mega)),
            expected(&[
                ("B", "#71e600"),
                ("BL", "#ffcc00"),
                ("BR", "#0000b3"),
                ("D", "#999999"),
                ("DBL", "#ff8433"),
                ("DBR", "#ff99ff"),
                ("DL", "#88ddff"),
                ("DR", "#ffffb3"),
                ("F", "#006600"),
                ("L", "#8a1aff"),
                ("R", "#dd0000"),
                ("U", "#ffffff"),
            ])
        );
    }

    #[test]
    fn invalid_megaminx_tokens_are_errors() {
        for scramble in ["R+++", "U3"] {
            assert_eq!(
                generate_scramble_svg(PuzzleType::Mega, scramble),
                Err(DrawError::InvalidScramble(scramble.to_string())),
                "{scramble}"
            );
        }
        for scramble in ["D--", "U'"] {
            assert!(
                generate_scramble_svg(PuzzleType::Mega, scramble).is_ok(),
                "{scramble}"
            );
        }
    }
}
