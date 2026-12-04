//! Megaminx: scramble generation (Pochmann-style random moves) and the
//! puzzle model that draws it. Port of Java's `MegaminxPuzzle`.

use std::collections::HashMap;
use std::f64::consts::PI;

use tnoodle_random::JavaRandom;
use tnoodle_svglite::{Color, Dimension, Element, Path, PathCommand, Svg, java_double};

use crate::puzzle::{ColorScheme, Puzzle, PuzzleError, PuzzleState, PuzzleStateAndGenerator};

/// Number of lines in a Megaminx scramble.
const HEIGHT: usize = 7;
/// Number of R/D moves per line.
const WIDTH: usize = 10;

/// Generate a WCA-standard Megaminx scramble.
///
/// Format: 7 lines of 10 R/D moves each, followed by U or U'.
/// Each R/D turn is randomly `++` or `--`; the U turn matches the last D turn.
pub fn generate_scramble(rng: &mut JavaRandom) -> String {
    let mut lines = Vec::with_capacity(HEIGHT);

    for _ in 0..HEIGHT {
        let mut line_moves = Vec::with_capacity(WIDTH + 1);
        let mut clockwise = true;

        for j in 0..WIDTH {
            let side = if j % 2 == 0 { "R" } else { "D" };
            clockwise = rng.next_index(2) == 0;
            line_moves.push(format!("{side}{}", if clockwise { "++" } else { "--" }));
        }

        // Pochmann style: the final U turn follows the direction of the last D turn.
        line_moves.push(if clockwise { "U" } else { "U'" }.to_string());

        lines.push(line_moves.join(" "));
    }

    lines.join("\n")
}

// ---------------------------------------------------------------------------
// Model
// ---------------------------------------------------------------------------

/// Faces in Java's `Face` enum order.
const FACE_NAMES: [&str; 12] = [
    "U", "BL", "BR", "R", "F", "L", "D", "DR", "DBR", "B", "DBL", "DL",
];
const U: usize = 0;
const BL: usize = 1;
const BR: usize = 2;
const R: usize = 3;
const F: usize = 4;
const L: usize = 5;
const D: usize = 6;
const DR: usize = 7;
const DBR: usize = 8;
const B: usize = 9;
const DBL: usize = 10;
const DL: usize = 11;

/// Ten stickers around each face, then its centre.
type Image = [[u8; 11]; 12];

const GAP: i32 = 2;
const MINX_RAD: i32 = 30;
const CENTER_INDEX: usize = 10;

/// Port of `turn(image, side, dir)`: `dir` fifths of a turn of one face.
fn turn(image: &mut Image, face: usize, dir: i32) {
    for _ in 0..dir.rem_euclid(5) {
        turn_once(image, face);
    }
}

fn turn_once(image: &mut Image, face: usize) {
    let b = if face >= 6 { 6 } else { 0 };
    let sides = match face % 6 {
        0 => [1, 6, 5, 4, 4, 2, 3, 0, 2, 8],
        1 => [0, 0, 2, 0, 9, 6, 10, 6, 5, 2],
        2 => [0, 2, 3, 2, 8, 4, 9, 4, 1, 4],
        3 => [0, 4, 4, 4, 7, 2, 8, 2, 2, 6],
        4 => [0, 6, 5, 6, 11, 0, 7, 0, 3, 8],
        _ => [0, 8, 1, 8, 10, 8, 11, 8, 4, 0],
    };
    for i in 0..3 {
        let cells: [(usize, usize); 5] =
            std::array::from_fn(|k| ((sides[2 * k] + b) % 12, (sides[2 * k + 1] + i) % 10));
        cycle(image, cells);
    }
    rotate_face(image, face);
}

/// Port of `swap`: the first cell takes the second's sticker, and so on,
/// the last taking the first's.
fn cycle(image: &mut Image, cells: [(usize, usize); 5]) {
    let temp = image[cells[0].0][cells[0].1];
    for k in 0..4 {
        image[cells[k].0][cells[k].1] = image[cells[k + 1].0][cells[k + 1].1];
    }
    image[cells[4].0][cells[4].1] = temp;
}

fn rotate_face(image: &mut Image, f: usize) {
    cycle(image, [0, 8, 6, 4, 2].map(|s| (f, s)));
    cycle(image, [1, 9, 7, 5, 3].map(|s| (f, s)));
}

