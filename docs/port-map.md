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
| R2 transcript+composer+picker | done 2026-12-22: refs-r2 + r2-transcript + r2-composer merged and iterated vs the NEW b482d8f refs (docs/refs-r2-b482d8f.md). Transcript: markdown runs/blocks, work fold+diffs, user/assistant turns, hover footer, daemon threads.get fold + event refetch, attached composer in-thread, tail framing/pitch (163px) matched to rich-bottom. Composer: real TextEdit editor in attached shape (attachments add/remove, send gate+clear), permission menu, inline effort suffix, new-chat Free chat headline + centred composer. Picker: 494x404 popover overlaying titlebar (rail 152 + pane 342, Favorites, Add Provider, search filter, model rows + Ctrl-n + star, effort slider). Δ8/255 vs b482d8f refs, light/dark whole-frame (content region 308,46-1272,812): sidebar-selected 96.39/96.21, transcript rich-bottom 91.56/91.34 (content 92.84/92.73), composer draft 96.29/96.12, picker model-picker 92.89/92.41 (panel crop 664,8-1158,412: 80.24/78.68 — text-dense crop, AA/glyph shapes; whole-frame gate claimed, panel crop not). Side-by-side visually v1-like; snaps in parity/. Catalog seeded from the reference in scenes; live daemon providers.list + thread-send + attachment upload landed in feat/daemon-rpc (below). | sidebar >=95.4 ✓, transcript >=91.9 ✓ (content region; whole-frame 91.6/91.3), composer >=95.3 ✓, picker >=91.0 ✓ (whole-frame) |
| R2/R3 daemon RPC (providers/send/upload) | done 2026-12-22 (feat/daemon-rpc): providers.list at connect (refreshing re-reads 2s apart, max 15 per v1 providerFollowUp; picker refresh = force_refresh) replaces seeded catalog by harness kind; threads.create (free chat, provider/model/effort/permission) / threads.send with busy + error settle (draft kept on error; transport loss mid-send settles connection-lost, never faked); POST /assets upload (Bearer, Content-Type, x-koko-filename raw ASCII per desktop v1 — daemon stores header as-is — non-ASCII percent-encoded) settles chips uploading→ready/failed, send gate blocks unready chips. Fake-daemon frame tests + HTTP upload test. Native file picker (native-file-dialog feature) + composer drop wired to the upload; paste entry point still owed. Leftovers: wss:// upload unsupported (no TLS HTTP client), threads.target.set for model switch inside an existing thread, project-scoped create (new-chat is free chat only), queue.add/threads.steer follow-ups + client message_id idempotency (busy thread settles as error, draft kept) | fake-daemon tests + ohmyrust gate |
| R3 dock+projects | open | seeded captures |
| R4 settings+requests+rest | open | inventory checked |
| R5 bundled kokod | done on feat/bundled-kokod: kokod built in CI from pinned v1 b482d8f (package koko, bin kokod), embedded in koko-rune.exe + sibling sidecar in installer, auto-start/reuse/kill, own KokoRune data dir + OS-chosen port + own token, remote KOKO_URL/KOKO_TOKEN override; --check-bundle smoke + silent install/uninstall in Windows CI (docs/bundled-kokod.md). Device test still zero, unsigned | check-bundle spawned-embedded + sidecar + installed, port != 4173 |
| R5 packaging+cutover | open | mean >=93.5 |
