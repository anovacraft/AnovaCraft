# App Store pictures

Screenshots and promotional artwork for the App Store listing (Mac and iPad,
one universal purchase), rendered from the app itself.

```sh
# 1. The app's screens, at 2× (needs a GPU driver or Mesa lavapipe on Linux).
ANOVACRAFT_GUI_SHOTS=/tmp/store cargo test -p app-gui store_screenshots -- --ignored --nocapture
# 2. Captions and frames, at App Store Connect's sizes (captions in captions.json).
node scripts/store/compose.mjs /tmp/store /tmp/store-out
# 3. Search-result and product-page header art.
python3 scripts/store/crops.py /tmp/store /tmp/store-crops
node scripts/store/banners.mjs /tmp/store-crops /tmp/store-out/banners
```

`STORE_SHOTS=a,b` takes only those screens; `STORE_DEVICES=mac` or `ipad`
only one device. The screens are listed in
`crates/app-gui/src/app/gui_tests/store_shots.rs`; the iPad ones use the
touch layout the iPad version starts in.

Sizes (App Store Connect, checked 2026-12-16):

| Picture | Size | Notes |
|---|---|---|
| Mac screenshots | 2880 × 1800 | 16:10; up to 10 |
| iPad 13-inch screenshots | 2752 × 2064 | landscape; up to 10; used for every iPad size |
| Search results art | 3840 × 2560 | 3:2; key art inside 2168 × 1030 at (836, 765) |
| Product page header art | 3840 × 1646 | 21:9; key art inside 1646 × 661 at (1097, 493) |
| Universal art (both) | 5244 × 2950 | 16:9; key art inside 1402 × 962 at (1921, 660) |

No picture may have an alpha channel; the scripts write opaque PNGs.
