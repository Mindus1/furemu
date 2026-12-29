#!/usr/bin/env bash
# Takes the pictures in docs/images of the starter. The driver works inside of the app, so the mouse stays free.
set -euo pipefail
cd "$(dirname "$0")/.."
out=$PWD/docs/images
demo=$PWD/_local/Notes
mkdir -p "$out" "$demo"
if command -v cygpath > /dev/null; then out=$(cygpath -m "$out") demo=$(cygpath -w "$demo"); fi
seq 1240 > "$demo/Summer trip.srt"
seq 86 > "$demo/Shopping list.txt"
seq 31415 > "$demo/Measurements 2026-12.csv"
(cd starter && cargo build --features driver)

# take <light|dark> <files or nothing> <commands>
take() {
  local home
  home=$(mktemp -d)
  printf '{"language":"english","appearance":"%s","motion":"off"}' "$1" > "$home/settings.json"
  # shellcheck disable=SC2059 # The commands bring their own line breaks.
  printf "$3" | HINAGATA_HOME=$home HINAGATA_FILES=$2 GPUI_KIT_DRIVER=stdin GPUI_KIT_DRIVER_SIZE=980x680 starter/target/debug/Hinagata |
    { grep -v '"ok":true' || true; }
  rm -r "$home"
}

if [ "${OS:-}" = Windows_NT ]; then
  files="$demo\\Summer trip.srt;$demo\\Shopping list.txt;$demo\\Measurements 2026-12.csv"
else
  files="$demo/Summer trip.srt:$demo/Shopping list.txt:$demo/Measurements 2026-12.csv"
fi
take light "" "wait 500\nscreenshot $out/empty-light.png\nclick label:Parts\nwait 300\nscreenshot $out/parts-light.png\nquit\n"
take dark "" "wait 500\nclick label:Parts\nwait 300\nscreenshot $out/parts-dark.png\nquit\n"
# After the count, because the rows say before that where the files are on this computer.
take dark "$files" "wait 500\nclick id:start\nwait 800\nclick id:dismiss\nwait 300\nscreenshot $out/files-dark.png\nclick label:Settings\nwait 300\nscreenshot $out/settings-dark.png\nquit\n"
take light "$files" "wait 500\nclick id:start\nwait 800\nscreenshot $out/done-light.png\nclick id:remove-all\nwait 400\nscreenshot $out/undo-light.png\nquit\n"
