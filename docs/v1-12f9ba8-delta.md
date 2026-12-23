# v1 delta audit: 8e4c057 (0.4.0) -> 12f9ba8 (0.4.1)

Audit only, 2026-12-23. Source: `gh api
repos/efrizalde/koko/compare/8e4c057...12f9ba8` (117 commits, 115
files) plus per-commit messages/patches for the desktop and
shared-client items, cross-checked by grep/reading of koko-rune
`src/` at main `a44550a`. No v1 code was cloned, built, or run.
Mobile-only items are ignored except where they land in shared
`packages/koko-client` code desktop also uses.

Of the 117 commits, 74 are merges / merge-main churn. The 34
substantive commits split: 15 `[mobile]`, 15 `[desktop]`, 1
`[client]`, 1 `[quote]`, 1 `[security]`, 1 `[release]`. Files:
54 `apps/gpuix` (desktop), 45 `apps/mobile`, 10
`packages/koko-client`, 6 root/security. **Zero files under
`crates/`** — see daemon verdict below.

Status key: **ported** = koko-rune already has it, **owed** =
desktop-visible and missing/partial in koko-rune, **n/a** = no
corresponding surface/mechanism in koko-rune today (revisit if
that surface lands). Status is from source inspection, not
execution.

## Parity labelling (read first)

Every parity number koko-rune currently reports is measured
against refs captured at `b482d8f` (0.3.2), with the `8e4c057`
(0.4.0) delta audited separately — **none of it is measured
against 12f9ba8 / latest main**, and must not be presented as
such. This delta does not re-capture refs. Of the items below,
the ones that would move snaps once refs are re-captured at
12f9ba8 are: file/language icons (every file row), Activity row
markers, markdown Properties panel, Tools settings rows, and
live work-row naming. The rest is behaviour/a11y, snap-neutral.
The bundled kokod pin is also still `b482d8f`
(`src/bundle.rs` `KOKOD_PIN`, `.github/workflows/ci.yml`); moving
it is a separate slice, not done here.

## Daemon RPC: no change

No `crates/` file changed in the whole range: no protocol crate,
no daemon, no store schema. `Cargo.toml`/`Cargo.lock` only carry
the workspace version bump 0.4.0 -> 0.4.1 (`f7a9928`). So: no new
or changed RPC methods, payloads, feature flags, or protocol
version between 8e4c057 and 12f9ba8, and nothing in this delta
requires a daemon newer than 8e4c057. (The pre-existing gap —
bundled kokod still at b482d8f vs the 8e4c057 RPC additions — is
unchanged by this delta, neither widened nor closed.)

## Desktop items

### 414e30e Accessibility: speak search and find counts — owed

Project text search announces "Searching." once, then the final
count / no matches / cap / "Search failed." (new
`contentSearchStatus.ts`), instead of streaming batch counts;
thread find, file find, and diff find counters become polite
live regions (`role="status" aria-live="polite"`), matching
preview find; the diff-find spoken count waits until patches
load or fail instead of announcing partial totals.
koko-rune: search/find surfaces exist in part (`src/search_rpc.rs`,
dock find), but there is no live-region/announcement mechanism
anywhere in `src/` (only the reconnect banner carries
`role="status"`). Owed, and first needs checking what
announcement/accessibility API Rune exposes — that check is part
of the slice, not assumed here.

### 948c8db Edit menu on the remaining raw fields — owed

Right-click edit menu (cut/copy/paste/select-all) wired into the
secret value, secret request, prompt, and form-secret fields —
reading ref-held values at click time so masked fields never cut
or copy and revealed fields act on current text — plus note
title and quick-note title fields.
koko-rune: no edit/context menu exists in `src/` at all, and
several of these fields (secret request/prompt/form secret, note
title editing) are not ported surfaces yet. Owed; lands with or
after those surfaces, with the masked-field rule (never cut/copy
while masked) carried over as a requirement, not a detail.

### deb91ae + 9bf9bb9 Settings Tools: open server sheets from the row — owed

Pressing a Tools server row opens its sheet; pressing a found
row opens the prefilled add sheet, still switched off; Edit/Add
buttons removed (one action, one control); enable switch and
the one fix action stay outside the press area; hover fill,
pointer cursor, keyboard focus ring, Enter/Space to open.
Follow-up copy: missing-secret lines say "Use Add token",
variable-only line says press the row to add a default.
koko-rune: `src/settings.rs` Tools pane is still the seeded
pre-delta shape — a static `filesystem` value row plus an
"Add server" button patching a local key. No sheets, switch,
fix action, or Add token. Owed as part of the real Tools pane,
not a tweak to the seeded rows. Snap-moving once refs move.

