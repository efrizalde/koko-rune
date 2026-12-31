# r66 basics: chat scroll + persistence audit

Base `d537b01` (origin/main), v1 pin `44e1640`
v0.5.7. Grope's 2026-12-24 unscrollable-chat
report: the `items_start` fix is in
(`transcript.rs`, group chat likewise), device
retest still pending — nothing here claims
scroll works on his Windows build.

## Scroll audit

| Path | State before r66 | Verdict |
| --- | --- | --- |
| Wheel over live transcript | `row().items_start()` + `stick_bottom`, column not stretched | Fixed earlier, untouched |
| Scroll up off tail | `on_scroll_tail_gap_if(1.0)` pill, press glides to tail | Done |
| Find jump / close restore | third-down placement, reader offset+tail frozen on open, hand scroll cancels | Done |
| Thread switch | Viewport key `transcript-scroll` is shared across threads; nothing cleared the leaving thread's pill/reader/visible state or re-pinned the detached offset, so the arriving thread could open mid-scroll and returning resurrected a stale pill | **Fixed r66** |
| Group chat timeline | `items_start` + `stick_bottom`, same pattern | Done |

Fix: `Rest::note_open_thread` clears pill,
find-reader and visible seqs on an actual
switch; the poll (early, before find/pin jump
reveals, so a queued jump still wins) re-pins
`transcript-scroll` to the tail the arriving
thread opens on. Test extends
`find_close_restores_reader_unless_scrolled`.

## Persistence audit

| Store | Write shape before r66 | Verdict |
| --- | --- | --- |
| Composer drafts (`composer-drafts.json`) | temp+rename, corrupt preserved/blocked; **but** saved marker moved before the write, so one transient failure dropped the draft for good | **Fixed r66** (retry) |
| Quote chips | Same marker-before-write bug | **Fixed r66** (retry) |
| Sidebar prefs (`sidebar-prefs.json`) | Same marker bug **and** direct `fs::write`: a crash mid-write tears the document, next load reads defaults and loses order/filter | **Fixed r66** (retry + temp/rename) |
| Stash, theme, onboarding, whats-new, pals, dock tabs/prefs | temp+rename | Done |
| Notify prefs, usage prefs, task-send prefs, space prefs, diff-comment queue | Direct `fs::write`, errors named or dropped per site | Owed: same temp+rename treatment, owners features/rest/dock lanes |
| Last-open thread restore | Still owed from r60 (`open_thread` starts empty) | Owed, merge-lane `main.rs` wiring |
| Window bounds restore | Blocked on Rune window-bounds API (r60) | Owed, do not fake |

Retry shape (all three fixed stores): the
saved marker moves only on success; a failure
is named once per distinct document, then
later polls retry quietly until it lands.
Tests: `failed_draft_save_retries_until_it_lands`
(main), `prefs_write_retries_after_failure_and_lands_atomically`
(projects).

## Owed, in order

1. Device proof: scroll (wheel, pill, thread
   switch re-pin) on Grope's Windows build.
2. Last-open thread/surface restore.
3. Temp+rename for the remaining direct-write
   prefs stores named above.
4. Window bounds restore (Rune API).
