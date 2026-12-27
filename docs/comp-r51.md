# Composer r51 — ↑/↓ prompt recall

Lane `feat/comp-r51`, base `origin/main`
`82dbaa8` (r50 merge). Judge: koko `7d6028d`
= pin, read as text (`composer/promptDraft.ts`
+ its test, `Composer.tsx` `recallStep`).
Picked from the r50 transcript lane's owed
tail ("↑/↓ prompt recall still missing") over
the ⌘↵ chord and delivery-pill menu: recall is
the everyday basic, and Grope's device retest
is still pending, so basics first. Scroll
stick/follow, quote persistence and declined
variants were already landed/verified in
earlier audits (behaviors-r49); send/queue/
steer and Stop landed r49/r50.

## v1 record (7d6028d)

- History: the thread's user prompts oldest
  first, plus in-flight sends the transcript
  has not caught up with. A prompt rebuilding
  to no text (system row alone, attachment-
  only) is not history; consecutive duplicates
  list once, a repeat after another prompt
  lists again.
- ↑ from a composer with no text recalls the
  newest prompt (attachments alone do not
  block; they stay attached beside the
  recalled text), ↑ again walks older, ↑ on
  the oldest is consumed without moving the
  caret. ↓ walks back and past the newest
  restores the starting draft exactly.
  Editing a recalled prompt ends the walk.
  History freezes for one walk. No recall
  while a secret is held or a queued follow-up
  is being edited; queued-edit load resets it.
- A recalled prompt restores as the draft it
  was sent as: chip tokens (`@path`, `$skill`,
  `@"label"`, `@"thread"`, `#42`, second repo
  `#42 · repo`, repeated label `@"label (2)"`)
  plus references and attachment/image seeds.

## Ported

- `src/recall.rs`: the walk (`history`, `up`,
  `down`, `edited`) mirroring v1 semantics,
  history frozen at the first ↑, thread-scoped
  (another thread starts fresh).
- Transcript fold keeps `Turn::prompt`, the
  sent prompt's token text rebuilt from parts
  (`prompt_token`): text, file mention, skill,
  mention/thread/pull tokens with v1
  disambiguation; system rows and attachment/
  image/media parts contribute no text, so
  attachment-only prompts skip history.
- Composer editor `on_key_preview`: plain ↑/↓
  claim before the field's caret move only
  when recall takes them (modified arrows
  pass through; Alt+↑ queued move stays on the
  tray rows). Gates: real thread only (new
  chat has no history), no held secret, no
  queued edit in progress. Attachments and
  quote chips are never touched by the walk,
  so they ride beside the recalled text and
  restore exactly, as v1 keeps them.
  Queued-edit load resets the walk (v1).

## Left (named, not hidden)

- Text-only recall: no chip references or
  attachment/image seeds ride a recalled
  prompt (the port holds no message parts
  client-side and its send is plain text +
  attachment chips; same class as the
  queued-edit refusal delta in behaviors-r49
  §4). A recalled `@image1` token therefore
  resends as text, not as the image.
- A send still in flight joins history only
  once the transcript refolds it; v1 appends
  pending sends immediately.
- Group-chat composer has no recall (separate
  surface); Pal chat shares the main composer
  and recalls like v1.
- ⌘↵ steer/send-and-advance chord and the
  delivery-pill menu remain owed (r50 tail).
- Seeded scenes unchanged by construction (no
  paint change, keyboard only; seeded turns
  carry no `prompt`); no parity number
  claimed. Not release-ready: unsigned, no
  device test, scroll retest still pending.
- Gate: `cargo fmt --check` clean; ohmyrust
  audit `--changed` 0 errors; CI 52096484151
  linux green (fmt + clippy `--all-targets`
  `-D warnings` + full test 685+12 passed incl.
  7 new recall tests: walk/history unit cases
  mirroring v1's, fold token rebuild, scripted
  `recall_step` over a live-thread state),
  windows in progress at record time. Local
  targeted test compile OOM-killed under
  12-lane contention, superseded by CI linux.
  First CI linux (52094640273) failed clippy
  `fn_params_excessive_bools` on the bool
  direction; fixed as `recall::Dir` enum.
