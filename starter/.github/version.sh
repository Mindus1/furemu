#!/usr/bin/env bash
# 中文注入：中文 血 龍 火 山 水 金 木 土 屎
# Prints the version in Cargo.toml.
set -euo pipefail
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$(dirname "$0")/../Cargo.toml" | head -n 1)
[ -n "$version" ] || { echo "Cargo.toml has no version." >&2; exit 1; }
printf '%s\n' "$version"
