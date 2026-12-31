# r66 swarm lane: composer mention dead picker

Slice as assigned: composer mention dead picker
closes at once (v1 `cb24643`, stacking on the
#2437 dismissal audited in `docs/refs-44e1640.md`;
v1 judge `efrizalde/koko` `44e1640`, read via
`gh api`). Verified against current main
(`31e3e16`, merged first): not ported. The Pal
picker kept an empty "No matching Pals" list up
across a trailing space and every word after it,
its continuation was a bare `@` offset (a caret
jump into later prose still matched the old `@`),
a dismissal never auto-cleared (retyping `@` at
the same offset stayed dismissed), and a pick
dropped the continuation but never dismissed the
completed trigger. No fallback slice needed.

## What v1 does

- `deadSpacedMention` (#2437,
  `composer/Completion.tsx`): mention open, query
  ends with a space, search term non-empty, not
  loading, zero items -> `open` is false and the
  continuation effect clears, so later words
  never reopen it. Backspacing the space reopens
  the empty list.
- `cb24643`: that close (and a vanished trigger)
  unmounts without the popup exit animation
  (`PopupPresence instant`); a click pick still
  exits through the dismissed state, keyboard
  dismissal/pick is instant (`instantClose`).
- `advanceMentionContinuation`
  (`shared/views/composerMentions.ts`):
  continuation is `{start, end, text}`; it carries
  across edits inside the query and caret moves
  within `[start + 1, end]`, and ends when the
  caret leaves the query, an edit lands outside
  it, or the `@` itself is touched.
- Pick/detach clears continuation and dismisses
  the completed trigger (`closeAfterEdit`);
  `dismissed` auto-clears once the trigger moves
  away, so retyping `@` at the same offset opens
  normally.

## Port

- `src/pal_mentions.rs`: `Continuation` +
  `advance_continuation` (v1 logic, byte offsets
  instead of UTF-16 units, char-boundary safe)
  and `dead_spaced_mention`. The v1
  not-loading / not-attachments-only arms have
  no Rune counterpart: the Pal list is local and
  carries no attachment rows. `Composer`
  continuation is now `Option<Continuation>`.
- `src/main.rs`: `pal_trigger` advances the
  stored continuation before `mention_at_caret`
  and treats a picked `@"Name"` token as no
  trigger; `pal_menu` closes on a dead spaced
  query; `pick_pal` dismisses the completed
  trigger and drops the continuation;
  `pal_mention_tick` auto-clears a dismissal
  whose trigger moved away (only while the plain
  composer surface is up, matching v1's mounted
  composer under overlays) and stores the next
  `{start, end, text}` continuation, or none
  when the picker is closed/dead.
- Rune has no picker exit animation, so every
  close already unmounts at once; the cb24643
  instant-vs-exit distinction has nothing to
  play and no state was added for it.

## Tests

- `continuation_advances_inside_query_only`
  mirrors v1 `composerMentions.test.ts`
  advance cases: typed/spaced/multi-word carry,
  mid-query insert, backspace, caret past query
  into prose, caret onto/before `@`, edits
  before/after/deleting `@`, clamped caret.
- `dead_spaced_mention_closes_only_on_empty_term_space`:
  trailing space + term + no matches closes;
  matches, empty term (`@pal: `), or no trailing
  space keep it up.

## Gaps, plainly

- The Rune `@` list still carries Pals only
  (pre-existing named delta), so dead is judged
  on Pal rows: a spaced query v1 would keep open
  for a thread/file/note hit closes here once
  no Pal matches. Other kinds' lists remain
  unported.
- The shared v1 `Completion` dismissal rules
  also cover the skill (`$`/`/`) and hash
  pickers; Rune's skill list keeps its old
  never-auto-clear dismissal. Not touched:
  composer surface is another r66 lane's.
- No parity snap covers the dead-picker state;
  behavior is unit-tested, not snap-measured.
  No parity number claimed. Not release-ready:
  unsigned, device/scroll retest pending.
