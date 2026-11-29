# Changelog

## 0.20.0

Mirrors [tnoodle-lib](https://github.com/thewca/tnoodle-lib) `v0.20.0`: a seed gives the same
scrambles as tnoodle, and the 3x3 solver returns tnoodle's exact text. `PARITY.md` lists every
intentional difference.

### Added

- `tnoodle-random`: `JavaRandom`, Sun's `SHA1PRNG` with the `java.util.Random` methods
  (`SecureRandom.getInstance("SHA1PRNG", "SUN")`).
- `tnoodle_scrambles::generate_scrambles` (`Puzzle.generateScrambles(int)`),
  `generate_seeded_scramble` (`Puzzle.generateSeededScramble(String)`),
  `generate_seeded_scrambles` (`Puzzle.generateSeededScrambles(String, int)`),
  `generate_wca_scramble` (`Puzzle.generateWcaScramble(Random)`), `generate_scramble_with`,
  `ScrambleOptions` and `SearchBudget`.
- `tnoodle_min2phase::search::SearchWca` (`SearchWCA`), `Verbose` (the `verbose` flags),
  `SearchError` (`"Error 1"` to `"Error 9"`), `SearchBudget`, and `Search::next`,
  `Search::number_of_probes`, `Search::length` (`next`, `numberOfProbes`, `length`).
- `tnoodle_min2phase::tools::random_last_layer`, `random_last_slot`, `random_zb_last_layer`,
  `random_corner_of_last_layer`, `random_edge_of_last_layer`, `random_cross_solved`,
  `random_edge_solved`, `random_corner_solved`, `super_flip`, `from_scramble_moves`
  (the `Tools` methods of the same names) and `InvalidMove`.
- `tnoodle_scrambles::puzzle::choose` (`Puzzle.choose`) and
  `PuzzleState::scramble_successor_names`.
- `tnoodle_scrambles::generate_scramble_svg_with` (`Puzzle.drawScramble(String, Map)`),
  `default_color_scheme` (`Puzzle.getDefaultColorScheme()`), `face_names`
  (`Puzzle.getFaceNames()`), `parse_color_scheme` (`Puzzle.parseColorScheme(String)`), the
  `ColorScheme` map, `DrawError` (`InvalidScrambleException`) and `ColorSchemeError` (the `null`
  `parseColorScheme` returns). Pyraminx, Skewb and Square-1 have their default schemes but drawing
  them returns `DrawError::Unsupported` (`PARITY.md`).
- `tnoodle_scrambles::puzzles::clock::ClockPuzzle` and `ClockState` (`ClockPuzzle`), and
  `puzzles::megaminx::MegaminxPuzzle` and `MegaminxState` (`MegaminxPuzzle`): models that apply a
  scramble and draw it.
- `tnoodle_svglite`: `InvalidHexColor` (`InvalidHexColorException`), `Color::from_rgba`,
  `invert_color` and `rgb` (`new Color(int)`, `invertColor`, `getRGB`), `java_double`
  (`Double.toString`), `Svg::set_size` and `get_size` (`setSize`, `getSize`), `Path::translate`
  (`Path.translate`), and `Transform::concatenate`, `rotate_about`, `get_translate_instance`,
  `get_rotate_instance`, `get_rotate_instance_about`, `is_identity`, `set_to_identity` and
  `to_svg_transform` (the `Transform` methods of the same names).

### Changed (breaking)

- `generate_scramble(PuzzleType, &mut impl Rng)` is now `generate_scramble(PuzzleType)`
  (`Puzzle.generateScramble()`); randomness is always a `JavaRandom`.
- `Puzzle::generate_random_moves` and `Puzzle::generate_wca_scramble` take `&mut JavaRandom`
  (`Puzzle.generateRandomMoves(Random)`, `Puzzle.generateWcaScramble(Random)`); random turns are
  chosen like `Puzzle.choose` over the successors in Java's order. `puzzle::choose_from_keys` is
  removed; use `puzzle::choose` (`Puzzle.choose`).
- `ScrambleCacher::new` takes a closure over `&mut JavaRandom` (`ScrambleCacher`).
- Every `puzzles::*::generate_scramble*` function takes `&mut JavaRandom`, among them
  `generate_scramble_ni`, `generate_scramble_fm` and `generate_scramble_555ni`; the 3x3 ones also
  take a `SearchBudget` (`ThreeByThreeCubePuzzle.generateRandomMoves`). When the budget's maximum
  runs out before any solution, they return the state's first solution instead of failing
  (`ThreeByThreeCubePuzzle` throws; see `PARITY.md`).
- `tnoodle_min2phase::search::Search::solution` returns `Result<String, SearchError>` with Java's
  text and takes `Verbose` (`Search.solution`). `SearchResult` and
  `Search::solution_with_restrictions` are removed; use `SearchWca::solution`
  (`SearchWCA.solution`).
- `tnoodle_min2phase::tools::random_cube` returns facelets drawn from a `JavaRandom`
  (`Tools.randomCube(Random)`); `tools::random_state` and `tools::parse_facelets` are removed;
  `tools::from_scramble` returns `Result` (`Tools.fromScramble(String)`).
- `tnoodle_min2phase::coord_cube` is rebuilt as tnoodle configures it (`USE_TWIST_FLIP_PRUN`,
  `USE_COMBP_PRUN` and `USE_CONJ_PRUN` on): `N_COMB` is 140, `CoordTables` gains
  `twist_flip_prun`, `CoordCube::set_with_prun` takes `&mut self` and returns `bool`, and
  `CoordCube` gains `calc_pruning` and `do_move_prun_conj` (`CoordCube`).
- `tnoodle_min2phase::phase2` (`Phase2Tables`, its `prun`, and `PHASE2_TABLES`) is removed: phase 2 uses Java's
  symmetry-reduced tables (`CoordCube`).
- `tnoodle_threephase::search::Search::random_state`, `tools::random_cube` and the piece
  constructors (`new_random`) take `&mut JavaRandom` (`Search.randomState(Random)`); the phase-1 candidate queue
  and the `Center1` symmetry choice follow Java's `PriorityQueue` and `getsym`.
- `tnoodle_sq12phase::full_cube::FullCube::random_cube` takes `&mut JavaRandom`
  (`FullCube.randomCube(Random)`).
- `tnoodle_solvers::{two_by_two, skewb, pyraminx}::random_state` take `&mut JavaRandom`
  (`TwoByTwoSolver`, `SkewbSolver`, `PyraminxSolver` `randomState(Random)`).
- `tnoodle_scrambles::generate_scramble_svg` returns `Result<String, DrawError>` and draws
  tnoodle's drawing with tnoodle's default colours (`Puzzle.drawScramble(String, null)`): faces in
  the order L, D, B, R, U, F, a root with `viewBox`, `version` and `px` sizes, and every element in
  a group translated by half a pixel. It draws Clock and Megaminx, and rejects the moves tnoodle
  rejects, such as `x`, `y` and `z` on a 2x2. `puzzles::cube_svg` and its `render_cube_svg` are
  removed; the cube model draws (`CubePuzzle.CubeState.drawScramble`).
- `Puzzle::default_color_scheme`, `Puzzle::draw_scramble` and `PuzzleState::draw_scramble` take
  and return `ColorScheme`, and `Puzzle::face_names` is new (`Puzzle.getDefaultColorScheme()`,
  `Puzzle.drawScramble`).
- `tnoodle_svglite::Element` is a struct like Java's (`Element`): the enum variants, `Attrs` and the
  builder methods `with_fill`, `with_stroke`, `with_stroke_width`, `with_transform`,
  `with_opacity`, `rect`, `fill`, `stroke`, `stroke_width`, `transform`, `attrs_mut`, `append` and
  `to_svg_string` are removed. Use `rectangle`, `circle`, `ellipse`, `text`, `group`, `path`,
  `set_fill`, `set_stroke`, `set_stroke_style`, `set_style`, `set_attribute`, `transform` (which
  now concatenates), `set_transform`, `append_child` and `to_string` (`Rectangle`, `Circle`,
  `Ellipse`, `Text`, `Group`, `Path`, `setFill`, `setStroke`, `setStyle`, `setAttribute`,
  `transform`, `setTransform`, `appendChild`, `toString`). Elements serialize as Java's: tab
  indents, close tags, `2.0` numbers.
- `tnoodle_svglite::Svg` derefs to its root `Element` and starts with Java's root attributes;
  `Svg::append` and the `size` field are removed; use `append_child` and `get_size` (`Svg`).
- `tnoodle_svglite::Transform::concat` is removed; `concatenate` composes in Java's order.
  `translate` and `rotate` now change the transform in place; the constructors are
  `get_translate_instance` and `get_rotate_instance`. `scale` and `to_svg_matrix` are removed;
  use `to_svg_transform`. `IDENTITY` is unchanged in value (`Transform`).
- `tnoodle_svglite::Path::close` and `to_d_string` are now `close_path` and `get_d`
  (`Path.closePath`, `Path.getD`), and `get_d` writes `2.0` numbers.
- `tnoodle_svglite::Color::GREEN` is `#00ff00` and `ORANGE` is removed (`Color.GREEN`);
  `from_hex` parses three or six digits and returns `InvalidHexColor`, which replaces
  `InvalidHexColorError` (`new Color(String)`); `to_hex` never writes the alpha (`Color.toHex`).
- `tnoodle_scrambles::puzzle::split_algorithm` splits as Java does: a leading separator gives an
  empty first move, and only ASCII whitespace separates moves, so `" R"` or `"R\u{A0}U"` is an
  invalid scramble everywhere a scramble is applied (`AlgorithmBuilder.splitAlgorithm`).
- Every crate is versioned `0.20.0`, after the tnoodle-lib release it mirrors (tnoodle-lib `v0.20.0`).