### cf90a56 Transcript: working indicators only on the latest turn — owed

Older segments settle even when their end marker is missing;
historical rows stop being kept mounted as live work (stale
"Working" / Stop controls on older turns).
koko-rune: transcript rows paint a static `tool.label`; there is
no segment-settling / live-work mounting logic in
`src/transcript.rs` to fix yet. Owed with the live transcript
work-row slice; the rule to carry: only the latest turn may show
working indicators.

### 2ca12ce Terminal: exact Cmd chords for copy/paste/find — owed (substrate ported)

On macOS, Cmd+Alt/Ctrl is rejected for terminal copy, paste,
find, and latest; Cmd+C/V, Cmd+Shift+V, Cmd+F, Cmd+End,
Cmd+Shift+End keep working; off-macOS chords unchanged.
koko-rune: `key_bytes` in `src/terminal.rs` already never sends
⌘/Super (`logo`) to the shell, so nothing leaks — but the
copy/paste/find chords themselves are caller-claimed and the
pane hookup is still owed (the function is `dead_code` outside
tests pending that lane). Owed at hookup: claim exactly the
chords above, reject Cmd+Alt/Ctrl variants, with the modifier
matrix covered by tests as v1 does.

### 03992f1 + f33499b OS badge resync — n/a today

A refused badge update is remembered as unapplied, resent once
on focus regain, and not retried on ordinary refreshes while
unchanged (only focus regain, the toggle, or a changed count
resends).
koko-rune: no OS badge exists — only the `badge_count` settings
toggle (`src/settings.rs`). n/a until an OS badge is ported;
when it is, port this refused-count state machine with it
rather than rediscovering it.

### 429202e Markdown Properties panel starts folded — owed

Front-matter Properties panel folds when a file has more than
two properties, header showing count plus status/type/created
summary; one header stop with expanded state opens the same
editable table, drafts/errors kept while folded; panel keyed by
file so each opens in its starting state.
koko-rune: no front-matter/Properties surface in `src/` at all.
Owed with the markdown-preview surface. Snap-moving for
markdown files with front matter once refs move.

### 00aa03d + 392c72c + 3b589cc Shared language/file icon registry — owed, biggest visual item

File-icon mapping moves into `packages/koko-client`
(`fileIcons.ts`, +750 lines): 110 brand marks, up from 15
(Dart, Flutter, Go, C++, Swift, Kotlin, Ruby, HTML, CSS,
Angular, Next.js, Nuxt, Astro, Docker, Kubernetes, Terraform,
tool-config signatures, …); distinct generic kinds for
database/markup/schema/key/binary/build; lockfiles get a lock
glyph instead of the settings gear; file rows coloured from the
registry on every desktop surface, ink marks take theme text
colour. Follow-ups fix brand-path rounding and ink colour for
near-black Angular/Netlify marks.
koko-rune: dock file rows use one glyph choice by dir/file and
transcript uses a single generic `FILE_ICON`; there is no
language/brand registry. Owed, and the most snap-visible item
in this delta — every explorer/diff/edited-files row changes.
Port the registry as data (name/extension -> mark + colour),
including the two follow-up fixes, not the pre-fix shapes.

### fc51519 Sidebar Activity row markers + tooltips — owed

Unsent-draft pencil and worktree fork icons move out of the
Activity row top line into the bottom-right under the relative
timestamp (Projects view unchanged), wrapped in tooltips
("Unsent draft", "Worktree: <branch>"); Pin/Unpin tooltip added
to the thread-row hover action.
koko-rune: Activity list exists (`activity_list` in
`src/projects.rs`) but has no draft/worktree markers and no
tooltips. Owed; small but snap-visible in Activity view. Note
the markers also imply per-thread unsent-draft and worktree
state reaching the row, which koko-rune does not carry yet.

### 213cf42 Sidebar sticky header out of list layout flow — n/a today

Sticky section header becomes an overlaid viewport with
constant-height clip (`stickyHeaderAt()`), so the virtual list
never resizes or clamps scrollTop; keyboard-focused rows scroll
clear of the 28px overlay.
koko-rune: the sidebar list is a plain scrolling column with
in-flow section rows — no sticky header, no virtual list — so
the bug this fixes cannot occur. n/a until/unless a sticky
header is ported; if it is, build it as an overlay from the
start.

