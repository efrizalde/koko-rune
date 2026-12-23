# v1 delta audit: 12f9ba8 (0.4.1) -> 081d21c (0.4.2)

Audit only, 2026-12-23. Source: `gh api
repos/efrizalde/koko/compare/12f9ba8...081d21c` (17 commits, 21
files) plus per-commit messages/patches for every substantive
commit, cross-checked by grep/reading of koko-rune `src/` at
main `f16e984`. No v1 code was cloned, built, or run. The one
mobile-only item is noted, not ported.

Of the 17 commits, 8 are merges. The 9 substantive commits
split: 5 `[desktop]`, 1 `[desktop]` docs, 1 `[mobile]`, 2
`[release]`. Files: 13 `apps/gpuix` (desktop), 5 `apps/mobile`,
3 root (`CHANGELOG.md`, `Cargo.toml`, `Cargo.lock`). **Zero
files under `crates/` and zero under `packages/koko-client`** —
see daemon verdict below.

Status key: **ported** = koko-rune already has it, **owed** =
desktop-visible and missing/partial in koko-rune, **n/a** = no
corresponding surface/mechanism in koko-rune today (revisit if
that surface lands). Status is from source inspection, not
execution.

## Parity labelling (read first)

The current pin is `8e4c057` (0.4.0): bundled kokod
(`src/bundle.rs` `KOKOD_PIN`) and the refs the parity numbers
are measured against. A `refs-36e2241` lane is in flight in
parallel (not this audit); until it and a pin bump land and
are accepted, **every parity number koko-rune reports is vs
8e4c057 refs and must not be presented as vs 081d21c / latest
main**. This delta does not re-capture refs, move the pin, or
re-measure anything. Of the items below, the only one that
would move snaps once refs are re-captured at 081d21c is the
list indent (3f2a802 — it widens the marker column for every
list, ordered or not). The rail tick change (82e36ba) is
paint-only with identical rest geometry, and the rest is
behaviour, snap-neutral.

## Daemon RPC: no change

No `crates/` file changed in the whole range: no protocol
crate, no daemon, no store schema. `Cargo.toml`/`Cargo.lock`
only carry the workspace version bump 0.4.1 -> 0.4.2
(`cf0709d`). So: no new or changed RPC methods, payloads,
feature flags, or protocol version between 12f9ba8 and
081d21c, and nothing in this delta requires a daemon newer
than 12f9ba8. (The pre-existing gap — bundled kokod still at
8e4c057, two releases behind — is unchanged by this delta,
neither widened nor closed; moving the pin is the in-flight
refs lane's business, not this audit's.)

## Desktop items

### 3f2a802 Transcript: multi-digit list numbers on one line — owed

`transcriptMarkdownStyle` (`apps/gpuix/src/native/markdown.ts`)
changes `listIndent: 20` to `listIndent: 2.5 * textSize` —
35px at the default 14px text size, scaling with the text
size setting. `listMarkerGap` stays 5, so the marker gets
indent-minus-gap = 30px: room for three digits and a period
(`100.`) on one line instead of wrapping inside the old 15px.
The comment in v1 is explicit that GPUIX wraps markers within
that box; nothing else in the style changes (marker size 4,
item gap 4, child gap 10.4 all unchanged). Because the indent
is shared, unordered lists get the wider marker column too —
this is the one snap-moving item in the delta.
koko-rune: `src/transcript.rs` has no ordered-list parsing at
all. `parse_blocks` only recognises `- ` / `* ` items into
`Block::List(Vec<String>)`, painted with a fixed 18px-wide
bullet label (`pl(4.0)`); a `10. foo` line falls through to
prose and paints as literal text. So the delta behaviour is
not just unported, the surface it adjusts does not exist yet.
Owed slice (`src/transcript.rs` only): parse ordered items
(carrying the number in `Block::List` or a sibling variant),
paint the marker in a column matching the new indent at 14px
text — exact column/gap split to be confirmed against
re-captured refs rather than assumed from GPUIX's
indent-minus-gap semantics — and keep the bullet column the
same width so mixed lists align. Tests: 9/10/100-item lists
parse with numbers intact, marker column width pinned.

