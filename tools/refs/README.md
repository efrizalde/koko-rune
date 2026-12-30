# tools/refs — v1 reference capture harness (not app code)

The only JS/TS in this repo lives here, on purpose and in
isolation. It is **not** part of the koko-rune app, is never
built into or shipped with the Windows exe/installer (CI
gates both), and exists for one reason: recording the v1
judge.

koko v1 (`efrizalde/koko` 44e1640, v0.5.7) is a TypeScript/gpuix
app. Its automation API (`@gpuix/react/automation`) is
TypeScript and only resolves inside the v1 checkout, so the
drivers that launch v1, seed it, click through a scene and
screenshot it at 1280×820 have to be TS run by bun inside
that tree:

- `capture-sidebar.ts` / `capture-r2.ts` / `capture-dock.ts` /
  `capture-r4.ts` / `capture-r5.ts` / `capture-v052.ts`
  — automation
  drivers, copied into the v1 checkout by the shell scripts.
- `capture-v1-sidebar.sh` / `capture-v1-r2.sh` /
  `capture-v1-dock.sh` / `capture-v1-r4.sh` /
  `capture-v1-r5.sh` / `capture-v1-v052.sh` — clone v1 at
  the pinned rev, build its fork addon, start the seeded
  daemon, capture under Xvfb, verify + write manifests.

Everything else in the parity loop is Rust (`xtask/`,
dev-only, also never shipped):

- `cargo run -p xtask -- fakedaemon [port] [profile]` —
  seeded fake kokod the captures run against.
- `cargo run -p xtask -- compare REF NEW [--region=X0,Y0,X1,Y1]`
  — Δ8/255 parity score.
- `cargo run -p xtask -- side-by-side REF_L REF_D NEW_L NEW_D OUT.png`
  — visual judging sheet.
- `cargo run -p xtask -- manifest-sidebar|manifest-r2|manifest-dock|manifest-r4|manifest-r5|manifest-v052 ...` —
  PNG verification + `manifest.json` for a capture.

Method, seeds and judging bars: `docs/refs-a29d4c6.md + docs/refs-44e1640.md`
(capture record + visual notes; scene/seed definitions in
the `docs/refs-*-b482d8f.md` set). The v052 capture (the
v0.5.2 surfaces outside the 48-frame denominator) is
wired in `.github/workflows/refs-v052.yml`; dispatch it,
review the artifact, and only then land PNGs under
`parity/v052/reference-44e1640/` (docs/seed052-r58.md). CI enforces the boundary: no
JS/TS outside this directory, no Python anywhere, and the
shipped Windows zips contain only `koko-rune.exe` /
`koko-rune-setup.exe`.
