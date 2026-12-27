# Find closing-restore r48

Lane `feat/find-r48` off origin/main `f28121a`
(r47 merged report: 96.3685% mean vs koko
`7d6028d`, find 95.5400 = 95.71/95.37 light/dark).
koko main re-verified `7d6028d` latest this lane.
v1 judge read as text at that pin:
`find/{store,useFindJump,keys}.ts(x)`,
`Transcript.tsx` (`noteScroll` wiring).

## Audit first (eye-check)

Find light + dark refs
(`parity/r5/reference-7d6028d/find-{light,dark}`)
eye-checked whole-frame: panel top-right over the
transcript, query `compare-and-swap`, 1 of 2, date
row, two result rows — as r46 measured, panel
geometry exact, residual text AA + shared chrome
outside the panel. No structural find gap to take;
this lane takes the owed behaviour r42/r46 named
blocked for lack of a scroll readback:
closing-find reading-position restore.

v1 semantics (`useFindJump.ts`): opening the bar
saves the reader anchor + tail flag; closing
returns there (tail re-pins to the bottom) unless
the reader scrolled meanwhile (`noteScroll`, wired
to wheel `deltaY` in `Transcript.tsx` — hand
scroll only, programmatic jump reveals do not
count). Re-pressing ⌘F while open keeps the first
save.

Rune now carries it: `El::on_scroll_offset_state`
reports offset/max/source, `Tx::scroll_to_y` /
`scroll_to_bottom_instant` restore. `read_anchor`
is virtual-list only and our transcript is a plain
scroll column, so the save is offset + tail, not
v1's row key + intra-row offset — same landing
while content above the reader does not resize
during the session; named deviation.

## Change

- `rest`: `find_reader` tracks the transcript
  position reported while the bar is closed
  (thread-tagged); `open_find` freezes it into
  `find_restore` on the closed→open transition
  only (re-press keeps the first save, another
  thread's position never freezes, thread switch
  and cross-thread jump seeding clear it).
  `note_transcript_scroll`: while open, Direct /
  Momentum sources set `find_moved`; Programmatic
  (jump reveals, stick-bottom follow) does not.
  `close_find(tx)` restores tail→bottom-instant,
  else the saved offset, unless moved; both close
  entries (Escape, close button) pass their `Tx`.
- `transcript`: live slice only,
  `on_scroll_offset_state` on `transcript-scroll`
  feeding `note_transcript_scroll` + `live_only`
  (bookkeeping, scrolling never commits a view).
  Seeded slices stay handler-free, so seeded find
  frames paint exactly as before.
- Test `find_close_restores_reader_unless_scrolled`:
  freeze, programmatic-keeps, re-press-keeps,
  tail + hand-scroll cancels, other-thread guard.

## Measured

Behaviour slice, seeded paint untouched by
construction (handler is Live-only), and measured
so: CI 52055491090 linux green at `8a1e15a`
(fmt + clippy `-D warnings` + test + snaps),
snaps artifact eye-checked light against the ref
(panel/geometry on-ref, no breakage) and scored
Δ8/255 whole-frame vs `reference-7d6028d`:
find light 95.7127, dark 95.3729 — the r47
merged 95.71/95.37 exactly, delta 0.0000, no
regression and no gain claimed. First CI
52053542204 caught the new test failing (freeze
ran before the thread-switch reset cleared it on
first open); fixed in `8a1e15a`, 640 other tests
passed there. Local cargo never ran to completion
(shared-target lock queue across r48 lanes + disk
quota on a fresh target); CI is the gate of
record, named plainly. Windows job still in
progress at record time, no windows claim.

## Left (named, not hidden)

- Placement third-down (centre-unless-visible
  stands), reading-row first jump (needs row seq
  from scroll position), older-history paging
  (daemon path), folded code-block expansion,
  local (not UTC) dates — unchanged.
- Restore is offset-based, not row-anchored (see
  audit); a thread switch while the bar is open
  keeps the bar open on the new thread where v1
  closes it — pre-existing, unchanged here.
- Not release-ready: unsigned, no device test.
