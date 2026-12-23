#!/usr/bin/env bash
# Build "AnovaCraft.app" for macOS from this workspace.
#
#   ./scripts/build-macos-app.sh            # app for this Mac's architecture
#   ./scripts/build-macos-app.sh universal  # one app for Apple silicon and Intel
#
# The app is built with the `dist` profile (thin LTO, one codegen unit:
# slower to build than --release, faster to run) and written to dist/. A zip
# of the app for downloads is written beside it.
#
# Signing. By default the app gets an ad-hoc signature only, so macOS asks the
# first time it is opened (System Settings ▸ Privacy & Security ▸ Open Anyway,
# or right-click ▸ Open on macOS 14 and earlier). To sign it with a Developer
# ID certificate from your keychain and have Apple notarize it, set:
#
#   ANOVACRAFT_SIGN_IDENTITY   the certificate, as `security find-identity -v
#                              -p codesigning` lists it, or just
#                              "Developer ID Application" when the keychain
#                              holds one such certificate
#   ANOVACRAFT_NOTARY_PROFILE  a notarytool keychain profile (made once with
#                              `xcrun notarytool store-credentials`); leave it
#                              unset to sign without notarizing
#
#   ANOVACRAFT_SIGN_IDENTITY="Developer ID Application" \
#   ANOVACRAFT_NOTARY_PROFILE=anovacraft-notary \
#     ./scripts/build-macos-app.sh universal
#
# The identity and credentials stay in the keychain and the environment; never
# write them into this repository.
set -euo pipefail
cd "$(dirname "$0")/.."

APP_NAME="AnovaCraft"
BUNDLE_ID="org.anovacraft.app"
# The version lives in the workspace manifest ([workspace.package]).
VERSION="$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -1)"
VERSION="${VERSION:-1.0.0}"

SIGN_IDENTITY="${ANOVACRAFT_SIGN_IDENTITY:-}"
NOTARY_PROFILE="${ANOVACRAFT_NOTARY_PROFILE:-}"
if [[ -n "$NOTARY_PROFILE" && -z "$SIGN_IDENTITY" ]]; then
  echo "ANOVACRAFT_NOTARY_PROFILE needs ANOVACRAFT_SIGN_IDENTITY: Apple notarizes only Developer ID-signed apps." >&2
  exit 1
fi
if [[ -n "$SIGN_IDENTITY" ]]; then
  # Fail before the long build when the certificate is missing.
  if ! security find-identity -v -p codesigning | grep -qF "$SIGN_IDENTITY"; then
    echo "No valid signing identity matching \"$SIGN_IDENTITY\" in the keychain." >&2
    echo "Installed identities (security find-identity -v -p codesigning):" >&2
    security find-identity -v -p codesigning >&2 || true
    exit 1
  fi
  if [[ -n "$NOTARY_PROFILE" ]] && ! xcrun notarytool history --keychain-profile "$NOTARY_PROFILE" >/dev/null 2>&1; then
    echo "The notarytool profile \"$NOTARY_PROFILE\" is missing or its credentials are refused." >&2
    echo "Make it with: xcrun notarytool store-credentials $NOTARY_PROFILE --apple-id <Apple ID> --team-id <team ID>" >&2
    exit 1
  fi
fi

TARGET_DIR="${CARGO_TARGET_DIR:-target}"
ARCH_LABEL="$(uname -m)"
if [[ "${1:-}" == "universal" ]]; then
  ARCH_LABEL=universal
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  cargo build --profile dist -p app-gui --target aarch64-apple-darwin
  cargo build --profile dist -p app-gui --target x86_64-apple-darwin
  mkdir -p "$TARGET_DIR/universal"
  lipo -create -output "$TARGET_DIR/universal/app-gui" \
    "$TARGET_DIR/aarch64-apple-darwin/dist/app-gui" "$TARGET_DIR/x86_64-apple-darwin/dist/app-gui"
  BINARY="$TARGET_DIR/universal/app-gui"
else
  cargo build --profile dist -p app-gui
  BINARY="$TARGET_DIR/dist/app-gui"
fi

