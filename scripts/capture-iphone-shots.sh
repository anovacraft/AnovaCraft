#!/usr/bin/env bash
# Take the pictures of the iPhone app's Quick Guide (docs/iphone-guide) and
# Reference Manual (docs/iphone-manual) in the iPhone Simulator, without
# tapping: each picture is the app launched straight onto one screen with
# `-demoSample` and `-demoScreen` (apple/AnovaCraftPhone/Demo.swift).
#
#   ./scripts/capture-iphone-shots.sh                # build, then take them all
#   ./scripts/capture-iphone-shots.sh --no-build     # use the last build
#   ./scripts/capture-iphone-shots.sh iphone-report  # only these pictures
#
# SIMULATOR names the device (default "iPhone 17 Pro"). Pictures are scaled
# to 590 pixels wide (the books show them at most 300 points wide) and
# written to both books' src/images folders. Needs a Mac with Xcode.
set -euo pipefail
cd "$(dirname "$0")/.."

simulator=${SIMULATOR:-"iPhone 17 Pro"}
bundle=com.anovacraft.ipad
derived=build/iphone
build=1
if [[ ${1:-} == --no-build ]]; then
  build=0
  shift
fi

# id | sample (start of its name) | screen
shots=(
  "iphone-projects|Silicon resistivity|projects"
  "iphone-form|Silicon resistivity|form:compare-groups"
  "iphone-report|Silicon resistivity|report"
  "iphone-data|Silicon resistivity|data"
  "iphone-analyses|Silicon resistivity|analyze"
  "iphone-manual||manual"
  "iphone-design||design:central-composite"
  "iphone-graph|Silicon resistivity|graph"
)

if [[ $build == 1 ]]; then
  xcodebuild -project ios/AnovaCraft.xcodeproj -scheme AnovaCraft \
    -destination "platform=iOS Simulator,name=$simulator" \
    -derivedDataPath "$derived" CODE_SIGNING_ALLOWED=NO build
fi
app=$(find "$derived/Build/Products" -maxdepth 2 -name 'AnovaCraft.app' -path '*iphonesimulator*' | head -1)
[[ -n $app ]] || { echo "No Simulator build in $derived; run without --no-build" >&2; exit 1; }

xcrun simctl boot "$simulator" 2>/dev/null || true
xcrun simctl bootstatus "$simulator" -b >/dev/null
xcrun simctl ui "$simulator" appearance light
xcrun simctl status_bar "$simulator" override --time 9:41 --batteryState charged --batteryLevel 100 \
  --cellularBars 4 --wifiBars 3
xcrun simctl install "$simulator" "$app"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for entry in "${shots[@]}"; do
  IFS='|' read -r id sample screen <<<"$entry"
  if [[ $# -gt 0 && " $* " != *" $id "* ]]; then
    continue
  fi
  echo "== $id ($screen)"
  xcrun simctl terminate "$simulator" "$bundle" 2>/dev/null || true
  args=(-demoScreen "$screen")
  [[ -n $sample ]] && args=(-demoSample "$sample" "${args[@]}")
  xcrun simctl launch "$simulator" "$bundle" "${args[@]}" >/dev/null
  # Opening a sample runs its reports; give the screen time to settle.
  sleep 6
  xcrun simctl io "$simulator" screenshot "$work/$id.png" >/dev/null
  sips --resampleWidth 590 "$work/$id.png" --out "$work/$id.png" >/dev/null
  for book in docs/iphone-guide docs/iphone-manual; do
    mkdir -p "$book/src/images"
    cp "$work/$id.png" "$book/src/images/$id.png"
  done
done
xcrun simctl terminate "$simulator" "$bundle" 2>/dev/null || true
xcrun simctl status_bar "$simulator" clear
echo "Pictures written to docs/iphone-guide/src/images and docs/iphone-manual/src/images"
