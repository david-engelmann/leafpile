#!/bin/sh
# A 30 second looseleaf run. From the repository root, run
#
#     sh examples/quickstart.sh
#
# It copies the clean test fixture into a fresh temporary directory and
# works only there, so nothing in the repository is written. The output
# captured from a real run is committed beside this script as
# quickstart.out.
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

echo "== 1. The memory is a folder of plain Markdown files"
ls memory
echo
echo "== 2. Check the bundle against the profile"
"$looseleaf" check memory
echo "exit $?"
echo
echo "== 3. The user changes their mind, so the agent appends a new daily log"
echo "==    whose claim supersedes the old one. Nothing earlier is edited."
cat > memory/daily/2026-11-03.md <<'MD'
---
type: Daily Log
title: "Daily log 2026-11-03"
description: "Extraction log for 2026-11-03 with claim blocks."
generated: { by: "process:memory-extraction", at: "2026-11-03T00:00:00Z" }
---

## Verified extraction

- [update|high] The user now prefers coffee over tea.
  - claim: 44444444444444444444444444444444
  - quote: "switched to coffee this week"
  - sources: message:m-4
  - supersedes: 22222222222222222222222222222222
MD
sed -n '/^- \[/,$p' memory/daily/2026-11-03.md
echo
echo "== 4. Check again. The registry no longer matches the logs"
"$looseleaf" check memory
echo "exit $?"
echo
echo "== 5. Rebuild the daily index and the claim registry"
"$looseleaf" write-indexes memory
"$looseleaf" write-registry memory --at 2026-11-03T00:00:00Z
grep '^- ' memory/claims.md
echo
echo "== 6. Promote the correction into curated memory with its reason"
"$looseleaf" promote memory --claim 44444444444444444444444444444444 --to curated/standing-facts.md --reason "the user switched to coffee"
"$looseleaf" write-registry memory --at 2026-11-03T00:00:00Z
grep '^- ' memory/claims.md
"$looseleaf" check memory
echo "exit $?"
echo
echo "== 7. A hand edit to the promoted copy is caught"
sed 's/now prefers coffee over tea/now prefers espresso/' memory/curated/standing-facts.md > edited.md
mv edited.md memory/curated/standing-facts.md
"$looseleaf" check memory
echo "exit $?"
