# Reference snaps captured from v1 4f45f35

`{settings-general,settings-appearance,settings-agents,settings-accounts,requests,schedules}-{light,dark}-1280x820.png` + `manifest.json`, captured 2026-12-24 via CI run
51526832655 (refs-r4) at `efrizalde/koko`
`4f45f35b6b44cab0ce3e64782cbf95632a47c874` (v0.4.3) and
visually inspected clean (dock scenes keep the titlebar
thread tooltip in frame, same as the 8e4c057 capture).
Method, seed, visual notes: `docs/refs-4f45f35.md`.
Harness: `tools/refs/capture-v1-r4.sh`. Judge Rune snaps side by side with
`cargo run -p xtask -- side-by-side`. The 49fe014 refs stay
until the new gate is accepted.
