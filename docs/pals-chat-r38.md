# Pals chat (r38 lane PALS CHAT)

Base: `origin/main` 28ce2f9. v1 judge: koko `6b5042c`
v0.5.0. Recorded from v1: `pals/PalHeader.tsx`,
`PalChatHero.tsx`, `PalTitleActions.tsx`, `store.ts`,
`activityPhrases.ts`, `marks.tsx`, `PalModelControl.tsx`
(`hasExplicitPalModel`), `packages/koko-client/src/pals.ts`
(`palForThread`/`palThreadIds`/`palMark`/`palStatusLine`),
`ThreadPage.tsx`, `Transcript.tsx`, `Composer.tsx`
(`chatOnly`, dual send), `nav/TitleBar.tsx`.

## Audit (before this lane)

- `pals.open` opened the canonical thread as an ordinary
  chat: thread title in the title bar, full coding
  composer (permission/model footer, steer pill), generic
  placeholder, no Pal header/hero.
- Pal-owned threads stayed in the ordinary lists, and a
  list refresh could yank an open canonical thread back
  to the sidebar selection (r37 owed).
- No model gate: a Pal with no explicit model could send
  on the app-default agent, against v1's rule.
- Running state read the sidebar row, so a Pal turn
  never queued/stopped correctly; drafts were lost
  leaving a Pal chat; working/waiting marks never fed.

## Landed

- Identity: the shell fold keeps description, status,
  built-in, canonical + side thread ids, attention,
  explicit-model readiness/label. `pal_for_thread` /
  `pal_thread_ids` mirror v1; deleting Pals list
  nowhere. `pals.open` puts the fresh Pal (v1 `put`)
  before opening, so the thread is Pal-owned at once.
- Lists/history: Pal threads are filtered out of
  projects/recents (and pruned if they landed before
  the Pals feed), an open Pal conversation survives
  list refreshes, history/streaming ride the ordinary
  transcript path (`threads.get` + live turns) with
  the v1 124px top clearance under the floating chip.
  Per-thread drafts stash on the Pal and restore.
- Header: title bar shows avatar + name + status line
  (`palStatusLine`) + settings gear; right side is Pal
  actions (Find in chat, Show technical steps toggle,
  Pause/Resume, Restart session with v1 toast, Pin/
  Unpin — lifecycle/flags wired through `pals.*`) +
  Toggle Pal details. Settings/Delete presses refuse
  named until their surfaces land. Dock-open pill
  carries the Pal avatar + name.
- Active chat: floating 52px ringed avatar + frosted
  name chip (radius 999 idle / 14 with status), quiet
  when idle, attention line on error, Paused, else a
  deterministic v1 activity phrase from the live tool;
  press toggles the details dock.
- Empty chat: `PalEmptyHero` — 76px avatar, Meet/name,
  intro, model guide card while no explicit model
  (picker/settings press into the settings lane), and
  the proactive welcome + starter prompts when a model
  becomes ready while the hero is up; a starter sends
  into the canonical thread.
- Composer states (v1 `chatOnly`): attach + text + send
  only, no footer strip/tab, placeholder precedence
  needs-model > approval > running follow-up >
  `Message {name}…`, read-only at 0.5 opacity with a
  named send refusal while no explicit model, running
  follow-ups always queue (never steer, queued rows
  lose steer), dual Queue-send + Stop while running
  with text, Stop alone otherwise (`threads.interrupt`,
  failure named). Running reads the list feed +
  streaming turn + starting send; marks feed from
  running/waiting thread state (`palMark` precedence).
- Seeded scenes `pal-chat`, `pal-chat-dark`,
  `pal-chat-empty`, `pal-chat-needs-model`.

## Still owed (exact)

- Pal settings/detail drawer behind the gear/menu/
  model-guide presses (settings lane), Delete dialog,
  transfer items in the actions menu (multi-computer).
- Desk strip (delegated background tasks), Pal turn
  cards + memory receipts in the transcript, technical
  steps actually switching transcript rendering (toggle
  state only), unread marks, preset portrait/uploaded
  avatar bytes, right-click Pal menu, split-pane Pal
  header, earlier-history paging beyond what
  `threads.get` returns.
- Parity % vs 6b5042c refs: no Pals chat reference
  frame captured yet; seeded scenes eye-checked only,
  no number claimed. Not release-ready: unsigned, no
  device test.

## Gate

fmt clean; clippy `--all-targets -D warnings` clean;
targeted unit tests pass (`pals` 32, `pal_chat` 1:
chat identity/marks/status, open put + model gate +
welcome, lifecycle settle, activity phrases, list
filtering/queue/model gate/draft). Seeded scenes
`pal-chat`, `pal-chat-empty`, `pal-chat-needs-model`
snapped and eye-checked (header, floating chip, hero,
guide card, chat-only composer). ohmyrust audit
--changed: 0 errors (6 pre-existing file-size/clone
warnings).
