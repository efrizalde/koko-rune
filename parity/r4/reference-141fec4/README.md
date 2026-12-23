# Reference snaps captured from v1 141fec4

`{settings-general,settings-appearance,settings-agents,settings-accounts,requests,schedules}-{light,dark}-1280x820.png` + `manifest.json`, captured 2026-12-23 via CI run
51387412914 (refs-r4) at `efrizalde/koko`
`141fec47af1b226aa64c808a1e138780c3ef9de5` (v0.4.2) and
visually inspected clean (dock scenes keep the titlebar
thread tooltip in frame, same as the 8e4c057 capture).
Method, seed, visual notes: `docs/refs-141fec4.md`.
Harness: `tools/refs/capture-v1-r4.sh`. Judge Rune snaps side by side with
`cargo run -p xtask -- side-by-side`. The 62b5248 refs stay
until the new gate is accepted.
