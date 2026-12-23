# Reference snaps captured from v1 49fe014

`{changes,history,files,editor,pulls,previews,notes}-{light,dark}-1280x820.png` + `manifest.json`, captured 2026-12-23 via CI run
51401017076 (refs-dock) at `efrizalde/koko`
`49fe0143281d34c0b9e910aac54c499b6442cd5e` (v0.4.3) and
visually inspected clean (dock scenes keep the titlebar
thread tooltip in frame, same as the 8e4c057 capture).
Method, seed, visual notes: `docs/refs-49fe014.md`.
Harness: `tools/refs/capture-v1-dock.sh`. Judge Rune snaps side by side with
`cargo run -p xtask -- side-by-side`. The 141fec4 refs stay
until the new gate is accepted.
