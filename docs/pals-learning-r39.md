# Pals learning rows (r39 lane PALS LEARNING)

Base: `origin/main` aa1a9a0 (r38 merged). v1 judge:
koko `6b5042c` v0.5.0. Sources read via gh api:
`apps/gpuix/src/pals/learning/LearningSettings.tsx`,
`learning/learning.ts`, `pals/PalSettings.tsx` (mount),
`packages/koko-client/src/palLearning.ts`
(`learningRunOutcome`), `shared/lib/format.ts`
(`relativeTime`), `kit/controls.ts` (sm secondary).
RPC types/actions already landed r36
(`pals.learning.get/set/run`, `PalLearningState`);
DescribePal draft already landed r38 (create lane);
learned-skill transcript receipts are the parallel
receipts lane, not here.

## Landed

- Memory page of the Pal settings drawer mounts the
  real Learning & routines rows under the v1 heading
  (was a named not-built line): Nightly review switch
  (checked = memory on && nightly, disabled + dimmed
  while memory is off, v1 copy both ways), Weekly tidy
  switch (one for every Pal), last-review line
  ("Reviewing now" / "Last review {when}: {outcome}" /
  "No review yet", v1 `when`/`relativeTime` rounding:
  just now, Nm/Nh/Nd/Nw ago, "on Dec 3" from five
  weeks) with the run summary under it while not
  running, and Run review now (sm secondary, disabled
  while memory off / a run is running / starting / the
  Pal is not active).
- Wiring (v1 `usePalLearning`): `pals.learning.get`
  queues on Memory-page entry, on reconnect while the
  rows are mounted, and on `pals.changed` naming this
  Pal or none while mounted. Rows paint nothing but
  the heading until the state answers; a
  method-not-found daemon hides them (heading stays,
  v1); other read failures keep the held state.
  Switches queue `pals.learning.set` with only the
  flipped field and adopt the answer whole (no
  optimistic flip, v1); Run queues
  `pals.learning.run` busy-guarded (`starting`) and
  adopts its answer. Set/run refusals notice named
  ("Couldn't change the learning settings. …" /
  "Couldn't review {name}. …", v1 toastProblem
  actions); offline mutations settle through the same
  named not-connected path as the rest of the drawer.
  Another Pal's state never adopts.
- Seeded `pal-settings-memory` scene now seeds a
  learning state (nightly + tidy on, last review
  updated with summary), so the snap shows the rows.

## Still owed (exact)

- Busy spinner glyph on Run review now while starting
  (disabled paint + busy guard landed; no spinner
  asset in the drawer yet) and switch slide animation
  (kit Switch motion, app-wide).
- Toast paint for set/run refusals (notice line
  meanwhile, house pattern); RPC error code through
  the daemon (method-not-found matched on message
  text, house pattern).
- Last tidy line: v1 shows none (only last review);
  `last_tidy` rides the state unused, as in v1.
- Parity % vs 6b5042c refs: no Pal settings reference
  frame captured yet; seeded scene is the capture
  target, no number claimed. Not release-ready:
  unsigned, no device test.
