# Pals chat/groups remaining (r40 lane PALS CHAT)

Base: `origin/main` 885522e. v1 judge: koko `6b5042c`
v0.5.0. Recorded from v1: `pals/GroupChat.tsx`,
`pals/groups.ts` (send/continue/stop/loadTimeline),
`packages/koko-client/src/palGroups.ts` (mention
picker, notice line, canContinue),
`palGroupConversations.ts` (plan actions/status,
keep-talking line), `pals/conversations/PlanCard.tsx`,
`nav/TitleBar.tsx` (group title actions), `App.tsx`
(group page replaces the thread canvas).

## Audit (before this lane)

Biggest remaining gap from the r38 owed lists: the
group chat stage did not exist. Opening a group held
`open_group` + its timeline (r38) but painted whatever
thread was open before — no timeline, no composer, no
send/stop/continue, even though the RPC layer already
carried `pals.groups.send/continue/stop/plan.act`.
The group fold also dropped speaking/planning/plan/
last-message, so no status line could paint.

## Landed

- Fold keeps speaking, planning, keep-talking round,
  plan, and last message. `close_group` on thread /
  Pal / desk / new-chat navigation (v1 `closeGroup`);
  `current_pal` is none while a group is open.
- Stage (`src/pals_group_chat.rs`, v1 `GroupChatPage`):
  replaces the thread canvas while a group is open.
  Floating 42px member cluster + frosted chip (name,
  Pal count, active dot, planning/writing status,
  radius 999 idle / 14 with status), press toggles
  the dock. Title bar carries no thread title, only
  Group actions (settings/stop/delete menu; settings
  and delete refuse named — settings lane) + Toggle
  Group details.
- Timeline: scroll column (stick-bottom, items-start
  like the transcript), 118/132 clearance, older-page
  button (`before_seq` first held), user bubbles
  right (78%-style cap, attachment chips), Pal bubbles
  with 32px portrait (press opens that Pal's settings)
  + name + Plan-step badge + step files, notice rows
  (`noticeLine` verbatim), round/plan-end rules,
  planning + round status rows with Stop (keep-talking
  line included), Continue discussion when
  `canContinue`. Plan card: status line, steps with
  status labels + pending notes, allowed actions
  (Start/Dismiss/Next step/Try again/Stop) queue
  `pals.groups.plan.act`; an ended plan paints its
  message text.
- Empty hero: 56px cluster, name, hello line, member
  chips opening each Pal.
- Composer: mention picker (`mentionQuery` /
  `mentionMatches` / `keptMentions` / `keepsEveryone`
  ported verbatim; everyone first, starts-then-
  contains), placeholder `Message {name}… Type @ to
  mention a Pal`, Split work while it can split
  (members > 1, no non-proposed plan), Stop while
  talking with nothing to send, else Send; 8000-char
  over-limit line; send is busy-guarded, keeps one
  client id across a failed retry, draft/picks clear
  only on success, refusal keeps both with the error
  line; posted message merges into the timeline.
  Stop/continue/plan-act fold the answered group;
  refusals notice.
- Seeded scenes `pals-group-chat`,
  `pals-group-chat-dark`, `pals-group-empty` (+ CI
  snaps).

## Still owed (exact)

- Group settings sheet (rename/members/organizer/
  keep-talking via `pals.groups.update`), group
  delete confirm, group detail pane (dock toggle
  opens the ordinary dock), row overflow/right-click
  menu — settings lane.
- Composer attachments upload (attach press refuses
  named; user-message attachment chips paint), plan
  step remove/reassign editing, streamed partial Pal
  text / silence-word hiding (timeline is whole
  messages only), unread marks, preset portraits.
- Pal 1:1 remaining from r38: technical-steps
  transcript switching (toggle state only), unread
  marks, split-pane Pal header, earlier-history
  paging beyond `threads.get`.
- Parity % vs 6b5042c refs: no Pals group-chat
  reference frame captured; seeded scenes eye-checked
  only, no number claimed. Not release-ready:
  unsigned, no device test.

## Gate

fmt clean; clippy `--all-targets -D warnings` clean;
targeted tests pass (82 pals tests; mention query/matches/kept/
everyone, notice lines, send mentions + retry client
id + refusal keeps draft + everyone/split params,
stop/continue settle + refusal notice, older page,
close keeps timeline). Seeded scenes snapped and
eye-checked (light/dark/empty). ohmyrust audit
--changed: 0 errors (file-size/clone warnings,
pre-existing pattern). `CARGO_BUILD_JOBS=1`.