/// Port of `bigTurn(image, side, dir)`: the Pochmann `R` (`DBR`) and `D`
/// turns of everything but the opposite face.
fn big_turn(image: &mut Image, face: usize, dir: i32) {
    for _ in 0..dir.rem_euclid(5) {
        big_turn_once(image, face);
    }
}

fn big_turn_once(image: &mut Image, face: usize) {
    if face == DBR {
        for i in 0..7 {
            cycle(
                image,
                [(0, 1), (4, 3), (11, 1), (10, 1), (1, 1)].map(|(f, s)| (f, (s + i) % 10)),
            );
        }
        swap_centers(image, [0, 4, 11, 10, 1]);
        swap_whole_face(image, [(2, 0), (3, 0), (7, 0), (6, 8), (9, 8)]);
        rotate_face(image, DBR);
    } else {
        debug_assert_eq!(face, D);
        for i in 0..7 {
            cycle(
                image,
                [(1, 9), (2, 1), (3, 3), (4, 5), (5, 7)].map(|(f, s)| (f, (s + i) % 10)),
            );
        }
        swap_centers(image, [1, 2, 3, 4, 5]);
        swap_whole_face(image, [(11, 0), (10, 8), (9, 6), (8, 4), (7, 2)]);
        rotate_face(image, D);
    }
}

fn swap_centers(image: &mut Image, faces: [usize; 5]) {
    cycle(image, faces.map(|f| (f, CENTER_INDEX)));
}

fn swap_whole_face(image: &mut Image, faces: [(usize, usize); 5]) {
    for i in 0..10 {
        cycle(image, faces.map(|(f, s)| (f % 12, (s + i) % 10)));
    }
    swap_centers(image, faces.map(|(f, _)| f));
}

/// Face turns `U`, `U2`, `U2'`, `U'`, and so on, as Java's `prettyDir`.
const PRETTY_DIR: [&str; 4] = ["", "2", "2'", "'"];
/// Pochmann turns `R+`, `R++`, `R--`, `R-`, as Java's `prettyPochmannDir`.
const PRETTY_POCHMANN_DIR: [&str; 4] = ["+", "++", "--", "-"];
const POCHMANN_FACES: [(&str, usize); 2] = [("R", DBR), ("D", D)];

/// The Megaminx image. Port of `MegaminxPuzzle.MegaminxState`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MegaminxState {
    image: Image,
}

impl MegaminxState {
    #[must_use]
    pub fn solved() -> Self {
        Self {
            image: std::array::from_fn(|f| [f as u8; 11]),
        }
    }
}

impl PuzzleState for MegaminxState {
    /// Port of `getSuccessorsByName`: four turns of each face, then the
    /// Pochmann `R` and `D` turns.
    fn successors_by_name(&self) -> HashMap<String, Self> {
        let mut successors = HashMap::new();
        for (face, name) in FACE_NAMES.iter().enumerate() {
            for (dir, pretty) in (1..).zip(PRETTY_DIR) {
                let mut image = self.image;
                turn(&mut image, face, dir);
                successors.insert(format!("{name}{pretty}"), Self { image });
            }
        }
        for (name, face) in POCHMANN_FACES {
            for (dir, pretty) in (1..).zip(PRETTY_POCHMANN_DIR) {
                let mut image = self.image;
                big_turn(&mut image, face, dir);
                successors.insert(format!("{name}{pretty}"), Self { image });
            }
        }
        successors
    }

    /// The one successor named `mv`, without building the other 55.
    fn apply(&self, mv: &str) -> Result<Self, PuzzleError> {
        let mut image = self.image;
        for (face, name) in FACE_NAMES.iter().enumerate() {
            if let Some(dir) = mv
                .strip_prefix(name)
                .and_then(|rest| PRETTY_DIR.iter().position(|&p| p == rest))
            {
                turn(&mut image, face, dir as i32 + 1);
                return Ok(Self { image });
            }
        }
        for (name, face) in POCHMANN_FACES {
            if let Some(dir) = mv
                .strip_prefix(name)
                .and_then(|rest| PRETTY_POCHMANN_DIR.iter().position(|&p| p == rest))
            {
                big_turn(&mut image, face, dir as i32 + 1);
                return Ok(Self { image });
            }
        }
        Err(PuzzleError::InvalidMove(format!("Unrecognized turn {mv}")))
    }

