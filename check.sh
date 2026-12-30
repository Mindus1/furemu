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
# Every chapter that the short version names is there, and Claude Code takes no more than 10,000 characters of it.
(cd docs && grep -oE '(design|engineering)/[a-z-]+\.md' ../RULES.md | xargs ls > /dev/null)
[ "$(wc -m < RULES.md)" -lt 10000 ]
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
# It follows Furēmu, a wrong color is noticed, and what is taken over is right again.
export FUREMU=$PWD
follows() { (cd "$work/Probe" && "$python" - "$@" < "$FUREMU/tools/follows.py"); }
follows
sed -i 's/"foreground": "#[0-9A-F]*"/"foreground": "#123456"/' "$work/Probe/themes/probe.json"
echo "# older" >> "$work/Probe/rustfmt.toml"
if follows > /dev/null; then
  echo "tools/follows.py doesn't notice what is different." >&2
  exit 1
fi
follows --fix > /dev/null
follows
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$PWD/starter/target}
"$work/Probe/check.sh"
