#!/usr/bin/env bash
# Archive AnovaCraft for iPad as a signed App Store build and, with --upload,
# send it to App Store Connect for TestFlight (see
# docs/developer/ipad-build.md).
#
#   ./scripts/archive-ios-app.sh --team TEAMID            # archive and export
#                                                         # dist/ios/AnovaCraft.ipa
#   ./scripts/archive-ios-app.sh --team TEAMID --upload   # archive and upload
#
# Needs Xcode signed in (Xcode ▸ Settings ▸ Accounts) to an Apple Developer
# Program account whose team is TEAMID, with the bundle ID com.anovacraft.ipad
# registered and an app record for it in App Store Connect. Signing is
# automatic: Xcode creates the Apple Distribution certificate and the App
# Store provisioning profile the first time if they are missing. To sign in
# with an App Store Connect API key instead of the Xcode account, set
# ASC_KEY_PATH (the .p8 file), ASC_KEY_ID and ASC_ISSUER_ID.
#
# The build number is the current time (YYYYMMDDHHMM), so every upload has a
# larger one than the last; override it with BUILD_NUMBER=… . The version is
# the workspace version in Cargo.toml.
set -euo pipefail
cd "$(dirname "$0")/.."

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
OUT=dist/ios
ARCHIVE="$OUT/AnovaCraft.xcarchive"
rm -rf "$ARCHIVE"
mkdir -p "$OUT"

AUTH=()
if [[ -n "${ASC_KEY_PATH:-}" ]]; then
  AUTH=(-authenticationKeyPath "$ASC_KEY_PATH" -authenticationKeyID "$ASC_KEY_ID"
        -authenticationKeyIssuerID "$ASC_ISSUER_ID")
fi

# The archive's build phase copies the web viewer (Publish as web app) and
# fails without it; build it now so the copy matches this version.
echo "== Building the web viewer"
./scripts/build-web-viewer.sh

echo "== Archiving AnovaCraft $VERSION ($BUILD_NUMBER) for iPad"
xcodebuild archive \
  -project ios/AnovaCraft.xcodeproj -scheme AnovaCraft -configuration Release \
  -destination 'generic/platform=iOS' -archivePath "$ARCHIVE" \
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
  echo "== Exporting $OUT/AnovaCraft.ipa"
fi
xcodebuild -exportArchive -archivePath "$ARCHIVE" -exportPath "$OUT" \
  -exportOptionsPlist "$OPTIONS" -allowProvisioningUpdates ${AUTH[@]+"${AUTH[@]}"}

if [[ $UPLOAD -eq 1 ]]; then
  echo "Uploaded build $BUILD_NUMBER. It appears under TestFlight in App Store Connect once processing finishes (usually 5 to 30 minutes)."
fi
