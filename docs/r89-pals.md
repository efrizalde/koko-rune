# r89 pals browsing activity phrase (judge koko 4dcaca7 v0.5.8)

Base `9a15932`. v1 read via `gh api` at `4dcaca7`:
`apps/gpuix/src/pals/activityPhrases.ts`
(`resolvePalActivityCategory`: waiting first, then
tool arms in order — `/(^|_)koko_browser_/` browsing,
`/(compact|summariz)/` compacting, subagents,
delegating, searching, testing, tidying — over the
110-phrase table, 10 per category),
`activityPhrases.test.ts` (`mcp__koko__koko_browser_read`
resolves browsing), and `PalChatHero.tsx`
(`useSmartStatus` feeds the live incomplete tool's
name into the resolver for the floating chip).

## Gap

The port's `activity_phrase` (`src/pals_ui.rs`) had
no browsing table or arm at all, and its compacting
arm matched only `compact`. A Pal running a browser
tool therefore fell through to the searching arm on
the `read` substring ("Searching the codebase…"
while browsing), and a `summarize…` tool fell to
generic working. Verified against current code at
base; not the r88/r87 delegation retry work.

## Fixed

- Browsing phrase table added verbatim (10 lines).
- Browsing arm first among tool arms, anchored as
  v1: name starts with `koko_browser_` or contains
  `_koko_browser_`, so `xkoko_browser_read` still
  resolves searching as in v1.
- Compacting arm also matches `summariz`, as v1.
- Test `activity_phrase_categories_and_determinism`
  extended: browser read → browsing, unanchored
  lookalike → searching, summarize → compacting.

## Verification

- Recorded after push (fmt + targeted test / CI).
- No parity number claimed; no seeded scene covers
  a live browser tool. Not release-ready: unsigned,
  no device test.

## Owed

- Signal arms the port's signature cannot see
  (`compacting` idle-compaction block, subagent
  count, delegating, reviewing) — callers pass only
  mark + tool name; widening that seam touches
  `src/main.rs`, outside this lane.
