#!/usr/bin/env bash
# Type-check the Swift code of the iPhone, iPad and Mac App Store apps
# (apple/) without building the Rust library or signing anything, so a
# pull request that breaks those apps fails its checks. Takes about a
# minute; needs Xcode with the iOS platform installed.
#
#   ./scripts/check-apple-apps.sh
set -euo pipefail
cd "$(dirname "$0")/.."

# Files a project compiles: every Swift file its build phase names.
sources() {
  local name path
  grep -oE '/\* [A-Za-z0-9_+-]+\.swift in Sources \*/ = ' "$1/AnovaCraft.xcodeproj/project.pbxproj" |
    sed -E 's|/\* (.*) in Sources.*|\1|' | sort -u | while read -r name; do
      path="$(find apple -name "$name")"
      if [[ -z "$path" ]]; then
        echo "$1/AnovaCraft.xcodeproj lists $name, which is not under apple/" >&2
        exit 1
      fi
      echo "$path"
    done
}

# check <project folder> <SDK> <target triple>
check() {
  local files=() f list
  list="$(sources "$1")"
  while read -r f; do files+=("$f"); done <<<"$list"
  echo "== Checking ${#files[@]} Swift files for $3"
  xcrun --sdk "$2" swiftc -typecheck -swift-version 5 -target "$3" \
    -module-name AnovaCraft \
    -import-objc-header apple/AnovaCraftIntents/AnovaCraftAgent.h \
    "${files[@]}"
}

# A Swift file nobody compiles is a file someone forgot to add to Xcode.
unlisted="$(comm -23 <(find apple -name '*.swift' | sort) <({ sources ios; sources macos; } | sort -u))"
if [[ -n "$unlisted" ]]; then
  echo "In no Xcode project: $unlisted" >&2
  exit 1
fi

check ios iphonesimulator arm64-apple-ios16.0-simulator
check macos macosx arm64-apple-macos13.0