    /// Port of `MegaminxState.drawScramble` (`drawMinx`): faces in `Face`
    /// order where Java takes a `HashMap`'s, which AD-018 leaves free.
    fn draw_scramble(&self, colors: &ColorScheme) -> Svg {
        let mut svg = Svg::new(MegaminxPuzzle::new().preferred_size());
        let layout = Layout::new();
        for (face, pentagon) in layout.face_boundaries().into_iter().enumerate() {
            let rotate_counter_clockwise = match face {
                U => 0,
                1..=5 => 1,
                _ => 2,
            };
            let label = (face == U || face == F).then_some(FACE_NAMES[face]);
            draw_pentagon(
                &mut svg,
                &pentagon,
                &self.image[face],
                rotate_counter_clockwise,
                label,
                colors,
            );
        }
        svg
    }
}

/// Port of `pentagon(pointup, minxRad)`, which closes the path twice.
fn pentagon(point_up: bool) -> Path {
    let mut angs = [1.3, 1.7, 0.1, 0.5, 0.9];
    for a in &mut angs {
        if point_up {
            *a -= 0.2;
        }
        *a *= PI;
    }
    let rad = f64::from(MINX_RAD);
    let x = angs.map(|a| rad * a.cos());
    let y = angs.map(|a| rad * a.sin());
    let mut p = Path::new();
    p.move_to(x[0], y[0]);
    for ch in 1..5 {
        p.line_to(x[ch], y[ch]);
    }
    p.line_to(x[0], y[0]);
    p.close_path();
    p
}

fn det(a: f64, b: f64, c: f64, d: f64) -> f64 {
    a * d - b * c
}

/// Port of `getLineIntersection`.
#[allow(clippy::too_many_arguments, reason = "Java's signature")]
fn line_intersection(
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
    x3: f64,
    y3: f64,
    x4: f64,
    y4: f64,
) -> (f64, f64) {
    let denominator = det(x1 - x2, y1 - y2, x3 - x4, y3 - y4);
    (
        det(det(x1, y1, x2, y2), x1 - x2, det(x3, y3, x4, y4), x3 - x4) / denominator,
        det(det(x1, y1, x2, y2), y1 - y2, det(x3, y3, x4, y4), y3 - y4) / denominator,
    )
}

/// The instance fields `MegaminxPuzzle` lays its net out with.
struct Layout {
    x: f64,
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    left_center_x: f64,
    left_center_y: f64,
    shift: f64,
}

impl Layout {
    #[allow(clippy::many_single_char_names, reason = "Java's field names")]
    fn new() -> Self {
        let (gap, rad) = (f64::from(GAP), f64::from(MINX_RAD));
        let x = rad * (2.0 * (1.0 - (0.6 * PI).cos())).sqrt();
        let a = rad * (0.1 * PI).cos();
        let b = x * (0.1 * PI).cos();
        let c = x * (0.3 * PI).cos();
        let d = x * (0.1 * PI).sin();
        let e = x * (0.3 * PI).sin();
        let left_center_x = gap + a + b + d / 2.0;
        let left_center_y = gap + x + rad - d;
        let f = (0.1 * PI).cos();
        let gg = (0.2 * PI).cos();
        let magic_shift_number = d * 0.6 + rad * (f + gg);
        Self {
            x,
            a,
            b,
            c,
            d,
            e,
            left_center_x,
            left_center_y,
            shift: left_center_x + magic_shift_number,
        }
    }

    /// Port of `getFaceBoundaries()`, indexed by face.
    fn face_boundaries(&self) -> [Path; 12] {
        let Self {
            x,
            a,
            b,
            c,
            d,
            e,
            left_center_x: lx,
            left_center_y: ly,
            shift,
        } = *self;
        let (gap, rad) = (f64::from(GAP), f64::from(MINX_RAD));
        let place = |px: f64, py: f64, up: bool| {
            let mut p = pentagon(up);
            p.translate(px, py);
            p
        };
        let mut faces: [Path; 12] = Default::default();
        faces[U] = place(lx, ly, true);
        faces[BL] = place(lx - c, ly - e, false);
        faces[BR] = place(lx + c, ly - e, false);
        faces[R] = place(lx + b, ly + d, false);
        faces[F] = place(lx, ly + x, false);
        faces[L] = place(lx - b, ly + d, false);
        faces[D] = place(shift + gap + a + b, gap + x + rad, false);
        faces[DR] = place(shift + gap + a + b - c, gap + x + e + rad, true);
        faces[DBR] = place(shift + gap + a, gap + x - d + rad, true);
        faces[B] = place(shift + gap + a + b, gap + rad, true);
        faces[DBL] = place(shift + gap + a + 2.0 * b, gap + x - d + rad, true);
        faces[DL] = place(shift + gap + a + b + c, gap + x + e + rad, true);
        faces
    }
}