APP="dist/$APP_NAME.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources/examples"
cp "$BINARY" "$APP/Contents/MacOS/$APP_NAME"
# No separate helper for AI agents: assistants start the app itself as
# `AnovaCraft mcp` (Settings ▸ AI agents shows the configuration).
cp -R examples/. "$APP/Contents/Resources/examples/"
# Licences: AnovaCraft's own and the third-party notices (also built into the
# binary, under Help ▸ About AnovaCraft ▸ Open-source licences).
cp COPYRIGHT LICENSE-APACHE LICENSE-MIT THIRD-PARTY-NOTICES.txt "$APP/Contents/Resources/"
# The web viewer that File ▸ Publish as web app… copies into the folder it
# writes (the app built for WebAssembly; a few minutes the first time).
# ANOVACRAFT_NO_WEB_VIEWER=1 leaves it out for a quicker test build.
if [[ -z "${ANOVACRAFT_NO_WEB_VIEWER:-}" ]]; then
  ./scripts/build-web-viewer.sh --copy-to "$APP/Contents/Resources/web-viewer"
fi

# App icon: an .icns built from the 1024-pixel artwork.
ICONSET="$(mktemp -d)/AppIcon.iconset"
mkdir -p "$ICONSET"
SRC=crates/app-gui/assets/icon-1024.png
for size in 16 32 128 256 512; do
  sips -z $size $size "$SRC" --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
  sips -z $((size * 2)) $((size * 2)) "$SRC" --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>$APP_NAME</string>
  <key>CFBundleDisplayName</key><string>$APP_NAME</string>
  <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleExecutable</key><string>$APP_NAME</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
  <!-- AnovaCraft projects (.acraft) belong to this app; data files can be opened with it. -->
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key><string>AnovaCraft Project</string>
      <key>CFBundleTypeRole</key><string>Editor</string>
      <key>LSHandlerRank</key><string>Owner</string>
      <key>CFBundleTypeIconFile</key><string>AppIcon</string>
      <key>LSItemContentTypes</key><array><string>org.anovacraft.project</string></array>
    </dict>
    <dict>
      <key>CFBundleTypeName</key><string>AnovaCraft Project Template</string>
      <key>CFBundleTypeRole</key><string>Editor</string>
      <key>LSHandlerRank</key><string>Owner</string>
      <key>CFBundleTypeIconFile</key><string>AppIcon</string>
      <key>LSItemContentTypes</key><array><string>org.anovacraft.project-template</string></array>
    </dict>
    <dict>
      <key>CFBundleTypeName</key><string>Data File</string>
      <key>CFBundleTypeRole</key><string>Viewer</string>
      <key>LSHandlerRank</key><string>Alternate</string>
      <key>LSItemContentTypes</key>
      <array>
        <string>public.comma-separated-values-text</string>
        <string>public.tab-separated-values-text</string>
        <string>public.json</string>
        <string>org.openxmlformats.spreadsheetml.sheet</string>
        <string>com.microsoft.excel.xls</string>
        <string>org.oasis-open.opendocument.spreadsheet</string>
        <string>org.anovacraft.excel-macro-workbook</string>
        <string>org.anovacraft.excel-binary-workbook</string>
      </array>
    </dict>
  </array>
  <key>UTExportedTypeDeclarations</key>
  <array>
    <dict>
      <key>UTTypeIdentifier</key><string>org.anovacraft.project</string>
      <key>UTTypeDescription</key><string>AnovaCraft Project</string>
      <key>UTTypeIconFile</key><string>AppIcon</string>
      <key>UTTypeConformsTo</key><array><string>public.data</string><string>public.content</string></array>
      <key>UTTypeTagSpecification</key>
      <dict><key>public.filename-extension</key><array><string>acraft</string></array></dict>
    </dict>
    <dict>
      <key>UTTypeIdentifier</key><string>org.anovacraft.project-template</string>
      <key>UTTypeDescription</key><string>AnovaCraft Project Template</string>
      <key>UTTypeIconFile</key><string>AppIcon</string>
      <key>UTTypeConformsTo</key><array><string>public.data</string><string>public.content</string></array>
      <key>UTTypeTagSpecification</key>
      <dict><key>public.filename-extension</key><array><string>acrafttemplate</string></array></dict>
    </dict>
  </array>
  <!-- Excel workbook forms with no system-declared type: macro-enabled (.xlsm) and binary (.xlsb). -->
  <key>UTImportedTypeDeclarations</key>
  <array>
    <dict>
      <key>UTTypeIdentifier</key><string>org.anovacraft.excel-macro-workbook</string>
      <key>UTTypeDescription</key><string>Excel Macro-Enabled Workbook</string>
      <key>UTTypeConformsTo</key><array><string>public.data</string></array>
      <key>UTTypeTagSpecification</key>
      <dict><key>public.filename-extension</key><array><string>xlsm</string></array></dict>
    </dict>
    <dict>
      <key>UTTypeIdentifier</key><string>org.anovacraft.excel-binary-workbook</string>
      <key>UTTypeDescription</key><string>Excel Binary Workbook</string>
      <key>UTTypeConformsTo</key><array><string>public.data</string></array>
      <key>UTTypeTagSpecification</key>
      <dict><key>public.filename-extension</key><array><string>xlsb</string></array></dict>
    </dict>
  </array>
