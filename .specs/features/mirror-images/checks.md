# Mirror images checks

Build: `cargo build --workspace --all-targets`; `cargo clippy --workspace --all-targets -q`; `cargo fmt --check`
Run rel: `cargo test --release -p tnoodle-svglite -p tnoodle-scrambles --lib`
Run xcheck: `JUDGE_COUNT=0 tools/java-crosscheck/run.sh 1 1`
Plan: `.specs/features/mirror-images/plan.md`

24 checks in 5 slices (C22-C24 from the Verifier) · 4 one-way doors · 0 open, of which 0 block

The proof pass runs `Run rel` and `Run xcheck` once each plus three lone commands, about 30 minutes
in all (AD-021): `JUDGE_COUNT=0` skips plan 1's unseeded judge, which this feature does not touch.

## Checks

### S1 - svglite writes Java's drawing

**C1** - The solved 3x3 drawn with the default scheme is the same drawing as Java's `drawScramble("", null)` (AC 1)
Proof: run xcheck | draw-solved OK

**C2** - The solved 3x3 SVG root is `svg` with `width="130px"`, `height="98px"`, `viewBox="0 0 130 98"`, `version="1.1"` and the SVG namespace, and holds exactly one `g` with transform `matrix(1.0,0.0,0.0,1.0,0.5,0.5)` that holds all 54 `rect` elements (AC 1)
Proof: run rel | puzzles::drawing::tests::solved_three_has_java_root_and_half_pixel_group ... ok

**C3** - `Color::from_hex` gives `#aabbcc` for `"#abc"`, `"abc"`, `"aabbcc"` and `"#AABBCC"`, and `Err(InvalidHexColor)` without panicking for `"1234"`, `"zzzzzz"`, `"#aabbccdd"` and `""` (AC 2)
Proof: run rel | color::tests::from_hex_matches_java ... ok

**C4** - `Color::GREEN` is `#00ff00`; `RED`, `BLUE`, `WHITE`, `BLACK`, `GRAY`, `YELLOW` are Java's; `to_hex` writes lowercase `#rrggbb` with no alpha, also for a colour with alpha 128 (AC 3)
Proof: run rel | color::tests::java_constants_and_hex ... ok

**C5** - `Transform::concatenate(&other)` sets `self = other * self`: translating by (10, 0) then rotating by π/2 maps (0, 0) to (0, 10), and `translate`/`rotate` on a transform compose in Java's order (door 4)
Proof: run rel | transform::tests::concatenate_applies_other_after_self ... ok

**C6** - An element serializes as Java writes it: tab indents, an explicit close tag for every element, numbers as `2.0`, a `style` attribute of `key:value;` pairs, no `transform` when it is within 1e-6 of identity, `none` for an absent fill or stroke, and no trailing newline (AC 1, assumption: number text)
Proof: run rel | element::tests::writes_java_markup ... ok

### S2 - Cube drawings and colour schemes

**C7** - 20 seeded scrambles for each of seeds `"a"` and `"tnoodle"` for `222`, `333`, `333ni`, `333fm`, `444`, `444fast`, `444ni`, `555`, `555ni`, `666`, `777`, and the empty scramble for each, draw the same drawing as Java's `drawScramble(scramble, null)` (AC 4)
Proof: run xcheck | draw-cube OK

**C8** - `default_color_scheme` for every cube event is B `#0000ff`, D `#ffff00`, F `#00ff00`, L `#ff8000`, R `#ff0000`, U `#ffffff`, and `face_names` is `["B", "D", "F", "L", "R", "U"]` (AC 5)
Proof: run rel | puzzles::drawing::tests::cube_default_scheme_and_face_names ... ok

**C9** - `generate_scramble_svg_with` and scheme `{U: #ff00ff}` colour every U sticker `#ff00ff` and every other face its default, and the drawing is Java's `drawScramble(scramble, {U: ff00ff})` (AC 6)
Proof: run rel | puzzles::drawing::tests::partial_scheme_overrides_u_only ... ok
Proof: run xcheck | draw-scheme OK

**C10** - `parse_color_scheme(Three, ..)`: `"00f,ff0,0f0,ff8000,f00,fff"` gives the default colours; `""` gives the default scheme; five colours give `WrongCount { expected: 6, got: 5 }`; `"zzzzzz,ff0,0f0,f80,f00,fff"` gives `InvalidColor("zzzzzz")`; `"bdflru"` gives `InvalidColor("b")` (AC 7)
Proof: run rel | puzzles::drawing::tests::parse_color_scheme_examples ... ok

