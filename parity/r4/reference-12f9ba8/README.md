# Reference snaps captured from v1 12f9ba8

`{settings-general,settings-appearance,settings-agents,settings-accounts,requests,schedules}-{light,dark}-1280x820.png` + `manifest.json`, captured 2026-12-23 via CI run
51270456699 (refs-r4) at `efrizalde/koko`
`12f9ba8323f704ee09e38d77efdf53cfebc958cb` (v0.4.1) and
visually inspected clean (dock scenes keep the titlebar
thread tooltip in frame, same as the 8e4c057 capture).
Method, seed, visual notes: `docs/refs-12f9ba8.md`.
Harness: `tools/refs/capture-v1-r4.sh`. Judge Rune snaps side by side with
`cargo run -p xtask -- side-by-side`. The 8e4c057 refs stay
until the new gate is accepted.
