# Pals avatar PNG square crop (r41 lane PALS)

Base: `origin/main` ef3c807. v1 judge: koko
`6b5042c` v0.5.0 (still latest main at lane start
per r40 report). Avoided other lanes'
group-settings / portraits / banner. Picked from
the owed lists (`docs/pals-create-r38.md`,
`docs/palsset-r40.md`): "PNG centre-square crop
before upload (v1 `squarePng.ts`); picked images
go as-is" — owed in both create and settings,
since both ride `read_avatar_image`.

## Audit (before)

- `read_avatar_image` sent PNG/JPEG/WebP bytes
  exactly as picked and checked the 5 MB cap
  before any crop. v1 `readAvatarImage`
  (`AvatarPicker.tsx`) crops a PNG to its centred
  square first, then applies the cap — so a wide
  PNG over 5 MB that crops under it was refused
  here and accepted in v1, and every uploaded PNG
  avatar kept its full frame instead of the
  centred square (max 512 a side).

## Landed

- `src/pals_square_png.rs`: v1 `squarePng.ts`
  ported case for case — decode 8-bit
  non-interlaced grayscale/RGB/palette(+tRNS)/
  gray+alpha/RGBA PNGs (all five row filters,
  Paeth included, 40M-pixel cap), centred square,
  nearest-neighbour downscale to at most 512,
  re-encode as RGBA PNG. Anything else (JPEG,
  WebP, 16-bit, interlaced, truncated, bad
  filter) returns `None` and goes as-is, v1's
  rule. zlib via `flate2` (rust backend; already
  in the tree through rune, now named directly —
  same pattern as `rune-unicode`).
- `read_avatar_image` (create + settings upload):
  PNG crop before the 5 MB check, v1 order;
  refusals verbatim unchanged.

## Still owed (exact)

- Picked-image avatar preview bytes in create
  (initial disc + "Image picked"), drag-drop onto
  the preview, preset portrait bytes, full
  model-picker popover, multi-computer create
  target (r38/r40 lists unchanged otherwise).
- Parity % vs 6b5042c refs: no visual surface
  changed (upload bytes only); no number claimed.
  Not release-ready: unsigned, no device test.

## Gate

CI linux green at 99f4765 (fmt `--check`, clippy
`--workspace --all-targets -D warnings`, full
`cargo test --workspace` incl. v1
`squarePng.test.ts` four cases ported:
round-trip, centred square columns, downscale to
limit, non-PNG left alone; plus create-path
picked-PNG crop; snaps), run 51945247086, windows
in progress at record. Local targeted run stopped
after CI went green — fresh worktree still
compiling dependencies under lane contention
(`CARGO_BUILD_JOBS=1`). ohmyrust audit --changed:
PASS 100/100, 0 errors (committed tree, 0 files
in scope).
