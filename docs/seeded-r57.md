# Round57 seeded skill insert-as-text list

Lane `feat/seed052-r57` off origin/main `b49f2c2`
(r55 merged, 96.4077/96.0904 vs koko `a29d4c6`
v0.5.2 = pin = refs = bundled kokod).

## Audit

Of the three named unseeded v0.5.2 surfaces, two
were already seeded in r55 (`docs/seeded-r55.md`):
sidebar group-by-worktree (`projects-worktrees{,-dark}`)
and Usage Profile (`usage-profile{,-dark}`), both
in the CI snap capture. The remaining one was
skill insert-as-text (#857, r54 composer lane):
implemented with unit coverage, but no seeded
draft stood in a `$`/`/` trigger, so no CI frame
ever painted the completion list or its
"⇧↩ Insert as text" hint (docs/comp-r54.md:
"Seeded scenes unchanged").

## Landed

Two scenes (light/dark), CI snaps 136 -> 138:

- `composer-skill-insert{,-dark}`: transcript-tail
  thread composer, draft
  `Review this with $review, then $` with the caret
  on the bare `$`, and a loaded five-skill catalog
  keyed to the chat's `skill_context` so rows paint
  instead of "Loading agent skills". Own skills
  sort first (changelog/Project, release-notes/
  Personal, review/Repo with the attached check,
  run-tests/Project), the other-agent
  security-audit row lists last, and the highlighted
  first row carries the insert-as-text hint.

`seeded_new_surfaces_paint` now also asserts the
seeded menu is not loading, row order, and that
`completion`, first/last rows, `completion-insert-text`
and `completion-attached-2` paint (no empty row).

Capture target only: no v1 ref exists for this
surface yet, so no Δ8 is claimed and the 48-frame
denominator is unchanged. Next refs round should
capture the same `$` list in v1 and add it to the
denominator explicitly. Not release-ready:
unsigned, no device test.
