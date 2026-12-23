#!/usr/bin/env bash
# Archive AnovaCraft for the Mac App Store (sandboxed, Apple silicon) and, with
# --upload, send it to App Store Connect for TestFlight (see
# docs/developer/building.md). For a Developer ID build to
# share outside the store, use scripts/build-macos-app.sh instead.
#
#   ./scripts/archive-macos-app.sh --team TEAMID            # archive and export
#                                                           # dist/macos-store/AnovaCraft.pkg
#   ./scripts/archive-macos-app.sh --team TEAMID --upload   # archive and upload
#   ./scripts/archive-macos-app.sh --xcode-phase            # run by macos/AnovaCraft.xcodeproj
#
# Needs Xcode signed in (Xcode ▸ Settings ▸ Accounts) to the Apple Developer
# Program team TEAMID and the App Store Connect app record for the bundle ID
# com.anovacraft.ipad with the macOS platform added (the Mac and iPad apps
# share one record, a universal purchase). Signing is automatic: Xcode makes
# the distribution certificates and the Mac App Store profile when they are
# missing. To sign in with an App Store Connect API key instead of the Xcode
# account, set ASC_KEY_PATH (the .p8 file), ASC_KEY_ID and ASC_ISSUER_ID.
#
# The build number is the current time (YYYYMMDDHHMM), so every upload has a
# larger one than the last; override it with BUILD_NUMBER=… . The version is
# the workspace version in Cargo.toml.
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ "${1:-}" == "--xcode-phase" ]]; then
  # Xcode has built the app (its Swift executable links the application,
  # built by scripts/build-intents-lib.sh) and will sign it after this
  # phase: add the sample data, licences and web viewer.
  resources="$TARGET_BUILD_DIR/$UNLOCALIZED_RESOURCES_FOLDER_PATH"
  mkdir -p "$resources/examples"
  cp -R examples/. "$resources/examples/"
  cp COPYRIGHT LICENSE-APACHE LICENSE-MIT THIRD-PARTY-NOTICES.txt "$resources/"
  # The web viewer Publish as web app… copies (see build-web-viewer.sh).
  if [[ -z "${ANOVACRAFT_NO_WEB_VIEWER:-}" ]]; then
    env -i HOME="$HOME" PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin" \
      USER="${USER:-}" TMPDIR="${TMPDIR:-/tmp}" ${CARGO_TARGET_DIR:+CARGO_TARGET_DIR="$CARGO_TARGET_DIR"} \
      ./scripts/build-web-viewer.sh --copy-to "$resources/web-viewer"
  fi
  exit 0
fi

TEAM=""
UPLOAD=0
while [[ $# -gt 0 ]]; do
  case "$1" in
    --team) TEAM="${2:-}"; shift 2 ;;
    --upload) UPLOAD=1; shift ;;
    *) echo "usage: $0 --team TEAMID [--upload]" >&2; exit 2 ;;
  esac
done
if [[ -z "$TEAM" ]]; then
  echo "usage: $0 --team TEAMID [--upload]" >&2
  echo "(the team ID is the ten-character code under Membership details at developer.apple.com/account)" >&2
  exit 2
fi

VERSION="$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -1)"
BUILD_NUMBER="${BUILD_NUMBER:-$(date +%Y%m%d%H%M)}"
OUT=dist/macos-store
ARCHIVE="$OUT/AnovaCraft.xcarchive"
rm -rf "$ARCHIVE"
mkdir -p "$OUT"

AUTH=()
if [[ -n "${ASC_KEY_PATH:-}" ]]; then
  AUTH=(-authenticationKeyPath "$ASC_KEY_PATH" -authenticationKeyID "$ASC_KEY_ID"
        -authenticationKeyIssuerID "$ASC_ISSUER_ID")
fi

echo "== Archiving AnovaCraft $VERSION ($BUILD_NUMBER) for the Mac App Store"
xcodebuild archive \
  -project macos/AnovaCraft.xcodeproj -scheme AnovaCraft -configuration Release \
  -destination 'generic/platform=macOS' -archivePath "$ARCHIVE" \
  -allowProvisioningUpdates ${AUTH[@]+"${AUTH[@]}"} \
  DEVELOPMENT_TEAM="$TEAM" MARKETING_VERSION="${VERSION:-1.0.0}" \
  CURRENT_PROJECT_VERSION="$BUILD_NUMBER"

OPTIONS="$(mktemp -t anovacraft-export).plist"
trap 'rm -f "$OPTIONS"' EXIT
DESTINATION=export
[[ $UPLOAD -eq 1 ]] && DESTINATION=upload
cat > "$OPTIONS" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>method</key><string>app-store-connect</string>
  <key>destination</key><string>$DESTINATION</string>
  <key>teamID</key><string>$TEAM</string>
  <key>signingStyle</key><string>automatic</string>
  <key>manageAppVersionAndBuildNumber</key><false/>
  <key>uploadSymbols</key><true/>
</dict>
</plist>
EOF

if [[ $UPLOAD -eq 1 ]]; then
  echo "== Uploading to App Store Connect"
else
  echo "== Exporting $OUT/AnovaCraft.pkg"
fi
xcodebuild -exportArchive -archivePath "$ARCHIVE" -exportPath "$OUT" \
  -exportOptionsPlist "$OPTIONS" -allowProvisioningUpdates ${AUTH[@]+"${AUTH[@]}"}

if [[ $UPLOAD -eq 1 ]]; then
  echo "Uploaded build $BUILD_NUMBER. It appears under TestFlight (macOS) in App Store Connect once processing finishes."
fi
