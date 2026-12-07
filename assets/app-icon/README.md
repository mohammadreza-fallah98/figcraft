# FigIran app icon

The final FigIran brand mark supplied by the owner: a colourful rounded "F" on a dark navy field,
cropped tight around the letter and clipped to a rounded square (corner radius 22 % of the side).

## Files

- `figiran-<size>.png` (16, 32, 48, 64, 128, 256, 512, 1024): renders of the tile; `packaging/macos/package.sh`
  builds the `.icns` from them.
- `figiran.ico`: Windows icon, 16/24/32/48/64/128/256 px (PNG entries). `winresource` embeds it through
  `apps/figiran/build.rs` when `rc.exe` exists; otherwise `build-app.bat` (repo root) stamps it with `rcedit`.
- `hicolor/<size>/apps/ai.figiran.app.png` (16-512): Linux icon theme; the 256 px one is also the
  runtime window icon off macOS.
- `figiran.svg` (full: tile, glow), `figiran-small.svg` (simplified for tiny sizes), `hicolor/scalable/...svg`: hand-drawn vector
  redraws of the mark (viewBox 0 0 1024 1024); `cargo xtask icon` renders the rasters from `figiran.svg`.

The original 1254 px artwork is not kept in this repo. The icon is the owner's own artwork.

## Nightly icons

The Nightly build ships the same chameleon on a deeper field (`#019668`), so the two icons are
told apart at 16 px without a badge, crescent or letter. Nothing is upscaled: `figiran-1024.png`
is the only input, each frame is an area average of it, and only the field's contribution to each
pixel moves (ink, paper, shading and alpha are untouched).

- `figiran-nightly.png`: the 512 px frame the Linux packages use.
- `figiran-nightly-<size>.png` (16–1024): the frames; `packaging/macos/nightly.sh` copies the
  committed `figiran-nightly.icns` into the bundle instead of building one on the runner.
- `figiran-nightly.ico`: 32bpp DIB frames for 16–128 px and a PNG frame for 256; embedded in the
  Nightly `.exe` by `apps/figiran/build.rs`.
- `figiran-nightly.icns`: PNG slots for 16–1024, including the @2x ones.
- `nightly-provenance.json`: the input and output hashes, the palette, the method and the
  generator's own hash.

Regenerate with `python3 packaging/nightly-icons.py` (no image tool needed); `--check` reports
whether the committed files still match. `packaging/nightly-icon-tests.py` checks both containers,
the PNG CRCs and the provenance record.
