//! Clock: scramble generation (WCA random-move format) and the puzzle model
//! that draws it. Port of Java's `ClockPuzzle`.

use std::collections::HashMap;
use std::f64::consts::FRAC_PI_2;
use std::hash::{Hash, Hasher};

use tnoodle_random::JavaRandom;
use tnoodle_svglite::{Color, Dimension, Element, Path, Svg, Transform};

use crate::puzzle::{ColorScheme, Puzzle, PuzzleState, PuzzleStateAndGenerator};

/// One turn such as `UR3+` or `ALL2-`, as Java writes it: `0+` for no turn.
fn pin_move(name: &str, rng: &mut JavaRandom) -> String {
    let turn = i32::try_from(rng.next_index(12)).expect("below 12") - 5;
    let direction = if turn >= 0 { '+' } else { '-' };
    format!("{name}{}{direction}", turn.abs())
}

/// Generate a WCA-standard Clock scramble.
///
/// Format: 9 pin-configuration turns on the front, `y2`, then 5 on the back.
/// Each turn is `0+`..`6+` or `1-`..`5-`.
pub fn generate_scramble(rng: &mut JavaRandom) -> String {
    let mut parts: Vec<String> = Vec::new();

    // Front side: 4 corner pins + 4 side pins + ALL, then the back side's 4 side
    // pins + ALL, each with a random turn from -5 to +6 (Java `nextInt(12) - 5`).
    for name in TURNS {
        parts.push(pin_move(name, rng));
    }
    parts.push("y2".to_string());
    for name in &TURNS[4..] {
        parts.push(pin_move(name, rng));
    }
    parts.join(" ")
}

// ---------------------------------------------------------------------------
// Model
// ---------------------------------------------------------------------------

const TURNS: [&str; 9] = ["UR", "DR", "DL", "UL", "U", "R", "D", "L", "ALL"];

/// How each turn moves the 18 clocks: front clocks forward, back clocks back.
const MOVES: [[i32; 18]; 9] = [
    [0, 1, 1, 0, 1, 1, 0, 0, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0], // UR
    [0, 0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, -1, 0, 0], // DR
    [0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, -1], // DL
    [1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, 0], // UL
    [1, 1, 1, 1, 1, 1, 0, 0, 0, -1, 0, -1, 0, 0, 0, 0, 0, 0], // U
    [0, 1, 1, 0, 1, 1, 0, 1, 1, -1, 0, 0, 0, 0, 0, -1, 0, 0], // R
    [0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, -1, 0, -1], // D
    [1, 1, 0, 1, 1, 0, 1, 1, 0, 0, 0, -1, 0, 0, 0, 0, 0, -1], // L
    [1, 1, 1, 1, 1, 1, 1, 1, 1, -1, 0, -1, 0, 0, 0, -1, 0, -1], // ALL
];

const STROKE_WIDTH: i32 = 2;
const FACE_STROKE_WIDTH: i32 = 1;
const RADIUS: i32 = 70;
const CLOCK_RADIUS: i32 = 14;
const CLOCK_OUTER_RADIUS: i32 = 21;
const POINT_RADIUS: i32 = (CLOCK_RADIUS + CLOCK_OUTER_RADIUS) / 2;
const TICK_MARK_RADIUS: i32 = 1;
const TOP_TICK_MARK_RADIUS: i32 = 2;
const ARROW_HEIGHT: i32 = 10;
const ARROW_RADIUS: i32 = 2;
const PIN_RADIUS: i32 = 4;
const GAP: i32 = 5;

fn arrow_angle() -> f64 {
    FRAC_PI_2 - (f64::from(ARROW_RADIUS) / f64::from(ARROW_HEIGHT)).acos()
}

fn color(colors: &ColorScheme, name: &str) -> Option<Color> {
    colors.get(name).copied()
}

/// The 18 clock positions (front then back) and which side faces the
/// viewer. Port of `ClockPuzzle.ClockState`; like Java's, equality looks at
/// the positions only.
#[derive(Debug, Clone)]
pub struct ClockState {
    posit: [i32; 18],
    right_side_up: bool,
}

impl PartialEq for ClockState {
    fn eq(&self, other: &Self) -> bool {
        self.posit == other.posit
    }
}

impl Eq for ClockState {}

impl Hash for ClockState {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.posit.hash(state);
    }
}

impl ClockState {
    /// Every clock at twelve, front side up.
    #[must_use]
    pub fn solved() -> Self {
        Self {
            posit: [0; 18],
            right_side_up: true,
        }
    }

