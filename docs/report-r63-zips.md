# Report: r63 stage 1 — zips refreshed — 2026-12-30

Latest koko main re-checked at run start: `fa16153`
(v0.5.5) = pin/refs/bundled kokod. No chase owed.
koko-rune origin/main `f76816d`, CI run 52567352252
success (linux+windows).

## Zips (refreshed first, before lanes)

From CI run 52567352252 `koko-windows` artifact
(head `f76816d`), copied to
`~/workspace/koko-rune-windows-{single,installer}.zip`,
replacing the stale Dec 28 pre-fa16153 builds:

- single zip (63,371,032 B, sha256
  e1e01b68b33e4f9d139ba858d17fafb249b8be523bae15ea21ecee5df7eadba7):
  exactly one entry, `koko-rune.exe` (163,225,600 B).
  Bundled kokod pin string
  `fa16153e928aeafee65ac7666f0900a550b897dc` verified
  inside the exe; APP_VERSION 0.5.5 present.
- installer zip (68,143,870 B, sha256
  72bc9b7191dc12affa5313d3a16a2d41b600f2072db8d191ce00fa3731fa6809):
  exactly one entry, `koko-rune-setup.exe`
  (68,676,323 B), unsigned (SmartScreen expected);
  installer ships sibling kokod.exe per
  docs/bundled-kokod.md.

Build head inside both: `f76816d`. Bundled kokod:
`fa16153` (v0.5.5). Own KokoRune data/port/token,
double-click, no terminal/env. Not release-ready:
unsigned, Grope device + scroll retest pending.

## Parity carried in (not re-measured yet this run)

Vs reference-fa16153, 48 frames, head 859c0ea:
93.8376 mean / 93.1421 per-image (6.1624/6.8579
behind). v052 12 frames landed at f76816d (60 total);
re-measure on 60 frames after r63 lanes land, frame
count named. Worst: requests 86.18, transcript 88.60,
find 88.63, projects 88.67, dock 91.06. Biggest lever:
single-row started-chat composer (v1 #2322), Rune
still two-row.

## Next

12 lane workers off origin/main, partitioned by
surface: composer single-row first, own-message tint,
thread-list next-turn model, titlebar icon/divider,
swarm deck, requests, transcript, find, projects,
dock, provider startup status, daemon-version rail
warning / show-window chord.
