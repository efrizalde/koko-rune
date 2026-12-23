# Reference snaps captured from v1 49fe014

`{settings-general,settings-appearance,settings-agents,settings-accounts,requests,schedules}-{light,dark}-1280x820.png` + `manifest.json`, captured 2026-12-23 via CI run
51401016892 (refs-r4) at `efrizalde/koko`
`49fe0143281d34c0b9e910aac54c499b6442cd5e` (v0.4.3) and
visually inspected clean (dock scenes keep the titlebar
thread tooltip in frame, same as the 8e4c057 capture).
Method, seed, visual notes: `docs/refs-49fe014.md`.
Harness: `tools/refs/capture-v1-r4.sh`. Judge Rune snaps side by side with
`cargo run -p xtask -- side-by-side`. The 141fec4 refs stay
until the new gate is accepted.
