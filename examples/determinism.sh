#!/bin/sh
# Regeneration in looseleaf is deterministic. From the repository root,
# run
#
#     sh examples/determinism.sh
#
# It copies the clean test fixture into two fresh temporary directories,
# deletes the generated registry and layer indexes in each, rebuilds them
# with the same stamp, and
# compares the results with each other and with the committed fixture.
# The output captured from a real run is committed beside this script
# as determinism.out.
set -u

cargo build --locked --quiet -p looseleaf || exit 1
target="${CARGO_TARGET_DIR:-target}"
case "$target" in
  /*) ;;
  *) target="$(pwd)/$target" ;;
esac
looseleaf="$target/debug/looseleaf"
fixture="$(pwd)/crates/looseleaf-core/tests/fixtures/clean"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cp -R "$fixture" "$work/committed"
cp -R "$fixture" "$work/first"
cp -R "$fixture" "$work/second"
cd "$work" || exit 1

for copy in first second; do
  echo "== Delete the claim registry and the eight layer indexes in $copy, then rebuild them"
  rm "$copy/claims.md" "$copy"/*/index.md
  "$looseleaf" write-registry "$copy" --at 2026-11-02T00:00:00Z
  "$looseleaf" write-indexes "$copy"
  "$looseleaf" write-root-index "$copy"
  echo
done

echo "== Compare the two runs, file by file"
if diff -r first second; then echo "first and second are byte identical"; fi
echo
echo "== Compare a run with the committed fixture"
if diff -r committed first; then echo "the regenerated bundle matches the committed fixture byte for byte"; fi
echo
echo "== Checksums of the claim registry"
for copy in committed first second; do
  printf '%s ' "$copy"
  cksum < "$copy/claims.md"
done
echo
echo "== Check the rebuilt bundle"
"$looseleaf" check first
echo "exit $?"
