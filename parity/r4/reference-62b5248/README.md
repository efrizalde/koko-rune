# Reference snaps captured from v1 62b5248

`{settings-general,settings-appearance,settings-agents,settings-accounts,requests,schedules}-{light,dark}-1280x820.png` + `manifest.json`, captured 2026-12-23 via CI run
51280831824 (refs-r4) at `efrizalde/koko`
`62b52489c48d3662eae1000b52d964bf8acfbd4e` (v0.4.2) and
visually inspected clean (dock scenes keep the titlebar
thread tooltip in frame, same as the 8e4c057 capture).
Method, seed, visual notes: `docs/refs-62b5248.md`.
Harness: `tools/refs/capture-v1-r4.sh`. Judge Rune snaps side by side with
`cargo run -p xtask -- side-by-side`. The 8e4c057/12f9ba8 refs stay
until the new gate is accepted.
