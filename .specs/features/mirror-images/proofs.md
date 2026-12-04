# mirror-images proofs

**HEAD**: 3b89edf
**Tree**: clean
**Shell**: /bin/sh
**Result**: 35 pass, 0 fail

| Check | Proof | Result |
| --- | --- | --- |
| C1 | `run xcheck / draw-solved OK` | pass |
| C2 | `run rel / puzzles::drawing::tests::solved_three_has_java_root_and_half_pixel_group ... ok` | pass |
| C3 | `run rel / color::tests::from_hex_matches_java ... ok` | pass |
| C4 | `run rel / color::tests::java_constants_and_hex ... ok` | pass |
| C5 | `run rel / transform::tests::concatenate_applies_other_after_self ... ok` | pass |
| C6 | `run rel / element::tests::writes_java_markup ... ok` | pass |
| C7 | `run xcheck / draw-cube OK` | pass |
| C8 | `run rel / puzzles::drawing::tests::cube_default_scheme_and_face_names ... ok` | pass |
| C9 | `run rel / puzzles::drawing::tests::partial_scheme_overrides_u_only ... ok` | pass |
| C9 | `run xcheck / draw-scheme OK` | pass |
| C10 | `run rel / puzzles::drawing::tests::parse_color_scheme_examples ... ok` | pass |
| C11 | `run rel / puzzles::drawing::tests::invalid_cube_moves_are_errors ... ok` | pass |
| C11 | `run xcheck / draw-error OK` | pass |
| C11 | `! grep -q 'svgrot' PARITY.md` | pass |
| C12 | `run rel / puzzles::drawing::tests::unmodelled_puzzles_are_unsupported ... ok` | pass |
| C12 | `grep -q 'DrawError::Unsupported.*AD-020' PARITY.md` | pass |
| C13 | `run xcheck / draw-clock OK` | pass |
| C14 | `run rel / puzzles::drawing::tests::clock_default_scheme ... ok` | pass |
| C15 | `run rel / puzzles::drawing::tests::invalid_clock_tokens_are_errors ... ok` | pass |
| C15 | `run xcheck / draw-error OK` | pass |
| C16 | `run xcheck / draw-minx OK` | pass |
| C17 | `run rel / puzzles::drawing::tests::megaminx_labels_u_and_f ... ok` | pass |
| C18 | `run rel / puzzles::drawing::tests::megaminx_default_scheme ... ok` | pass |
| C19 | `run rel / puzzles::drawing::tests::invalid_megaminx_tokens_are_errors ... ok` | pass |
| C19 | `run xcheck / draw-error OK` | pass |
| C20 | `tools/java-crosscheck/selftest.sh` | pass |
| C21 | `tools/tests/versions_and_changelog.sh` | pass |
| C22 | `run rel / puzzles::drawing::tests::invalid_cube_moves_are_errors ... ok` | pass |
| C22 | `run rel / puzzle::tests::split_algorithm_basic ... ok` | pass |
| C22 | `run xcheck / draw-error OK` | pass |
| C23 | `run rel / color::tests::from_hex_matches_java ... ok` | pass |
| C24 | `run xcheck / draw-cube OK` | pass |
| Build | `cargo build --workspace --all-targets` | pass |
| Build | `cargo clippy --workspace --all-targets -q` | pass |
| Build | `cargo fmt --check` | pass |

## Output

`Run xcheck` - exit 0

```
pyram-solve-solves                100       0  OK
sq1-solution                       60       0  OK
sq1-solution-opt                   60       0  OK
min2phase-search                 6000       0  OK
min2phase-search-optimal           50       0  OK
min2phase-search-wca              600       0  OK
min2phase-next                    100       0  OK
min2phase-errors                  202       0  OK
min2phase-tools                    10       0  OK
min2phase-from-scramble           200       0  OK
seeded-identical                   44       0  OK
seeded-three-family                12       0  OK
seeded-skewb-pyram                  8       0  OK

puzzle    rust min/avg/max      java min/avg/max      moves Java never uses
```

`Run rel` - exit 0

```
test color::tests::java_constants_and_hex ... ok
test color::tests::from_hex_matches_java ... ok
test element::tests::path_writes_d_from_its_commands ... ok
test transform::tests::concatenate_applies_other_after_self ... ok
test transform::tests::identity_within_java_threshold ... ok
test path::tests::triangle_path ... ok
test number::tests::writes_java_double_text ... ok
test svg::tests::root_has_java_attributes ... ok
test element::tests::writes_java_markup ... ok

test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

    Finished `release` profile [optimized] target(s) in 0.06s
     Running unittests src/lib.rs (target/release/deps/tnoodle_scrambles-324822cf529b1b6e)
     Running unittests src/lib.rs (target/release/deps/tnoodle_svglite-b7b6ea2c788b39c9)
```

`! grep -q 'svgrot' PARITY.md` - exit 0

```
(no output)
```

`grep -q 'DrawError::Unsupported.*AD-020' PARITY.md` - exit 0

```
(no output)
```

`tools/java-crosscheck/selftest.sh` - exit 0

```
selftest: PASS
```

`tools/tests/versions_and_changelog.sh` - exit 0

```
versions_and_changelog: PASS
```
