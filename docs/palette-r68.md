# Palette r68 (vs koko `4dcaca7` v0.5.8)

Base `origin/main` `ff431ce`, branch `feat/r68-palette`.
Judge: v1 `apps/gpuix/src/nav/Palette.tsx` +
`paletteSearch.ts` at `4dcaca7`, frames
`parity/r5/reference-4dcaca7/{palette,onboarding}-*.png`.

## Record

- Onboarding frames are byte-identical between
  `reference-44e1640` and `reference-4dcaca7`, and the
  hero copy/geometry already match v1 `Hero.tsx`
  (headline, subline, Set up Koko/Enter, Skip ·
  Connect). No onboarding change this lane; owed items
  stay as recorded in `docs/onboarding-r38.md`.
- Palette frames vs `44e1640` differ only behind the
  dialog (sidebar); the dialog itself (placeholder,
  tabs, Suggested order/caps) is unchanged in v1 and
  already painted here. The stale `parity/palette.png`
  snap predates the full placeholder string the code
  already carries.
- Three behaviour gaps against `Palette.tsx` found by
  reading the judge, all in `src/rest.rs`:

## Landed

- **Command keywords.** Suggested rows searched by
  label only (secret-add excepted), so v1 keyword
  queries (`dock`, `clipboard`, `history`, `shelf`,
  `triage`, …) found nothing. `palette_keywords`
  carries v1's `keywords` verbatim for every Suggested
  command v1 lists (plus its Tasks-group pair for
  Open/New task, which koko-rune keeps in Suggested);
  rows only koko-rune lists still search by label.
  Label matching is separate in both, so verbatim
  keywords cannot lose a label match.
- **Settle flips to Reopen.** v1's settle row reads
  "Reopen thread" on a settled thread; ours always
  read "Settle thread" and refused as already settled.
  The row now flips (back glyph, same keywords) and
  runs the existing `settle_at` toggle: optimistic
  flag, live `PaletteCall::Reopen`
  (`threads.update {move_out_of_older:true}`), seeded
  notice. Settle refusals (running/waiting) unchanged.
- **Go forward row.** v1 lists `go-forward` after
  Go back when forward history can move, never inside
  Settings; `go_forward` existed here (titlebar,
  Alt+→) but had no palette row. Row paints only with
  a non-empty forward stack outside Settings, caps
  Alt+→, so the seeded palette scene is unchanged.

## Still owed (honest)

- v1 conditional Suggested rows not yet listed here:
  Close pane (in split), Switch to recent thread,
  space switch/rename inside Suggested (ours paint as
  a separate Spaces group below Projects), project
  rename/add/add-group/clone/folders/repositories.
  Go back also paints unconditionally here; v1 gates
  it on back history (or Settings open) — gating it
  needs the seeded scene to carry a back entry, a
  `src/main.rs` seed change outside this lane.
- Toggle right sidebar / Split right / Mark unread /
  Next attention / Copy surface page gating (v1 hides
  them off home/notes/tasks as applicable) not ported.

## Verification

`cargo fmt`; unit assertions added to
`palette_suggested_matches_v1_order_and_actions`
(reopen flip + run, go-forward row presence/caps,
keyword queries). No snap re-capture: seeded scene
unchanged by construction (forward stack empty,
selected thread unsettled, empty query). Full
test/clippy left to CI per lane rules.
