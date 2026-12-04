# Mirror images: svglite, colour schemes, cube, Megaminx and Clock drawings

**Approved**: 2026-11-29 - user: "cool let's do it"

> Build this with **tlc-implement**. Every criterion becomes a check with a proof; nothing under
> the open questions is settled while building.

## Problem

tnoodle-rs draws scrambles unlike tnoodle-lib v0.20.0, and cannot draw most events at all.

- `svglite` serializes no Java element the same way: self-closing tags and two-space indents where
  Java writes close tags and tabs, numbers as `2` where Java writes `2.0`, a root `<svg>` with no
  `viewBox`, `version` or `px` sizes, no `0.5` translate wrapper, `Transform::concat` in the opposite
  order to Java's `concatenate`, no `Text` styles, no `setStroke(width, miter, join)`, no `"none"`
  fill or stroke, and `GREEN` as `#008000` where Java's is `#00ff00` (audit of 2026-11-22).
- Cube drawings ignore colour schemes: the renderer hard-codes the cube timer app's palette
  (`cube_svg.rs:32-39`), draws the faces in another order (R U F L D B against Java's L D B R U F),
  and parses scrambles leniently, so a 2x2 scramble containing `x`, `y` or `z` is drawn where Java
  throws `InvalidScrambleException` (the open `svgrot` row of `PARITY.md`, whose wording names only
  `y` and `z`).
- There is no `parse_color_scheme`, `face_names` or default colour scheme for any puzzle.
- Megaminx and Clock have random-move generators but no state model, so `generate_scramble_svg`
  returns `""` for both.
- The cross-check compares only sticker colours by position for cubes, so none of the above shows up
  as a failure.

Who pays: anyone who renders tnoodle scrambles with the crates (the cube timer app, competition tools
that print scramble sheets), and anyone proving the port correct.

When this ships, a caller drawing a cube, Megaminx or Clock scramble gets tnoodle's drawing for that
scramble and colour scheme, and the cross-check fails on any drawing difference not in `PARITY.md`.

## Shape

This reuses `CubeState` (the cube model that already applies scrambles and rejects 2x2 rotations),
the Megaminx and Clock generators, `svglite`, `PARITY.md` and the Java cross-check, instead of the
separate lenient renderer in `cube_svg.rs`, which is removed. Every rule that decides a drawing
(which moves are valid, sticker colours, geometry, the colour scheme merge) runs in the library
crates, which `cargo test` and the cross-check reach directly.

1. caller -> `tnoodle_scrambles` drawing API (door 1) - puzzle type, scramble text, optional colour
   scheme
2. `ColorScheme` (door 2) - the caller's entries merged over the puzzle's Java default scheme, as
   `Puzzle.drawScramble` does; `parse_color_scheme` builds one from text
3. puzzle model - `CubeState` (exists), `MegaminxState` (new), `ClockState` (new) - starts solved
   and applies the scramble; an invalid move is `DrawError::InvalidScramble` (door 3); a puzzle with
   no model is `DrawError::Unsupported` (door 3, AD-020)
4. the model's `draw` - lays out Java's geometry and colours as a `svglite` tree (exists, reshaped
   to Java's elements and transform order, door 4)
5. `Puzzle::draw_scramble` (exists) - wraps every child in Java's `translate(0.5, 0.5)` group and
   sets the root's `width`/`height` in `px`, `viewBox` and `version`
6. out: the SVG `String`
7. `tools/java-crosscheck` (exists) - draws the same scrambles and schemes in Java and Rust, parses
   both SVGs and compares them as AD-018 defines, honouring `PARITY.md`

```mermaid
flowchart LR
    C[caller] -->|1. type, scramble, scheme| API["drawing API (door 1)"]
    API -->|2. merged scheme| CS["ColorScheme (door 2)"]
    CS -->|3. solved state + moves| M["CubeState (exists), MegaminxState (new), ClockState (new)"]
    M -->|3. DrawError (door 3)| C
    M -->|4. svglite tree| SV["svglite (exists, door 4)"]
    SV -->|5. wrapped root| P["Puzzle::draw_scramble (exists)"]
    P -->|6. SVG String| C
    X["java-crosscheck (exists)"] -->|7. same scrambles, parsed compare| P
    X -.->|reads| PA["PARITY.md (exists)"]
```

**Changes underneath**

| Front | What changes |
| --- | --- |
| domain | `generate_scramble_svg(PuzzleType, &str) -> String` becomes `-> Result<String, DrawError>` (AD-004, AD-005: the name stays) - the cube timer app calls it in `rust/src/api/simple.rs:46-48`; it moves on the user's go (AD-006) |
| domain | cube drawings change colours from the app palette to Java's defaults (AD-019), face order to Java's L D B R U F, and the root gains `viewBox`, `version` and the `0.5` group - every caller that styles or measures the SVG sees it |
| domain | `cube_svg::render_cube_svg` is removed; its slice math stays as the private `cube_slices` the cube model is built from, and its callers `src/bin/demo-svg.rs` and `examples/crosscheck.rs` move to the drawing API |
| domain | `svglite`: `Color::GREEN` becomes `#00ff00`, `Transform` composes in Java's order, `Color` parses as Java does - no caller outside this repo |
| stored data | nothing stored |
| readers | the cube timer app's scramble image (`SvgPicture.string` at fixed sizes) - outside this plan (AD-006) |

Data: none - drawings are computed per call.

## Surface

None - no HTTP routes. The consumed surface is the public Rust API in Landing doors 1-4; how each
item fails:

- `generate_scramble_svg`, `generate_scramble_svg_with` - `Err(DrawError::InvalidScramble)` for a
  scramble Java rejects, `Err(DrawError::Unsupported)` for Pyraminx, Skewb and Square-1
- `parse_color_scheme` - `Err(ColorSchemeError::WrongCount { expected, got })` or
  `Err(ColorSchemeError::InvalidColor(text))` where Java returns `null` or throws
- `default_color_scheme`, `face_names` - no error path
- `svglite::Color::from_hex` - `Err(InvalidHexColor(text))` where Java throws
  `InvalidHexColorException` or `NumberFormatException`

## Landing

| One-way door | Literal shape | Alternative rejected |
| --- | --- | --- |
| 1. drawing API | `generate_scramble_svg(PuzzleType, &str) -> Result<String, DrawError>`; `generate_scramble_svg_with(PuzzleType, &str, &ColorScheme) -> Result<String, DrawError>`; `default_color_scheme(PuzzleType) -> ColorScheme`; `face_names(PuzzleType) -> Vec<String>`; `parse_color_scheme(PuzzleType, &str) -> Result<ColorScheme, ColorSchemeError>` | keeping `-> String` with `""` on failure - a caller cannot tell an invalid scramble from an undrawable puzzle (AD-004) |
| 2. `ColorScheme` | `pub type ColorScheme = BTreeMap<String, svglite::Color>`, keyed by Java's face names; iteration order is Java's `getFaceNames()` order | `HashMap` - unordered, so `face_names` and `parse_color_scheme` would need a second source of order |
| 3. errors | `pub enum DrawError { InvalidScramble(String), Unsupported(PuzzleType) }`; `pub enum ColorSchemeError { WrongCount { expected: usize, got: usize }, InvalidColor(String) }` | Java's `null` and exceptions (AD-001, AD-004) |
| 4. svglite API | element and transform semantics follow Java: `Transform::concatenate(&mut self, &Transform)` sets `self = other * self` as Java's `concatenate`; `Color` has Java's constants and parses 3- or 6-digit hex with an optional `#` | keeping `concat` as `self * other` - every Java drawing that composes transforms would port with its operands swapped |

- Nothing else in this change is hard to reverse

## Criteria

### S1: svglite writes Java's drawing (P1)

The solved 3x3 drawing is the same drawing as Java's.

**Acceptance Criteria**

1. WHEN the solved 3x3 is drawn with the default scheme THEN the Rust SVG SHALL be the same drawing as Java's `drawScramble("", null)` (AD-018): a root `svg` with `width` and `height` in `px`, `viewBox`, `version="1.1"` and the SVG namespace, holding one `g` with transform `matrix(1,0,0,1,0.5,0.5)` that holds every other element
2. WHEN `Color::from_hex` gets `"#abc"`, `"abc"`, `"aabbcc"` or `"#AABBCC"` THEN it SHALL return the colour Java's `new Color(String)` returns; IF it gets a length other than 3 or 6 after `#`, or a non-hex character THEN it SHALL return `Err(InvalidHexColor)` and not panic
   - `"1234"` → error (Java throws `InvalidHexColorException`); `"zzzzzz"` → error (Java throws `NumberFormatException`); `"#aabbccdd"` → error (Rust accepted it before)
3. The system SHALL make `svglite::Color::GREEN` `#00ff00`, and every colour SHALL serialize as Java's `#rrggbb` lowercase with no alpha

### S2: Cube drawings and colour schemes (P1)

Every cube event draws Java's drawing for a scramble and a colour scheme.

**Acceptance Criteria**

4. WHEN `generate_scramble_svg` draws 20 seeded scrambles for each of seeds `"a"` and `"tnoodle"` for `222`, `333`, `333ni`, `333fm`, `444`, `444fast`, `444ni`, `555`, `555ni`, `666` and `777` THEN each SHALL be the same drawing as Java's `drawScramble(scramble, null)` for that puzzle
   - the empty scramble draws the solved cube; `333ni` and `555ni` scrambles end in wide reorientation moves and still match
5. The system SHALL return from `default_color_scheme` for every cube event B `#0000ff`, D `#ffff00`, F `#00ff00`, L `#ff8000`, R `#ff0000`, U `#ffffff`, and `face_names` SHALL be `["B", "D", "F", "L", "R", "U"]`
6. WHEN `generate_scramble_svg_with` draws a 3x3 scramble with the scheme `{U: #ff00ff}` THEN the U stickers SHALL be `#ff00ff`, every other face its default, and the drawing the same as Java's `drawScramble(scramble, {U: ff00ff})`
7. WHEN `parse_color_scheme(PuzzleType::Three, text)` gets six comma-separated hex colours THEN it SHALL assign them to `face_names` in order; WHEN it gets an empty string THEN it SHALL return the default scheme; IF the count is not 6 THEN `WrongCount { expected: 6, got }`; IF a colour is invalid THEN `InvalidColor(that text)` (AD-002: Java returns `null` or throws)
   - `"00f,ff0,0f0,ff8000,f00,fff"` → the default colours (corrected mid-build from `f80`, which Java reads as `#ff8800`); five colours → `WrongCount { expected: 6, got: 5 }`; `"zzzzzz,..."` → `InvalidColor("zzzzzz")`; `"bdflru"` (one character per face, Java's other branch) → `InvalidColor("b")`
8. IF a cube scramble contains a move Java rejects THEN drawing SHALL return `Err(DrawError::InvalidScramble)` with the scramble text
   - 2x2 `R x`, `R y`, `R z` → error, as Java's `InvalidScrambleException` (the `svgrot` row leaves `PARITY.md`); 3x3 `R3` → error; 3x3 `R x` → drawn as Java draws it
9. IF the puzzle is `pyram`, `skewb` or `sq1` THEN drawing SHALL return `Err(DrawError::Unsupported(type))` (AD-020, listed in `PARITY.md`)

### S3: Clock drawings (P1)

Clock scrambles draw as Java draws them.

**Acceptance Criteria**

10. WHEN 20 seeded Clock scrambles for each of seeds `"a"` and `"tnoodle"`, and the empty scramble, are drawn THEN each SHALL be the same drawing as Java's `ClockPuzzle.drawScramble`
11. The system SHALL return from `default_color_scheme(Clock)` Back `#ccddee`, BackClock `#113366`, BackHand `#ccddee`, BackHandBorder `#ccddee`, BackPin `#446699`, BackTopClock `#cc6600`, Front `#113366`, FrontClock `#ccddee`, FrontHand `#113366`, FrontHandBorder `#113366`, FrontPin `#88aacc`, FrontTopClock `#ffcc44`
12. IF a Clock scramble contains a token Java rejects THEN drawing SHALL return `Err(DrawError::InvalidScramble)`
    - `UR7+` → error; `x` → error; `y2` → drawn as Java draws it

### S4: Megaminx drawings (P1)

Megaminx scrambles draw as Java draws them.

**Acceptance Criteria**

13. WHEN 20 seeded Megaminx scrambles for each of seeds `"a"` and `"tnoodle"`, and the empty scramble, are drawn THEN each SHALL be the same drawing as Java's `MegaminxPuzzle.drawScramble`, its elements compared as a set (AD-018)
    - the U and F face labels are present and placed as Java places them
14. The system SHALL return from `default_color_scheme(Mega)` B `#71e600`, BL `#ffcc00`, BR `#0000b3`, D `#999999`, DBL `#ff8433`, DBR `#ff99ff`, DL `#88ddff`, DR `#ffffb3`, F `#006600`, L `#8a1aff`, R `#dd0000`, U `#ffffff`
15. IF a Megaminx scramble contains a token Java rejects THEN drawing SHALL return `Err(DrawError::InvalidScramble)`
    - `R+++` → error; `U3` → error; `D--` and `U'` → drawn as Java draws them

### S5: The gate holds the drawings (P1)

A drawing difference fails the local gate unless `PARITY.md` lists it.

**Acceptance Criteria**

16. IF one Rust drawing differs from Java's in one attribute value (a sticker colour, or a coordinate by more than 1e-9) and `PARITY.md` does not list it THEN `tools/java-crosscheck/run.sh` SHALL exit non-zero and name the case
17. The system SHALL keep every crate at `0.20.0`, and `CHANGELOG.md` SHALL list each removed or changed public drawing and `svglite` item with the Java member it now mirrors

## Out of scope

| Excluded | Why |
| --- | --- |
| Pyraminx, Skewb and Square-1 models and drawings | deferred by the user (AD-011) |
| FTO model and drawing | its own later plan (AD-011) |
| `getPreferredSize(maxW, maxH)`, `PuzzleImageInfo`, long names, ScrambleCacher listener/stop/counts | the small-API-gaps plan (AD-011) |
| Moving the cube timer app to the new drawing API | separate repo; moves only on the user's go (AD-006) |
| CI workflows | cost; `tools/check.sh` instead (AD-007) |

## Assumptions

| Assumption | Chosen default | Rationale | Confirmed? |
| --- | --- | --- | --- |
| How exact a drawing must match | the same drawing, as AD-018 defines it | asked - user: "Same drawing (Recommended)" | y |
| Where the app's palette lives | the app passes it as a colour scheme; the library ships Java's defaults only | asked - user: "App passes it (Recommended)" (AD-019) | y |
| Drawing an unmodelled puzzle | `DrawError::Unsupported` | asked - user: "Typed error (Recommended)" (AD-020) | y |
| Proof pass length | about 30 minutes; the 2,000-per-event judge is not repeated | asked - user: "~30 min (Recommended)" (AD-021) | y |
| Number text in the SVG | Rust prints numbers as Java's `Double.toString` does where it is the shortest form (`2.0`, `0.5`) and otherwise its own shortest form | AD-018 compares values, so the text only has to read like Java's; a full Java 17 `Double.toString` port would cost about 300 lines for no compared difference | n |
| Seeds for drawing cases | `"a"` and `"tnoodle"`, 20 scrambles each | plan 1 already proved the scrambles; two seeds cover the drawing code within the AD-021 budget | n |
| `getPreferredSize` | each drawn puzzle reports Java's `getPreferredSize()`; the `(maxW, maxH)` variant stays in the API-gaps plan | it sets the root `width`/`height` that criterion 1 compares | n |

**Open questions:** none - all resolved or logged above.

## Differences from the source

| Source shows | Product shows | Confirmed |
| --- | --- | --- |
| Java's SVG text: HashMap attribute order, Java 17 `Double.toString`, Megaminx elements in identity-hash order | the same drawing with Rust's attribute order and number text, Megaminx in a fixed order | y - AD-018 |
| Java draws a Pyraminx, Skewb or Square-1 scramble | `DrawError::Unsupported` until their plans land | y - AD-020 |
| Java's `parseColorScheme` returns `null` or throws `NumberFormatException` | `ColorSchemeError` | y - AD-002 |

## Sources

- Drawing-gap audit of tnoodle-lib v0.20.0 against tnoodle-rs `86e520b`, 2026-11-22 - binding - the divergences this plan closes
- tnoodle-lib tag `v0.20.0` (commit `b7f9bfe`), https://github.com/thewca/tnoodle-lib - binding - the reference behaviour
- `.specs/STATE.md` AD-001 to AD-017 - binding
