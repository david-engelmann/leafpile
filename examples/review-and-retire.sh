#!/bin/sh
# Review dates, verification and retirement in looseleaf. From the
# repository root, run
#
#     sh examples/review-and-retire.sh
#
# It copies the clean test fixture into a fresh temporary directory and
# works only there. The output captured from a real run is committed
# beside this script as review-and-retire.out.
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
cp -R "$fixture" "$work/memory"
cd "$work" || exit 1

echo "== 1. The owner gives the standup topic a review date of 2026-11-15"
awk '{ print } /^description: "Notes on how the standup runs."$/ { print "stale_after: 2026-11-15" }' \
  memory/topics/standup-notes.md > topic.md
mv topic.md memory/topics/standup-notes.md
sed -n '2,5p' memory/topics/standup-notes.md
"$looseleaf" check memory
echo "exit $?"
echo
echo "== 2. Before the review date nothing is stale"
"$looseleaf" staleness memory --at 2026-11-10T00:00:00Z
echo
echo "== 3. After it, the topic is reported stale and never verified"
"$looseleaf" staleness memory --at 2026-12-01T00:00:00Z
echo
echo "== 4. A person verifies it. The stamp is recorded, and staleness still reads the review date"
"$looseleaf" stamp-verified memory --path topics/standup-notes.md --by person:ada --at 2026-12-01T00:00:00Z
"$looseleaf" staleness memory --at 2026-12-01T00:00:00Z
echo
echo "== 5. The owner retires the topic in favour of the curated standing facts"
"$looseleaf" deprecate memory --path topics/standup-notes.md --superseded-by curated/standing-facts.md --at 2026-12-01T00:00:00Z
grep -E '^(status|superseded_by|deprecated)' memory/topics/standup-notes.md
"$looseleaf" check memory
echo "exit $?"
echo
echo "== 6. The file is still there and still readable. Nothing was deleted"
ls memory/topics
