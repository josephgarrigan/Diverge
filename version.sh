#!/usr/bin/env bash
# version.sh — set the version of every Diverge package to a single value.
# Touches Rust crates and JS packages, and every file that writes the
# version out as a literal. Skips pnpm-lock.yaml, which regenerates on
# the next pnpm install, and the specification in diverge-specification,
# whose versions are folders kept by hand.
#
# The old version is read from diverge-sdk-rs/Cargo.toml before anything
# is changed; the literals are that string, replaced by the new one.
#
# Usage:
#   bash version.sh <new-version>
# Example:
#   bash version.sh 2.1.0

set -euo pipefail

if [ "$#" -ne 1 ] || [ -z "${1:-}" ]; then
  echo "Usage: $0 <new-version>" >&2
  echo "Example: $0 2.1.0" >&2
  exit 1
fi

NEW_VERSION="$1"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# The version being replaced: the SDK crate's. Read before any file is
# touched.
OLD_VERSION="$(awk -F'"' '/^version = "[^"]+"/ { print $2; exit }' "$REPO_ROOT/diverge-sdk-rs/Cargo.toml")"
if [ -z "$OLD_VERSION" ]; then
  echo "diverge-sdk-rs/Cargo.toml has no version" >&2
  exit 1
fi

# ---------------------------------------------------------------------------
# Primitives
# ---------------------------------------------------------------------------
# Everything is awk-based so the script is portable between GNU and BSD
# toolchains (macOS sed's `-i` flag and GNU sed's `0,/pat/` range syntax
# don't agree).

# Rewrite the first line matching $pat with the literal replacement $repl.
# If no match is found, the file is left unchanged (no error).
first_line_replace() {
  local file="$1"
  local pat="$2"
  local repl="$3"
  local tmp
  tmp=$(mktemp)
  awk -v pat="$pat" -v repl="$repl" '
    !done && $0 ~ pat { print repl; done=1; next }
    { print }
  ' "$file" > "$tmp"
  mv "$tmp" "$file"
}

# On each line matching $line_pat, replace every occurrence of $token_pat
# with $token_repl. Other lines pass through unchanged.
inline_substitute() {
  local file="$1"
  local line_pat="$2"
  local token_pat="$3"
  local token_repl="$4"
  local tmp
  tmp=$(mktemp)
  awk -v lp="$line_pat" -v tp="$token_pat" -v tr="$token_repl" '
    $0 ~ lp { gsub(tp, tr) }
    { print }
  ' "$file" > "$tmp"
  mv "$tmp" "$file"
}

# Insert $insert_line right after the first line matching $pat. Idempotent
# guard left to the caller — this always inserts if the anchor matches.
insert_after_first() {
  local file="$1"
  local pat="$2"
  local insert_line="$3"
  local tmp
  tmp=$(mktemp)
  awk -v pat="$pat" -v ins="$insert_line" '
    { print }
    !done && $0 ~ pat { print ins; done=1 }
  ' "$file" > "$tmp"
  mv "$tmp" "$file"
}

# Replace every occurrence of the literal string $old with $new. No
# pattern is involved, so the dots of a version match only dots. A file
# without the string is left untouched, byte for byte.
replace_literal() {
  local file="$1"
  local old="$2"
  local new="$3"
  if ! grep -qF -- "$old" "$file"; then
    return
  fi
  local tmp
  tmp=$(mktemp)
  awk -v old="$old" -v new="$new" '
    {
      out = ""
      while ((i = index($0, old)) > 0) {
        out = out substr($0, 1, i - 1) new
        $0 = substr($0, i + length(old))
      }
      print out $0
    }
  ' "$file" > "$tmp"
  mv "$tmp" "$file"
}

# ---------------------------------------------------------------------------
# Per-file-type updaters
# ---------------------------------------------------------------------------

# Cargo.toml [package] version.
# Convention in our repo: the first `^version = "..."` line is the package
# version. Third-party dependency version specs never appear at column 0
# without a leading `= {` so this targets the right line.
set_toml_package_version() {
  local file="$1"
  first_line_replace "$file" \
    '^version = "[^"]+"' \
    "version = \"$NEW_VERSION\""
}

# The version a published crate names another crate of the workspace
# by: `diverge-sdk = { path = "…", version = "=1.0.4" }`. The three
# that are published beside the SDK, the daemon, the provider and the
# CLI, name what they depend on by its path, for a build here, and by
# its version, for crates.io, and the version is the release's own.
set_toml_workspace_dependency_versions() {
  local file="$1"
  inline_substitute "$file" \
    '^diverge-(sdk|daemon|provider) = \{.*path = ' \
    'version = "=[^"]+"' \
    "version = \"=$NEW_VERSION\""
}