/// Port of `drawPentagon`: ten stickers around a centre pentagon, each
/// coloured by the face its sticker belongs to, and the face's label.
#[allow(clippy::many_single_char_names, reason = "Java's names")]
fn draw_pentagon(
    g: &mut Svg,
    p: &Path,
    state: &[u8; 11],
    rotate_counter_clockwise: usize,
    label: Option<&str>,
    colors: &ColorScheme,
) {
    let mut xpoints = [0.0; 5];
    let mut ypoints = [0.0; 5];
    for (ch, command) in p.commands().iter().take(5).enumerate() {
        if let PathCommand::MoveTo(x, y) | PathCommand::LineTo(x, y) = *command {
            xpoints[ch] = x;
            ypoints[ch] = y;
        }
    }

    let mut xs = [0.0; 10];
    let mut ys = [0.0; 10];
    for i in 0..5 {
        xs[i] = 0.4 * xpoints[(i + 1) % 5] + 0.6 * xpoints[i];
        ys[i] = 0.4 * ypoints[(i + 1) % 5] + 0.6 * ypoints[i];
        xs[i + 5] = 0.6 * xpoints[(i + 1) % 5] + 0.4 * xpoints[i];
        ys[i + 5] = 0.6 * ypoints[(i + 1) % 5] + 0.4 * ypoints[i];
    }

    let mut ps: [Path; 11] = Default::default();
    let intpent: [(f64, f64); 5] = std::array::from_fn(|i| {
        let (j, k) = (5 + (3 + i) % 5, 5 + (4 + i) % 5);
        line_intersection(
            xs[i],
            ys[i],
            xs[j],
            ys[j],
            xs[(i + 1) % 5],
            ys[(i + 1) % 5],
            xs[k],
            ys[k],
        )
    });
    for (i, &(x, y)) in intpent.iter().enumerate() {
        if i == 0 {
            ps[10].move_to(x, y);
        } else {
            ps[10].line_to(x, y);
        }
    }
    ps[10].close_path();

    for i in 0..5 {
        let k = 5 + (4 + i) % 5;
        ps[2 * i]
            .move_to(xpoints[i], ypoints[i])
            .line_to(xs[i], ys[i])
            .line_to(intpent[i].0, intpent[i].1)
            .line_to(xs[k], ys[k])
            .close_path();

        ps[2 * i + 1]
            .move_to(xs[i], ys[i])
            .line_to(xs[i + 5], ys[i + 5])
            .line_to(intpent[(i + 1) % 5].0, intpent[(i + 1) % 5].1)
            .line_to(intpent[i].0, intpent[i].1)
            .close_path();
    }

    for (i, path) in ps.into_iter().enumerate() {
        let j = if i < 10 {
            (i + 2 * rotate_counter_clockwise) % 10
        } else {
            i
        };
        let mut sticker = Element::path(path);
        sticker.set_stroke(Some(Color::BLACK));
        sticker.set_fill(colors.get(FACE_NAMES[state[j] as usize]).copied());
        g.append_child(sticker);
    }

    if let Some(label) = label {
        let mut center_x = 0.0;
        let mut center_y = 0.0;
        let mut min_height = f64::MAX;
        // Java's Double.MIN_VALUE, the smallest positive double.
        let mut max_height = f64::from_bits(1);
        for &(x, y) in &intpent {
            center_x += x;
            center_y += y;
            if y < min_height {
                min_height = y;
            }
            if y > max_height {
                max_height = y;
            }
        }
        center_x /= 5.0;
        center_y /= 5.0;
        let mut text = Element::text(label, center_x, center_y);
        text.set_style("font-family", "sans-serif");
        text.set_attribute("text-anchor", "middle");
        // Java's Math.round, floor(x + 0.5), stored in a double: "6.0px".
        let pentagon_height = (max_height - min_height).abs();
        let vertical_shift_px = (pentagon_height * 0.2 + 0.5).floor();
        text.set_attribute("dy", &format!("{}px", java_double(vertical_shift_px)));
        g.append_child(text);
    }
}

