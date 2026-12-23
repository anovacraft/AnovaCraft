#!/usr/bin/env bash
# Build libapp_intents.a (crates/app-intents with its `app` feature: the
# whole application, plus the C interface its Shortcuts actions call) for
# the iPad and Mac App Store app targets, whose Swift executable links it.
# Xcode runs it as the app target's first build phase:
#
#   scripts/build-intents-lib.sh --xcode-phase
#
# which builds for the platform being built and puts the library in
# target/intents/$PLATFORM_NAME/, where the target's LIBRARY_SEARCH_PATHS
# point, with link-flags.txt beside it: the system frameworks and libraries
# the Rust code needs, which the target's OTHER_LDFLAGS read. By hand:
# scripts/build-intents-lib.sh <platform>, with platform iphoneos,
# iphonesimulator or macosx. The Mac library is Apple silicon only.
set -euo pipefail
cd "$(dirname "$0")/.."

PLATFORM="${PLATFORM_NAME:-${2:-}}"
[[ "${1:-}" != "--xcode-phase" ]] && PLATFORM="${1:-$PLATFORM}"

# Archives (DEBUG_INFORMATION_FORMAT = dwarf-with-dsym) carry crash symbols:
# the library keeps line tables, which Xcode's dSYM of the app picks up.
SYMBOLS=""
[[ "${DEBUG_INFORMATION_FORMAT:-}" == "dwarf-with-dsym" ]] && SYMBOLS=1

# The App Group the Mac app shares with AI assistants' relay (`AnovaCraft
# mcp`, see crates/app-mcp/src/sandbox.rs), in the team-prefixed form macOS
# uses, built in so the team ID is never written in the sources.
APP_GROUP=""
[[ "$PLATFORM" == "macosx" && -n "${DEVELOPMENT_TEAM:-}" ]] && APP_GROUP="$DEVELOPMENT_TEAM.com.anovacraft.agents"

# Xcode's environment (SDKROOT, deployment targets, linker flags) confuses
# cargo's own builds of host tools, so cargo runs with a clean one.
clean_cargo() {
  local path="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
  env -i HOME="$HOME" PATH="$path" USER="${USER:-}" TMPDIR="${TMPDIR:-/tmp}" \
    ${DEVELOPER_DIR:+DEVELOPER_DIR="$DEVELOPER_DIR"} \
    ${CARGO_TARGET_DIR:+CARGO_TARGET_DIR="$CARGO_TARGET_DIR"} \
    IPHONEOS_DEPLOYMENT_TARGET="${IPHONEOS_DEPLOYMENT_TARGET:-16.0}" \
    MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-13.0}" \
    ${APP_GROUP:+ANOVACRAFT_APP_GROUP="$APP_GROUP"} \
    ${SYMBOLS:+CARGO_PROFILE_DIST_DEBUG=line-tables-only} \
    cargo "$@"
}

OUT="target/intents/$PLATFORM"
mkdir -p "$OUT"

# Build for Rust target $1 into $OUT, with the link flags.
build() {
  local path="$HOME/.cargo/bin:$PATH"
  if PATH="$path" command -v rustup >/dev/null 2>&1; then
    PATH="$path" rustup target add "$1" >/dev/null
  fi
  echo "== Building AnovaCraft (app-intents, dist profile) for $1"
  # rustc names the native libraries a static library needs only when it
  # links it; when cargo finds the library up to date it says nothing, and
  # the flags written last time still hold.
  local log
  log="$(mktemp -t anovacraft-lib)"
  clean_cargo rustc --profile dist -p app-intents --features app --lib --crate-type staticlib \
    --target "$1" -- --print native-static-libs 2>&1 | tee "$log" >&2
  [[ "${PIPESTATUS[0]}" == 0 ]] || { rm -f "$log"; exit 1; }
  local flags
  flags="$(sed -n 's/.*native-static-libs: //p' "$log" | tail -1)"
  rm -f "$log"
  [[ -n "$flags" ]] && echo "$flags" > "$OUT/link-flags.txt"
  [[ -f "$OUT/link-flags.txt" ]] || { echo "error: no link flags for $1; remove target/$1/dist and build again" >&2; exit 1; }
  cp "${CARGO_TARGET_DIR:-target}/$1/dist/libapp_intents.a" "$OUT/"
}

case "$PLATFORM" in
  iphoneos) build aarch64-apple-ios ;;
  iphonesimulator) build aarch64-apple-ios-sim ;;
  macosx) build aarch64-apple-darwin ;;
  *) echo "error: unknown platform '$PLATFORM' (iphoneos, iphonesimulator or macosx)" >&2; exit 1 ;;
esac
echo "Built $OUT/libapp_intents.a"

# In Xcode, also put in the app what the iPhone's Publish as web app copies:
# the licence notices and the web viewer that scripts/build-web-viewer.sh
# builds (target/web-viewer). A Debug build without the viewer only warns;
# a Release device build (what archive-ios-app.sh makes, which builds the
# viewer first) fails without it, so an iPhone/iPad archive never ships
# without one. (The Mac archive puts its own fresh copy in, in
# archive-macos-app.sh.)
if [[ "${1:-}" == "--xcode-phase" && -n "${TARGET_BUILD_DIR:-}" && -n "${UNLOCALIZED_RESOURCES_FOLDER_PATH:-}" ]]; then
  resources="$TARGET_BUILD_DIR/$UNLOCALIZED_RESOURCES_FOLDER_PATH"
  mkdir -p "$resources"
  cp THIRD-PARTY-NOTICES.txt "$resources/"
  viewer="${CARGO_TARGET_DIR:-target}/web-viewer"
  if [[ -f "$viewer/anovacraft_viewer.js" && -f "$viewer/anovacraft_viewer_bg.wasm" ]]; then
    mkdir -p "$resources/web-viewer"
    cp "$viewer/anovacraft_viewer.js" "$viewer/anovacraft_viewer_bg.wasm" "$resources/web-viewer/"
  elif [[ "${CONFIGURATION:-}" == Release && "$PLATFORM" == iphoneos ]]; then
    echo "error: no web viewer in $viewer; run scripts/build-web-viewer.sh first (Publish as web app needs it)" >&2
    exit 1
  else
    echo "warning: no web viewer in $viewer, so Publish as web app will not work in this build (scripts/build-web-viewer.sh builds it)"
  fi
fi
