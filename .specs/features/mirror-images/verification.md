# Mirror images verification

**Verdict**: PASS
Re-judged at `3b89edf`: C22-C24 hold and all four findings are closed. `proofs.md` is still at `51e41a3`, so `check_proofs.py` must be rerun at `3b89edf`.
**Proofs**: `proofs.md` at 51e41a3
**Verifier**: independent sub-agent (author != verifier)

## Checks

| Check | Test | Holds |
| --- | --- | --- |
| C1 | `run xcheck` `draw-solved` (`print_draw_cases` in `crosscheck.rs`, `drawingDiff` in `CrossCheck.java`) | yes - the root's `width`, `height`, `viewBox`, `version`, `xmlns` and the `0.5` group are all compared attributes |
| C2 | `puzzles::drawing::tests::solved_three_has_java_root_and_half_pixel_group` | yes - every root attribute, one `g`, its matrix text and 54 `rect` children asserted by value |
| C3 | `color::tests::from_hex_matches_java` | yes - the four named inputs give `#aabbcc` (and alpha 0, as Java's `new Color(int)`), the four named bad inputs are `Err`; a panic fails the test |
| C4 | `color::tests::java_constants_and_hex` | yes - all seven constants and the alpha-128 case asserted by text |
| C5 | `transform::tests::concatenate_applies_other_after_self` | yes - translate-then-rotate maps (0,0) to (0,10); the swapped order gives (10,0), so the test discriminates |
| C6 | `element::tests::writes_java_markup` | yes - full-string equality on tabs, close tags, `2.0`, style, `none`, the 1e-6 identity cut and no trailing newline |
| C7 | `run xcheck` `draw-cube` (seeded `"a"`/`"tnoodle"` x 20 per cube event, plus the empty scramble, in `print_seeded_cases`/`print_draw_cases`) | yes - full ordered drawing compare against Java; but see the coverage finding: no rotation or numbered-wide move is drawn beyond what seeded scrambles contain |
| C8 | `puzzles::drawing::tests::cube_default_scheme_and_face_names` | yes - table over all 11 cube types, exact hex and face order |
| C9 | `puzzles::drawing::tests::partial_scheme_overrides_u_only`; `run xcheck` `draw-scheme` | yes - 9 `#ff00ff`, 0 `#ffffff`, 9 of each other default, and the three schemed drawings compared with Java's |
| C10 | `puzzles::drawing::tests::parse_color_scheme_examples` | yes - each named input asserted to its exact `Ok` colours or exact error value |
| C11 | `puzzles::drawing::tests::invalid_cube_moves_are_errors`; `run xcheck` `draw-error`; `! grep -q svgrot PARITY.md` | yes - exact `InvalidScramble(<text>)`; Java's verdict compared on all five; 3x3 `R x` drawing compared in full |
| C12 | `puzzles::drawing::tests::unmodelled_puzzles_are_unsupported`; `grep ... AD-020 PARITY.md` | yes |
| C13 | `run xcheck` `draw-clock` | yes - full ordered drawing compare, seeded x 2 seeds x 20 plus the empty scramble |
| C14 | `puzzles::drawing::tests::clock_default_scheme` | yes - all 12 keys by exact hex |
| C15 | `puzzles::drawing::tests::invalid_clock_tokens_are_errors`; `run xcheck` `draw-error` | yes - the unit test only checks `y2` contains `<ellipse ` (loose), but `draw-error` compares the `y2` drawing with Java's in full |
| C16 | `run xcheck` `draw-minx` | yes - multiset match of every element, each sticker's `d` and `fill` unique, so the match is a bijection |
| C17 | `puzzles::drawing::tests::megaminx_labels_u_and_f` | yes for the claim as written; `dy` is only checked to end in `px` - its value and the label positions are held by C16 |
| C18 | `puzzles::drawing::tests::megaminx_default_scheme` | yes - all 12 faces by exact hex |
| C19 | `puzzles::drawing::tests::invalid_megaminx_tokens_are_errors`; `run xcheck` `draw-error` | yes - `D--`/`U'` only `is_ok()` in the unit test (loose), but `draw-error` compares both drawings with Java's |
| C20 | `tools/java-crosscheck/selftest.sh` (`selftest/wrong_drawing.tsv`) | yes - a colour change, a 1e-6 coordinate change and a Megaminx colour change fail and are named; the 1e-12 change passes (3 cases, 2 differ) |
| C21 | `tools/tests/versions_and_changelog.sh` | yes at `3b89edf` - versions exact; each removed `pub` item must now appear as a whole word inside backticks in the `## 0.20.0` section (passes at `3b89edf`). At `51e41a3` it only partly held, because it matched a substring anywhere in the file. It still cannot see a behaviour change behind an unchanged signature, which the plan does not ask it to |
| C22 | `puzzles::drawing::tests::invalid_cube_moves_are_errors` (adds `" R"`, `"R\u{A0}U"`, Clock `" UR1+"`, Megaminx `"\nR++ D--"`); `puzzle::tests::split_algorithm_basic`; `run xcheck` `draw-error` (10 new rows) | yes - exact `InvalidScramble(<text>)` per case; `split_algorithm` asserted token-by-token (leading `""`, NBSP and U+0085 kept inside a token); `draw-error` compares all ten with Java, `"R \t U \n"` drawn in full. Re-run at `3b89edf`: 22 `draw-error` rows, 0 differ; my nine original whitespace rows, 0 differ |
| C23 | `color::tests::from_hex_matches_java` | yes - the named Unicode inputs asserted to exact hex, the named bad inputs `is_err()`. Beyond the test: every BMP char tripled gives the same result in Rust `from_hex` and Java `new Color` (394 accepted, 0 differ), and 13 signed or mixed inputs agree |
| C24 | `run xcheck` `draw-cube` (`messy_algorithm` rows in `crosscheck.rs` `main`) | yes - 240 + 60 messy algorithms printed as `draw-cube` and compared in full order. Re-run at `3b89edf`: 751 `draw-cube` rows (451 seeded + 300 messy), 0 differ; 8 are 2x2 rotation rows that both reject |

## Findings

| Finding | Evidence | Fix | Closed |
| --- | --- | --- | --- |
| Drawing accepts scrambles Java rejects when they start with whitespace or hold non-ASCII whitespace (AC 8, 12, 15) | Throwaway cross-check case file at `HEAD`: 3x3 `" R"`, Clock `" UR1+"`, Megaminx `"\tR++"` and `"\nR++ D--"`, 3x3 `"\u000bR"`, `"\nR"`, `"R U"`, `"R U"`, `"R\u0085U"` - `java ERR, rust draws it` on all nine. Java's `AlgorithmBuilder.splitAlgorithm` checks `trim().isEmpty()` then `split("\\s+")`, so a leading separator yields an empty move and `\s` is ASCII only; Rust's `puzzle::split_algorithm` trims and uses Unicode `split_whitespace`. Not in `PARITY.md`. Trailing whitespace agrees. | port `splitAlgorithm` exactly (split on ASCII `[ \t\n\x0B\f\r]+` without trimming the leading run) or list the difference in `PARITY.md`; add `" R"`, `"\nR++ D--"` and `"R U"` rows to `draw-error` | `3b89edf` - C22 |
| `Color::from_hex` rejects hex digits Java accepts (AC 2: "return the colour Java's `new Color(String)` returns") | Throwaway Java/Rust probe: `"ＡＢＣ"` (fullwidth) Java `#aabbcc`, Rust `Err`; `"１２３"` Java `#112233`, Rust `Err`; `"٠١٢٣٤٥"` Java `#012345`, Rust `Err`. Java's `Integer.parseInt(s, 16)` uses `Character.digit`, which reads Unicode digits and fullwidth Latin letters. `parse_color_scheme(Three, "ＡＢＣ,ff0,0f0,ff8000,f00,fff")` is `Err(InvalidColor)` where Java returns a scheme. 29 other `from_hex` inputs (signs, `#`-only, `##abc`, spaces, `0x`, supplementary digits) and 26 `parse_color_scheme` inputs over every puzzle agree | map each char through a `Character.digit`-equivalent (Unicode `Nd` digits and fullwidth `Ａ`-`Ｆ`/`ａ`-`ｆ`) before parsing, or list ASCII-only hex in `PARITY.md` under AD-002 | `3b89edf` - C23 |
| The gate no longer draws cube rotations, slices or numbered wide moves except 3x3 `R x` | `git diff 86e520b..51e41a3 -- crates/scrambles/examples/crosscheck.rs` removes the `svg`/`svgrot` cases (40 messy algorithms per size 2-7, 10 with rotations); `draw-cube` now draws only seeded scrambles, which hold no `x`/`y`/`z` and, on 4x4-7x7, no `3Rw`-style moves outside `555ni`. Throwaway rows (`R U x y z R'`, `Rw x 2R`, `3Rw 3Uw' x' Lw2 Bw z2 Dw`, `3Rw 3Uw2 3Fw' x2 Lw B 3Dw`, `4Rw`, `M`, `u`, `R'2`, ...) all match Java today, so this is coverage, not a wrong drawing | restore drawing of the `messy_algorithm` sequences (with and without rotations) as `draw-cube` rows | `3b89edf` - C24 |
| C21's changelog check passes on a name that appears anywhere in `CHANGELOG.md` | `tools/tests/versions_and_changelog.sh` - `grep -q "$name" "$changelog"` over the whole file, so `concat` is satisfied by `concatenate`, and names like `new` or `text` by any earlier entry; semantic changes with an unchanged signature are not seen. The 0.20.0 section does name every item today | grep only the `## 0.20.0` section, as a whole word in backticks | `3b89edf` - C21 (guard scoped to the `0.20.0` section, whole backticked words; it then found `prun` unnamed, now named) |

Comparator (`drawingDiff`): sound for every drawing tnoodle-lib v0.20.0 makes. Tags, attribute key sets, child counts and order (or a multiset match for Megaminx) are exact; `fill`/`stroke` are exact strings; every other attribute and style value must have the same non-numeric text with numbers within 1e-9. Its one blind spot is a colour outside `fill`/`stroke`: `sameNumbers("#0a0000", "#00a000")` is true, because both read as `#NaN` with numbers [0, 0]. Java's svglite writes colours only through `setFill`/`setStroke` today, so no current drawing is affected. Plans that add drawings with colours in `style` or other attributes (Skewb sets `stroke-width` with `setAttribute`) should compare `#`-prefixed values as exact strings.