/// Port of `MegaminxPuzzle`.
#[derive(Debug, Clone, Copy, Default)]
pub struct MegaminxPuzzle;

impl MegaminxPuzzle {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl Puzzle for MegaminxPuzzle {
    type State = MegaminxState;

    fn short_name(&self) -> &'static str {
        "minx"
    }

    fn long_name(&self) -> &'static str {
        "Megaminx"
    }

    /// Port of `MegaminxPuzzle.getDefaultColorScheme()`.
    fn default_color_scheme(&self) -> ColorScheme {
        [
            ("U", 0x00ff_ffff),
            ("BL", 0x00ff_cc00),
            ("BR", 0x0000_00b3),
            ("R", 0x00dd_0000),
            ("F", 0x0000_6600),
            ("L", 0x008a_1aff),
            ("D", 0x0099_9999),
            ("DR", 0x00ff_ffb3),
            ("DBR", 0x00ff_99ff),
            ("B", 0x0071_e600),
            ("DBL", 0x00ff_8433),
            ("DL", 0x0088_ddff),
        ]
        .into_iter()
        .map(|(face, rgb)| (face.to_string(), Color::from_rgba(rgb)))
        .collect()
    }

    /// Port of `getPreferredSize()`: the unfolded net's width and height,
    /// truncated as Java's `(int)` casts do.
    #[allow(clippy::cast_possible_truncation, reason = "Java's (int) cast")]
    fn preferred_size(&self) -> Dimension {
        let unfold_height = 2.0 + 3.0 * (0.3 * PI).sin() + (0.1 * PI).sin();
        let unfold_width = 4.0 * (0.1 * PI).cos() + 2.0 * (0.3 * PI).cos();
        let rad = f64::from(MINX_RAD);
        Dimension::new(
            (unfold_width * 2.0 * rad + 3.0 * f64::from(GAP)) as i32,
            (unfold_height * rad + 2.0 * f64::from(GAP)) as i32,
        )
    }

    fn solved_state(&self) -> MegaminxState {
        MegaminxState::solved()
    }

    fn random_move_count(&self) -> i32 {
        11 * 7
    }

    /// Port of `MegaminxPuzzle.generateRandomMoves`.
    fn generate_random_moves(
        &self,
        rng: &mut JavaRandom,
    ) -> PuzzleStateAndGenerator<MegaminxState> {
        let generator = generate_scramble(rng);
        let state = self
            .solved_state()
            .apply_algorithm(&generator)
            .expect("generated scramble is valid");
        PuzzleStateAndGenerator { state, generator }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_mega_scramble() {
        let mut rng = JavaRandom::from_entropy();
        let scramble = generate_scramble(&mut rng);
        let line_count = scramble.lines().count();
        assert_eq!(line_count, 7);
        for line in scramble.lines() {
            let move_count = line.split_whitespace().count();
            assert_eq!(move_count, 11); // 10 R/D + 1 U
            let moves: Vec<&str> = line.split_whitespace().collect();
            let expected_u = if moves[9] == "D++" { "U" } else { "U'" };
            assert_eq!(moves[10], expected_u, "{line}");
        }
    }

    #[test]
    fn apply_agrees_with_successors_and_turns_have_order_five() {
        let solved = MegaminxState::solved();
        let scrambled = solved.apply_algorithm("R++ D-- U' BL2 DBR2'").unwrap();
        for (name, next) in scrambled.successors_by_name() {
            assert_eq!(scrambled.apply(&name).unwrap(), next, "{name}");
            let five = std::iter::repeat_n(name.as_str(), 5)
                .collect::<Vec<_>>()
                .join(" ");
            assert_eq!(
                scrambled.apply_algorithm(&five).unwrap(),
                scrambled,
                "{name}"
            );
        }
        assert_eq!(scrambled.successors_by_name().len(), 56);
    }

    #[test]
    fn preferred_size_is_javas() {
        let size = MegaminxPuzzle::new().preferred_size();
        assert_eq!((size.width, size.height), (304, 146));
    }
}
