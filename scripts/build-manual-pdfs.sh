#!/usr/bin/env bash
# Build the PDFs of the manuals that the app carries (Help ▸ Quick guide and
# Help ▸ Reference manual, and the iPhone app's own Quick Guide and Reference
# Manual) into crates/app-gui/assets/manuals/, with the docs stamp the app's
# tests compare against the Markdown. Run it in every change that touches
# docs/manual, docs/guide, docs/iphone-guide, docs/iphone-manual,
# docs/formulas.md or docs/scripting.md, and commit the files it writes.
#
#   ./scripts/build-manual-pdfs.sh
#
# Needs mdBook 0.4.40 (`mdbook`, or MDBOOK=/path/to/mdbook) and Node with
# Playwright and its Chromium (npm install -g playwright; npx playwright
# install chromium). MANUAL_IMAGE_WIDTH and MANUAL_JPEG_QUALITY tune how the
# screenshots are compressed (defaults 1100 and 0.65).
set -euo pipefail
cd "$(dirname "$0")/.."

mdbook=${MDBOOK:-mdbook}
out=crates/app-gui/assets/manuals
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$out"

"$mdbook" build docs/guide -d "$work/guide"
"$mdbook" build docs/manual -d "$work/manual"
node scripts/book-pdf.mjs "$work/guide" "$out/quick-guide.pdf" "AnovaCraft Quick Guide" docs/guide/src
node scripts/book-pdf.mjs "$work/manual" "$out/reference-manual.pdf" "AnovaCraft Reference Manual" docs/manual/src
for book in iphone-guide iphone-manual; do "$mdbook" build "docs/$book" -d "$work/$book"; done
node scripts/book-pdf.mjs "$work/iphone-guide" "$out/iphone-quick-guide.pdf" "AnovaCraft for iPhone: Quick Guide" docs/iphone-guide/src
node scripts/book-pdf.mjs "$work/iphone-manual" "$out/iphone-reference-manual.pdf" \
  "AnovaCraft for iPhone: Reference Manual" docs/iphone-manual/src
node scripts/manual-stamp.mjs > "$out/docs-stamp.txt"
ls -lh "$out"
