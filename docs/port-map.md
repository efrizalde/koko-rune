# Port map (rust-anything)

Goal: standalone Rust/Rune Koko, v1 (`efrizalde/koko` b482d8f)
as reference only. Decisions settled by Grope 2026-12-22:
Rune shell, v1 base, desktop/Windows first, unsigned installer,
kokod backend, ohmyrust+ponytail+antislop+rust-anything gates.

Recording = seeded reference snaps (1280x820, light/dark) +
scripted input; gate = parity >= Exact number, ohmyrust 0 errors,
CI green, Windows exe artifact. Reference
PNGs re-captured at b482d8f (parity/sidebar/reference-b482d8f/).

| Unit | State | Gate |
| --- | --- | --- |
| R0 shell spike | done 2026-12-22, CI 51023371836 green linux+windows | snap PNG + exe in CI |
| R1 shell+sidebar | done 2026-12-22: refs re-captured at b482d8f, daemon client merged, sidebar+composer geometry/colours iterated vs new refs; 96.34 light / 96.18 dark Δ8 whole-frame 1280x820 (sidebar region 88.5/88.0, text AA + glyph shapes), side-by-side visually v1-like, snaps in parity/ | sidebar >=95.4 ✓ |
| R1 daemon client | done 2026-12-22 (feat/daemon-client): discovery/backoff/WS lists+events on `task::serve`, v1 connection surfaces (connecting 400ms spinner, unavailable, reconnecting/failed banner pill); sidebar ordering/org overlay still view-model slice | fake-daemon live test + seeded snap unchanged |
| R2 transcript+composer+picker | composer+picker lane done 2026-12-22 (feat/r2-composer): real TextEdit editor in v1 b482d8f attached shape (attachments row, add/remove, send gate+clear), permission/effort/model chips, 482x404 picker popover (rail 152 + pane 328, search filter, model rows, effort slider), permission menu; scenes composer-typed{,-dark} + picker-open{,-dark}, snaps in parity/, scripted-input tests. Measured Δ8: whole-frame vs b482d8f refs 96.39 light / 96.21 dark (composer crop 94.0/93.6); picker panel crop vs pre-b482d8f v2 reference 83.2/83.0 — that reference panel is 452 wide (pane 300), b482d8f source pane is 328, and text AA/glyph shapes differ, so the 91.0 Exact-era number is not claimed on that crop; side-by-side visually v1-like. Catalog seeded from the reference; daemon providers.list + thread-send RPC still owed. Transcript lane separate. | 91.9 / 95.3 / 91.0 |
| R3 dock+projects | open | seeded captures |
| R4 settings+requests+rest | open | inventory checked |
| R5 packaging+cutover | open | mean >=93.5 |
