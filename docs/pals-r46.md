# Pals chat apps settings (r46 lane PALS BEHAVIOR)

Base: `origin/main` 09a1116. v1 judge: koko
`7d6028d` (re-verified latest main via gh at lane
start). Recorded from v1 as text:
`apps/gpuix/src/pals/channels/{ChatApps,model,store}.tsx/ts`
+ `model.test.ts`, client guest-limit constants
(1/5/50).

## Audit (what was actually left)

Group settings sheet (r41), preset portraits
(r41), uploaded-avatar decode (r42), banner /
What's new host (r41), group plan editing (r42)
and group attachments (r45) had all landed. The
named remainder in the drawer was Chat apps:
`pals_settings.rs` painted "Chat apps aren't in
this build yet" while every `pals.channels.*` RPC
(list/create/update/delete/test/set_secrets) and
the detail-pane read list already existed. That
is this slice. Still owed elsewhere: drag reorder
of Pal cards, Group Details pane, Pals onboarding
flow, memory feed/popover depth.

## Landed

- Chat apps page in the Pal settings drawer (v1
  `ChatApps`): this Pal's connections from
  `pals.channels.list {}` (all Pals held, page
  filters, v1 store), re-read on page entry,
  detail-pane Manage entry, reconnect while
  mounted, and `pals.channels.changed` while
  mounted. Method-not-found paints v1's "Chat
  apps need a newer Koko on the computer this Pal
  lives on."; other list refusals keep held rows.
- Add Telegram/Discord/Slack (`pals.channels.create
  {pal_id, provider}`), busy-guarded, refusal on
  the page problem line; outbound/no-server note
  verbatim.
- Per-connection card (v1 `ChannelCard`): label +
  status chip (Off/Connected/Connecting/Problem/
  Stopped, switch first) + `statusLine` verbatim,
  enable switch, setup-steps toggle (open by
  default on a fresh tokenless card) with v1 steps
  verbatim, secure write-only token boxes (Slack
  bot + app-level; placeholders name saved state;
  only non-empty trimmed boxes travel in
  `pals.channels.set_secrets`, boxes clear only on
  success, "Saved the token" notice), Check tokens
  (`pals.channels.test`, disabled until tokens are
  ready; ok notice names the bot, problem paints
  on the card), owner id box with v1 hints,
  audience radios (people box only beyond owner),
  allowed-chats box, group-reply radios, guests
  section (only beyond owner or with allowed
  chats: guest-access radios, guest-memory switch,
  guest reply limit clamped 1..=50), Reconnect on
  an enabled error card, two-press Remove
  (`pals.channels.delete`, "Removed {label}").
- Id boxes commit on Enter via v1 `parseIds`
  (comma/space/line split, deduped) and queue
  `pals.channels.update` only when the list moves;
  a moved saved value re-seeds the box, an
  unchanged re-read never clobbers typing. Every
  control saves on its own; one channel write in
  flight at a time; refusals paint on the card
  (daemon words kept), busy clears on disconnect.
- Seeded `pal-settings-chat-apps{,-dark}` scenes
  (connected Telegram + fresh Slack with guests)
  and CI snaps. No v1 ref frame for the page
  exists in the parity set, so no parity % is
  claimed.

## Honest deltas / owed

- Id/limit boxes commit on Enter only; v1 also
  commits on blur.
- Remove confirm does not auto-expire after 4s
  (v1 timer); it stays armed until pressed or the
  drawer closes.
- Busy buttons dim instead of v1's spinner;
  refusal lines are "Couldn't … {daemon words}"
  (house shape), not v1 `problemSentence` wrap.
- Drag reorder, Group Details pane, Pals
  onboarding flow, memory feed/popover still owed
  (unchanged).
- Not release-ready: unsigned, no device test.

## Gates

fmt clean local; ohmyrust audit 0 errors / 96
warnings (normalized 96, unchanged); local
clippy/test memory-starved under the 12-worker
swarm, CI gates plainly: run 52030950912 linux
success at f7bd5ba (fmt/clippy -D warnings/test/
snaps), seeded chat-apps snaps eye-checked
light+dark (connected Telegram card, chip, token
box, radios all paint clean). Windows job still
in progress at report.
