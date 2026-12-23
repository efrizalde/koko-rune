# Delta port lane B: v1 62b5248..141fec4 (desktop)

Judge: v1 source at `141fec4`. Branch `feat/delta-141-b` off
main `0d66f2d`. Four pieces, each recorded from v1 first,
ported with logic tests. Not merged; not release-ready
(unsigned, Grope's Windows device test still zero).

## 1. Settings search filters Tools servers (43caa04, ae5ecc4)

Landed `c5be6cf`. SearchField at top of Settings > Tools
beside Add server; filters saved + found servers by name,
address/command, source-agent display name, case-insensitive
trimmed. Sections with no matches hide (Servers stays while
unloaded/error, Found stays while found unloaded), the
"full" row hides while searching, hidden saved servers
needing attention are counted (`{n} hidden server(s)
need(s) attention.`), empty state `No servers match
"{query}".` with no Clear search button (ae5ecc4; the field
x and Escape are the clear controls). Test:
`tools_search_filters_and_counts_hidden_attention` ports the
v1 `toolsModel.test.ts` search suite.

## 2. Copy a file itself from file menus (a267c76, 5b5d139)

Landed `e478193`. `src/copy_file.rs` ports v1
`platform/os.ts` exactly: macOS JXA `writeObjects`
NSURL, Windows PowerShell `-EncodedCommand` (base64
UTF-16LE, path on stdin, `SetFileDropList` +
`SetDataObject($d,$true)`), Linux `xclip`/`wl-copy`
`text/uri-list` with `fileUri + "\r\n"` on stdin, per-segment
`encodeURIComponent` file URIs, 5s timeout, path never in
argv. Refusals match v1 sentences: missing file, folder,
Koko state folder (v1 state dirs plus this app's own
`KokoRune` dirs). Success notice `File copied - {name}
pastes as a file now.` Surfaces: editor header file-actions
menu (Copy file / Copy relative path / Copy absolute path)
and a live-only Explorer header Copy file button.

Gaps, named: edited-files menu, chat file-link menu and
video viewer bar do not exist in rune yet, so no Copy file
there; Explorer copy is a header button, not a row context
menu (no row menus exist); editor menu is the copy subset
(no Open/Reveal/Send-to/Copy contents); remote-file
download-before-copy not implemented (dock is local
project only); copy runs synchronously on press.

## 3. Sessions resume picker names the agent on title collisions (24be23d)

Landed `15496f5`. New `src/sessions.rs`: real resume picker
(dialog 672, header copy, search field, 180ms debounced
server-side search, `sessions.list` per provider in v1
`SESSION_PROVIDERS` order, newest-first merge, 100-row cap,
per-provider error lines, empty/loading copy, footer hints,
Resume session/Open thread/Opening... labels,
`sessions.resume` -> thread). `colliding_session_labels`
ports v1 exactly: trimmed title or "Untitled session",
case-insensitive collision count within shown rows, agent
named via v1 provider display names (claude-code "Claude
Code", pi "pi", omp "Oh My Pi", acp "ACP agent", unknown =
kind) unless it equals the title, label
`[title, agent, folder, "In Koko"].join(", ")`, agent paints
in the secondary line and the row a11y label. Folder =
owning project by cwd prefix, else cwd basename. Both v1
collision tests ported verbatim.

Gaps, named: first page per provider only (no cursor
paging / Load more), no agent/project filter chips, no
refresh button, no provider-availability check (all 8
asked, errors named per provider), no machine scope, no
provider marks.

## 4. Declined question answers return to composer (2919c24, 2454237)

Landed `893f402`. Draft model ports v1 `questionDrafts.ts`:
worth-saving (touched values or attachments), restore lines
(`For "{question}": {values}`), restore attachments deduped
by asset/path, `mergeRestoreText` (append after existing,
never duplicate), defensive parse (kind whitelist,
asset-or-path required), `restorePending`, prune to newest
50. Typed custom field on live question and
ui_input/ui_editor cards ("Your answer" / "Type your
answer"); declining returns the line merged into that
thread's composer with attachments back as chips once, or
keeps the draft restore-pending when another thread's
composer is showing. Restore notice: "Your typed answer is
saved" / "Restore them into the composer to review and
send." with the hint wrapping/shrinking so it cannot clip
behind Dismiss/Restore at narrow widths (2454237). Drafts
persist to `<app root>/question-drafts.json` (live only;
seeded scenes never load). Secret answers are never saved
or returned; declining with nothing typed leaves the
composer untouched. v1 `questionDrafts.test.ts` cases
ported plus decline/secret/form tests.

Gaps, named: single-question cards only (multi-question
step flow not ported), no attach UI on the question card
(kept/persisted attachments restore, none can be added
there yet), no expired-question detection (notice covers
restore-pending only, expired title/hint variants not
painted), option picks are immediate answers so a declined
draft carries typed text, not a prior pick; mobile parts of
2919c24 out of scope for this desktop lane.

## Gate

See branch CI after push; local gate run before push:
`cargo fmt --check`, `cargo clippy --all-targets --
-D warnings`, full `cargo test`, `ohmyrust` audit.
