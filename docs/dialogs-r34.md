# Dialogs r34 — add-secret sheet

Lane `feat/dlg-r34` off main `d104a15`. Judge: koko v1
latest main `3a8730e` (v0.4.6, re-verified at lane
start; pin already `3a8730e`).

## Audit (owed candidates)

Landed dialog kinds before this lane: Confirm,
AddMachine, Snooze, NewSpace, EditSpace, DeleteSpace,
MoveProject (`src/rest.rs` `Dialog`). None of the owed
kinds existed. v1 dialog union at `3a8730e`
(`apps/gpuix/src/dialogs/store.ts`): project, group,
repositories, folders, worktree, export, fork-turn,
fork, move, provision, account, report, crash, secret,
snooze, goal; plus platform WhatsNew.

Picked: **secret** (`dialogs/AddSecret.tsx`, 136
lines) — bounded, and wired to real daemon calls
(`secrets.target` check without a value, `secrets.add`
write), not intent-only paint. Export (91 lines) and
WorktreeCleanup (79) are also bounded; fork/move sheets
and WhatsNew are larger. Declined-question restore
variants and the client first-response stall probe were
not touched.

## Ported 1:1

- Entry: palette `secret-add` "Add a secret to this
  workspace" (v1 keywords, `key-01` glyph), after the
  space commands; paints only with a workspace
  (selected thread; v1 draft-project branch has no
  state in this client yet, so the new-chat surface
  paints no row — same null v1 gives a free-chat draft).
- Sheet: overlay Dialog 480/radius 24/scrim 0.6, pad
  20/20/20/16 gap 14; title 17/600, subtitle
  "For {project}. Koko writes it to the file. The agent
  never sees it." (`SECRET_REQUEST_COPY.footnote`).
- Fields: Variable name (mono, `$` leading,
  `STRIPE_SECRET_KEY` placeholder, uppercased as typed,
  `NAME_RULE` invalid edge + copy), Env file (`.env`
  default), Value (lg field, masked via `El::secure`,
  Show/Hide ghost button, Enter saves). Edit menu
  treats the unrevealed value as masked (no cut/copy).
- Target check: `secrets.target {thread_id|project_id,
  env_key, file}` debounced 200 ms after name/file
  settle; guidance copy verbatim (tracked / not ignored
  / replaces / saves-to), red when failing. Save
  blocked while unchecked, refused, tracked, or
  unignored (v1 `blocked`); a criteria change drops
  the settled check at once (stricter than v1, which
  keeps old guidance painted until the new answer).
- Save: `secrets.add {…, value, file}`; busy label
  "Saving…", "Replace" when the check says replaces,
  else "Save securely"; busy refuses close/Escape;
  settle closes, clears the form/value, notices
  "Saved {env_key} to {file}" (+ replaced sentence;
  notice pill is this client's toast surface). Refusal
  keeps the sheet open with the error inline.
- The value is never Debug-printed (`SecretValue`
  redacted, form Debug redacted), never stored past
  the call, cleared on close.
- Offline: no target check queues/paints (v1 no-client
  behaviour); an offline save settles named inline.

Seeded scenes: no dialog scene added; the palette
Suggested list gains the secret-add row below the fold
(position 12, after New space) as v1 latest paints it
with a selected thread — seeded palette snap will
differ from the older-pin refs there until refs
recapture (already owed vs `3a8730e`).

## Leftovers

- Dialog kinds still owed: export, fork-turn, fork,
  move, provision, account, report, crash, goal,
  worktree cleanup, folders, repositories, group,
  WhatsNew.
- Declined-question restore multi-step/attach/expired
  variants; client first-response stall probe.
- Outside-press dialog close (all dialogs; no scrim
  press precedent in this client yet).
- Draft-project workspace for secret-add on new chat
  (needs composer draft-project state).
- Field focus/hover edges (kit FieldShell states) not
  painted; invalid halo approximated by the red edge.

Not release-ready: unsigned, no device test.
