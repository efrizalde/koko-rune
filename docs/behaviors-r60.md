# Behaviors still missing / partial — r60 top gaps

Refresh 2026-12-29, lane `feat/r60-delta` off
origin/main `b0cec00` (r59 landed, pin/refs/bundled
kokod `52d4680` v0.5.3, parity 96.4853 mean / 96.1965
per-image vs `reference-52d4680`, 48 frames — see
`docs/report-r59-land.md`). This file only re-ranks the
top of the list after the 74e7be7 -> 52d4680 delta
audit (`docs/v1-52d4680-delta.md`, slices cited);
`docs/behaviors-r49.md` remains the long-tail record
for everything not named here. Docs only.

## Top gaps, ranked

1. **Terminal replay answers queries** (delta slice
   6.1, urgent). Bundled 52d4680 kokod marks retained
   scrollback `replay:true`; Rune drops the flag, so
   query replies can land as stray shell input on
   attach/reconnect.
2. **Usage page layout** (slice 1). Rune still paints
   tiles + "Tokens by day" + "Active hours"; v1 is
   chart/breakdown, Most active strip, unified
   Activity By hour/By day heatmap with persisted view.
   Already visible in the 52d4680 refs.
3. **Sidebar thread cards** (slice 2). No micro-token
   cue model, no ThreadPeek hover, no double-click
   rename (F2/menu rename exists).
4. **Notes tabs** (slice 3). Single dock editor vs v1
   pinned gallery + open note tabs in the title bar,
   closed-tab stack, mod+number/Ctrl+Tab/mod+W routing.
5. **Version misreport** (slice 5). `APP_VERSION`
   0.5.2 + release history tops at 0.5.2 while bundled
   kokod is 0.5.3. Cheapest fix in the delta.
6. **Rebindable chords** (slice 4). Close tab, zoom
   trio, tab/space numbers, Steer-or-send-and-advance
   are fixed builtins in Rune, bindable in v1; plus
   new Reset color theme chord/flag (slice 8).
7. **SSH host-key trust** (slice 7). No fingerprint
   question/store, no ssh_config Include walk, no
   never-connected vs stalled-handshake copy.
8. **Composer basics** (slice 9). Queue-a-follow-up
   return-at-once + ordering chain unverified; no
   account-name hover on the model picker; attachment
   names do not preserve the extension when truncated.
9. **Protocol fields** (slice 6.2-6.4). `events.lagged`
   resync is all-subscriptions, not the named one; no
   `snooze_client_now`; no `skills_only`.
10. **Theme import** (slice 8). No contrast warnings,
    no detected-format line, no broken-theme escape.

Below the top 10: diff picked-range/repo-filter audit,
subagent hover, client logic hardening batch, PDF
touchpad scroll + webview first-click Send on Windows
(delta slices 10/12), then the behaviors-r49 long tail
and the owed 12 v052 reference frames (settings-storage
fakedaemon crash first). Grope device/scroll retest
still pending; not release-ready.
