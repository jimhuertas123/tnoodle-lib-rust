# LESSONS - auto-maintained by scripts/lessons.py

> Machine-owned. Do NOT hand-edit. Changes are overwritten on the next `lessons.py` write.
> Canonical state lives in `.specs/lessons.json`. Edit lessons only via the script.
> promote_threshold=2 distinct features · window_days=45 · quarantine_threshold=2

## Confirmed (load these at Plan/Checks)

Corroborated across multiple features. Safe to apply as guidance.

_none_

## Candidates (under observation - do NOT load as guidance yet)

Seen once or not yet corroborated. Tracked, not trusted.

### L-001 - When porting a Java path that throws, decide the Rust outcome explicitly and test the error input; a retry loop around a Result can turn Java's exception into a hang.
- signal: `ac_gap` · recurrence: 1 feature(s) · scope: `scrambles` · harmful: 0
- features: mirror-cubes
- evidence: C26 (scrambles)
- last seen: 2026-11-22T05:53:12Z

### L-002 - Every limit an AC names (min and max, time and probes) needs its own assertion; one budget mode's test does not cover the other.
- signal: `ac_gap` · recurrence: 1 feature(s) · scope: `min2phase` · harmful: 0
- features: mirror-cubes
- evidence: C27 (min2phase)
- last seen: 2026-11-22T05:53:12Z

### L-003 - Derive a changelog guard's item list from the public-API diff, not from names picked by hand.
- signal: `weak_test` · recurrence: 1 feature(s) · scope: `tools` · harmful: 0
- features: mirror-cubes
- evidence: C23 (tools)
- last seen: 2026-11-22T05:53:12Z

### L-004 - Pin each enumerated error code with a fixed input; random corruptions reach rare codes only by chance.
- signal: `weak_test` · recurrence: 1 feature(s) · scope: `crosscheck` · harmful: 0
- features: mirror-cubes
- evidence: C12 (crosscheck)
- last seen: 2026-11-22T05:53:12Z

### L-005 - Port Java's string splitting and trim exactly: regex \s and String.trim are ASCII-only and a leading separator yields an empty token, unlike Rust's Unicode split_whitespace.
- signal: `ac_gap` · recurrence: 1 feature(s) · scope: `scrambles` · harmful: 0
- features: mirror-images
- evidence: C22 (verification.md finding 1) (scrambles)
- last seen: 2026-11-29T20:53:37Z

### L-006 - Java's Integer.parseInt reads every Unicode decimal digit and fullwidth letter; generate digit tables from the JDK instead of assuming ASCII.
- signal: `ac_gap` · recurrence: 1 feature(s) · scope: `svglite` · harmful: 0
- features: mirror-images
- evidence: C23 (verification.md finding 2) (svglite)
- last seen: 2026-11-29T20:53:37Z

### L-007 - When a cross-check case family is replaced, carry its inputs over to the new comparison so coverage of rare moves is not lost.
- signal: `weak_test` · recurrence: 1 feature(s) · scope: `crosscheck` · harmful: 0
- features: mirror-images
- evidence: C24 (verification.md finding 3) (crosscheck)
- last seen: 2026-11-29T20:53:37Z

### L-008 - Match changelog item names as whole backticked words inside the release section, not as substrings anywhere in the file.
- signal: `weak_test` · recurrence: 1 feature(s) · scope: `tools` · harmful: 0
- features: mirror-images
- evidence: C21 (verification.md finding 4) (tools)
- last seen: 2026-11-29T20:53:37Z

## Quarantined (failed when applied - ignore)

A confirmed lesson that recurred alongside failure. Kept for the maintainer to review.

_none_
