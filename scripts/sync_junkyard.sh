#!/usr/bin/env bash
# sync_junkyard.sh
#
# Manually-triggered CI job that scrapes external C++ library indexes and
# writes them into Scrap's junkyard branch as:
#   - catalogue.toml        (aggregate list, consumed by `scrap list`)
#   - index/<shard>/<name>.toml   (sparse sharded entries, consumed by `scrap add`)
#
# Usage (local):
#   DRY_RUN=true ./scripts/sync_junkyard.sh          # preview only
#   DRY_RUN=false ./scripts/sync_junkyard.sh         # write files (commit handled by CI)
#
# Required env (optional):
#   LIB_QUERY   - substring filter for library names (case-insensitive)
#   DRY_RUN     - "true" => don't write files; "false" => write files
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORK_DIR="$(mktemp -d)"
JUNKYARD_DIR="$WORK_DIR/junkyard"
CATALOGUE="$JUNKYARD_DIR/catalogue.toml"
INDEX_DIR="$JUNKYARD_DIR/index"

LIB_QUERY="${LIB_QUERY:-}"
DRY_RUN="${DRY_RUN:-true}"

mkdir -p "$JUNKYARD_DIR" "$INDEX_DIR"

# ---- shard path for a library name (matches deps::index_rel_path) ----
shard_path() {
  local name="$1"
  local lower
  lower="$(echo "$name" | tr '[:upper:]' '[:lower:]')"
  local len=${#lower}
  if [ "$len" -eq 0 ]; then
    echo "0.toml"
  elif [ "$len" -eq 1 ]; then
    echo "1/${lower}.toml"
  elif [ "$len" -eq 2 ]; then
    echo "2/${lower}.toml"
  elif [ "$len" -eq 3 ]; then
    echo "3/${lower:0:1}/${lower}.toml"
  else
    echo "${lower:0:2}/${lower:2:4}/${lower}.toml"
  fi
}

write_entry() {
  local name="$1" git="$2" tag="$3" include="${4:-}" sources="${5:-}"
  local rel
  rel="$(shard_path "$name")"
  local dest="$INDEX_DIR/$rel"
  mkdir -p "$(dirname "$dest")"
  {
    echo "name = \"$name\""
    echo "git = \"$git\""
    echo "default-tag = \"$tag\""
    if [ -n "$include" ]; then echo "include = \"$include\""; fi
    if [ -n "$sources" ]; then echo "sources = [$sources]"; fi
    echo ""
  } > "$dest"
}

# ---- fetch a URL, fail gracefully ----
fetch() {
  local url="$1"
  curl -fsSL --max-time 60 "$url" 2>/dev/null || true
}

matches_query() {
  local name="$1"
  if [ -z "$LIB_QUERY" ]; then
    return 0
  fi
  local lower
  lower="$(echo "$name" | tr '[:upper:]' '[:lower:]')"
  local q
  q="$(echo "$LIB_QUERY" | tr '[:upper:]' '[:lower:]')"
  [[ "$lower" == *"$q"* ]]
}

# ======================================================================
# SOURCE 1: vcpkg (https://github.com/microsoft/vcpkg)
#   port list: https://raw.githubusercontent.com/microsoft/vcpkg/master/ports/CMakeLists.txt  (not a list)
#   Better: fetch the ports directory listing via the GitHub API
# ======================================================================
echo "==> Fetching vcpkg ports..."
VCPKG_PORTS_URL="https://api.github.com/repos/microsoft/vcpkg/contents/ports"
vcpkg_json="$(fetch "$VCPKG_PORTS_URL")"

vcpkg_count=0
if [ -n "$vcpkg_json" ]; then
  # Extract port names from the GitHub API JSON array
  while IFS= read -r port; do
    [ -z "$port" ] && continue
    matches_query "$port" || continue

    # Each port has a vcpkg.json with version info; fetch it
    port_json="$(fetch "https://raw.githubusercontent.com/microsoft/vcpkg/master/ports/$port/vcpkg.json")"
    version="$(echo "$port_json" | grep -o '"version" *: *"[^"]*"' | head -1 | sed 's/.*"version" *: *"//;s/"//')"
    [ -z "$version" ] && version="latest"

    # Guess git url from port name heuristic is unreliable; use the vcpkg repo as the git source
    git_url="https://github.com/microsoft/vcpkg.git"
    write_entry "$port" "$git_url" "$version" "include" ""
    vcpkg_count=$((vcpkg_count + 1))
  done < <(echo "$vcpkg_json" | grep -o '"name": *"[^"]*"' | sed 's/"name": *"//;s/"//')
  echo "    vcpkg: $vcpkg_count entries"
fi

# ======================================================================
# SOURCE 2: conan-center-index (https://github.com/conan-io/conan-center-index)
#   recipes are in recipes/<name>/conanfile.py
# ======================================================================
echo "==> Fetching conan-center-index recipes..."
CONAN_URL="https://api.github.com/repos/conan-io/conan-center-index/contents/recipes"
conan_json="$(fetch "$CONAN_URL")"

conan_count=0
if [ -n "$conan_json" ]; then
  while IFS= read -r recipe; do
    [ -z "$recipe" ] && continue
    matches_query "$recipe" || continue

    recipe_json="$(fetch "https://raw.githubusercontent.com/conan-io/conan-center-index/master/recipes/$recipe/conanfile.py")"
    version="$(echo "$recipe_json" | grep -oE "version[[:space:]]*=[[:space:]]*['\"][^'\"]+['\"]" | head -1 | tr -d "'\" " | cut -d= -f2)"
    [ -z "$version" ] && version="latest"

    write_entry "$recipe" "https://github.com/conan-io/conan-center-index.git" "$version" "include" ""
    conan_count=$((conan_count + 1))
  done < <(echo "$conan_json" | grep -o '"name": *"[^"]*"' | sed 's/"name": *"//;s/"//')
  echo "    conan-center-index: $conan_count entries"
fi

# ======================================================================
# Build catalogue.toml from all shard entries
# ======================================================================
echo "==> Building catalogue.toml..."
{
  echo "# Auto-generated by sync_junkyard.sh - do not edit by hand"
  echo ""
} > "$CATALOGUE"

entry_count=0
shopt -s nullglob
for entry_file in "$INDEX_DIR"/*/*/*.toml; do
  [ -f "$entry_file" ] || continue
  name="$(grep -oP 'name = "\K[^"]+' "$entry_file")"
  git="$(grep -oP 'git = "\K[^"]+' "$entry_file")"
  tag="$(grep -oP 'default-tag = "\K[^"]+' "$entry_file")"
  [ -z "$name" ] && continue

  matches_query "$name" || continue

  {
    echo "[[library]]"
    echo "name = \"$name\""
    echo "git = \"$git\""
    echo "default-tag = \"$tag\""
    echo ""
  } >> "$CATALOGUE"
  entry_count=$((entry_count + 1))
done
shopt -u nullglob

echo "    catalogue: $entry_count entries"

# ======================================================================
# Write results back to repo (unless dry run)
# ======================================================================
if [ "$DRY_RUN" = "true" ]; then
  echo "==> DRY_RUN enabled - not writing files"
  echo "    Would write $entry_count catalogue entries and $(find "$INDEX_DIR" -name '*.toml' | wc -l) shard entries"
  rm -rf "$WORK_DIR"
  echo "changed=false" >> "$GITHUB_OUTPUT" 2>/dev/null || true
  exit 0
fi

# Copy into the repo root (junkyard branch content lives at repo root)
cp "$CATALOGUE" "$REPO_ROOT/catalogue.toml"
rm -rf "$REPO_ROOT/index"
cp -r "$INDEX_DIR" "$REPO_ROOT/index"

echo "==> Wrote catalogue.toml and index/ to repo root"
echo "changed=true" >> "$GITHUB_OUTPUT" 2>/dev/null || true
rm -rf "$WORK_DIR"