# Root "version": "..." in a package.json or a tauri.conf.json. Relies on the standard layout
# where "version" is the first occurrence in the file (right after "name").
set_package_json_version() {
  local file="$1"
  first_line_replace "$file" \
    '^[[:space:]]*"version":[[:space:]]*"[^"]+"' \
    "  \"version\": \"$NEW_VERSION\","
}

# ---------------------------------------------------------------------------
# File lists
# ---------------------------------------------------------------------------

CARGO_TOMLS=(
  diverge-agents/agy/Cargo.toml
  diverge-agents/antigravity/Cargo.toml
  diverge-agents/cc/Cargo.toml
  diverge-agents/codex/Cargo.toml
  diverge-agents/hermes/Cargo.toml
  diverge-agents/lone/Cargo.toml
  diverge-container-proxy/Cargo.toml
  diverge-agents/openrouter/Cargo.toml
  diverge-sdk-rs/Cargo.toml
  diverge-provider/Cargo.toml
  diverge-postgres/Cargo.toml
  diverge-daemon/Cargo.toml
  diverge-cli/Cargo.toml
  diverge-tools/antigravity/Cargo.toml
  diverge-tools/identity-diverge-network/Cargo.toml
  diverge-examples/agents/human/Cargo.toml
  diverge-examples/tools/human-desk/Cargo.toml
  diverge-examples/tools/alarm/Cargo.toml
  diverge-examples/tools/chat/Cargo.toml
  diverge-examples/tools/courier/Cargo.toml
  diverge-examples/tools/memory/Cargo.toml
  diverge-examples/tools/taskboard/Cargo.toml
  diverge-viewer/src-tauri/Cargo.toml
)

# The crates published to crates.io beside the SDK: each names the
# crates of the workspace it depends on by version too.
PUBLISHED_CARGO_TOMLS=(
  diverge-provider/Cargo.toml
  diverge-daemon/Cargo.toml
  diverge-cli/Cargo.toml
)

# Python projects: the `[project]` table's `version`, the first
# `version = "..."` line, as a Cargo manifest's is.
PYPROJECTS=(
  diverge-sdk-py/pyproject.toml
)

PACKAGE_JSONS=(
  diverge-antigravity-plugin/plugin.json
  diverge-sdk-js/package.json
  diverge-viewer/package.json
  diverge-viewer/src-tauri/tauri.conf.json
)

# Files that write the version out as a literal: doc comments that show
# an `info` answer, reports, skills, and the viewer's stub.
LITERALS=(
  diverge-sdk-js/reports/build-order.md
  diverge-sdk-js/src/container_proxy/inside/mcp_peer.ts
  diverge-sdk-py/src/diverge_sdk/__init__.py
  diverge-sdk-rs/reports/5-active-inactive-local-connection.md
  diverge-sdk-rs/src/daemon/endpoints/info/server/response/frame.rs
  diverge-sdk-rs/src/daemon/endpoints/info/server/response/info.rs
  diverge-sdk-rs/src/provider/endpoints/info/server/response/frame.rs
  diverge-skills/diverge-logs/SKILL.md
)

# ---------------------------------------------------------------------------
# Apply
# ---------------------------------------------------------------------------

update() {
  local kind="$1"
  local rel="$2"
  local file="$REPO_ROOT/$rel"
  if [ ! -f "$file" ]; then
    echo "  skip   $rel (not found)"
    return
  fi
  echo "  $kind  $rel"
  case "$kind" in
    cargo)
      set_toml_package_version "$file"
      ;;
    pins)
      set_toml_workspace_dependency_versions "$file"
      ;;
    pkg)
      set_package_json_version "$file"
      ;;
    lit)
      replace_literal "$file" "$OLD_VERSION" "$NEW_VERSION"
      ;;
  esac
}

echo "Setting version to $NEW_VERSION (was $OLD_VERSION)"

for rel in "${CARGO_TOMLS[@]}";   do update cargo "$rel"; done
for rel in "${PUBLISHED_CARGO_TOMLS[@]}"; do update pins "$rel"; done
for rel in "${PYPROJECTS[@]}";    do update cargo "$rel"; done
for rel in "${PACKAGE_JSONS[@]}"; do update pkg   "$rel"; done

if [ "$OLD_VERSION" != "$NEW_VERSION" ]; then
  for rel in "${LITERALS[@]}"; do update lit "$rel"; done
fi

# Sync Cargo.lock to the new workspace versions, so that no later cargo
# invocation rewrites the lockfile mid-build.
if command -v cargo >/dev/null 2>&1; then
  echo
  echo "Refreshing Cargo.lock workspace versions..."
  ( cd "$REPO_ROOT" && cargo update -w >/dev/null 2>&1 ) && echo "  Cargo.lock synced." \
    || echo "  Cargo.lock refresh failed — run 'cargo update -w' manually."
else
  echo
  echo "WARNING: cargo not found on PATH. Run 'cargo update -w' manually before"
  echo "         pushing."
fi

echo
echo "Done. pnpm-lock.yaml will refresh on next pnpm install."
