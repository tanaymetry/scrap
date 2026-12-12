#!/usr/bin/env bash
# install.sh - Install scrap without cargo
#
# Downloads a pre-built scrap binary from GitHub Releases and installs it.
#
# Usage:
#   curl -fsSL https://raw.githubusercontent.com/tanaymetry/scrap/main/install.sh | sh
#   or
#   wget -qO- https://raw.githubusercontent.com/tanaymetry/scrap/main/install.sh | sh
#
# Supported OS: linux, darwin (macOS), windows (via Git Bash / MSYS2 / WSL)
# Supported arch: x86_64, aarch64 (arm64)

set -euo pipefail

REPO="tanaymetry/scrap"
INSTALL_DIR="${SCRAP_INSTALL_DIR:-$HOME/.local/bin}"
BINARY_NAME="scrap"

# Detect OS
case "$(uname -s)" in
  Linux*)     OS="linux";;
  Darwin*)    OS="darwin";;
  CYGWIN*|MINGW*|MSYS*|Windows*) OS="windows";;
  *)          echo "Unsupported OS: $(uname -s)" >&2; exit 1;;
esac

# Detect architecture
ARCH="$(uname -m)"
case "$ARCH" in
  x86_64|amd64) ARCH="x86_64";;
  arm64|aarch64) ARCH="aarch64";;
  *) echo "Unsupported architecture: $ARCH" >&2; exit 1;;
esac

# Determine file extension and archive format
if [ "$OS" = "windows" ]; then
  EXT=".zip"
  ARCHIVE_FMT="zip"
else
  EXT=".tar.gz"
  ARCHIVE_FMT="tar.gz"
fi

# Resolve version: use latest release by default
VERSION="${SCRAP_VERSION:-latest}"

if [ "$VERSION" = "latest" ]; then
  echo "Fetching latest release info from GitHub..."
  TAG_URL="https://api.github.com/repos/${REPO}/releases/latest"
  RESPONSE="$(curl -fsSL --max-time 30 "$TAG_URL" 2>/dev/null || echo "")"
  if [ -z "$RESPONSE" ]; then
    echo "Failed to fetch release info. Try setting SCRAP_VERSION explicitly." >&2
    exit 1
  fi
  VERSION="$(echo "$RESPONSE" | grep -o '"tag_name": *"[^"]*"' | head -1 | sed 's/"tag_name": *"//;s/"//')"
  if [ -z "$VERSION" ]; then
    echo "Could not parse latest version from GitHub API response." >&2
    exit 1
  fi
fi

# Strip leading 'v' if present for asset naming
VERSION_NO_V="${VERSION#v}"

ASSET_NAME="scrap-${VERSION_NO_V}-${OS}-${ARCH}${EXT}"
DOWNLOAD_URL="https://github.com/${REPO}/releases/download/${VERSION}/${ASSET_NAME}"

echo "Installing scrap ${VERSION} for ${OS}-${ARCH}..."
echo "Download URL: ${DOWNLOAD_URL}"

# Create install directory
mkdir -p "$INSTALL_DIR"

# Download to temp dir
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

ARCHIVE_PATH="${TMP_DIR}/scrap${EXT}"
echo "Downloading..."
curl -fsSL --max-time 120 -o "$ARCHIVE_PATH" "$DOWNLOAD_URL"

# Extract
if [ "$ARCHIVE_FMT" = "zip" ]; then
  if command -v unzip >/dev/null 2>&1; then
    unzip -o "$ARCHIVE_PATH" -d "$TMP_DIR"
  else
    echo "unzip not found. Please install unzip or use a different method." >&2
    exit 1
  fi
else
  tar -xzf "$ARCHIVE_PATH" -C "$TMP_DIR"
fi

# Find the binary
FOUND_BINARY=""
for candidate in "$TMP_DIR/$BINARY_NAME" "$TMP_DIR/$BINARY_NAME.exe" "$TMP_DIR/scrap-${VERSION_NO_V}-${OS}-${ARCH}/$BINARY_NAME" "$TMP_DIR/scrap-${VERSION_NO_V}-${OS}-${ARCH}/$BINARY_NAME.exe"; do
  if [ -f "$candidate" ]; then
    FOUND_BINARY="$candidate"
    break
  fi
done

if [ -z "$FOUND_BINARY" ]; then
  echo "Could not find scrap binary in the archive." >&2
  exit 1
fi

# Install
DEST="${INSTALL_DIR}/${BINARY_NAME}"
if [ "$OS" = "windows" ]; then
  DEST="${DEST}.exe"
fi

cp "$FOUND_BINARY" "$DEST"
chmod +x "$DEST"

echo "scrap installed to ${DEST}"

# Check PATH
if ! command -v scrap >/dev/null 2>&1; then
  echo ""
  echo "NOTE: ${INSTALL_DIR} may not be in your PATH."
  echo "Add it to your shell config (e.g. ~/.bashrc, ~/.zshrc):"
  echo "  export PATH=\"\$PATH:${INSTALL_DIR}\""
fi

echo ""
echo "Done. Run 'scrap -v' to verify."
