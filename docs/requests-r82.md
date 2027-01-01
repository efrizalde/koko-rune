# r82 requests: well fill composites over the card

Judge: v1 `4dcaca7` (v0.5.8), refs
`parity/r4/reference-4dcaca7/requests-{light,dark}-1280x820.png`.
r81 parity: requests 94.215 (light 95.49, dark 92.94) — dark
the drag. `docs/parity-r81.md` eye-checked it as "approval
card fill a tone step lighter than the ref"; pixel sampling
the ref says the card itself is exact and the well inside it
is the flat area that is off.

Measured off the ref (flat areas, both themes):

- Card fill: dark #2e2e2e, light #f2f1ec — exactly
  `t.popover`, as painted.
- Content well: dark #343433, light #eae9e4.
- Highlight row: dark #4a503f = accent at 0.17 over the
  card, as painted. Composer bar #2a2a2a, sidebar #1e1e1e,
  content #151515 — all as painted.

Fixed (`src/settings.rs` requests well only):

- The well painted `t.code_bg`, the opaque flattening of
  v1's `codeSurface` over the content surface (#1b1b1a
  dark / #e9e8e2 light). In v1 `codeSurface` is not a
  slab: `theme.ts` resolves it to
  `--app-chat-code-surface`, which `theme.logic.ts`
  sources from `--color-background-user-message` =
  `buttonSecondaryBackground` — the theme ink at alpha
  0.04 light, 0.04 + contrast*0.02 dark, where the
  default seed's normalized contrast is -0.7, so 0.026
  dark. It composites over whatever is under it; on the
  popover card that lands at #343433 / #eae9e4, the ref
  well. `Card.tsx` `useCardTokens.wellFill` is that token
  (glass aside).
- So the well now fills `t.wash(0.026 dark / 0.04 light)`
  instead of `t.code_bg`. Dark moves from 27 to ~51-52
  per channel (ref 52); light from 233 to ~233 (ref 234).
  The well is ~702x40 of the 1280x820 frame, ~2.7% of
  pixels sitting ~25 levels off in dark — that is the
  2.55-point light/dark split at r81, so dark should
  land near light's 95.49 at the next measure. No parity
  % claimed here; the r82 measure is the verdict.
- Transcript/output code surfaces keep `t.code_bg`: they
  sit on the content surface, where the flattening is
  the right composite. Only the requests well sits on
  the raised card.

Verification: `cargo fmt --all -- --check` clean.
Compile/clippy/test verdict left to CI on the branch
(12-lane contention locally) — not claimed green here
unless the branch CI run says so.

Still owed, named plainly (carried from r81): StatusRow
surfaces, AccountCards / Activity / PlanStrip /
ScheduleCard / TypingHint (typing guard) / VisualAnswer
surfaces, decline note for summoned
sign-in/permission/SSH cards (choices.tsx; those cards
are not row cards here yet), and the question card's
fuller v1 shape (multi-question steps/review,
multi-select Space toggling with an explicit Send,
free-row field open/close beside a picked option,
option descriptions/previews, attachments in the
payload). Glass-material well fill (v1 `rgba(0,0,0,0.16)`
under glass) is also unpainted: the card paints solid
popover in every material here.
Not release-ready: unsigned, no device test.
