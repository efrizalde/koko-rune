# r54 transcript/find lane

Base: koko-rune `origin/main` ed716f2. Judge delta:
koko 7d6028d -> a29d4c6 (360 commits, audited via
`gh api compare` + per-commit file lists; the compare
file list caps at 300, alphabetically through
`shell/`, so transcript commits were enumerated from
the commit list).

## Delta audit (transcript/find/search)

Most of the 360 is spoken-a11y surface work plus
perf. Transcript/find proper:

- Message pin spoken results (3db44c2 + c9845cc,
  PR #2099): `transcript/messagePinSpoken.ts` (271
  lines at a29d4c6) + test (245) + hook + announcer,
  wired into `PinAction`, environment
  `PinnedMessages` (retained announcers), Pal detail.
  Biggest behavior slice in this lane. **Ported.**
- Find jumps perf (2ca3b9d): `find/model.ts`
  `nthMatch` ASCII fast path, line-bounded Unicode
  scan, Blood match for long ASCII, `answerMatch`
  per-target cache; `Transcript.tsx` collapsed-diff
  `patchOffsets` guard. Behavior-identical perf;
  Rune's `nth_match` is currently unwired
  (dead-code expect in `search_rpc.rs`), so this is
  owed with the find-reveal hookup, not ported here.
- Transcript perf series (d97d9e6, 42616cd, 8a5dd82,
  215e8d8, 72c716a, d5f6718, 5d97e33, 3a47040,
  83f4173, f91b06c, 7a4d149): Blood viewport
  prefetch/release leads, offscreen paint trims,
  streamed-Markdown resume, tool-panel layout
  simplification. Rune has no WorkWindow paging;
  scrollfix (`items_start`/`stick_bottom`) untouched.
  Owed/not applicable as-is.
- Turn timestamp one line (8f49d51): `whiteSpace:
  nowrap, flexShrink: 0` on the TurnFooter clock.
  Small visual; owed.
- Tool result choices survive page unmount
  (2d4d13b): owed with WorkWindow paging.
- Store find perf (203c94c): daemon-side
  (`koko-store/src/find.rs`), bundled kokod carries
  it when the pin moves; no client change.
- Thread note spoken (05f6395/c79aad5), settled work
  (fcdc73a/a79a912), archived bar (f93b3a8+),
  plan strip, aside: adjacent surfaces, other lanes.

## Ported: message pin spoken

`src/pin_spoken.rs`: 1:1 port of
`messagePinSpoken.ts` as an owned struct (v1 module
globals -> app state; semantics/caps/lines exact):
identity (machine/thread/message), busy/result
lines, press claim (`offer_busy` returns `None`
while in flight), stale-settle refusal, announcer
claim/deliver/release, delivered-never-repeats,
confirmed-move `rekey` with bounded aliases (32),
announcer register/unregister migration across
machines, entry cap 32 evicting non-busy first.
All 13 v1 test cases mirrored.

Wired live path: Pal detail pinned list unpin
(the only message-pin press Rune has today —
transcript `PinAction` and environment
`PinnedMessages` do not exist in Rune yet).
`Detail::begin_unpin` claims the press + busy line,
retains the announcer past its row (last 8, v1
`PinnedMessages` retained), `unpin_settled` offers
"Message unpinned." on success and forgets the busy
line on failure (toast speaks). One zero-size
polite live region per pinned/retained message
(`message-pin-announcer-{id}`), geometry unchanged,
seeded scenes unchanged by construction (no pins
seeded with a spoken line; announcer is 0x0).

Deviations, named: no 50ms label-fill / 600ms
clear timers (no timer seam in render; label
follows the entry, changes only when the line
does); machine identity is `"local"` (single
bundled daemon; v1's fallback); `rekey` and
register/migrate are ported + tested but no
confirmed-move observer or second announcer calls
them yet.

Owed: transcript pin action + environment pinned
list (then pin presses speak too), move-observer
`rekey` wiring, find `nthMatch`/`answerMatch` perf
with find-reveal, turn-timestamp nowrap, tool
result choices. No parity % claimed (a11y-only,
0x0 announcer). Not release-ready: unsigned, no
device test.
