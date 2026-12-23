#!/usr/bin/env bash
# Build AnovaCraft for the iPad Simulator (see docs/developer/ipad-build.md).
#
#   ./scripts/build-ios-app.sh                  # build for the iPad Simulator,
#                                               # then open it there
#   ./scripts/build-ios-app.sh --simulator "iPad Air 11-inch (M3)"
#                                               # the same, on that simulator
#
# For a TestFlight or App Store build, see scripts/archive-ios-app.sh.
#
# To install on a real iPad, open ios/AnovaCraft.xcodeproj in Xcode, choose
# your Apple ID's team under Signing & Capabilities, pick the iPad and press
# Run; Xcode builds the application with scripts/build-intents-lib.sh and
# links it into the app's Swift executable, with the Shortcuts actions. A
# free Apple ID is enough (the app then has to be reinstalled every 7 days).
# This script's quick Simulator build leaves the Shortcuts actions out.
#
# Needs Xcode (not only the command-line tools) and the Rust iOS targets,
# which are added with rustup if missing. Apple-silicon Macs only for the
# simulator. Builds use the release profile: a debug build of the whole app
# is too slow on an iPad.
set -euo pipefail
cd "$(dirname "$0")/.."

APP_NAME="AnovaCraft"
DEPLOYMENT_TARGET="16.0"
BUNDLE_ID="com.anovacraft.ipad"

# Cargo run from inside Xcode must not see Xcode's build settings (SDKROOT
# and friends would make build scripts for the Mac compile against the iOS
# SDK), so it runs with a clean environment.
clean_cargo() {
  local path="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
  env -i HOME="$HOME" PATH="$path" USER="${USER:-}" TMPDIR="${TMPDIR:-/tmp}" \
    ${DEVELOPER_DIR:+DEVELOPER_DIR="$DEVELOPER_DIR"} \
    ${CARGO_TARGET_DIR:+CARGO_TARGET_DIR="$CARGO_TARGET_DIR"} \
    IPHONEOS_DEPLOYMENT_TARGET="$DEPLOYMENT_TARGET" \
    cargo "$@"
}

ensure_target() {
  local path="$HOME/.cargo/bin:$PATH"
  if PATH="$path" command -v rustup >/dev/null 2>&1 && ! PATH="$path" rustup target list --installed | grep -qx "$1"; then
    echo "Installing the $1 target"
    PATH="$path" rustup target add "$1"
  fi
}

# Build app-gui for Rust target $1; prints the executable's path.
build_binary() {
  ensure_target "$1" >&2
  echo "== Building app-gui for $1 (release)" >&2
  clean_cargo build --release -p app-gui --target "$1" >&2 || exit 1
  echo "${CARGO_TARGET_DIR:-target}/$1/release/app-gui"
}

# Compile the asset catalog (the app icon, drawn from one 1024-pixel image)
# into bundle $1 for platform $2 and add its icon entries to the bundle's
# Info.plist. Xcode does this itself for device builds.
add_icons() {
  local partial
  partial="$(mktemp -t anovacraft-icons).plist"
  xcrun actool ios/AnovaCraft/Assets.xcassets --compile "$1" --platform "$2" \
    --minimum-deployment-target "$DEPLOYMENT_TARGET" --target-device ipad \
    --app-icon AppIcon --output-partial-info-plist "$partial" \
    --output-format human-readable-text >/dev/null
  /usr/libexec/PlistBuddy -c "Merge $partial" "$1/Info.plist" >/dev/null
  rm -f "$partial"
}

SIMULATOR=""
if [[ "${1:-}" == "--simulator" ]]; then
  SIMULATOR="${2:-}"
elif [[ -n "${1:-}" ]]; then
  echo "usage: $0 [--simulator [device name]]" >&2
  exit 2
fi

VERSION="$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -1)"
BINARY="$(build_binary aarch64-apple-ios-sim)"

APP="dist/ios-simulator/$APP_NAME.app"
rm -rf "$APP"
mkdir -p "$APP"
cp "$BINARY" "$APP/$APP_NAME"
# The same Info.plist Xcode uses, with its build settings filled in.
sed -e "s/\$(EXECUTABLE_NAME)/$APP_NAME/" \
    -e "s/\$(PRODUCT_NAME)/$APP_NAME/" \
    -e "s/\$(PRODUCT_BUNDLE_IDENTIFIER)/$BUNDLE_ID/" \
    -e "s/\$(MARKETING_VERSION)/${VERSION:-1.0.0}/" \
    -e "s/\$(CURRENT_PROJECT_VERSION)/1/" \
    ios/AnovaCraft/Info.plist > "$APP/Info.plist"
plutil -insert MinimumOSVersion -string "$DEPLOYMENT_TARGET" "$APP/Info.plist"
plutil -insert UIDeviceFamily -json '[2]' "$APP/Info.plist"
plutil -insert CFBundleSupportedPlatforms -json '["iPhoneSimulator"]' "$APP/Info.plist"
add_icons "$APP" iphonesimulator
codesign --force --sign - "$APP" >/dev/null

# The named simulator, else a booted iPad, else the first available iPad.
udid_of() { grep -oE '\(([0-9A-F]{8}-([0-9A-F]{4}-){3}[0-9A-F]{12})\)' | head -1 | tr -d '()'; }
if [[ -n "$SIMULATOR" ]]; then
  UDID="$(xcrun simctl list devices available | grep -F "$SIMULATOR (" | udid_of || true)"
else
  UDID="$(xcrun simctl list devices booted | grep 'iPad' | udid_of || true)"
  [[ -n "$UDID" ]] || UDID="$(xcrun simctl list devices available | grep 'iPad' | udid_of || true)"
fi
if [[ -z "$UDID" ]]; then
  echo "No iPad simulator found. Add one in Xcode ▸ Settings ▸ Components (iOS), or name one with --simulator." >&2
  echo "The app is built at $APP." >&2
  exit 1
fi
echo "== Opening $APP_NAME on simulator $UDID"
xcrun simctl boot "$UDID" 2>/dev/null || true
# Xcode 27 replaced Simulator.app with DeviceHub; the window is optional.
open -a Simulator --args -CurrentDeviceUDID "$UDID" 2>/dev/null \
  || open -a "$(xcode-select -p)/../Applications/DeviceHub.app" 2>/dev/null \
  || echo "(No simulator window app found; the app still runs in the simulator.)"
xcrun simctl install "$UDID" "$APP"
xcrun simctl launch "$UDID" "$BUNDLE_ID"
