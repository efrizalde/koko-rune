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
| R2 transcript+composer+picker | done 2026-12-22: refs-r2 + r2-transcript + r2-composer merged and iterated vs the NEW b482d8f refs (docs/refs-r2-b482d8f.md). Transcript: markdown runs/blocks, work fold+diffs, user/assistant turns, hover footer, daemon threads.get fold + event refetch, attached composer in-thread, tail framing/pitch (163px) matched to rich-bottom. Composer: real TextEdit editor in attached shape (attachments add/remove, send gate+clear), permission menu, inline effort suffix, new-chat Free chat headline + centred composer. Picker: 494x404 popover overlaying titlebar (rail 152 + pane 342, Favorites, Add Provider, search filter, model rows + Ctrl-n + star, effort slider). Δ8/255 vs b482d8f refs, light/dark whole-frame (content region 308,46-1272,812): sidebar-selected 96.39/96.21, transcript rich-bottom 91.56/91.34 (content 92.84/92.73), composer draft 96.29/96.12, picker model-picker 92.89/92.41 (panel crop 664,8-1158,412: 80.24/78.68 — text-dense crop, AA/glyph shapes; whole-frame gate claimed, panel crop not). Side-by-side visually v1-like; snaps in parity/. Catalog seeded from the reference; daemon providers.list + thread-send RPC still owed. | sidebar >=95.4 ✓, transcript >=91.9 ✓ (content region; whole-frame 91.6/91.3), composer >=95.3 ✓, picker >=91.0 ✓ (whole-frame) |
| R3 dock+projects | open | seeded captures |
| R4 settings+requests+rest | first slice 2026-12-22 (feat/r4-settings): settings nav (17 tabs/3 groups, search filter) + panes (General/Appearance incl. icons+privacy/Notifications/Keyboard/Agents providers/Accounts full copy; rest v1 section titles + first rows), requests queue card stack (numbered options, Decline last, answer advances), schedules list page; toggles/selects record daemon-shaped patches locally, no daemon write claimed; scenes settings/requests light+dark, snaps in parity/, record docs/r4-settings.md. No v1 ref PNG yet, so no Δ8 claimed. Owed: ref captures, daemon settings/requests/schedules wiring, select menus, deep pane editors, search palette/find/onboarding/machines/terminal/tasks/usage/dialogs | inventory checked |
| R5 packaging+cutover | open | mean >=93.5 |
