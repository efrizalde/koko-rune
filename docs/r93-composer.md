# Composer r93: new-chat background start

Judge: koko `4dcaca7` (v0.5.8). Evidence: v1
`apps/gpuix/src/Composer.tsx` `DraftComposer`
(`advanceHint`, `backgroundNote`, the `background`
leg of `onSend`) and `composer/sendAdvance.ts`
header — in a new chat the steer-or-send-and-
advance chord "starts the thread in the background
and leaves a fresh draft with the same project,
workspace mode, and base branch". Re-verified on
current main (`7a05503`, r92 landed): Rune's chord
in a new chat sent in place and the settle opened
the created thread, switching the reader to it —
the exact remaining item r88 named and r89–r92
carried. No seeded frame carries the chord, so
parity frames bound the surface, not this slice.

## Gap (v1 behaviour)

- The chord on a plain new chat creates the
  thread and stays on the draft; the send
  button's tip names it ("Send ↵ · Start in
  background ⌘↵", bound chord). Task and
  Coordinator sends keep switching to their
  thread (neither surface is this composer in
  Rune).
- The create is awaited: a refused create keeps
  the draft and its error here; an accepted one
  drops the sent draft, leaves a fresh draft
  with the project (and, in v1, workspace mode
  and base branch) kept, and shows the feedback
  line "Started in the background".
- Moving on while the create runs is never
  yanked back.

## Port

- `src/main.rs`: `background_pending` on `State`
  (draft project + FIFO settles left, mirroring
  `advance_pending`). `send_chord` records it
  only when a plain create actually dispatched
  from a new chat; the `SendSettled` leg counts
  settles down, and on its own accepted settle
  suppresses opening the created thread and
  paints "Started in the background" on the
  notice pill (Rune's feedback line) while the
  reader is still on that draft. A refusal keeps
  the existing draft + error leg. The send tip
  names the background start in a new chat.
  Rune's new-chat create carries no workspace
  mode/base branch pick of its own, so the
  project is the kept scope here.
- Wiring test: project draft chord dispatches a
  create for that project, accepted settle stays
  on the fresh draft with the start named and
  the thread unopened, a refusal keeps draft +
  error with no start named, and a move on
  meanwhile is neither yanked nor told.

## Verification

Recorded in the lane report; no parity number
claimed in this lane.

## Remaining (exact)

- Tray sections beyond queued (subagents, tasks,
  helpers), `@pastedN` inline token chip,
  sent-message preview "Edit as draft", the
  remote-machine relay leg, and picker refusals:
  unchanged from r92.
- Away-machine queued/held background notes and
  the comparison-runs background note: Rune
  sends are local-daemon only and the new-chat
  composer has no comparison create, so neither
  state exists yet.
