#!/usr/bin/env bash
# Checks that Furēmu holds what it says.
#   ./check.sh          the documents, the colors and the starter
#   ./check.sh quick    without the starter
set -euo pipefail
cd "$(dirname "$0")"
# On Windows python3 can be a placeholder that only opens the store.
for python in python3 python; do "$python" -c "" 2> /dev/null && break; done

"$python" tools/links.py
"$python" tools/accent.py --check
for chapter in $(grep -oE '(design|engineering)/[a-z-]+\.md' starter/docs/furemu.md); do
  [ -f "docs/$chapter" ] || { echo "starter/docs/furemu.md: $chapter doesn't exist" >&2; exit 1; }
done
cmp .github/workflows/pull-request.yml starter/.github/workflows/pull-request.yml
cmp .githooks/pre-push starter/.githooks/pre-push
[ "${1:-}" != quick ] || exit 0

# An app made from the starter is checked, so that the tool that makes it is as well.
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
"$python" tools/new-app.py Probe '#B83280' "$work/Probe" 'Tries out the starter'
if grep -rni 'hinagata' "$work/Probe" --exclude-dir=.git; then
  echo "The starter's name is left in there." >&2
  exit 1
fi
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/starter/target}
"$work/Probe/check.sh"