### 00042df Share image chunks within web-view message limit — n/a

Share-image base64 is sent in 60 KiB messages to leave room for
JSON metadata under the native web-view limit.
koko-rune: no share-image feature and no web-view bridge. n/a.

## Shared koko-client items

### eb888ba Name the running work in live rows — owed

A queued read/search gives way to other work in flight in the
live tail so a slow command is named while it runs; command
labels look through `time`/`nice` wrappers (options and
redirections, whole-strip bail on any unrecognized shape); a
search limited to a file pattern names the pattern when there
is no folder (structured glob/include keys and shell glob
flags); the work row renders search scope (folder basename or
file pattern), matching the chip row. (`toolActivity.ts`
+161/-29, `workRun.ts` +19/-3.)
koko-rune: no live-tail naming, wrapper unwrapping, or search
scope rendering; tool rows paint the daemon/seeded label as-is.
Owed with the live work-row slice (same slice as cf90a56).
Carry the conservatism: unrecognized wrapper shape keeps the
old label, never guesses a program.

### 39e345c Quote cap on whole characters — n/a today, owed with quotes

Shared `capQuoteChars` (4000 cap) leaves out a character whose
UTF-16 surrogate pair straddles the cap instead of keeping its
first half; routed through shared quote text, file quote text,
and both chips; a stored chip exactly at cap drops a trailing
half character on restore.
koko-rune: no quote-chip feature or 4000-char cap exists (only
markdown blockquote parsing). n/a today. When quotes land, note
the semantics are UTF-16 code units in v1; a Rust port must
decide explicitly whether the cap counts chars, graphemes, or
UTF-16 units to match v1 truncation points, and never split a
character either way.

### machines.ts phase-timer fixes (3003705/c83ef03, 06155ae/938a3d4) — owed to verify

Labelled `[mobile]`, but the change is in shared
`packages/koko-client/src/machines.ts`: a phase timer that
fires a hair before its boundary re-arms instead of applying
the pre-boundary phase, and if the offline window already ran
out while arming, the offline transition lands immediately
instead of leaving status stuck at reconnecting with no timer.
koko-rune: machine status is its own fold (`src/machines_rpc.rs`,
daemon-driven), with no phase timer/grace window of this shape
found in `src/`. Not ported; owed is only a check when the
machines live-status slice lands — if koko-rune grows a
reconnecting->offline grace timer, it needs both edge cases;
if status stays purely daemon-driven, this stays n/a. Recorded
here so the shared-client change is not lost as "mobile".

### fileDiffMatch.ts (683eb81, mobile file-link diff) — n/a today

New shared helper: which changed file a chat file link names —
exact/renamed-old path wins, unique suffix matches, ambiguous
refuses, absolute paths match the longest changed path they end
with. Desktop does not consume it in this delta (mobile "open
diff from file link" does).
koko-rune: no open-diff-from-file-link. n/a; if that feature is
ported, port this matching rule (especially refuse-on-ambiguous)
with it.

### fileIcons.ts / quoteText.ts

Covered above under icons (00aa03d) and quote cap (39e345c);
they are the koko-client halves of those desktop items.

## Release / security / docs

- `f7a9928` version bump to 0.4.1 + `CHANGELOG.md` +
  `releaseHistory.json`: n/a as code; the changelog is the
  index this audit was checked against (23 updates listed).
- `381799f` security: bump es-toolkit, except domutils highs
  (`security/js-advisory-exceptions.json`, lockfiles): n/a —
  koko-rune ships no JS; nothing to bump.
- `DESIGN.md` quote-part paragraph: describes the mobile
  quote-part sheet; n/a for desktop, noted only so the design
  doc delta is accounted for.

## Summary for R5 planning

Nothing here blocks on the daemon (no RPC change), and nothing
is already ported except the terminal substrate (Cmd never
reaches the shell). Owed, in rough snap/visibility order:
file-icon registry (00aa03d), Activity markers (fc51519),
Properties fold (429202e), Tools row sheets (deb91ae), live
work-row naming + latest-turn-only working (eb888ba, cf90a56),
edit menu on raw fields (948c8db), search/find live regions
(414e30e), exact terminal Cmd chords at pane hookup (2ca12ce).
n/a until their surfaces exist: OS badge resync, sticky header,
share-image chunking, quote cap, file-link diff matching,
machines phase timer (verify at machines slice). Parity numbers
remain vs b482d8f/8e4c057 refs, not 12f9ba8, until refs are
re-captured at the new pin.