    /// Port of `drawBackground`.
    fn draw_background(&self, g: &mut Svg, colors: &ColorScheme) {
        let sides = if self.right_side_up {
            ["Front", "Back"]
        } else {
            ["Back", "Front"]
        };
        let corners = [-2 * CLOCK_OUTER_RADIUS, 2 * CLOCK_OUTER_RADIUS];
        for (s, side) in (0..).zip(sides) {
            let t = Transform::get_translate_instance(
                f64::from((s * 2 + 1) * (RADIUS + GAP)),
                f64::from(RADIUS + GAP),
            );

            for cx in corners {
                for cy in corners {
                    let mut c = Element::circle(
                        f64::from(cx),
                        f64::from(cy),
                        f64::from(CLOCK_OUTER_RADIUS),
                    );
                    c.set_transform(&t);
                    c.set_stroke(Some(Color::BLACK));
                    g.append_child(c);
                }
            }

            let mut outer = Element::circle(0.0, 0.0, f64::from(RADIUS));
            outer.set_transform(&t);
            outer.set_stroke(Some(Color::BLACK));
            outer.set_fill(color(colors, side));
            g.append_child(outer);

            for cx in corners {
                for cy in corners {
                    // Java's float `clockOuterRadius - STROKE_WIDTH/2f`, which
                    // keeps the thick outer border unclobbered.
                    let inner = f64::from(CLOCK_OUTER_RADIUS) - f64::from(STROKE_WIDTH) / 2.0;
                    let mut c = Element::circle(f64::from(cx), f64::from(cy), inner);
                    c.set_transform(&t);
                    c.set_fill(color(colors, side));
                    g.append_child(c);
                }
            }

            for i in -1..=1 {
                for j in -1..=1 {
                    let mut t_copy = t;
                    t_copy.translate(
                        f64::from(2 * i * CLOCK_OUTER_RADIUS),
                        f64::from(2 * j * CLOCK_OUTER_RADIUS),
                    );

                    let mut face = Element::circle(0.0, 0.0, f64::from(CLOCK_RADIUS));
                    face.set_stroke_style(FACE_STROKE_WIDTH, 10, "round");
                    face.set_stroke(Some(Color::BLACK));
                    face.set_fill(color(colors, &format!("{side}Clock")));
                    face.set_transform(&t_copy);
                    g.append_child(face);

                    for k in 0..12 {
                        let r = if k == 0 {
                            TOP_TICK_MARK_RADIUS
                        } else {
                            TICK_MARK_RADIUS
                        };
                        let mut tick = Element::circle(0.0, f64::from(-POINT_RADIUS), f64::from(r));
                        let top = if k == 0 { "Top" } else { "" };
                        tick.set_fill(color(colors, &format!("{side}{top}Clock")));
                        tick.rotate(f64::from(30 * k).to_radians());
                        tick.transform(&t_copy);
                        g.append_child(tick);
                    }
                }
            }
        }
    }

    /// Port of `drawClock`.
    fn draw_clock(&self, g: &mut Svg, clock: usize, position: i32, colors: &ColorScheme) {
        let mut t = Transform::IDENTITY;
        t.rotate(f64::from(position * 30).to_radians());
        let side = if (clock < 9) ^ self.right_side_up {
            "Back"
        } else {
            "Front"
        };
        let clock = if clock < 9 {
            t.translate(f64::from(RADIUS + GAP), f64::from(RADIUS + GAP));
            clock
        } else {
            t.translate(f64::from(3 * (RADIUS + GAP)), f64::from(RADIUS + GAP));
            clock - 9
        };
        let clock = i32::try_from(clock).expect("below 9");
        t.translate(
            f64::from(2 * ((clock % 3) - 1) * CLOCK_OUTER_RADIUS),
            f64::from(2 * ((clock / 3) - 1) * CLOCK_OUTER_RADIUS),
        );

        let (r, angle) = (f64::from(ARROW_RADIUS), arrow_angle());
        let mut path = Path::new();
        path.move_to(0.0, 0.0);
        path.line_to(r * angle.cos(), -r * angle.sin());
        path.line_to(0.0, f64::from(-ARROW_HEIGHT));
        path.line_to(-r * angle.cos(), -r * angle.sin());
        path.close_path();
        let mut arrow = Element::path(path);
        arrow.set_stroke(color(colors, &format!("{side}HandBorder")));
        arrow.set_transform(&t);
        g.append_child(arrow.clone());

        let mut hand_base = Element::circle(0.0, 0.0, r);
        hand_base.set_stroke(color(colors, &format!("{side}HandBorder")));
        hand_base.set_transform(&t);
        g.append_child(hand_base.clone());

        // Java copies both, then fills them and drops the stroke.
        arrow.set_fill(color(colors, &format!("{side}Hand")));
        arrow.set_stroke(None);
        arrow.set_transform(&t);
        g.append_child(arrow);

        hand_base.set_fill(color(colors, &format!("{side}Hand")));
        hand_base.set_stroke(None);
        hand_base.set_transform(&t);
        g.append_child(hand_base);
    }

