#!/usr/bin/env bash
# Render the pictures of both user manuals (docs/manual and docs/guide) from
# the running app, at one fixed 1440 × 900 window, into
# docs/manual/src/images (the Quick Guide's guide-* pictures then move to
# docs/guide/src/images).
#
#   ./scripts/capture-manual-shots.sh                    # every picture
#   ./scripts/capture-manual-shots.sh pareto-chart arima # only these
#
# Needs a GPU driver or a software one (on Linux: apt-get install
# mesa-vulkan-drivers). The pictures are listed in
# crates/app-gui/src/app/gui_tests/manual.rs.
set -euo pipefail
cd "$(dirname "$0")/.."
only=$(IFS=,; echo "$*")
ANOVACRAFT_GUI_SHOTS="${ANOVACRAFT_GUI_SHOTS:-$PWD/docs/manual/src/images}" \
MANUAL_SHOTS="$only" \
  cargo test -p app-gui manual_screenshots -- --ignored --nocapture

# Pictures taken partway through ordinary GUI tests (manual.rs TEST_SHOTS).
listing=$(MANUAL_SHOTS="$only" cargo test -p app-gui print_test_shots -- --ignored --nocapture)
tests=$(sed -n 's/^TEST_SHOTS //p' <<<"$listing")
if [[ -n "$tests" ]]; then
  # A test may fail after its picture is taken, since the window is resized
  # for it; its pictures are still written. Its output is above.
  # shellcheck disable=SC2086
  ANOVACRAFT_GUI_SHOTS="${ANOVACRAFT_GUI_SHOTS:-$PWD/docs/manual/src/images}" MANUAL_TEST_SHOTS=1 \
    cargo test -p app-gui -- --test-threads=2 $tests ||
    echo "warning: a picture-taking test failed (output above); pictures taken before the failure are written" >&2
fi

# The Quick Guide's pictures (guide-*) live in its own images folder.
dir="${ANOVACRAFT_GUI_SHOTS:-$PWD/docs/manual/src/images}"
if [[ -z "${ANOVACRAFT_GUI_SHOTS:-}" ]]; then
  for png in "$dir"/guide-*.png; do
    [[ -e "$png" ]] && mv "$png" docs/guide/src/images/
  done
fi

# Shrink the pictures (a 256-colour palette suits screenshots and keeps the
# repository small), when Python's imaging library is installed.
if ! python3 -c 'import PIL' 2>/dev/null; then
  echo "Pillow is not installed (pip install pillow); pictures left uncompressed" >&2
  exit 0
fi
python3 - "$dir" docs/guide/src/images "$@" <<'PY'
import pathlib, sys
from PIL import Image
folders, only = [pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])], set(sys.argv[3:])
for png in sorted(p for folder in folders for p in folder.glob("*.png")):
    if only and png.stem not in only:
        continue
    with Image.open(png) as im:
        if im.mode == "P":
            continue
        small = im.convert("RGB").quantize(colors=256, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    small.save(png, optimize=True)
PY
