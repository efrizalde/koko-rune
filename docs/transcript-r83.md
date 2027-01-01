# Transcript (r83)

v1 judge: `4dcaca7` v0.5.8.

## Gap fixed this lane

Retry live countdown: r82's remaining list named
"retry live countdown". In v1, a `provider_retry`
notice counts its reported wait down once a second
while its turn runs (`retryNotice.ts` +
`NoticeText`/`useLoaderSecond`, rows.tsx): the
stated wait rewrites in place ("Retrying in 8 s",
then "Retrying now"), a delay with no stated wait
gains one with its attempt, and settled history
keeps the daemon's words. The port painted the
settled words always, so a rate-limited turn sat
on a stale "Retrying in 13 s" until output landed.

Ported in `src/transcript.rs` plus the poll wiring
in `src/main.rs`:

- The fold keeps the notice stamp and the reported
  fields (`retry_delay_ms`/`attempt`/`max_retries`
  under `api_retry` or `retry`, v1 `retryFields`;
  only fields actually reported, positive integers
  only). Clearing the row clears them too.
- `retry_notice_text` is v1's, whole: remaining
  clamped to the reported delay against clock skew,
  no countdown past an hour or once the turn
  settles, seconds under a minute and minutes
  above, the stated-wait span (`now` / `in under a
  second` / `in N s|min`) rewritten in place, the
  gained suffix otherwise. The reason line is now
  v1 `oneLine` exactly: first line, whitespace
  collapsed, 180 graphemes with an ellipsis (was
  180 chars, no ellipsis).
- Paint counts down on the same liveness as the
  working indicators; `retry_tick`/`retry_pending`
  on the poll repaint once a second while a wait
  stands, standing in for `useLoaderSecond`.

No paint changes at rest: a settled or delay-less
row paints its words as before (bar the grapheme
clip above), so seeded parity frames are
untouched.

## Verification, honestly

- Targeted check/clippy/test results are in the
  lane return; CI is the final judge.
- No parity number is claimed from this lane.

## Remaining, exactly

- Details leftovers: preview toggle.
- Code leftovers: unwrapped horizontal scroll,
  run-in-terminal action, chunked paint in preview
  surfaces, diff full-patch dialog, persisted
  `expandCode` expansion, copy flash in preview
  surfaces.
- Everything else from r82's remaining list
  stands: TableBlock copy menu, `ToolPreviewBody`
  structured bodies + result-card narrowing +
  View-raw/Terminal toggle + find re-windowing,
  math/mermaid/svg renderers, chat-link preview
  dialog width, footer fork/edit/pin/branch/
  regenerate wiring, send-failed card.