**C11** - Drawing 2x2 `R x`, `R y`, `R z` and 3x3 `R3` returns `Err(DrawError::InvalidScramble(<the scramble>))`; 3x3 `R x` draws; Java agrees on all five, and `PARITY.md` no longer lists `svgrot` (AC 8)
Proof: run rel | puzzles::drawing::tests::invalid_cube_moves_are_errors ... ok
Proof: run xcheck | draw-error OK
Proof: `! grep -q '`svgrot`' PARITY.md`

**C12** - Drawing `pyram`, `skewb` or `sq1` returns `Err(DrawError::Unsupported(type))`, and `PARITY.md` lists it with AD-020 (AC 9)
Proof: run rel | puzzles::drawing::tests::unmodelled_puzzles_are_unsupported ... ok
Proof: `grep -q 'DrawError::Unsupported.*AD-020' PARITY.md`

### S3 - Clock drawings

**C13** - 20 seeded Clock scrambles for each of seeds `"a"` and `"tnoodle"`, and the empty scramble, draw the same drawing as Java's (AC 10)
Proof: run xcheck | draw-clock OK

**C14** - `default_color_scheme(Clock)` is Back `#ccddee`, BackClock `#113366`, BackHand `#ccddee`, BackHandBorder `#ccddee`, BackPin `#446699`, BackTopClock `#cc6600`, Front `#113366`, FrontClock `#ccddee`, FrontHand `#113366`, FrontHandBorder `#113366`, FrontPin `#88aacc`, FrontTopClock `#ffcc44` (AC 11)
Proof: run rel | puzzles::drawing::tests::clock_default_scheme ... ok

**C15** - Drawing Clock `UR7+` or `x` returns `Err(DrawError::InvalidScramble)`; `y2` draws; Java agrees on all three (AC 12)
Proof: run rel | puzzles::drawing::tests::invalid_clock_tokens_are_errors ... ok
Proof: run xcheck | draw-error OK

### S4 - Megaminx drawings

**C16** - 20 seeded Megaminx scrambles for each of seeds `"a"` and `"tnoodle"`, and the empty scramble, draw the same drawing as Java's, elements compared as a set (AC 13)
Proof: run xcheck | draw-minx OK

**C17** - The solved Megaminx drawing has 132 `path` elements and two `text` elements, `U` and `F`, each with `text-anchor="middle"`, a `dy` in `px` and `font-family:sans-serif` (AC 13)
Proof: run rel | puzzles::drawing::tests::megaminx_labels_u_and_f ... ok

**C18** - `default_color_scheme(Mega)` is B `#71e600`, BL `#ffcc00`, BR `#0000b3`, D `#999999`, DBL `#ff8433`, DBR `#ff99ff`, DL `#88ddff`, DR `#ffffb3`, F `#006600`, L `#8a1aff`, R `#dd0000`, U `#ffffff` (AC 14)
Proof: run rel | puzzles::drawing::tests::megaminx_default_scheme ... ok

**C19** - Drawing Megaminx `R+++` or `U3` returns `Err(DrawError::InvalidScramble)`; `D--` and `U'` draw; Java agrees on all four (AC 15)
Proof: run rel | puzzles::drawing::tests::invalid_megaminx_tokens_are_errors ... ok
Proof: run xcheck | draw-error OK

### S5 - The gate holds the drawings

**C20** - A drawing case whose Rust SVG differs from Java's in one sticker colour, or in one coordinate by 1e-6, fails the cross-check, which exits non-zero and names the case; a coordinate off by 1e-12 does not differ (AC 16)
Proof: `tools/java-crosscheck/selftest.sh`

**C21** - Every crate is at `0.20.0`, and `CHANGELOG.md` names every removed or changed public `svglite` and drawing item with its Java counterpart (AC 17)
Proof: `tools/tests/versions_and_changelog.sh`

### Verifier findings

**C22** - A scramble with a leading separator, or with whitespace Java's `\s` does not match, returns `Err(DrawError::InvalidScramble)`: 3x3 `" R"`, `"R\u{A0}U"`, Clock `" UR1+"`, Megaminx `"\nR++ D--"`; Java agrees on these and on `"\nR"`, `"\u{0B}R"`, `"R\u{2003}U"`, `"R\u{85}U"`, `"\tR++"`, and draws `"R \t U \n"` (Verifier finding 1)
Proof: run rel | puzzles::drawing::tests::invalid_cube_moves_are_errors ... ok
Proof: run rel | puzzle::tests::split_algorithm_basic ... ok
Proof: run xcheck | draw-error OK

**C23** - `Color::from_hex` reads the digits Java's `parseInt(s, 16)` reads: fullwidth `"ＡＢＣ"` gives `#aabbcc`, `"１２３"` gives `#112233`, Arabic-Indic `"٠١٢٣٤٥"` gives `#012345`, `"-00001"` gives `#ffffff`; `"+"`, `"-ab"`, supplementary digits and fullwidth `G` are errors (Verifier finding 2)
Proof: run rel | color::tests::from_hex_matches_java ... ok

