# r89 main lane

Judge: koko v1 `4dcaca7` (v0.5.8).

## Card tone candidate — checked, not a token gap

`docs/parity-r81.md` notes requests-dark's approval
card fill a tone step lighter than the ref. The fill
is `t.popover` in both: v1
`transcript/Requests.tsx` `StackedPanel` paints
`frostFill(g, 'composer', t.popover, 'frostStacked')`,
and v1's dark popover token is pinned
`DARK_POPOVER = "#2e2e2e"`
(`shared/lib/kit/theme/theme.logic.ts`), exactly
`Tokens::of(Dark).popover` here. Changing the token
would break every other popover surface; the residual
is not a main.rs token fix.

## Gap fixed: request collapse keyed by id

v1 `requests/collapse.ts`: collapse state is a
module-level set keyed by request id — "A new request
has a new id, so it always surfaces expanded; a
collapsed id is forgotten when its request resolves."
Hiding a card, switching threads, and coming back
keeps it folded.

Here collapse was one bool (`settings.requests_open`)
reset whenever a transcript snapshot's front id
changed, so revisiting a thread re-expanded a card
the reader had hidden. `apply_requests` in
`src/main.rs` now notes the outgoing front's fold,
forgets folded ids a same-thread queue no longer
carries, and opens the arriving front only when its
id is not folded. One test:
`hidden_request_stays_folded_across_thread_switches`.
