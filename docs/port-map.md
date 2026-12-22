# Port map (rust-anything)

Goal: standalone Rust/Rune Koko, v1 (`efrizalde/koko` b482d8f)
as reference only. Decisions settled by Grope 2026-12-22:
Rune shell, v1 base, desktop/Windows first, unsigned installer,
kokod backend, ohmyrust+ponytail+antislop+rust-anything gates.

Recording = seeded reference snaps (1280x820, light/dark) +
scripted input; gate = parity >= Exact number, ohmyrust 0 errors,
CI green, Windows exe artifact. Note: R1 audit found reference
PNGs predate b482d8f sidebar changes; re-capture before gating R1.

| Unit | State | Gate |
| --- | --- | --- |
| R0 shell spike | done 2026-12-22, CI 51023371836 green linux+windows | snap PNG + exe in CI |
| R1 shell+sidebar | claimed 2026-12-22, seeded scene (feat/r1-sidebar) | sidebar >=95.4 |
| R1 daemon client | done 2026-12-22 (feat/daemon-client): discovery/backoff/WS lists+events on `task::serve`, v1 connection surfaces (connecting 400ms spinner, unavailable, reconnecting/failed banner pill); sidebar ordering/org overlay still view-model slice | fake-daemon live test + seeded snap unchanged |
| R2 transcript+composer+picker | open | 91.9 / 95.3 / 91.0 |
| R3 dock+projects | open | seeded captures |
| R4 settings+requests+rest | open | inventory checked |
| R5 packaging+cutover | open | mean >=93.5 |
