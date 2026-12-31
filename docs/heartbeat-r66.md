# Pal Heartbeat check-in (r66)

v1 judge: `efrizalde/koko` `44e1640` (#2447),
`apps/gpuix/src/pals/Heartbeat.tsx`,
`PalChatHero.tsx`, `transcript/WavyLine.tsx`,
`packages/koko-client/src/palHeartbeat.ts`,
`apps/gpuix/src/composer/quotes.ts`.

## Landed

- In-flow check-in, never a floating overlay: at the
  transcript tail (last scroll-column row before the
  bottom space, Live slice only) and in the empty
  Pal hero, where it replaces the starter prompts
  (max 560 wide). Boxless full-width prose:
  `paddingTop 20 / paddingBottom 8`, message at
  transcript text size, actions `marginTop 10`.
- Gate matches v1: active Pal, canonical chat,
  heartbeat enabled, waiting message left in this
  thread (`heartbeatCard`), plus the caller gate —
  Pal chat, composer present, thread idle
  (`composer_running` proxy), explicit Pal model.
  Nothing paints without a matching message.
- Wavy divider: mirrored `WavyLine` sides (height
  8, half-wavelength 10, amplitude 1.75, stroke
  1.5, brand accent at event alpha 0.36 dark /
  0.45 light), label slot height 22, gap 12,
  divider `paddingBottom 12`. Label: heartbeat
  mark (12px, brand accent at mark alpha 0.8/0.7),
  `Heartbeat` with an inline `· reason` (muted
  0.45 dot, 0.65 truncating reason) or
  `{name} · Heartbeat` without one.
- Actions under one busy guard (`explore | later |
  dismiss | less`): Reply (primary), Explore this
  (secondary), spacer, Later (ghost, "Remind me
  later"), More (ellipsis icon button), Dismiss
  (x icon button). Kit sm geometry: 24 high,
  padX 8, radius 8, 12/16 label; busy keeps the
  label led by a 12px spinner; the rest disable.
- Reply stages the check-in as an assistant quote
  chip in this thread's composer (v1 `makeQuote`
  role assistant + `insertQuoteIntoComposer`):
  trimmed, 4000-char cap with truncated flag,
  "Assistant reply" source label, assistant-leg
  `serializeQuote` on send, same-message re-quote
  merges, 8-chip draft cap. Chips persist with
  source/source_id; pre-existing rows read as
  terminal chips.
- Explore this sends `exploreHeartbeat(text)`
  through the normal chat (draft, attachments and
  chips swapped out and back so it goes alone and
  nothing typed is lost), then dismisses only
  after that send settles OK; a failed send keeps
  the check-in, clears busy, and the send error
  stands. Busy holds until the dismiss settles.
- Later / Dismiss queue `pals.heartbeat`
  later/dismiss at the held revision; busy clears
  on settle either way (v1 `finally`), a refusal
  names itself ("Couldn't update heartbeat. …").
- More menu (210 wide, above the trigger, right
  edges aligned): "Check less often" with detail
  `Every {formatHeartbeatInterval(next)}` (hidden
  at 1440), doubling capped at 1440, success
  toast "{name} will check every {interval}";
  "Heartbeat settings…" opens the settings drawer
  on its Heartbeat page.
- `formatHeartbeatInterval` ported with v1 test
  cases (30m / 1h / 1h 30m / 4h / 24h).

## Honest gaps

- No fresh-arrival motion (v1 `useWaveArrival` /
  `useFresh` draw-out + label rise) and no exit
  `Presence` row collapse; the card appears and
  leaves statically. Rune has no paint-transform
  substrate for this yet.
- No hover tooltip on the divider label (v1 `Tip`
  with `eventHint(at, name)`); the who/when words
  ride the divider row's accessibility label.
  "Later" and "Dismiss" likewise carry labels, no
  visible tips.
- More menu: no outside-press dismissal (trigger
  toggles, a pick closes), no keyboard menu
  navigation beyond press; v1 `Menu` handles both.
- Action row does not wrap (v1 `flexWrap: wrap`);
  at very narrow widths the row can squeeze
  instead of wrapping Later/More/Dismiss below.
- Explore send goes through Rune's composer send
  path with state swapped, not v1 `sendToThread`;
  if the composer refuses (e.g. no model), the
  check-in stays with a notice instead of v1's
  `toastProblem` sentence.
- Seeded `--snap` scenes do not paint the card
  (Live only), so no parity % is claimed for this
  surface; judged against v1 source tokens only.