    /// Port of `drawPins`.
    fn draw_pins(&self, g: &mut Svg, colors: &ColorScheme) {
        let (left, right) = if self.right_side_up {
            ("BackPin", "FrontPin")
        } else {
            ("FrontPin", "BackPin")
        };
        let mut t = Transform::IDENTITY;
        t.translate(f64::from(RADIUS + GAP), f64::from(RADIUS + GAP));
        for pin_color in [left, right] {
            for i in [-1, 1] {
                for j in [-1, 1] {
                    let mut tt = t;
                    tt.translate(
                        f64::from(j * CLOCK_OUTER_RADIUS),
                        f64::from(i * CLOCK_OUTER_RADIUS),
                    );
                    let mut pin = Element::circle(0.0, 0.0, f64::from(PIN_RADIUS));
                    pin.set_transform(&tt);
                    pin.set_fill(color(colors, pin_color));
                    g.append_child(pin);
                }
            }
            t.translate(f64::from(2 * (RADIUS + GAP)), 0.0);
        }
    }
}

impl PuzzleState for ClockState {
    /// Port of `getSuccessorsByName`: every pin turn by 0 to 11 hours, named
    /// `0+`..`6+` and `5-`..`1-`, and `y2`.
    fn successors_by_name(&self) -> HashMap<String, Self> {
        let mut successors = HashMap::new();
        for (turn, name) in TURNS.iter().enumerate() {
            for rot in 0..12 {
                let mut posit = [0; 18];
                for (p, slot) in posit.iter_mut().enumerate() {
                    *slot = (self.posit[p] + rot * MOVES[turn][p] + 12) % 12;
                }
                let suffix = if rot < 7 {
                    format!("{rot}+")
                } else {
                    format!("{}-", 12 - rot)
                };
                successors.insert(
                    format!("{name}{suffix}"),
                    Self {
                        posit,
                        right_side_up: self.right_side_up,
                    },
                );
            }
        }
        let mut posit = [0; 18];
        posit[9..].copy_from_slice(&self.posit[..9]);
        posit[..9].copy_from_slice(&self.posit[9..]);
        successors.insert(
            "y2".to_string(),
            Self {
                posit,
                right_side_up: !self.right_side_up,
            },
        );
        successors
    }

    /// Port of `ClockState.drawScramble`.
    fn draw_scramble(&self, colors: &ColorScheme) -> Svg {
        let mut svg = Svg::new(ClockPuzzle.preferred_size());
        svg.set_stroke_style(STROKE_WIDTH, 10, "round");
        self.draw_background(&mut svg, colors);
        for (clock, &position) in self.posit.iter().enumerate() {
            self.draw_clock(&mut svg, clock, position, colors);
        }
        self.draw_pins(&mut svg, colors);
        svg
    }
}

/// Port of `ClockPuzzle`.
#[derive(Debug, Clone, Copy, Default)]
pub struct ClockPuzzle;

impl Puzzle for ClockPuzzle {
    type State = ClockState;

    fn short_name(&self) -> &'static str {
        "clock"
    }

    fn long_name(&self) -> &'static str {
        "Clock"
    }

    /// Port of `ClockPuzzle.getDefaultColorScheme()`.
    fn default_color_scheme(&self) -> ColorScheme {
        let bright = Color::from_rgba(0x00cc_ddee);
        let dark = Color::from_rgba(0x0011_3366);
        [
            ("Front", dark),
            ("FrontClock", bright),
            ("FrontTopClock", Color::from_rgba(0x00ff_cc44)),
            ("FrontHand", dark),
            ("FrontHandBorder", dark),
            ("FrontPin", Color::from_rgba(0x0088_aacc)),
            ("Back", bright),
            ("BackClock", dark),
            ("BackTopClock", Color::from_rgba(0x00cc_6600)),
            ("BackHand", bright),
            ("BackHandBorder", bright),
            ("BackPin", Color::from_rgba(0x0044_6699)),
        ]
        .into_iter()
        .map(|(name, c)| (name.to_string(), c))
        .collect()
    }

    fn preferred_size(&self) -> Dimension {
        Dimension::new(4 * (RADIUS + GAP), 2 * (RADIUS + GAP))
    }

    fn solved_state(&self) -> ClockState {
        ClockState::solved()
    }

    fn random_move_count(&self) -> i32 {
        19
    }

    /// Port of `ClockPuzzle.generateRandomMoves`.
    fn generate_random_moves(&self, rng: &mut JavaRandom) -> PuzzleStateAndGenerator<ClockState> {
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
    fn generate_clock_scramble() {
        let mut rng = JavaRandom::from_entropy();
        let scramble = generate_scramble(&mut rng);
        assert!(!scramble.is_empty());
        let moves: Vec<&str> = scramble.split_whitespace().collect();
        assert_eq!(moves.len(), 15, "{scramble}");
        assert_eq!(moves[9], "y2");
    }

    #[test]
    fn y2_swaps_sides_and_turns_reach_twelve_hours() {
        let solved = ClockState::solved();
        let turned = solved.apply_algorithm("UR6+ UR6+").unwrap();
        assert_eq!(turned, solved);
        let flipped = solved.apply_algorithm("ALL1+ y2").unwrap();
        assert!(!flipped.right_side_up);
        assert_eq!(flipped.posit[9..], [1; 9]);
        // The back corners turned back an hour; the back edges and centre have no pin link.
        assert_eq!(flipped.posit[..9], [11, 0, 11, 0, 0, 0, 11, 0, 11]);
    }
}
