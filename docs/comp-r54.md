# Composer r54 — skill insert-as-text (#857) + skill list

Lane `feat/comp-r54`, base `origin/main`
`ed716f2` (r53 merged). Judge: koko
`a29d4c6`, delta audited `7d6028d..a29d4c6`
(360 commits) via `gh` patches. Composer
delta in range: skill insert-as-text
`1b93085` + `130279c` + `166f9a9` (#2112),
queued-row hover Steer `0bd4050`, attachment
budget per-file refusal `3999da0`, remote
new-chat queue on mid-create drop `a5dfc3c`,
image-preview attach-region `eb1a656`, Pal
single Stop/Send button `37e6670`, plus
spoken-results bulk (other lanes). Biggest
first: skill insert — and it was entirely
missing, because the `$`/`/` completion list
itself was missing (no `skills.list` call,
no trigger, no menu). This lane ports the
skill arms of that list with the insert.

## v1 record (a29d4c6)

- Shift+Enter on a skill row in the `$` and
  `/` lists (plugin rows in `@` too) inserts
  the skill's instructions as editable prompt
  text; Enter keeps the `$name` chip pick.
- Body read through `skills.read` (only a
  skill the chat's machine lists for its
  project and agent), capped 64 KB, front
  matter left out; the typed trigger is
  replaced in one undoable edit.
- Draft changed/extended during the read,
  too long, or no instructions: draft left
  alone, plain notice. Offline machine:
  "Couldn't insert {name}: its computer is
  offline."
- Highlighted row shows "⇧↩ Insert as text"
  (attached rows too, left of the remove
  mark in `@`); while reading, "Inserting
  text…", and Send holds with "The skill
  text is still loading. Send once it is in
  the draft."

## Ported

- `src/skill_text.rs`: trigger rules
  (`skillTriggerAt` letter-led `$` query +
  prefix punctuation; `/` whitespace-before,
  `skill:` narrowing), ranking (`fuzzyScore`/
  `rowScore`/`scoreSkills`: own skills then
  other agents' folders on `$`, 12 each;
  `/` own only, 16; plugin scope excluded),
  `uniqueSkills`, title/source labels, and
  `skillTextInsertion` verbatim (truncated/
  binary/empty refusals, extended-trigger
  refusal, front matter out via the existing
  `front_matter::split`).
- Daemon `Command::SkillText` /
  `Event::SkillText`: `skills.list`
  (`include_other_agents`) and `skills.read`
  (`max_bytes` 65536) on the chat's machine,
  relay when the thread is remote; context
  is thread machine + own project (else
  draft project, else free-chat id) +
  provider kind/instance (v1 `listClient`).
- Menu: opaque list floating above the
  composer at its width, 36px rows, icon,
  title, muted description, source label,
  attached check, Shift+Enter hint /
  "Inserting text…" on the highlighted (or
  reading) row; empty/loading words as v1.
  Keys: ↑/↓ move (wrap), Enter/Tab pick
  `$name ` (whitespace-after and closing
  punctuation rules), Shift+Enter insert,
  Escape dismisses that trigger; empty list
  claims only Escape so Enter still sends.
  Send (incl. ⌘↵ chord and queued-edit save)
  holds while a read is in flight.
- Seeded scenes unchanged by construction
  (no seeded draft stands in a trigger; the
  list fetch needs a client). No parity
  number claimed.

## Left (named, not hidden)

- The rest of v1 completion: `@` mention
  list (files/threads/notes/tasks/models/
  projects/pulls/folders/attachments and
  plugin-skill rows with their attached
  group + remove mark), slash commands
  ranked beside skills, `#` pull list,
  other-machine "Copy here" rows, ACP agent
  commands, attached-row detach on re-pick,
  fenced-code chip relocation, hover moving
  the highlight, token-chip paint for picked
  `$name` (plain text here; send still
  carries it as text, no skill part).
- Rest of the r54 composer delta, owed:
  queued-row hover Steer `0bd4050`,
  attachment budget `3999da0` (this
  composer's cap is still the stale 25 MB
  with no 20-file/100 MB budget check),
  remote new-chat mid-create queue
  `a5dfc3c`, image-preview attach-region
  `eb1a656` (viewer markup owed since r53),
  Pal single Stop/Send button `37e6670`.
- Menu anchor is the default-window composer
  geometry (thread 422/736, new-chat
  394/792, dock 364/312); a resized window
  keeps that anchor, as other menus here do.
- Not release-ready: unsigned, no device
  test, scroll retest still pending.
- Gate: `cargo fmt` clean; ohmyrust audit
  run (pre-existing warnings only after the
  one new raw-bool param became an enum);
  local `cargo test skill` OOM-killed
  compiling `rune-text` under 12-lane
  contention, retry at jobs=1 still building
  at commit time — CI on push is the gate of
  record (clippy + tests incl. new skill
  units), as r53.
