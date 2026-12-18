#!/usr/bin/env bash
# Pack the Antigravity plugin (plugin.json, README.md, rules/, and all
# diverge-skills/) into one archive:
#
#   ./package-antigravity-plugin.sh <out-dir>
#
# The archive is <out-dir>/diverge-antigravity-plugin-<version>.zip,
# with <archive>.sha256 beside it.
set -euo pipefail

[[ $# -eq 1 && "$1" != --* ]] || { echo "usage: $0 <out-dir>" >&2; exit 2; }
out="$1"

workspace="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
version="$(awk -F'"' '/^version = "[^"]+"/ { print $2; exit }' "$workspace/diverge-sdk-rs/Cargo.toml")"
[[ -n "$version" ]] || { echo "error: no version in diverge-sdk-rs/Cargo.toml" >&2; exit 1; }

plugin_dir="$workspace/diverge-antigravity-plugin"
[[ -f "$plugin_dir/plugin.json" ]] || { echo "error: missing $plugin_dir/plugin.json" >&2; exit 1; }
[[ -f "$plugin_dir/README.md" ]] || { echo "error: missing $plugin_dir/README.md" >&2; exit 1; }
[[ -f "$plugin_dir/rules/AGENTS.md" ]] || { echo "error: missing $plugin_dir/rules/AGENTS.md" >&2; exit 1; }

skills="$workspace/diverge-skills"
[[ -d "$skills" ]] || { echo "error: no skills at $skills" >&2; exit 1; }

stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT

cp "$plugin_dir/plugin.json" "$stage/plugin.json"
cp "$plugin_dir/README.md" "$stage/README.md"
mkdir -p "$stage/rules" "$stage/skills"
cp "$plugin_dir/rules/AGENTS.md" "$stage/rules/AGENTS.md"

count=0
for folder in "$skills"/*/; do
    name="$(basename "$folder")"
    [[ -f "$folder/SKILL.md" ]] || { echo "error: $name holds no SKILL.md" >&2; exit 1; }
    mkdir -p "$stage/skills/$name"
    cp "$folder/SKILL.md" "$stage/skills/$name/SKILL.md"
    count=$((count + 1))
done
[[ $count -gt 0 ]] || { echo "error: no skills in $skills" >&2; exit 1; }

mkdir -p "$out"
out="$(cd "$out" && pwd)"
archive="diverge-antigravity-plugin-$version.zip"
rm -f "$out/$archive"

if command -v zip >/dev/null 2>&1; then
    (cd "$stage" && zip -r -q -X "$out/$archive" plugin.json README.md rules skills)
else
    (cd "$stage" && "${SYSTEMROOT:-C:\\Windows}/System32/tar.exe" -a -c -f "$out/$archive" plugin.json README.md rules skills)
fi

if command -v sha256sum >/dev/null 2>&1; then
    (cd "$out" && sha256sum "$archive" > "$archive.sha256")
else
    (cd "$out" && shasum -a 256 "$archive" > "$archive.sha256")
fi

echo "packed $out/$archive ($count skills)"
