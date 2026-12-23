# Reference snaps captured from v1 8e4c057

`settings-{general,appearance,agents,accounts}-{light,dark}-1280x820.png`, `requests-{light,dark}-1280x820.png`, `schedules-{light,dark}-1280x820.png` + `manifest.json`, captured 2026-12-23 via CI run
51247685456 (refs-r4) at `efrizalde/koko`
`8e4c057e07a7ae309201960f01e203c30782d128` (v0.4.0) and
visually inspected clean (dock scenes keep the titlebar
thread tooltip in frame, same as the b482d8f capture).
Method, seed, visual notes: `docs/refs-8e4c057.md`.
Harness: `tools/refs/capture-v1-r4.sh`. Judge Rune snaps side by side with
`cargo run -p xtask -- side-by-side`. The b482d8f refs stay
until the new gate is accepted.