### 82e36ba Scroll perf: render only what moved — n/a today, verify

Two halves. (1) Native fork pin bump in
`apps/gpuix/native/FORK`: gpuix `4138fba` -> `40483e4`, zed
`7e21dd4` -> `cce15e4` (both forks' `scroll-frames` branches,
one commit each; 35fd145 then notes they were fast-forwarded
into both forks' `koko` branches 2026-12-23). Behaviour: a
smooth wheel step and a scroll-bar drag render only the view
they belong to (no `window.refresh()`), a motion asks only
its own virtual row for another frame, and unchanged
`paintTransform`/`paintTranslate` sources are not re-parsed
or re-solved per frame. No shader change; built/tested on
Windows per the FORK note. (2) The message rail's ticks
(`apps/gpuix/src/transcript/rail.tsx`) animate as a paint
transform instead of a layout width: fixed width `TICK`,
`paintTransform` `scaleX` by distance (1 / 0.68 / 0.44 / 0.25
at distance 0/1/2/more, unchanged), origin `[0, 0.5]`,
`retain: true`, transition `TICK_EASE` — the old spring
(stiffness 360, damping 32, mass 0.6) fitted to a 0.54s
cubic-bezier `[0.29, 0.73, 0, 1]`, within half a pixel of it;
reduced motion still means duration 0. Rest geometry is
identical; only the animation path changes.
koko-rune: neither half has a counterpart to port. There is
no gpuix/zed fork — Rune owns rendering, and transcript
scrolling is `ScrollSpec::default()` (`src/transcript.rs`);
whether Rune re-renders only what moved on scroll is a
framework property to verify by measurement, not app code to
copy. The prompt rail (`prompt_rail` in `src/transcript.rs`)
is a static seeded ornament — five fixed ticks
(7/11/16/11/7px) at an absolute position, no hover, no
highlight tracking, no animation — so there is no layout-width
animation to convert. n/a today. Owed is only a check, twice:
when the live prompt rail is ported, animate tick width as a
paint transform (or Rune's equivalent) from the start with
the 0.54s fitted curve, never as layout; and scroll-frame
cost on a long transcript should be measured once against
v1's claim rather than assumed equivalent.

### 8f56a1c Pulls: bot mentions and package scopes stay plain — owed

The mention linkifier in `apps/gpuix/src/pulls/markdown/
forgeFormat.ts` gains three negative lookaheads after the
handle: not followed by `[bot]`, not followed by `/`, and
not followed by a hyphen plus alphanumeric. Exact behaviour,
pinned by
the new `forgeFormat.test.ts` cases: `@dependabot[bot]`,
`@my-ci-bot[bot]`, `@acme/pkg`, `@my-org/pkg` — including
parenthesised — stay plain text, whole and unlinked; the
hyphen guard stops a shorter handle linking out of either
(`@my` out of `@my-ci-bot[bot]`, `@my-org` out of
`@my-org/pkg`). Ordinary mentions still link to
`<origin>/<handle>` with trailing punctuation outside the
link (`Hi @alice.` -> `Hi [@alice](https://github.com/alice).`,
hyphenated `@alice-smith` links whole). Code spans, existing
links, emails, and bare URLs containing `@alice` are
unchanged. Lead-in is still start-of-text, whitespace, or
`(`; handle shape unchanged (alphanumeric ends, hyphens
inside, max 39 chars).
koko-rune: there is no forge-markdown formatter at all — no
`forgeFormat` counterpart, no mention linkifier, no PR/issue
body rendering. The dock Links tab (`src/dock.rs`,
`src/dock_rpc.rs`) paints pull rows (number, title, reason,
+/- counts) and issue rows only; titles paint as plain text.
So nothing in koko-rune currently mis-links a bot mention,
but only because nothing linkifies. Owed with the PR-detail /
body-markdown surface, not before: when that formatter is
ported, these guards and their test cases (bot, package
scope, hyphenated, code/link/email/URL non-interference) are
part of the port, in whatever module owns forge markdown
(new file, e.g. alongside `src/dock.rs` paint code), not a
follow-up fix to rediscover.

### 9d88482 Palette: title matches ahead of project-name matches — owed

Ranking moves out of `Palette.tsx` into new
`apps/gpuix/src/nav/paletteSearch.ts`. Exact behaviour:
matches rank in four tiers — exact-accent label, exact-accent
project-only, folded-only label, folded-only project-only —
where for thread rows the label is the title and the keywords
carry `title + project name`, so a keyword-only thread match
is by construction a project-name match. Input order holds
inside every tier (threads stay newest-first within a tier;
the list is sorted `updated_at` descending before ranking).
Non-thread groups (Suggested, Notes, Tasks, Projects, themes)
keep one tier for label and keyword matches, as before.
Highlight ranges come from the label match only; keywords are
not consulted when the label already matches exactly.
Separately, browsing vs searching splits: with no query the
palette lists the 40 most recent active threads
(`PALETTE_THREAD_BROWSE_LIMIT`); once a query is typed it
filters the full active thread list, so an older title match
past the browsing slice still appears. Archived-tab and
daemon-matched rows are untouched by the ranking (archived
rows only get label ranges attached).
koko-rune: `palette_items` in `src/rest.rs` does none of
this. Matching is `to_lowercase().contains(query)` against
the label only — thread rows match on title alone, the
project name sits in `meta` and is never searched, so
project-name-only matches do not list at all today (the
pre-delta v1 behaviour this commit re-ranks). There is no
accent folding or exact-vs-folded tier (the folding in
`src/search_rpc.rs` `find_ranges` is lowercase-only and
documents that composed/decomposed accents do not
cross-match), no keyword field on `PaletteItem`, no highlight
ranges, no 40-thread browsing slice, and thread order is
project order then recents — the UI `Thread` model in
`src/main.rs` does not even carry `updated_at` (the daemon
row in `src/daemon.rs` does), so newest-first is not
currently expressible in the palette. Owed slice
(`src/rest.rs`, plus `src/search_rpc.rs` / `src/main.rs` as
needed): give `PaletteItem` keywords (title + project name
for threads), port the four-tier stable ranking and the
browse-40/search-all split, carry `updated_at` into the UI
thread model for the newest-first input order, and decide
the accent-folding matcher explicitly (v1's is
`packages/koko-client` `searchText.ts`
`prepareSearchQuery`/`matchSearchText`) rather than extending
the lowercase `contains`. Tests mirror
`paletteSearch.test.ts`: title before newer project-only,
project-only still lists newest-first, match past the
browsing slice appears when searched, exact-accent tiers
with title tier inside each, other groups single-tier.

### b17de2c Transcript: double-click selects whole inline code — owed

Double-clicking inside an inline code snippet selects the
whole snippet, so keyboard copy pastes it exactly and the
quote toolbar records the snippet, not one word. Mechanism
(`apps/gpuix/src/transcript/inlineCodeSelection.ts` +
`quoteSelection.ts`): the second press is noted on mouse-down
(click count >= 2, left button, not right-click), and on the
mouse-up that ends it — same pane/thread/seq/role, within
1000ms, release within 6px of the press on each axis (a
farther release is a drag and keeps exactly what it dragged
over) — the native word selection grows via `setTextSelection`
to the code span containing it. Expansion is conservative:
the snippet's rendered text must occur exactly once in the
painted run the selection reports and must contain the
selected word; the selection must be a single range whose
text matches the recorded selection; prose, prose repeating
the snippet's words, a snippet written twice, a selection
already wider than the snippet, plain clicks, and drag
releases all keep the selection they already have. Spans are
parsed from the message source as they render: fenced
(``` / ~~~, closer at least as long, no info string) and
indented code skipped, escaped backticks skipped, closer is
a later run of exactly the same tick count, CommonMark
one-space trim applied (`\` git status \`` copies as
`git status`), link-text code still expands
(`[\`src/app/main.ts\`](src/app/main.ts)`), all-space spans
ignored.
koko-rune: no part of this exists. There is no text selection
in the transcript, no quote-selection/quote toolbar (only a
"Quote selection" shortcut row in `src/settings.rs` copy),
no click-count handling, and `parse_inline` in
`src/transcript.rs` recognises only single-backtick spans
(no multi-tick runs, no escape handling, no space trim; link
labels are painted as plain label text, so code inside link
text does not even render as code today). Owed, and gated on
a substrate check first: what text-selection API Rune
exposes (read selection + painted run, set selection range)
is part of the slice, not assumed here — v1's design leans
on `getTextSelection`/`setTextSelection` reporting the
painted run. Slice (`src/transcript.rs`, event wiring in
`src/main.rs` if needed): span parser with the fence/indent/
escape/trim rules above, the exactly-once expansion rule,
double-press tracking with the 1000ms/6px drag guard, and
tests mirroring `inlineCodeSelection.test.ts` +
`quoteSelection.test.ts` (multi-word snippet from any word,
own-run snippet, prose, repeated text, wider selection,
fences, padded span, link-text code, drag release, plain
click). If quotes land first, the recorded quote text must
be the expanded snippet, as in v1.

## Mobile item (note only)

### a56cce7 Model picker: exact model ID search first — note only

Mobile only (`apps/mobile`): in model search, a
case-insensitive exact model-ID match (`model-a`) leads the
list ahead of starred partial matches (`model-a-mini`);
browsing and partial searches keep favorites-first in starred
order, then catalog order; the exact row is pulled out of
both the favorites and rest lists so it never duplicates.
No desktop file changed, and nothing here is owed to the
desktop port. Recorded only so it is not lost: koko-rune's
desktop picker (`model_picker` in `src/main.rs`) searches by
display name substring only — model ID is not searched, there
is no exact-ID ranking, and Favorites is a separate rail page
rather than a starred-first section — so if desktop picker
search is ever revisited against a newer v1, this ordering is
the mobile reference, not current desktop behaviour. Do not
port it as a desktop delta on this commit's authority.

## Release / docs

- `cf0709d` + `bd2f92a`: version bump to 0.4.2, `CHANGELOG.md`
  Stable 0.4.2 entry (2026-12-23; bd2f92a adds the palette and
  inline-code updates to it, so the shipped entry lists 6
  updates), regenerated `releaseHistory.json`, mobile version
  strings. n/a as code; the changelog is the index this audit
  was checked against.
- `35fd145`: FORK doc note that the scroll-frames commits are
  on both forks' `koko` branches. Covered under 82e36ba.

## Summary for R5 planning

Nothing here blocks on the daemon (no RPC change), and
nothing is already ported. Owed, in rough visibility order:
list indent + ordered-list parsing (3f2a802, the only
snap-moving item), palette title/project ranking with
browse-40/search-all (9d88482), inline-code double-click
selection (b17de2c, gated on Rune's selection API), forge
mention guards with the PR-body surface (8f56a1c). n/a until
their surfaces/mechanisms exist: scroll-frames fork perf and
rail tick paint transform (82e36ba — verify Rune scroll cost
and build the live rail paint-only when it lands), mobile
exact-ID model search (a56cce7, note only). Parity numbers
remain vs 8e4c057 refs, not 081d21c, until the in-flight
refs lane and pin bump land and refs are re-captured at the
new pin.
