"""Cut the plot canvases the banners use from the Mac store screenshots.

    python3 scripts/store/crops.py <shots-folder> <crops-folder>

The boxes are in the pixels of the 2× Mac pictures that the ignored GUI
test `store_screenshots` writes to <shots-folder>/mac.
"""
import pathlib
import sys

from PIL import Image

BOXES = {
    "contour": ("response-surface.png", (600, 350, 1820, 980)),
    "canonical": ("discriminant.png", (590, 340, 1820, 1000)),
    "survival": ("survival.png", (590, 385, 1820, 1060)),
    "chart": ("control-chart-dark.png", (560, 373, 1880, 840)),
    "trace": ("bayes-model.png", (590, 359, 1820, 950)),
    "forecast": ("arima.png", (590, 388, 1820, 950)),
}

shots, out = pathlib.Path(sys.argv[1]) / "mac", pathlib.Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
for name, (picture, box) in BOXES.items():
    Image.open(shots / picture).convert("RGB").crop(box).save(out / f"{name}.png")