</dict>
</plist>
PLIST

ZIP="dist/$APP_NAME-$VERSION-macos-$ARCH_LABEL.zip"

if [[ -z "$SIGN_IDENTITY" ]]; then
  # Ad-hoc signature so Apple silicon will launch it locally.
  codesign --force --deep --sign - "$APP"
else
  # Developer ID signature with the hardened runtime and a secure timestamp,
  # both required for notarization. Code is signed from the inside out (any
  # nested executable or library first, the bundle last) rather than with
  # --deep, which Apple advises against for distribution.
  echo "Signing with \"$SIGN_IDENTITY\"…"
  while IFS= read -r -d '' file; do
    [[ "$file" == "$APP/Contents/MacOS/$APP_NAME" ]] && continue
    if file -b "$file" | grep -q "Mach-O"; then
      codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" "$file"
    fi
  done < <(find "$APP/Contents" -type f -print0)
  codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" "$APP"
  codesign --verify --strict --verbose=2 "$APP"

  if [[ -n "$NOTARY_PROFILE" ]]; then
    # Apple takes the app as a zip, checks it (usually a few minutes) and
    # records a ticket; stapling the ticket to the app lets Gatekeeper accept
    # it offline. The download zip is made afterwards so it holds the ticket.
    echo "Submitting to Apple's notary service (profile $NOTARY_PROFILE)…"
    SUBMIT_ZIP="$(mktemp -d)/$APP_NAME-notarize.zip"
    ditto -c -k --keepParent "$APP" "$SUBMIT_ZIP"
    RESULT="$(xcrun notarytool submit "$SUBMIT_ZIP" --keychain-profile "$NOTARY_PROFILE" \
      --wait --output-format json)" || true
    rm -f "$SUBMIT_ZIP"
    STATUS="$(printf '%s' "$RESULT" | sed -n 's/.*"status" *: *"\([^"]*\)".*/\1/p')"
    SUBMISSION="$(printf '%s' "$RESULT" | sed -n 's/.*"id" *: *"\([^"]*\)".*/\1/p')"
    if [[ "$STATUS" != "Accepted" ]]; then
      echo "Notarization failed (status: ${STATUS:-unknown})." >&2
      printf '%s\n' "$RESULT" >&2
      [[ -n "$SUBMISSION" ]] && echo "Apple's log: xcrun notarytool log $SUBMISSION --keychain-profile $NOTARY_PROFILE" >&2
      exit 1
    fi
    xcrun stapler staple "$APP"
    xcrun stapler validate "$APP"
    spctl --assess --type execute --verbose=2 "$APP"
    echo "Notarized and stapled (submission $SUBMISSION)."
  else
    echo "Signed but not notarized: set ANOVACRAFT_NOTARY_PROFILE to notarize."
  fi
fi

# Tell Finder and the Dock about the (possibly changed) icon: macOS caches app
# icons by bundle and otherwise keeps showing a blank or outdated one.
touch "$APP"
LSREGISTER=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
[[ -x "$LSREGISTER" ]] && "$LSREGISTER" -f "$APP" >/dev/null 2>&1 || true

# A zip for downloads (ditto keeps the bundle's signature, stapled ticket and
# attributes).
rm -f "$ZIP"
ditto -c -k --keepParent "$APP" "$ZIP"

echo "Built: $APP"
echo "Zipped: $ZIP"
echo "Install by dragging it to /Applications, or run: open \"$APP\""
