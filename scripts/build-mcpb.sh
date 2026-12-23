#!/usr/bin/env bash
# Build the AnovaCraft MCP bundle (.mcpb) for Claude Desktop and other hosts
# that install MCP bundles: the anovacraft-mcp helper with the manifest in
# packaging/mcpb. One bundle per platform:
#
#   ./scripts/build-mcpb.sh                  # this computer (macOS: universal)
#   ./scripts/build-mcpb.sh x86_64-pc-windows-gnu   # Windows, cross-built with MinGW
#
# Result: dist/anovacraft-<version>-<platform>.mcpb. Double-click it (or drag
# it onto Claude Desktop's Settings > Extensions) to install; the folders the
# helper may use are chosen there.
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)"
TARGET="${1:-}"
TARGET_DIR="${CARGO_TARGET_DIR:-target}"
STAGE="$(mktemp -d)/anovacraft"
mkdir -p "$STAGE/server" dist

case "$TARGET" in
  "")
    if [[ "$(uname -s)" == "Darwin" ]]; then
      rustup target add aarch64-apple-darwin x86_64-apple-darwin >/dev/null
      cargo build --profile dist -p app-mcp --target aarch64-apple-darwin
      cargo build --profile dist -p app-mcp --target x86_64-apple-darwin
      lipo -create -output "$STAGE/server/anovacraft-mcp" \
        "$TARGET_DIR/aarch64-apple-darwin/dist/anovacraft-mcp" "$TARGET_DIR/x86_64-apple-darwin/dist/anovacraft-mcp"
      PLATFORM=macos-universal
      HOST=darwin
      if [[ -n "${ANOVACRAFT_SIGN_IDENTITY:-}" ]]; then
        codesign --force --options runtime --timestamp --sign "$ANOVACRAFT_SIGN_IDENTITY" "$STAGE/server/anovacraft-mcp"
      else
        codesign --force --sign - "$STAGE/server/anovacraft-mcp"
      fi
    else
      cargo build --profile dist -p app-mcp
      cp "$TARGET_DIR/dist/anovacraft-mcp" "$STAGE/server/"
      PLATFORM="linux-$(uname -m)"
      HOST=linux
    fi
    ;;
  *windows*)
    rustup target add "$TARGET" >/dev/null
    export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc
    cargo build --profile dist -p app-mcp --target "$TARGET"
    cp "$TARGET_DIR/$TARGET/dist/anovacraft-mcp.exe" "$STAGE/server/"
    PLATFORM=windows-x64
    HOST=win32
    ;;
  *)
    rustup target add "$TARGET" >/dev/null
    cargo build --profile dist -p app-mcp --target "$TARGET"
    cp "$TARGET_DIR/$TARGET/dist/anovacraft-mcp" "$STAGE/server/"
    PLATFORM="$TARGET"
    case "$TARGET" in
      *apple-darwin*) HOST=darwin ;;
      *linux*) HOST=linux ;;
      *) echo "error: no MCP bundle platform for $TARGET" >&2; exit 1 ;;
    esac
    ;;
esac

# The staged manifest names this bundle's version and its one platform (the
# file in packaging/ lists all three), so a host refuses a bundle built for
# another system instead of failing to start it.
sed -e "s/\"version\": \"[^\"]*\"/\"version\": \"$VERSION\"/" \
    -e "s/\"platforms\": \[[^]]*\]/\"platforms\": [\"$HOST\"]/" \
    packaging/mcpb/manifest.json > "$STAGE/manifest.json"
grep -q "\"platforms\": \[\"$HOST\"\]" "$STAGE/manifest.json" || { echo "error: could not set the platform in the manifest" >&2; exit 1; }
cp crates/app-gui/assets/icon-1024.png "$STAGE/icon.png"
cp COPYRIGHT LICENSE-APACHE LICENSE-MIT THIRD-PARTY-NOTICES.txt "$STAGE/"
OUT="$PWD/dist/anovacraft-$VERSION-$PLATFORM.mcpb"
rm -f "$OUT"
(cd "$STAGE" && zip -qr "$OUT" .)
echo "Built: $OUT"