**C24** - 240 messy algorithms and 60 with rotations, 2x2 to 7x7, draw the same drawing as Java's or are rejected by both (Verifier finding 3)
Proof: run xcheck | draw-cube OK

## Coverage

| Set (size) | Member -> proof | Unproven |
| --- | --- | --- |
| cube events drawn (11) | 222 C7 · 333 C7 C1 · 333ni C7 · 333fm C7 · 444 C7 · 444fast C7 · 444ni C7 · 555 C7 · 555ni C7 · 666 C7 · 777 C7 | - |
| seeds for drawing cases (2) | `"a"` C7 C13 C16 · `"tnoodle"` C7 C13 C16 | - |
| drawn puzzle families (3) | cubes C7 · Clock C13 · Megaminx C16 | - |
| unmodelled puzzles (3) | `pyram` C12 · `skewb` C12 · `sq1` C12 | - |
| `from_hex` examples, AC 2 (8) | `"#abc"` C3 · `"abc"` C3 · `"aabbcc"` C3 · `"#AABBCC"` C3 · `"1234"` C3 · `"zzzzzz"` C3 · `"#aabbccdd"` C3 · `""` C3 | - |
| Java colour constants (7) | RED C4 · GREEN C4 · BLUE C4 · WHITE C4 · BLACK C4 · GRAY C4 · YELLOW C4 | - |
| cube scheme faces (6) | C8, table-driven over all 6 | - |
| Clock scheme keys (12) | C14, table-driven over all 12 | - |
| Megaminx scheme faces (12) | C18, table-driven over all 12 | - |
| `parse_color_scheme` examples, AC 7 (5) | six colours C10 · empty C10 · five colours C10 · invalid hex C10 · one character per face C10 | - |
| invalid-token examples (9) | 2x2 `R x` C11 · 2x2 `R y` C11 · 2x2 `R z` C11 · 3x3 `R3` C11 · Clock `UR7+` C15 · Clock `x` C15 · Megaminx `R+++` C19 · Megaminx `U3` C19 · (drawn) 3x3 `R x` C11, Clock `y2` C15, Megaminx `D--` `U'` C19 | - |
| AD-018 comparison rules (5) | element order C7 · attributes and colours exact C20 · numbers within 1e-9 C20 · root and `0.5` group C1 C2 · Megaminx as a set C16 | - |
| Surface error paths (4) | `InvalidScramble` C11 C15 C19 · `Unsupported` C12 · `ColorSchemeError` C10 · `InvalidHexColor` C3 | - |
| Landing doors (4) | drawing API C7 C8 C9 C10 C12 · `ColorScheme` C8 C9 · errors C10 C11 C12 · svglite API C3 C4 C5 C6 | - |

## Swept

- validation: C3, C10, C11, C15, C19
- failure modes: C11, C12, C15, C19
- idempotency: n/a - drawing is a pure function of the puzzle, scramble and scheme
- authorization: n/a - a library with no callers to tell apart
- concurrency: n/a - drawing shares no state between calls; the cube move tables are `OnceLock`s that plan 1 already proved under concurrent use
- data lifecycle: n/a - nothing is stored
- dependency failure: n/a - drawing calls nothing external; Java runs only in the cross-check
- state transitions: C13, C16 - every Clock and Megaminx move is applied to a model and the result compared with Java's drawing
- observability: n/a - the library has no logging or metrics requirement, as Java

## Handoff

- **Settled mid-build:** none
- **Dispatched:** Verifier (fresh sub-agent) at `51e41a3`, diff `86e520b..51e41a3`, 2026-11-29 - returned FAIL with 4 findings, closed by `3b89edf`; resumed at `3b89edf` to judge C22-C24 - returned PASS
- **Boundary:** none closed yet
- **Abandoned:** none
- **Found mid-build:** C2's size was miscomputed as 146x110 when the checks were written; Java's `getPreferredSize()` for the 3x3 is 130x98, corrected before its test existed. AC 7's example `"00f,ff0,0f0,f80,f00,fff"` does not give the defaults in Java either (`f80` is `#ff8800`, the default L is `#ff8000`); the example is now `ff8000`, and the test also pins `f80` to `#ff8800`. Parsed colours carry Java's alpha 0, so schemes are compared by hex. The first cross-check run failed Megaminx because the set comparison compared the group's children in order; the drawings matched element for element, and the comparator now recurses as a set, with a Megaminx row in the self-test proving it still fails on one wrong colour.
