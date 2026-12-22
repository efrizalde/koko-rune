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
| R2 transcript | done lane 2026-12-22 (feat/r2-transcript): markdown runs/blocks, tool fold+diffs, user/assistant turns, hover footer, daemon threads.get fold + event refetch; seeded tail vs koko-v2 rich-bottom refs 93.58 light / 93.31 dark Δ8 content region 308,46-1272,812 (whole-frame 91.64/89.81, refs predate b482d8f shell), top 89.53/89.08 content, work scene expands members+diff beyond ref summary row; snaps in parity/transcript*.png, side-by-side visually v1-like | transcript >=91.9 ✓ (content) |
| R2 composer+picker | open | 95.3 / 91.0 |
| R3 dock+projects | open | seeded captures |
| R4 settings+requests+rest | open | inventory checked |
| R5 packaging+cutover | open | mean >=93.5 |
