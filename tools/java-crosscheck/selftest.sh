#!/usr/bin/env bash
# Proves that the cross-check fails on a difference PARITY.md does not list,
# and reports a listed one as `expected` without failing. The fixture case
# canonicalizes "R R" and claims Rust answered "R R"; Java answers "R2".
# The drawing fixture is the solved 2x2 with one sticker colour changed, then
# one coordinate moved by 1e-6 (both differ), then one moved by 1e-12 (same);
# then the solved Megaminx, compared as a set, with one sticker colour changed.
set -uo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
cases="$here/selftest/wrong_canon.tsv"

out=$(CROSSCHECK_CASES="$cases" PARITY_FILE="$here/selftest/parity_empty.md" "$here/run.sh" 2>&1)
status=$?
if [ $status -eq 0 ] || ! grep -Eq '^canon +1 +1  FAIL$' <<<"$out"; then
    echo "FAIL: an unlisted difference must fail (exit $status)"; echo "$out"; exit 1
fi

out=$(CROSSCHECK_CASES="$cases" PARITY_FILE="$here/selftest/parity_lists_canon.md" "$here/run.sh" 2>&1)
status=$?
if [ $status -ne 0 ] || ! grep -Eq '^canon +1 +1  expected$' <<<"$out"; then
    echo "FAIL: a listed difference must be expected and pass (exit $status)"; echo "$out"; exit 1
fi

out=$(CROSSCHECK_CASES="$here/selftest/wrong_drawing.tsv" PARITY_FILE="$here/selftest/parity_empty.md" "$here/run.sh" 2>&1)
status=$?
if [ $status -eq 0 ] || ! grep -Eq '^draw-cube +3 +2  FAIL$' <<<"$out" \
    || ! grep -q "222 '' *$" <<<"$out" \
    || ! grep -q 'fill: java #ff8000 rust #ff8001' <<<"$out" \
    || ! grep -q 'x: java 2.0 rust 2.000001$' <<<"$out" \
    || ! grep -Eq '^draw-minx +1 +1  FAIL$' <<<"$out"; then
    echo "FAIL: a drawing difference must fail and name the case (exit $status)"; echo "$out"; exit 1
fi

echo "selftest: PASS"
